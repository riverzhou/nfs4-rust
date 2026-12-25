'use strict';
/*
 * Round 666 - dynamic caller probe for the procedural road-marking generator.
 *
 * Installed by capture_markcaller.py through Frida.  No game code or data is
 * modified.  The probe hooks the *export entry points* of vulkana.dll (the
 * same addresses the retail loader stores into dword_9E7Fxx), tracks the
 * game's SELECT_TEXTURE state1 value per thread, and records the x86 return
 * address (= MSVC _ReturnAddress() / [esp] at entry) plus the draw arguments
 * whenever a polygon draw happens with state1 == 4098 / 4104 (slot1 edge /
 * slot7 centre; optional 4108 slot11 and 4289 ZR01).
 */

var G = {
  initialized: false,
  startMs: Date.now(),
  targets: [4098, 4104],
  perKeyLimit: 2,
  windowPerKeyLimit: 2,
  stride: 1024,
  sampleLimit: 1000,
  windowMin: 0,
  windowMax: 0,
  totalDrawCalls: 0,
  totalHits: 0,
  counts: {},
  sampleCounts: {},
  windowCounts: {},
  stateHist: {},
  stateHistOther: 0,
  samples: [],
  errors: [],
  errorCount: 0,
  hooks: [],
  setStateCalls: 0,
  setState1Calls: 0,
  setTextureCalls: 0,
  targetsMap: {},
  // Round 668: flush-origin tracking.  Every target draw is attributed to the
  // per-thread stack of active 46C970 / 510C90 / 510CD0 / 4CA690 entries
  // (call-site return address + list head).  The bump allocator 510B60 is
  // tracked separately so a descriptor node address can be matched back to
  // the exact allocation call site that produced it.
  flush: {
    entries: 0,
    origins: {},
    originSamples: [],
    originSampleCounts: {},
    hitByChainState: {},
    hitByListHead: {},
    hitByChain: {},
    maxDepth: 0,
    stackErrors: 0
  },
  alloc: {
    calls: 0,
    ok: 0,
    failures: 0,
    byCaller: {},
    byCallerSize: {},
    ptrInfo: {},
    ptrCount: 0,
    nodeHits: {},
    nodeMiss: 0,
    nodeStale: 0,
    nodeReadErrors: 0,
    nodeLookups: 0
  },
  originSampleLimit: 200
};
var state1ByTid = {};
var originStacks = {};
var NFS4 = null;
var VK = null;
// The IDA virtual address 0x853B5C is absolute (image base 0x400000).  Frida
// module bases are real, so add only the RVA, not the full VA.
var TICK_VA = 0x853b5c;
var TICK_RVA = TICK_VA - 0x400000;
var DRAW_HOOK_NAMES = [
  { name: '_THRASH_drawquad@16', kind: 'drawquad' },
  { name: '_THRASH_drawquadmesh@12', kind: 'drawquadmesh' },
  { name: '_THRASH_drawtri@12', kind: 'drawtri' },
  { name: '_THRASH_drawtrifan@8', kind: 'drawtrifan8' },
  { name: '_THRASH_drawtrifan@12', kind: 'drawtrifan12' },
  { name: '_THRASH_drawtrimesh@12', kind: 'drawtrimesh' },
  { name: '_THRASH_drawtristrip@8', kind: 'drawtristrip8' }
];

function err(where, e) {
  G.errorCount++;
  if (G.errors.length < 24) G.errors.push(String(where) + ': ' + String(e));
}
function hex(v) {
  var n = (v >>> 0).toString(16);
  while (n.length < 8) n = '0' + n;
  return '0x' + n;
}
function phex(p) {
  try { return p.isNull() ? null : p.toString(); } catch (e) { return null; }
}
function u32(p) {
  try { return p.toUInt32(); } catch (e) { return 0; }
}
function ptrFromU32(v) {
  return ptr('0x' + (v >>> 0).toString(16));
}
function findModule(lowerName) {
  var mods = Process.enumerateModules();
  for (var i = 0; i < mods.length; i++) {
    if (mods[i].name.toLowerCase() === lowerName) return mods[i];
  }
  return null;
}
function findExport(mod, name) {
  try {
    if (mod.findExportByName) {
      var ep = mod.findExportByName(name);
      if (ep) return ep;
    }
  } catch (e) {}
  try { return Module.findExportByName(mod.name, name); } catch (e2) { return null; }
}
function moduleFor(addr) {
  try {
    var mods = Process.enumerateModules();
    for (var i = 0; i < mods.length; i++) {
      var m = mods[i];
      var base = m.base;
      if (addr.compare(base) >= 0 && addr.compare(base.add(m.size)) < 0) {
        return { name: m.name, base: base, size: m.size };
      }
    }
  } catch (e) {}
  return null;
}
function frameDesc(addr) {
  try {
    var m = moduleFor(addr);
    if (!m) return { addr: addr.toString(), module: null, rva: null };
    var rva = addr.sub(m.base).toUInt32();
    return { addr: addr.toString(), module: m.name, rva: rva, rvaHex: hex(rva) };
  } catch (e) {
    return { addr: String(addr), module: null, rva: null };
  }
}

