// Round 674 stage 1 — C664-A active-race run: read-only observation hooks.
//
// Snapshot payloads are read by the Python driver through ReadProcessMemory;
// this script only adds call-site counters and a tiny ring of entry records
// (registers + 24 stack dwords) for the sites named in
// build/recon/round664/s1_captureplan_REPORT.md §3.1.  It never writes to the
// game, never sends per-call messages and never blocks the game thread with
// large reads.  Entry records exist so the post-run analysis can match an
// argument on the stack / in a register against the racer pointer table.
//
// `rva` is the offset from the nfs4.exe module base (VA - 0x400000), because
// Interceptor.attach is given moduleBase + rva (round673 p208cap3 convention).

var nb = null;
var hooked = false;
var installInfo = {sites: {}};
var errors = [];
var errorCount = 0;
var MAX_REC = 24;
var STACK_WORDS = 24;

var SITES = [
  {name: 'sub_5241C0_ai_driving', rva: 0x1241c0},
  {name: 'sub_448540_sound_event', rva: 0x48540},
  {name: 'sub_44AEA0_wheel_query', rva: 0x4aea0},
  {name: 'sub_449B30_reader_1A4', rva: 0x49b30},
  {name: 'sub_44C430_reader_1A8', rva: 0x4c430},
  {name: 'sub_44BD80_reader_1A4u16', rva: 0x4bd80},
  {name: 'sub_501860_writer_430', rva: 0x101860},
  {name: 'sub_44E380_glow_a', rva: 0x4e380},
  {name: 'sub_44E620_glow_b', rva: 0x4e620},
  {name: 'sub_43BF60_camera_kind', rva: 0x3bf60}
];

var counts = {};
var byTick = {};
var minTick = {};
var maxTick = {};
var records = {};
for (var si = 0; si < SITES.length; si++) {
  var sn = SITES[si].name;
  counts[sn] = 0;
  byTick[sn] = {};
  minTick[sn] = null;
  maxTick[sn] = null;
  records[sn] = [];
}

var TICK_ADDR = 0x853b5c;
var START_TICK_ADDR = 0x853b64;

function rd32(a) { try { return ptr(a).readU32() >>> 0; } catch (e) { return null; } }
function hexs(addr, n) {
  try {
    var u = new Uint8Array(ptr(addr).readByteArray(n));
    var s = '';
    for (var i = 0; i < u.length; i++) s += ('0' + u[i].toString(16)).slice(-2);
    return s;
  } catch (e) { return null; }
}
function num(p) { return parseInt(p.toString(), 16) >>> 0; }

function doSetup() {
  try {
    var mods = Process.enumerateModules();
    for (var i = 0; i < mods.length; i++) {
      if (mods[i].name.toLowerCase() === 'nfs4.exe') nb = mods[i].base;
    }
  } catch (e) { errorCount++; if (errors.length < 20) errors.push({where: 'setup', error: String(e)}); }
  return {nb: nb ? nb.toString() : null, hooked: hooked};
}

function mkOnEnter(name) {
  return function () {
    try {
      var tk = rd32(TICK_ADDR);
      counts[name]++;
      if (tk !== null) {
        var bt = byTick[name];
        bt[tk] = (bt[tk] || 0) + 1;
        if (minTick[name] === null || tk < minTick[name]) minTick[name] = tk;
        if (maxTick[name] === null || tk > maxTick[name]) maxTick[name] = tk;
      }
      var rr = records[name];
      if (rr.length < MAX_REC) {
        var c = this.context;
        var sp = num(c.esp);
        var rec = {
          tick: tk, tid: Process.getCurrentThreadId(),
          ret: this.returnAddress.toString(),
          eax: num(c.eax), ebx: num(c.ebx), ecx: num(c.ecx), edx: num(c.edx),
          esi: num(c.esi), edi: num(c.edi), ebp: num(c.ebp), esp: sp,
          stack: []
        };
        for (var i = 0; i < STACK_WORDS; i++) rec.stack.push(rd32(sp + i * 4));
        rr.push(rec);
      }
    } catch (e) {
      errorCount++;
      if (errors.length < 20) errors.push({where: 'enter:' + name, error: String(e)});
    }
  };
}

function install() {
  if (hooked) return {hooked: true, sites: installInfo.sites};
  if (!nb) doSetup();
  if (!nb) return {hooked: false, error: 'nfs4.exe module not found'};
  var ok = 0, failed = [];
  for (var i = 0; i < SITES.length; i++) {
    var site = SITES[i];
    try {
      var addr = nb.add(site.rva);
      var pro = hexs(addr, 20);
      if (!pro || pro === '0000000000000000000000000000000000000000') {
        failed.push({name: site.name, rva: site.rva, error: 'empty prologue'});
        continue;
      }
      Interceptor.attach(addr, {onEnter: mkOnEnter(site.name)});
      installInfo.sites[site.name] = {rva: site.rva, addr: addr.toString(), prologue: pro};
      ok++;
    } catch (e) {
      errorCount++;
      failed.push({name: site.name, rva: site.rva, error: String(e)});
      if (errors.length < 20) errors.push({where: 'install:' + site.name, error: String(e)});
    }
  }
  hooked = ok > 0;
  return {hooked: hooked, attached: ok, failed: failed, sites: installInfo.sites};
}

rpc.exports = {
  setup: doSetup,
  install: install,
  stats: function () {
    return {nb: nb ? nb.toString() : null, hooked: hooked, counts: counts,
            byTick: byTick, minTick: minTick, maxTick: maxTick,
            records: records, installInfo: installInfo, errorCount: errorCount,
            errors: errors, maxRec: MAX_REC};
  },
  tick: function () { return {tick: rd32(TICK_ADDR), start: rd32(START_TICK_ADDR)}; }
};
