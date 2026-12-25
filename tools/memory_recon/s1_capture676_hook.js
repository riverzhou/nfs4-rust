// Round 676 stage 1 — active-race run with fixed W throttle: read-only hooks.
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
  {name: 'sub_43BF60_camera_kind', rva: 0x3bf60},
  // Round676: call counters for remaining-gap writer/reader candidates
  // (Round675 mine report: 0x1CC.., 0x5DC.., 0x5F0.., 0x6BC..).
  {name: 'sub_448FC0_reset_timers', rva: 0x48fc0},
  {name: 'sub_417100_timer_writer', rva: 0x17100},
  {name: 'sub_417260_timer_writer', rva: 0x17260},
  {name: 'sub_45E2B0_collision_frame', rva: 0x5e2b0},
  {name: 'sub_40CBD0_countdown_init', rva: 0xcbd0},
  {name: 'sub_4185C0_countdown_dec', rva: 0x185c0},
  {name: 'sub_418740_5e0_writer', rva: 0x18740},
  {name: 'sub_405A00_5f0_writer', rva: 0x5a00},
  {name: 'sub_404CC0_state_machine', rva: 0x4cc0},
  {name: 'sub_50ED00_timer_reader', rva: 0x10ed00}
];

// Sites whose first argument (eax) is a Racer*: sample the collision/timer
// fields around every call (onEnter = before, onLeave = after the write).
var PROBE_SITES = [
  {name: 'sub_44DDD0_driver_state', rva: 0x4ddd0},
  {name: 'sub_45D8C0_wall_collision', rva: 0x5d8c0},
  {name: 'sub_45B4C0_car_collision', rva: 0x5b4c0},
  {name: 'sub_44BB90_wheel_impact', rva: 0x4bb90}
];
var probeCounts = {};
var probeErrors = 0;
var collisionWatch = [];
var collisionWatchTotal = 0;
var MAX_COLLISION_WATCH = 400;
var collisionFieldTotals = {reset: 0, other: 0, strength: 0, event_code: 0,
                            wheel_mask: 0, wheel_ticks: 0, fallback: 0,
                            timer_1cc: 0, timer_1d0: 0};
var collisionFirstSeen = {};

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
  for (var pi = 0; pi < PROBE_SITES.length; pi++) {
    var ps = PROBE_SITES[pi];
    try {
      var paddr = nb.add(ps.rva);
      var ppro = hexs(paddr, 20);
      if (!ppro || ppro === '0000000000000000000000000000000000000000') {
        failed.push({name: ps.name, rva: ps.rva, error: 'empty prologue'});
        continue;
      }
      (function (sname, sadd) {
        Interceptor.attach(sadd, {
          onEnter: function (args) {
            try {
              var tk = rd32(TICK_ADDR);
              var rp = num(this.context.eax);
              this.probeRacer = rp;
              probeFields(sname, rp, tk, 'enter');
            } catch (e) {
              probeErrors++;
              if (errors.length < 20) errors.push({where: 'probe-enter:' + sname, error: String(e)});
            }
          },
          onLeave: function (retval) {
            try {
              probeFields(sname + '_leave', this.probeRacer, rd32(TICK_ADDR), 'leave');
            } catch (e) {
              probeErrors++;
              if (errors.length < 20) errors.push({where: 'probe-leave:' + sname, error: String(e)});
            }
          }
        });
      })(ps.name, paddr);
      installInfo.sites[ps.name] = {rva: ps.rva, addr: paddr.toString(), prologue: ppro,
                                    probe: true};
      ok++;
    } catch (e) {
      errorCount++;
      failed.push({name: ps.name, rva: ps.rva, error: String(e)});
      if (errors.length < 20) errors.push({where: 'install-probe:' + ps.name, error: String(e)});
    }
  }
  hooked = ok > 0;
  return {hooked: hooked, attached: ok, failed: failed, sites: installInfo.sites};
}

function probeFields(site, racerPtr, tk, phase) {
  probeCounts[site] = (probeCounts[site] || 0) + 1;
  if (!racerPtr) return;
  var a = ptr(racerPtr);
  var reset = a.add(0x1a4).readU16();
  var other = a.add(0x1a8).readU32();
  var strength = a.add(0x1ac).readU32();
  var eventCode = a.add(0x1c8).readU32();
  var wm = a.add(0xa0c).readU32();
  var wt = a.add(0xa10).readU32();
  var fb = a.add(0x144).readU32();
  if (!(reset || other || strength || eventCode || wm || wt || fb)) return;
  collisionWatchTotal++;
  var fields = {reset: reset, other: other, strength: strength, event_code: eventCode,
                wheel_mask: wm, wheel_ticks: wt, fallback: fb,
                timer_1cc: a.add(0x1cc).readU32(), timer_1d0: a.add(0x1d0).readU32()};
  for (var fk in fields) {
    if (!fields[fk]) continue;
    collisionFieldTotals[fk]++;
    if (!collisionFirstSeen[fk]) {
      collisionFirstSeen[fk] = {tick: tk, site: site, racer: '0x' + racerPtr.toString(16),
                                value: fields[fk]};
    }
  }
  if (collisionWatch.length < MAX_COLLISION_WATCH) {
    collisionWatch.push({
      site: site, phase: phase, tick: tk, racer: '0x' + racerPtr.toString(16),
      reset: reset, other: other, strength_bits: strength, event_code: eventCode,
      wheel_mask: wm, wheel_ticks: wt, fallback: fb,
      timer_1cc: a.add(0x1cc).readU32(), timer_1d0: a.add(0x1d0).readU32()
    });
  }
}

rpc.exports = {
  setup: doSetup,
  install: install,
  stats: function () {
    return {nb: nb ? nb.toString() : null, hooked: hooked, counts: counts,
            byTick: byTick, minTick: minTick, maxTick: maxTick,
            records: records, installInfo: installInfo, errorCount: errorCount,
            errors: errors, maxRec: MAX_REC,
            probeCounts: probeCounts, probeErrors: probeErrors,
            collisionWatchTotal: collisionWatchTotal,
            collisionWatch: collisionWatch,
            collisionFieldTotals: collisionFieldTotals,
            collisionFirstSeen: collisionFirstSeen};
  },
  tick: function () { return {tick: rd32(TICK_ADDR), start: rd32(START_TICK_ADDR)}; }
};