// ---------------------------------------------------------------------------
// Round 668: flush-origin hooks (nfs4.exe fixed RVAs, image base 0x400000)
// and bump-allocator hook.
//
//  sub_46C970 (a1@eax, listHead@[esp+4], count@[esp+8])  -> sub_46C900(listHead)
//  sub_510C90 (a1@eax, pair@edx) -> *pair = listHead, pair[1] = count
//  sub_510CD0 (a1@eax, pair@edx, float@[esp+4]) -> same
//  sub_4CA690 (a1@eax) -> tiny 510C00 / 510C90 / 510B00 wrapper (4 call sites
//                          in sub_4CD4A0, disambiguates that group's flushes)
//  sub_510B60 (out@eax, size@edx) -> bump allocator; on return *out =
//                          allocated address.  Caller return address tells
//                          which producer allocated a descriptor node.
// ---------------------------------------------------------------------------
var FLUSH_HOOKS = [
  { id: 1, label: '46C970', rva: 0x6c970, mode: 'stack2', bytes: '525589e5' },
  { id: 2, label: '510C90', rva: 0x110c90, mode: 'edxPair', bytes: '5156575589e5' },
  { id: 3, label: '510CD0', rva: 0x110cd0, mode: 'edxPair', bytes: '535156575589e5' },
  { id: 4, label: '4CA690', rva: 0xca690, mode: 'viewOnly', bytes: '5256575589e5' },
  { id: 5, label: '510B60', rva: 0x110b60, mode: 'alloc', bytes: '5351565589e5' }
];
var RUNNER_RVA_START = 0x6afa0;   // sub_46AFA0 .. sub_46B366 (kind-0 runner)
var RUNNER_RVA_END = 0x6b366;
var RUNNER_NODE_LOCAL = 0x18;      // [ebp-0x18] = current node in sub_46AFA0

function readU32AtAddr(addrU32) {
  try { return ptrFromU32(addrU32).readU32() >>> 0; } catch (e) { return null; }
}
function bytesAtHex(addr, n) {
  try {
    var b = new Uint8Array(addr.readByteArray(n));
    var s = '';
    for (var i = 0; i < b.length; i++) s += ('0' + b[i].toString(16)).slice(-2);
    return s;
  } catch (e) { return null; }
}
function rvaOfAddr(addr) {
  try {
    var r = addr.sub(NFS4.base);
    var u = r.toUInt32();
    if (u < NFS4.size) return u;
  } catch (e) {}
  return null;
}
function originStackFor(tid) {
  var st = originStacks[tid];
  if (!st) { st = []; originStacks[tid] = st; }
  return st;
}
function originKeyOfFrame(fr) {
  return fr.fn + '@' + fr.retRvaHex;
}
function originChainArray(tid) {
  var st = originStacks[tid];
  if (!st || !st.length) return [];
  var out = [];
  for (var i = st.length - 1; i >= 0; i--) {
    var fr = st[i];
    out.push({
      fn: fr.fn, ret: fr.ret, retRva: fr.retRva, retRvaHex: fr.retRvaHex,
      listHead: fr.listHead !== undefined ? fr.listHead : null,
      listHeadPtr: fr.listHeadPtr !== undefined ? fr.listHeadPtr : null,
      viewPtr: fr.viewPtr !== undefined ? fr.viewPtr : null
    });
  }
  return out;
}
function originChainKey(tid) {
  var st = originStacks[tid];
  if (!st || !st.length) return 'none';
  var parts = [];
  for (var i = st.length - 1; i >= 0; i--) parts.push(originKeyOfFrame(st[i]));
  return parts.join(' <- ');
}
function currentListHeadOf(tid) {
  var st = originStacks[tid];
  if (!st || !st.length) return null;
  for (var i = st.length - 1; i >= 0; i--) {
    var lh = st[i].listHead;
    if (lh !== undefined && lh !== null && lh !== 0) return lh;
  }
  return null;
}
function sampleListNodes(listHeadU32, maxNodes) {
  var out = [];
  if (!listHeadU32) return out;
  var p = ptrFromU32(listHeadU32);
  for (var i = 0; i < maxNodes; i++) {
    try {
      var addr = p.toUInt32();
      if (!addr) break;
      var node = {
        addr: hex(addr),
        next: p.readU32() >>> 0,
        kind: p.add(4).readU16(),
        flags: p.add(6).readU16(),
        texRec: p.add(24).readU32() >>> 0,
        texHandle: null
      };
      if (node.texRec) {
        try { node.texHandle = ptrFromU32(node.texRec).add(4).readU32() >>> 0; } catch (e) {}
      }
      out.push(node);
      if (!node.next) break;
      p = ptrFromU32(node.next);
    } catch (e) { break; }
  }
  return out;
}
function captureOrigin(spec, args, ret, tid) {
  var ctx = this.context;
  var o = {
    seq: G.flush.entries,
    timeMs: Date.now(),
    tick: readTick(),
    tid: tid,
    fn: spec.label,
    ret: ret ? ret.toString() : null,
    retRva: null,
    retRvaHex: 'null',
    listHead: null,
    listHeadPtr: null,
    viewPtr: null,
    arg2: null,
    argsHex: [],
    chain: originChainArray(tid),
    listNodes: [],
    backtrace: { accurate: [], fuzzy: [] }
  };
  try {
    if (ret) {
      var rva = rvaOfAddr(ret);
      if (rva !== null) { o.retRva = rva; o.retRvaHex = hex(rva); }
    }
  } catch (e) { err('origin_retmeta', e); }
  if (spec.mode === 'stack2') {
    o.viewPtr = u32(ctx.eax);
    o.listHead = u32(args[0]);
    o.arg2 = u32(args[1]);
    o.argsHex = [hex(u32(args[0])), hex(u32(args[1]))];
  } else if (spec.mode === 'edxPair') {
    o.viewPtr = u32(ctx.eax);
    o.listHeadPtr = u32(ctx.edx);
    o.listHead = readU32AtAddr(o.listHeadPtr);
    o.arg2 = readU32AtAddr(o.listHeadPtr + 4);
  } else if (spec.mode === 'viewOnly') {
    o.viewPtr = u32(ctx.eax);
  }
  try { o.listHeadHex = o.listHead === null ? null : hex(o.listHead); } catch (e) {}
  if (spec.mode === 'edxPair') o.argsHex = [o.listHeadHex, o.arg2 === null ? null : hex(o.arg2)];
  try { o.listNodes = sampleListNodes(o.listHead, 10); } catch (e) { err('origin_listnodes', e); }
  try {
    if (ctx) {
      var bta = Thread.backtrace(ctx, Backtracer.ACCURATE);
      for (var a = 0; a < bta.length && a < 20; a++) o.backtrace.accurate.push(frameDesc(bta[a]));
      var btf = Thread.backtrace(ctx, Backtracer.FUZZY);
      for (var b = 0; b < btf.length && b < 20; b++) o.backtrace.fuzzy.push(frameDesc(btf[b]));
    }
  } catch (e) { err('origin_backtrace', e); }
  return o;
}
function makeOriginHook(spec) {
  return {
    onEnter: function (args) {
      try {
        G.flush.entries++;
        var tid = Process.getCurrentThreadId();
        var ret = this.returnAddress;
        var rec = {
          hid: spec.id, fn: spec.label,
          ret: ret ? ret.toString() : null,
          retRva: null, retRvaHex: 'null',
          listHead: undefined, listHeadPtr: undefined, viewPtr: undefined
        };
        if (ret) {
          var r = rvaOfAddr(ret);
          if (r !== null) { rec.retRva = r; rec.retRvaHex = hex(r); }
        }
        if (spec.mode === 'stack2') {
          rec.viewPtr = u32(this.context.eax);
          rec.listHead = u32(args[0]);
          rec.arg2 = u32(args[1]);
        } else if (spec.mode === 'edxPair') {
          rec.viewPtr = u32(this.context.eax);
          rec.listHeadPtr = u32(this.context.edx);
          rec.listHead = readU32AtAddr(rec.listHeadPtr);
        } else if (spec.mode === 'viewOnly') {
          rec.viewPtr = u32(this.context.eax);
        }
        var st = originStackFor(tid);
        st.push(rec);
        if (st.length > G.flush.maxDepth) G.flush.maxDepth = st.length;
        var key = spec.label + '@' + rec.retRvaHex;
        G.flush.origins[key] = (G.flush.origins[key] || 0) + 1;
        var sc = G.flush.originSampleCounts[key] || 0;
        if (G.flush.originSamples.length < G.originSampleLimit && sc < G.perKeyLimit) {
          var o = captureOrigin.call(this, spec, args, ret, tid);
          G.flush.originSamples.push(o);
          G.flush.originSampleCounts[key] = sc + 1;
        }
      } catch (e) { err('origin_enter:' + spec.label, e); }
    },
    onLeave: function (retval) {
      try {
        var tid = Process.getCurrentThreadId();
        var st = originStacks[tid];
        if (!st || !st.length) { G.flush.stackErrors++; return; }
        var idx = st.length - 1;
        while (idx >= 0 && st[idx].hid !== spec.id) idx--;
        if (idx < 0) { G.flush.stackErrors++; return; }
        if (idx !== st.length - 1) G.flush.stackErrors++;
        st.length = idx;
      } catch (e) { err('origin_leave:' + spec.label, e); }
    }
  };
}
function makeAllocHook(spec) {
  return {
    onEnter: function (args) {
      try {
        this.__markAlloc = {
          outPtr: u32(this.context.eax),
          size: u32(this.context.edx),
          ret: this.returnAddress,
          tick: readTick()
        };
      } catch (e) { err('alloc_enter', e); }
    },
    onLeave: function (retval) {
      try {
        var a = this.__markAlloc;
        if (!a) return;
        G.alloc.calls++;
        if ((retval.toUInt32() >>> 0) === 0) { G.alloc.failures++; return; }
        var p = readU32AtAddr(a.outPtr);
        if (p === null || p === 0) { G.alloc.failures++; return; }
        G.alloc.ok++;
        var rva = a.ret ? rvaOfAddr(a.ret) : null;
        var rvaHex = rva === null ? 'null' : hex(rva);
        G.alloc.byCaller[rvaHex] = (G.alloc.byCaller[rvaHex] || 0) + 1;
        var k2 = rvaHex + '|' + a.size;
        G.alloc.byCallerSize[k2] = (G.alloc.byCallerSize[k2] || 0) + 1;
        var pk = '0x' + p.toString(16);
        if (G.alloc.ptrInfo[pk] === undefined) G.alloc.ptrCount++;
        G.alloc.ptrInfo[pk] = { rvaHex: rvaHex, size: a.size, tick: a.tick };
      } catch (e) { err('alloc_leave', e); }
    }
  };
}
function findRunnerNode(ctx, retAddr) {
  try {
    if (!ctx || !ctx.ebp || !NFS4 || !retAddr) return null;
    var base = NFS4.base.toUInt32();
    // The direct drawquad call site is inside sub_46AFA0 (return 0x46b319),
    // so this.context.ebp is sub_46AFA0's frame.  Its prologue pushes six
    // registers before `mov ebp, esp`, so the runner's local `a1/node` is
    // [ebp-0x18] exactly as in the Hex-Rays code (the return address is at
    // [ebp+0x18], not [ebp+4]).
    //
    // Clipped draws (return addresses inside sub_454E60 / sub_456C00 /
    // sub_456000) are NOT resolved here: those helpers do `sub ebp, 82h`, so
    // treating [ebp] as a normal frame chain crashed the first version of
    // this function (round668 run: "access violation accessing 0xff0004";
    // nodeLookups 117803 == nodeReadErrors 117803).  Only the direct
    // drawquad path is used for node attribution; it covers ~91.7% of the
    // target hits (round667 counts).
    var r = (retAddr.toUInt32() >>> 0) - base;
    if (r >= RUNNER_RVA_START && r < RUNNER_RVA_END) {
      return ctx.ebp.sub(RUNNER_NODE_LOCAL).readU32() >>> 0;
    }
  } catch (e) { err('findRunnerNode', e); }
  return null;
}

function readTick() {
  try {
    if (!NFS4) return null;
    return NFS4.base.add(TICK_RVA).readU32();
  } catch (e) { return null; }
}
function bumpStateHist(s1) {
  if (G.stateHist[s1] === undefined) {
    var n = 0;
    for (var k in G.stateHist) if (Object.prototype.hasOwnProperty.call(G.stateHist, k)) n++;
    if (n < 512) G.stateHist[s1] = 1;
    else G.stateHistOther++;
  } else {
    G.stateHist[s1]++;
  }
}
function readRvx(p) {
  try {
    var b = new Uint8Array(p.readByteArray(32));
    var dv = new DataView(b.buffer);
    return {
      x: dv.getFloat32(0, true), y: dv.getFloat32(4, true),
      z: dv.getFloat32(8, true), rhw: dv.getFloat32(12, true),
      color: dv.getUint32(16, true) >>> 0, specular: dv.getUint32(20, true) >>> 0,
      u: dv.getFloat32(24, true), v: dv.getFloat32(28, true)
    };
  } catch (e) { return null; }
}
function readVerticesAt(addrU32, maxN, into) {
  var p = ptrFromU32(addrU32);
  for (var i = 0; i < maxN && into.length < 20; i++) {
    var v = readRvx(p.add(i * 32));
    if (v === null) break;
    into.push(v);
  }
}
function bytesHexAt(ptrObj, n) {
  try {
    var b = new Uint8Array(ptrObj.readByteArray(n));
    var s = '';
    for (var i = 0; i < b.length; i++) s += ('0' + b[i].toString(16)).slice(-2);
    return s;
  } catch (e) { return null; }
}
function dumpIndices(addrU32, n) {
  try {
    var b = new Uint8Array(ptrFromU32(addrU32).readByteArray(n));
    var dv = new DataView(b.buffer);
    var u16 = [], u32 = [];
    for (var i = 0; i + 1 < b.length && u16.length < 16; i += 2) u16.push(dv.getUint16(i, true));
    for (var j = 0; j + 3 < b.length && u32.length < 8; j += 4) u32.push(dv.getUint32(j, true) >>> 0);
    return { hex: bytesHexAt(ptrFromU32(addrU32), n), u16: u16, u32: u32 };
  } catch (e) { return null; }
}
function dumpGeometry(kind, args) {
  var out = { vertexSource: null, vertices: [], index: null, count: null };
  try {
    if (kind === 'drawquad') {
      out.vertexSource = 'args[0..3]';
      for (var i = 0; i < 4; i++) {
        var v = readRvx(args[i]);
        if (v) out.vertices.push(v);
      }
    } else if (kind === 'drawtri') {
      out.vertexSource = 'args[0..2]';
      for (var j = 0; j < 3; j++) {
        var t = readRvx(args[j]);
        if (t) out.vertices.push(t);
      }
    } else if (kind === 'drawquadmesh' || kind === 'drawtrimesh') {
      out.count = u32(args[0]);
      out.vertexSource = 'args[1]';
      readVerticesAt(u32(args[1]), 16, out.vertices);
      out.index = dumpIndices(u32(args[2]), 48);
    } else if (kind === 'drawtrifan8' || kind === 'drawtristrip8') {
      out.count = u32(args[0]);
      out.vertexSource = 'args[1]';
      readVerticesAt(u32(args[1]), 16, out.vertices);
    } else if (kind === 'drawtrifan12') {
      out.count = u32(args[0]);
      out.vertexSource = 'args[1]';
      readVerticesAt(u32(args[1]), 16, out.vertices);
    }
  } catch (e) { err('geometry:' + kind, e); }
  return out;
}
function captureSample(hook, kind, ret, s1, hitNumber, args) {
  var ctx = this.context;
  var tid = Process.getCurrentThreadId();
  var o = {
    seq: G.samples.length + 1,
    timeMs: Date.now(),
    tick: readTick(),
    tid: tid,
    kind: kind,
    exportName: hook.names.join(' / '),
    state1: s1,
    hitNumber: hitNumber,
    ret: ret ? ret.toString() : null,
    retRva: null,
    retModule: null,
    args: [],
    argsHex: [],
    argc: hook.argc,
    geometry: null,
    regs: null,
    stack: null,
    backtrace: null
  };
  try {
    if (ret) {
      var m = moduleFor(ret);
      if (m) {
        o.retModule = m.name;
        var rva = ret.sub(m.base).toUInt32();
        o.retRva = hex(rva);
        o.retRvaNum = rva;
      }
    }
  } catch (e) { err('retmeta', e); }

  var maxArgs = hook.argc > 0 ? hook.argc : 4;
  for (var i = 0; i < maxArgs; i++) {
    // Frida 17's Interceptor `args` object only supports indexed reads:
    // touching `args.length` throws "RangeError: invalid array index"
    // (reproduced with frida 17.24.3).  The argc is known from the export
    // name, so read exactly that many entries.
    var raw = u32(args[i]);
    o.args.push(raw);
    o.argsHex.push(hex(raw));
  }
  try {
    o.geometry = dumpGeometry(kind, args);
  } catch (e) { err('geometry', e); }

  try {
    if (ctx) {
      o.regs = {};
      var regs = ['eip', 'esp', 'ebp', 'eax', 'ebx', 'ecx', 'edx', 'esi', 'edi'];
      for (var r = 0; r < regs.length; r++) {
        try {
          var val = ctx[regs[r]];
          o.regs[regs[r]] = val ? val.toString() : null;
        } catch (e2) {}
      }
      if (ctx.esp) {
        var words = [], wordshex = [];
        var sp = ctx.esp;
        for (var w = 0; w < 24; w++) {
          try {
            var wd = sp.add(w * 4).readU32() >>> 0;
            words.push(wd);
            wordshex.push(hex(wd));
          } catch (e3) { break; }
        }
        o.stack = { words: words, hex: wordshex };
      }
    }
  } catch (e) { err('regs', e); }
  try {
    o.backtrace = { accurate: [], fuzzy: [] };
    if (ctx) {
      try {
        var bta = Thread.backtrace(ctx, Backtracer.ACCURATE);
        for (var a = 0; a < bta.length && a < 24; a++) o.backtrace.accurate.push(frameDesc(bta[a]));
      } catch (e4) { err('bt_accurate', e4); }
      try {
        var btf = Thread.backtrace(ctx, Backtracer.FUZZY);
        for (var b = 0; b < btf.length && b < 24; b++) o.backtrace.fuzzy.push(frameDesc(btf[b]));
      } catch (e5) { err('bt_fuzzy', e5); }
    }
  } catch (e) { err('backtrace', e); }
  try {
    o.origins = originChainArray(tid);
    o.originDepth = o.origins.length;
    o.originKey = originChainKey(tid);
    o.listHead = currentListHeadOf(tid);
    o.listHeadHex = o.listHead === null ? null : hex(o.listHead);
    var node = findRunnerNode(ctx, ret);
    o.runnerNode = node === null ? null : hex(node);
    o.nodeAlloc = null;
    if (node !== null) {
      var ni = G.alloc.ptrInfo['0x' + node.toString(16)];
      if (ni) {
        var age = (ni.tick !== null && o.tick !== null) ? (o.tick - ni.tick) : null;
        o.nodeAlloc = {
          callerRva: ni.rvaHex, size: ni.size, allocTick: ni.tick,
          tickAge: age, fresh: (age !== null && age >= -1 && age <= 2)
        };
      }
    }
  } catch (e) { err('origin_sample', e); }
  return o;
}

var TARGETS_MAP = {};
function refreshTargets() {
  TARGETS_MAP = {};
  for (var i = 0; i < G.targets.length; i++) TARGETS_MAP[G.targets[i]] = 1;
}
refreshTargets();

function onSetState(args) {
  try {
    G.setStateCalls++;
    var st = u32(args[0]);
    if ((st & 0xffff) === 1 && (st >>> 16) === 0) {
      state1ByTid[Process.getCurrentThreadId()] = u32(args[1]);
      G.setState1Calls++;
    }
  } catch (e) { err('setstate', e); }
}
function onSetTexture(args) {
  try {
    G.setTextureCalls++;
    state1ByTid[Process.getCurrentThreadId()] = u32(args[0]);
  } catch (e) { err('settexture', e); }
}

function makeDrawHook(hook) {
  return function (args) {
    try {
      G.totalDrawCalls++;
      var tid = Process.getCurrentThreadId();
      var s1 = state1ByTid[tid];
      if (s1 === undefined) s1 = 0;
      if (!TARGETS_MAP[s1]) {
        bumpStateHist(s1);
        return;
      }
      var ret = this.returnAddress;
      var retStr = ret ? ret.toString() : '0x0';
      var key = hook.kind + '|' + retStr + '|' + s1;
      var n = (G.counts[key] || 0) + 1;
      G.counts[key] = n;
      G.totalHits++;
      var tick = readTick();
      // Round 668 attribution: which flush wrapper/call site is the active
      // outer context of this draw, and which bump-allocation created the
      // current kind-0 descriptor node ([ebp-0x18] in sub_46AFA0).
      try {
        var chainKey = originChainKey(tid);
        var chainStateKey = chainKey + '|' + s1 + '|' + hook.kind;
        G.flush.hitByChainState[chainStateKey] = (G.flush.hitByChainState[chainStateKey] || 0) + 1;
        G.flush.hitByChain[chainKey] = (G.flush.hitByChain[chainKey] || 0) + 1;
        var lh = currentListHeadOf(tid);
        if (lh !== null) {
          var lhk = hex(lh) + '|' + s1 + '|' + hook.kind;
          G.flush.hitByListHead[lhk] = (G.flush.hitByListHead[lhk] || 0) + 1;
        }
        G.alloc.nodeLookups++;
        var node = findRunnerNode(this.context, ret);
        if (node === null) {
          G.alloc.nodeReadErrors++;
        } else {
          var ai = G.alloc.ptrInfo['0x' + node.toString(16)];
          if (!ai) {
            G.alloc.nodeMiss++;
          } else {
            var age = (tick !== null && ai.tick !== null) ? (tick - ai.tick) : null;
            if (age !== null && age >= -1 && age <= 2) {
              var nk = ai.rvaHex + '|' + s1 + '|' + hook.kind;
              G.alloc.nodeHits[nk] = (G.alloc.nodeHits[nk] || 0) + 1;
            } else {
              G.alloc.nodeStale++;
            }
          }
        }
      } catch (e) { err('origin_hit', e); }
      var sc = G.sampleCounts[key] || 0;
      var wc = G.windowCounts[key] || 0;
      var inWindow = (G.windowMin > 0 && tick !== null && tick >= G.windowMin && tick <= G.windowMax);
      var want = false;
      if (G.samples.length < G.sampleLimit) {
        if (sc < G.perKeyLimit) want = true;
        else if (inWindow && wc < G.windowPerKeyLimit) want = true;
        else if (G.stride > 0 && (n % G.stride) === 0) want = true;
      }
      if (want) {
        var sample = captureSample.call(this, hook, hook.kind, ret, s1, n, args);
        G.samples.push(sample);
        G.sampleCounts[key] = sc + 1;
        if (inWindow) G.windowCounts[key] = wc + 1;
      }
    } catch (e) { err('draw:' + hook.kind, e); }
  };
}

function hookInfo() {
  return {
    ok: G.initialized,
    hooks: G.hooks,
    errors: G.errors,
    errorCount: G.errorCount,
    nfs4: NFS4 ? { name: NFS4.name, base: NFS4.base.toString(), size: NFS4.size, path: NFS4.path } : null,
    vulkana: VK ? { name: VK.name, base: VK.base.toString(), size: VK.size, path: VK.path } : null
  };
}

function setup() {
  if (G.initialized) return hookInfo();
  NFS4 = findModule('nfs4.exe');
  VK = findModule('vulkana.dll');
  if (!NFS4 || !VK) {
    err('setup', 'nfs4.exe or vulkana.dll module not found');
    return hookInfo();
  }
  var p = null;
  try {
    p = findExport(VK, '_THRASH_setstate@8');
  } catch (e) { err('find:_THRASH_setstate@8', e); }
  if (p) {
    Interceptor.attach(p, { onEnter: onSetState });
    G.hooks.push({ kind: 'setstate', names: ['_THRASH_setstate@8'], address: p.toString() });
  } else {
    err('hook', '_THRASH_setstate@8 not found');
  }
  p = null;
  try {
    p = findExport(VK, '_THRASH_settexture@4');
  } catch (e) { err('find:_THRASH_settexture@4', e); }
  if (p) {
    Interceptor.attach(p, { onEnter: onSetTexture });
    G.hooks.push({ kind: 'settexture', names: ['_THRASH_settexture@4'], address: p.toString() });
  } else {
    err('hook', '_THRASH_settexture@4 not found');
  }
  var hooked = 0;
  for (var i = 0; i < DRAW_HOOK_NAMES.length; i++) {
    var spec = DRAW_HOOK_NAMES[i];
    var addr = null;
    try { addr = findExport(VK, spec.name); } catch (e) { err('find:' + spec.name, e); }
    if (!addr) { err('hook', spec.name + ' not found'); continue; }
    var parts = spec.name.split('@');
    var argc = parts.length > 1 ? parseInt(parts[1], 10) / 4 : 0;
    var hook = { kind: spec.kind, names: [spec.name], address: addr.toString(), argc: argc, spec: spec };
    Interceptor.attach(addr, { onEnter: makeDrawHook(hook) });
    G.hooks.push({ kind: hook.kind, names: hook.names, address: hook.address, argc: argc });
    hooked++;
  }
  // Round 668 flush-origin + allocator hooks (fixed nfs4.exe RVAs).
  var originHooked = 0;
  for (var fi = 0; fi < FLUSH_HOOKS.length; fi++) {
    var fs = FLUSH_HOOKS[fi];
    var faddr = null;
    try { faddr = NFS4.base.add(fs.rva); } catch (e) { err('origin_addr:' + fs.label, e); }
    var got = faddr ? bytesAtHex(faddr, fs.bytes.length / 2) : null;
    if (got !== fs.bytes) {
      err('origin_bytes', fs.label + ' expected ' + fs.bytes + ' got ' + got);
      continue;
    }
    if (fs.mode === 'alloc') {
      Interceptor.attach(faddr, makeAllocHook(fs));
      G.hooks.push({ kind: 'alloc_' + fs.label, names: ['sub_' + fs.label],
                     address: faddr.toString(), rva: hex(fs.rva), argc: 0 });
    } else {
      Interceptor.attach(faddr, makeOriginHook(fs));
      G.hooks.push({ kind: 'flush_' + fs.label, names: ['sub_' + fs.label],
                     address: faddr.toString(), rva: hex(fs.rva), argc: 0 });
    }
    originHooked++;
  }
  G.flush.hooksInstalled = originHooked;
  G.flush.hooksExpected = FLUSH_HOOKS.length;
  G.initialized = hooked > 0 && originHooked === FLUSH_HOOKS.length;
  if (!G.initialized) {
    err('setup', 'drawHooks=' + hooked + ' originHooks=' + originHooked + '/' + FLUSH_HOOKS.length);
  }
  var info = hookInfo();
  try { send({ type: 'markcaller_hooks', payload: info }); } catch (e) {}
  return info;
}

function snapshot() {
  return {
    ok: G.initialized,
    timeMs: Date.now(),
    elapsedMs: Date.now() - G.startMs,
    tick: readTick(),
    targets: G.targets,
    windowMin: G.windowMin,
    windowMax: G.windowMax,
    perKeyLimit: G.perKeyLimit,
    windowPerKeyLimit: G.windowPerKeyLimit,
    stride: G.stride,
    sampleLimit: G.sampleLimit,
    totalDrawCalls: G.totalDrawCalls,
    totalHits: G.totalHits,
    counts: G.counts,
    sampleCounts: G.sampleCounts,
    windowCounts: G.windowCounts,
    stateHist: G.stateHist,
    stateHistOther: G.stateHistOther,
    samples: G.samples,
    errors: G.errors,
    errorCount: G.errorCount,
    hooks: G.hooks,
    setStateCalls: G.setStateCalls,
    setState1Calls: G.setState1Calls,
    setTextureCalls: G.setTextureCalls,
    flush: G.flush,
    alloc: {
      calls: G.alloc.calls,
      ok: G.alloc.ok,
      failures: G.alloc.failures,
      byCaller: G.alloc.byCaller,
      byCallerSize: G.alloc.byCallerSize,
      ptrCount: G.alloc.ptrCount,
      nodeHits: G.alloc.nodeHits,
      nodeMiss: G.alloc.nodeMiss,
      nodeStale: G.alloc.nodeStale,
      nodeReadErrors: G.alloc.nodeReadErrors,
      nodeLookups: G.alloc.nodeLookups
    },
    modules: {
      nfs4: NFS4 ? { name: NFS4.name, base: NFS4.base.toString(), size: NFS4.size, path: NFS4.path } : null,
      vulkana: VK ? { name: VK.name, base: VK.base.toString(), size: VK.size, path: VK.path } : null
    }
  };
}

rpc.exports = {
  configure: function (opts) {
    if (!opts) return true;
    if (opts.targets) {
      var t = [];
      for (var i = 0; i < opts.targets.length; i++) t.push(opts.targets[i] >>> 0);
      G.targets = t;
      refreshTargets();
    }
    if (opts.perKeyLimit !== undefined) G.perKeyLimit = opts.perKeyLimit;
    if (opts.windowPerKeyLimit !== undefined) G.windowPerKeyLimit = opts.windowPerKeyLimit;
    if (opts.stride !== undefined) G.stride = opts.stride;
    if (opts.sampleLimit !== undefined) G.sampleLimit = opts.sampleLimit;
    if (opts.windowMin !== undefined) G.windowMin = opts.windowMin;
    if (opts.windowMax !== undefined) G.windowMax = opts.windowMax;
    return snapshot();
  },
  setup: setup,
  info: hookInfo,
  stats: snapshot,
  tick: readTick,
  reset: function () {
    G.counts = {}; G.sampleCounts = {}; G.windowCounts = {};
    G.stateHist = {}; G.stateHistOther = 0; G.samples = [];
    G.totalHits = 0; G.totalDrawCalls = 0;
    G.setStateCalls = 0; G.setState1Calls = 0; G.setTextureCalls = 0;
    G.flush.entries = 0; G.flush.origins = {}; G.flush.originSamples = [];
    G.flush.originSampleCounts = {}; G.flush.hitByChainState = {};
    G.flush.hitByListHead = {}; G.flush.hitByChain = {}; G.flush.maxDepth = 0;
    G.flush.stackErrors = 0;
    G.alloc.calls = 0; G.alloc.ok = 0; G.alloc.failures = 0;
    G.alloc.byCaller = {}; G.alloc.byCallerSize = {}; G.alloc.ptrInfo = {};
    G.alloc.ptrCount = 0; G.alloc.nodeHits = {}; G.alloc.nodeMiss = 0;
    G.alloc.nodeStale = 0; G.alloc.nodeReadErrors = 0; G.alloc.nodeLookups = 0;
    return snapshot();
  }
};
