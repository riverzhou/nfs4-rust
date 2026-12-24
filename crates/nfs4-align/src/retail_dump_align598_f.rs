//! Round 598 Batch F -- dump-numeric alignment of eight high-caller helpers.
//!
//! Evidence comes only from Hex-Rays output (`re/decompiled/all/...`), the
//! x86-32 disassembly of `re/ida/bin/nfs4.exe` (image base `0x400000`) and
//! seven sparse full-process dumps read through their `*.ranges.json`
//! sidecars:
//! `build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2}.full.bin`,
//! `build/recon/agent_round594/capture_A/attempt6/dialog_snapshot.full.bin` and
//! `build/recon/agent_round595/capture_C/pause_snapshot.full.bin`.
//! No reference image, MAE or SSIM input is involved.
//!
//! | function | status | dump observation |
//! |---|---|---|
//! | `sub_4293F0` | verified | not an argument-permutation forwarder: EAX/EDX are two `vec3`s, `sub_546F60` subtracts them into three f32 lanes, `sub_547600` returns the x87 `fsqrt` length and this function's `fistp` rounds it to the nearest integer. All 56 dumped `(flt_5CEF24, racer+8)` pairs reproduce the dumped racer distances (`1,15,28,42,56,69,83,97` in pairfinal). |
//! | `sub_41BB10` | verified | two-phase shift/gear gauge update. `sub_41AB90` sums 15 stride-3 samples of `dword_5CCE74/78/7C` (`-13/-16/-28` in pairfinal) and moves `dword_5CCE68` from the racer's `+1476`; `sub_41AD10` then computes `a1[+2056]` from road-node fields (`+48/+52/+56/+60`), the shared gauge and `flt_591F40=0.5`. pairfinal `dword_5CCE68=6` predicts racer 1..7 `+2056` exactly (`-2.0` x6, `-2.25`). |
//! | `sub_475E50` | verified | wrapper for `sub_475DF0(a1, 0)`: lookup slot `a1` in `dword_68A094[0..50]`, then return object `+924`. All seven dumps have the same 23 live slots (mask `0x7fffff`) with `+924=120000/20000/80000/.../50000`. |
//! | `sub_492430` | verified | returns `*(dword_72939C + 0x14)` when non-null else 0. Dumps: `dword_72939C=0x68c870` (five RDC dumps, pause) -> `0x5973c8` = ASCII `pause`; dialog594 -> `0x68c8d0` -> `0x7166f6` = ASCII `main`. |
//! | `sub_526460` | verified | frame pump: `sub_54A790` (timer callbacks), `sub_526020` (all 9 state globals zero in every dump -> immediate return), `sub_41FF30` (dword_5CEA70=2, dword_5AEBF8=1, dword_5CEA80=1 in six dumps -> poll then low reset). Deadlines and due callbacks reproduce all seven dumps. |
//! | `sub_55989D` | verified | `xor eax,eax; call sub_546BB4` (noreturn fatal exit). `off_5C3A28`/`off_5C3A2C` both point at `0x546bb0` (single `ret`), `dword_9EED30=0` in all dumps, `off_5C5FDC=0`, `off_5C5F94=0`, `off_5C5F88=0x560b04`. |
//! | `sub_588CE0` | verified | 912-byte audio synthesis frame, modelled end-to-end in Round 650 (r650_588ce0_frame): header gains `(flt_5C8FB4/5C8FF4[idx]-a1[276+4i])*0.25`, 4x108-sample bands with `step=read4/15`, ramp gain `a1[20+4*idx]`, 588188 Huffman / 2-bit fallback decode, stereo v49 lane + v47 zero-or-58832C-filter/half-gain, the a1[54..93] ramp/prev/ring negative-v54 aliases, the 324-float copy a1[2100..3396]->a1[372..1668], four gain adds, and 4 calls to the 588438 12-tap filter (x87 bias 12582912.0 through a2=1). 13 full frames from the dump code bytes under Unicorn reproduce the final 0xD58 bytes bit-exact; the same oracle exposed that sub_588188 has a 29-entry state table (symbols 8..28), not 8. |
//! | `sub_510620` | verified | VIV directory loader: `fseek(12)`, read one u32, bswap -> allocation/read size `size+16`, then bswap header words 0, 2, 3 (word 1 untouched). In-memory `BIGF` headers in the dumps (pairfinal `0x8d24bf8`: raw `[0x46474942,0xfc644d00,0x1c000000,0x14020000]` -> `[0x42494746,0xfc644d00,0x1c,0x214]`, 28 entries ending at +0x214) reproduce the directory transform. |
//!
//! Python re-reader: `build/recon/agent_round598/batch_f/verify_dump_align598_f.py`.
//! Unit tests inline the dump-observed words; the sparse dumps are not part of
//! the repository/CI.

#![allow(dead_code)]

/// The seven dumps used by every per-dump array, in array order.
pub const R598_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog594",
    "pause595",
];

/// `dword_72939C + 0x14` strings, read through the dumped pointers.
pub const R598_72939C_NAMES: [&str; 7] =
    ["pause", "pause", "pause", "pause", "pause", "main", "pause"];

/// The three x87 `f64` constants read by `sub_588CE0`.
pub const R598_5AB61C_BITS: u64 = 0x3fd0_0000_0000_0000; // 0.25
pub const R598_5AB624_BITS: u64 = 0x3fb1_1111_1111_1111; // 1/15
pub const R598_5AB62C_BITS: u64 = 0x3fe0_0000_0000_0000; // 0.5

/// Shape constants of `sub_588CE0` (decompiled loop bounds / copy lengths).
pub const R598_588CE0_OUTPUT_FLOATS: usize = 432;
pub const R598_588CE0_COPIED_FLOATS: usize = 324;
pub const R598_588CE0_BAND_BASE: i32 = 216;
pub const R598_588CE0_BAND_STRIDE: i32 = 108;
/// Round 649: the 324-dword copy is `a1[2100..3396] -> a1[372..1668]`
/// (disassembly 0x00588e9a..0x00588eb3: first read at `eax+0x830` with
/// `eax = a1+4`, first write at `eax+0x170`; 0x510/4 = 324 iterations).
pub const R598_588CE0_COPY_SRC_OFF: usize = 2100;
pub const R598_588CE0_COPY_DST_OFF: usize = 372;

/// Round 649: live codec dispatch state read from the seven dumps.
///
/// `sub_57C560` branches on `dword_5C3958`; all seven dumps have 1, so the
/// first callback set (`9F03C4/CC/D0 = sub_586010/sub_5861F0/sub_5863F0`)
/// is the active one.  That init returns 3412 bytes (`0xD54`) and installs
/// `sub_586060` as the sampler callback; `sub_586060` is the caller that
/// reaches `sub_588CE0(state, 1)`.
pub const R598_CODEC_VARIANT_SWITCH: [u32; 7] = [1; 7];
pub const R598_CODEC_CALLBACKS: [u32; 3] = [0x00586010, 0x005861F0, 0x005863F0];
pub const R598_588CE0_INIT: u32 = 0x005861F0;
pub const R598_588CE0_SAMPLER: u32 = 0x00586060;
pub const R598_588CE0_SAMPLER_FLAG: i32 = 1;
pub const R598_588CE0_STATE_BYTES: u32 = 0xD54; // 3412
pub const R598_588CE0_STATE_A849_OFF: usize = 0xD44; // 3396
pub const R598_588CE0_STATE_A850_OFF: usize = 0xD48; // 3400
pub const R598_588CE0_STATE_A851_OFF: usize = 0xD4C; // 3404
pub const R598_588CE0_STATE_A852_OFF: usize = 0xD50; // 3408
/// The sampler reads a u16 at +3412 (`0xD54`), 2 bytes past the `0xD54`
/// size the init callback returns; the caller's allocation must round up.
pub const R598_588CE0_STATE_U16_OFF: usize = 0xD54;
pub const R598_588CE0_INIT_A849: u32 = 1;
/// Direct `call 0x588CE0` return addresses in its six callers.
pub const R598_588CE0_CALLER_RETS: [u32; 6] = [
    0x00585F8C, 0x005861DF, 0x005863D8, 0x0058651C, 0x005867A1, 0x005869CB,
];
pub const R598_588CE0_TEB_HITS: u32 = 0;
pub const R598_588CE0_TEB_STACK_BYTES: u32 = 19_513_344;
/// Per-dump state-shape candidates after the structural filter
/// (`+8<=32`, `+12<=1`, `17<=+16<=32`, `+3400 in 1..=1<<20`,
/// `+3404<=+3400`, `+3408<=432`): none has a 64-float gain table in
/// [8,150] with a near-zero +276..+372 tail, i.e. no live decoder state.
pub const R598_588CE0_STATE_CANDIDATES: [u32; 7] = [3226, 1679, 1774, 1808, 1918, 1835, 1697];
pub const R598_588CE0_GAIN_TABLE_CANDIDATES: [u32; 7] = [0; 7];

const fn r598_f32(bits: u32) -> f32 {
    f32::from_bits(bits)
}

// ===========================================================================
// sub_4293F0 -- integer 3-D distance between two f32 vectors
// ===========================================================================
//
// 0x004293F0 (34 B) is *not* the decompiler's "forward a3,a2,a1,a2" wrapper.
// The disassembly is:
//   55 89 e5 83 ec 08          push ebp; mov ebp,esp; sub esp,8
//   89 45 f8 89 55 fc          save eax (p1) at [ebp-8], edx (p2) at [ebp-4]
//   8b 55 fc 8b 45 f8          reload edx=p2, eax=p1
//   e8 <sub_546F60>            x87: {p2.x-p1.x, p2.y-p1.y, p2.z-p1.z} as f32
//   sub esp,4; db 1c 24; pop eax; leave; ret
//                              fistp rounds st0 to int with the x87 control word
//                              (default round-to-nearest-even) and returns it.
// `sub_547600` is `fsqrt(x*x+y*y+z*z)` in x87 extended precision.  So the
// observable contract is `round_ties_even(sqrt(sum(f32(delta)^2)))`.

pub fn r598_4293f0_distance_to_int(p1: [f32; 3], p2: [f32; 3]) -> i32 {
    // sub_546F60 stores each subtract result with `fstp dword [esp+n]`, so the
    // three lanes are rounded to f32 before the squares are accumulated.
    let dx = (p2[0] - p1[0]) as f64;
    let dy = (p2[1] - p1[1]) as f64;
    let dz = (p2[2] - p1[2]) as f64;
    let len = (dx * dx + dy * dy + dz * dz).sqrt();
    len.round_ties_even() as i32
}

// ===========================================================================
// sub_41BB10 -- shift/gauge update: sub_41AB90 then sub_41AD10
// ===========================================================================
//
// sub_41AB90 reads three 45-dword globals at stride 3 (15 samples each) and
// sums them: v2/v3/v4.  Starting from state `a1[+1476]` it picks `idx-1` when
// v2 > v3, `idx+1` when v4 > max(v2,v3); stores clamp(idx,0,13) into
// `dword_5CCE68` and returns the *pre-clamp* value.  sub_41AD10 then uses the
// shared `dword_5CCE68`, the road node 84-byte record (`+48/+52` f32 clamps,
// `+56/+60` f32 rates, `+68/+72` int thresholds), `a1[+144]` and the sign/rate
// globals `dword_5CCE6C`, `flt_591F40` to overwrite the f32 at `a1[+2056]`.

/// Returns `(pre_clamp_return, stored_after_clamp)` of `sub_41AB90`.
pub fn r598_41ab90_select(cur: i32, a: &[i32; 15], b: &[i32; 15], c: &[i32; 15]) -> (i32, i32) {
    let v2: i32 = a.iter().sum();
    let v3: i32 = b.iter().sum();
    let v4: i32 = c.iter().sum();
    let mut raw = cur;
    let mut v5 = v3;
    if v2 > v3 {
        raw = cur - 1;
        v5 = v2;
    }
    if v4 > v5 {
        raw = cur + 1;
    }
    let stored = raw.clamp(0, 13);
    (raw, stored)
}

/// One 84-byte road-node record fields used by `sub_41AD10`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R598ShiftNode {
    pub e48: f32,
    pub e52: f32,
    pub e56: f32,
    pub e60: f32,
    pub e68: i32,
    pub e72: i32,
}

impl R598ShiftNode {
    pub const fn from_bits(bits: [u32; 4], e68: i32, e72: i32) -> Self {
        Self {
            e48: f32::from_bits(bits[0]),
            e52: f32::from_bits(bits[1]),
            e56: f32::from_bits(bits[2]),
            e60: f32::from_bits(bits[3]),
            e68,
            e72,
        }
    }
}

/// `sub_41AD10`: compute the new f32 stored at `a1 + 2056`.
/// `idx` is `dword_5CCE68`, `cce6c` is `dword_5CCE6C`, `half` is
/// `flt_591F40` (0.5 in every dump), and `flag_1449` is the byte at
/// `a1 + 1449` (its bit 1 negates the rate).
pub fn r598_41ad10_update(
    idx: i32,
    node: &R598ShiftNode,
    f144: f32,
    flag_1449: u8,
    cce6c: i32,
    half: f32,
) -> f32 {
    let f144d = f144 as f64;
    let mut v: f32;
    let special = (6 - node.e68 == idx) || (node.e72 + 7 == idx);
    if special {
        if idx >= 7 {
            let t = ((idx - 7) as f64 * node.e60 as f64) as f32;
            v = (f144d + t as f64) as f32;
        } else {
            let t = ((1 - (7 - idx)) as f64 * node.e56 as f64) as f32;
            v = (t as f64 - f144d) as f32;
        }
    } else if idx >= 7 {
        let t = ((idx - 7) as f64 * node.e60 as f64) as f32;
        v = (t as f64 + node.e60 as f64 * half as f64) as f32;
    } else {
        let t = ((1 - (7 - idx)) as f64 * node.e56 as f64) as f32;
        v = (t as f64 - node.e56 as f64 * half as f64) as f32;
    }
    // Node +52 is an upper clamp measured relative to a1[+144]; +48 is lower.
    let hi = (node.e52 as f64 - f144d) as f32;
    if hi < v {
        v = hi;
    }
    let lo = (f144d - node.e48 as f64) as f32;
    if lo > v {
        v = lo;
    }
    if cce6c != 0 {
        let rate = if flag_1449 & 2 != 0 {
            -(cce6c as f64)
        } else {
            cce6c as f64
        };
        v = (rate * f144d + v as f64) as f32;
    }
    v
}

// ===========================================================================
// sub_475E50 -- car-info slot lookup, field 0 (dword +924)
// ===========================================================================
//
// sub_4734F0(a1) accepts 0..=49, returns 0 outside that range, and otherwise
// returns dword_68A094[a1] (lazily filled by sub_471EE0/sub_471F20 when zero).
// sub_475DF0(a1,a2) returns *(obj + 4*a2 + 924); this wrapper fixes a2=0.

/// `sub_475DF0(a1,0)` semantics: None for out-of-range or not-yet-resolved
/// slots (both are impossible for valid callers in the dumps).
pub fn r598_475e50_select(a1: i32, present_mask: u64, field0_by_slot: &[i32; 23]) -> Option<i32> {
    if !(0..=49).contains(&a1) {
        return None;
    }
    let idx = a1 as usize;
    if present_mask & (1u64 << idx) == 0 {
        return None;
    }
    field0_by_slot.get(idx).copied()
}

// ===========================================================================
// sub_492430 -- current state-name pointer from the dword_72939C object
// ===========================================================================

/// `sub_492430`: `dword_72939C ? *(dword_72939C + 0x14) : 0`.
pub fn r598_492430_field20(ptr_72939c: u32, field20: u32) -> u32 {
    if ptr_72939c != 0 {
        field20
    } else {
        0
    }
}

// ===========================================================================
// sub_526460 -- per-frame pump: sub_54A790, sub_526020, sub_41FF30
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R598TimerSlot {
    pub callback: u32,
    pub interval: u32,
    pub deadline: u32,
    pub active: u32,
}

/// `sub_54A790`: when `last_tick != tick`, visit the 16 callback slots in
/// order; fire when callback!=0, tick>=deadline and active==0; accumulate the
/// return value; write back `deadline = tick + interval`.  Returns the fired
/// `(callback, next_deadline)` pairs (the accumulator is the callback's return).
pub fn r598_54a790_due(slots: &[R598TimerSlot], last_tick: u32, tick: u32) -> Vec<(u32, u32)> {
    let mut fired = Vec::new();
    if last_tick == tick {
        return fired;
    }
    for s in slots {
        if s.callback != 0 && tick >= s.deadline && s.active == 0 {
            fired.push((s.callback, tick.wrapping_add(s.interval)));
        }
    }
    fired
}

/// `sub_526020`'s first test is `cmp dword_87F338,0; jz ret`.
pub fn r598_526020_early_out(phase_87f338: u32) -> bool {
    phase_87f338 == 0
}

/// Branch outcome of `sub_41FF30` for the three dumped globals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R598Call41ff30 {
    Noop,
    Mode3,
    PollLowReset,
    PollNoLowReset,
}

/// `sub_41ff30`: mode 0 -> nothing; 3 -> sub_420C30; other non-zero with
/// dword_5AEBF8!=0 -> sub_54A560(this,&dword_5CEA80), then if the result is
/// < 2 the low reset pair sub_54A4C0(0,0) + sub_41F4C0(0,dword_7C3CF0,..).
pub fn r598_41ff30_branch(cea70: u32, aebf8: u32, cea80: u32) -> R598Call41ff30 {
    if cea70 == 0 {
        R598Call41ff30::Noop
    } else if cea70 == 3 {
        R598Call41ff30::Mode3
    } else if aebf8 != 0 {
        if cea80 < 2 {
            R598Call41ff30::PollLowReset
        } else {
            R598Call41ff30::PollNoLowReset
        }
    } else {
        R598Call41ff30::Noop
    }
}

// ===========================================================================
// sub_55989D -- noreturn fatal exit through sub_546BB4
// ===========================================================================
//
// 7 bytes: `31 c0 e8 10 d3 fe ff` = xor eax,eax; call 0x546bb4.
// sub_546BB4 calls off_5C3A28(), then if byte_9EED30==0 calls
// sub_562A4C(0x10,0xff), then tail-calls sub_546BE0 (which again calls both
// off_5C3A28/off_5C3A2C nullsubs, optional callbacks, then ExitProcess).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R598ExitPlan {
    FiniThenTerminate,
    SkipFiniThenTerminate,
}

/// Plan selected by `cmp byte_9EED30,0` inside `sub_546BB4`.
pub fn r598_546bb4_plan(fini_flag: u8) -> R598ExitPlan {
    if fini_flag == 0 {
        R598ExitPlan::FiniThenTerminate
    } else {
        R598ExitPlan::SkipFiniThenTerminate
    }
}

// ===========================================================================
// sub_588CE0 -- audio synthesis frame (dump-verified constants only)
// ===========================================================================

/// First table lookup `(flt_5C8FB4[idx] - state276) * 0.25`.
pub fn r598_588ce0_gain(raw_gain: f32, state276: f32) -> f32 {
    (((raw_gain as f64) - (state276 as f64)) * 0.25) as f32
}

/// Inner mixing loop: `state_step*prev + gain*excited`, computed in x87
/// double and stored as f32.
pub fn r598_588ce0_mix(prev: f32, excited: f32, gain: f32, step: f64) -> f32 {
    (step * prev as f64 + gain as f64 * excited as f64) as f32
}

/// `v51=216, v51+=108 per block, v54=v51-v12`; the history read address is
/// `a1 + 4*(v54 + 93)`.
pub fn r598_588ce0_band_offset(band: i32, v12: i32) -> i32 {
    R598_588CE0_BAND_BASE + R598_588CE0_BAND_STRIDE * band - v12
}

// ===========================================================================
// Round 650: complete sub_588CE0 frame model + observed-state oracle
// ===========================================================================
//
// Round 650 executes the dump's own 588CE0/5880D0/58812C/588188/58832C/
// 588378/588438 bytes under Unicorn on a scratch decoder workspace (the
// seven dumps are only ever read).  The model below reproduces the final
// 0xD58-byte state of 13 full frames bit-exact: 6 frames seeded through the
// real sub_588BF4 header (stream = LCG top bytes) and 7 frames on a direct
// hand-built workspace (reader cursor=1, buf=stream[0], bits=8,
// ramp[i]=0.25+0.5i, bound 17/32, channels 0/1, a2 0/1).  The six seeded
// frames cover both the Huffman (v4 != 0) and the 2-bit fallback (v4 == 0)
// decode paths, and stereo v47==0 (58832C reconstruction + half gain) and
// v47!=0 (zero the other lane) as well as mono.

/// Byte size of the `a1` decoder workspace the sampler passes to `sub_588CE0`.
pub const R650_588CE0_STATE_BYTES: usize = 0xD58;
/// Word offsets in the workspace (`a1[0]` pointer, [1] bitbuf, [2] bitcount).
pub const R650_588CE0_WORDS: usize = 849;
pub const R650_588CE0_RAMP_OFF: usize = 5; // a1[5..69]: 64 f32 ramp/gain table
pub const R650_588CE0_RAMP_FLOATS: usize = 64;
pub const R650_588CE0_PREV_OFF: usize = 69; // a1[69..81]: running gain taps
pub const R650_588CE0_PREV_FLOATS: usize = 12;
pub const R650_588CE0_RING_OFF: usize = 81; // a1[81..93]: 12-tap FIR ring
pub const R650_588CE0_RING_FLOATS: usize = 12;
pub const R650_588CE0_HIST_OFF: usize = 93; // a1[93..849]: 756-float window
pub const R650_588CE0_HIST_FLOATS: usize = 756;
/// `a1[93]` is the float index that `v54` (216+108*band-v12) is relative to.
/// v54 is in -39..=540, so a history read can land on the ramp tail, the
/// gain taps or the FIR ring (indices 54..93) — not only in `hist`.
pub const R650_588CE0_HIST_BASE: i32 = 93;
/// The two elements per 12-float record whose x87 accumulator is popped to
/// its ring slot before the bias is added (so the bias sees the rounded f32).
/// 588438 disassembly: k=3 at 0x5886D8 and k=10 at 0x588B25 use `fstp`.
pub const R650_588CE0_BIAS_ROUNDED_K: [usize; 2] = [3, 10];

/// Round-650 stream generator (Numerical Recipes LCG, top byte) — matches the
/// Python oracle script and the instruction stream fed to the dump code.
pub fn r650_588ce0_lcg(seed: u32, n: usize) -> Vec<u8> {
    let mut s = seed;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        out.push((s >> 24) as u8);
    }
    out
}

/// Reconstructed `a1` workspace.  Field order is the retail layout above;
/// `cursor` is a byte offset into the compressed stream (`a1[0]` minus the
/// stream base pointer).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R650588ce0State {
    pub cursor: usize,
    pub bitbuf: u32,
    pub bits: u32,
    pub channels: u32,
    pub bound: u32,
    pub ramp: [f32; R650_588CE0_RAMP_FLOATS],
    pub prev: [f32; R650_588CE0_PREV_FLOATS],
    pub ring: [f32; R650_588CE0_RING_FLOATS],
    pub hist: [f32; R650_588CE0_HIST_FLOATS],
}

impl R650588ce0State {
    pub const fn new() -> Self {
        R650588ce0State {
            cursor: 0,
            bitbuf: 0,
            bits: 0,
            channels: 0,
            bound: 0,
            ramp: [0.0; R650_588CE0_RAMP_FLOATS],
            prev: [0.0; R650_588CE0_PREV_FLOATS],
            ring: [0.0; R650_588CE0_RING_FLOATS],
            hist: [0.0; R650_588CE0_HIST_FLOATS],
        }
    }

    /// f32 at a1 float index `idx` (54..849).  Mirrors the 588CE0 mix loop's
    /// negative-index reads: a1[54..69] is the ramp tail, a1[69..81] prev,
    /// a1[81..93] the FIR ring, a1[93..849] the 756-float history window.
    pub fn get_a1(&self, idx: i32) -> f32 {
        let i = idx as usize;
        if i < 69 {
            self.ramp[i - 5]
        } else if i < 81 {
            self.prev[i - 69]
        } else if i < 93 {
            self.ring[i - 81]
        } else {
            self.hist[i - 93]
        }
    }

    /// `sub_5880D0`: mask from dword_5C8F90[n], LSB-first refill of one byte
    /// whenever fewer than 8 bits remain (signed `jl` compare).
    fn read_bits(&mut self, stream: &[u8], n: u32) -> u32 {
        let v = self.bitbuf & R598_5C8F90[n as usize];
        self.bitbuf >>= n;
        self.bits = self.bits.wrapping_sub(n);
        if (self.bits as i32) < 8 {
            let b = u32::from(stream[self.cursor]);
            self.cursor += 1;
            self.bitbuf |= b << self.bits;
            self.bits = self.bits.wrapping_add(8);
        }
        v
    }

    /// `sub_58812C`: same shift + refill, result discarded.
    fn skip_bits(&mut self, stream: &[u8], n: u32) {
        self.bitbuf >>= n;
        self.bits = self.bits.wrapping_sub(n);
        if (self.bits as i32) < 8 {
            let b = u32::from(stream[self.cursor]);
            self.cursor += 1;
            self.bitbuf |= b << self.bits;
            self.bits = self.bits.wrapping_add(8);
        }
    }

    /// Canonical 849-word image (word 0 = cursor offset, word 848 = 0).
    pub fn to_words(&self) -> [u32; R650_588CE0_WORDS] {
        let mut w = [0u32; R650_588CE0_WORDS];
        w[0] = self.cursor as u32;
        w[1] = self.bitbuf;
        w[2] = self.bits;
        w[3] = self.channels;
        w[4] = self.bound;
        for i in 0..R650_588CE0_RAMP_FLOATS {
            w[R650_588CE0_RAMP_OFF + i] = self.ramp[i].to_bits();
        }
        for i in 0..R650_588CE0_PREV_FLOATS {
            w[R650_588CE0_PREV_OFF + i] = self.prev[i].to_bits();
        }
        for i in 0..R650_588CE0_RING_FLOATS {
            w[R650_588CE0_RING_OFF + i] = self.ring[i].to_bits();
        }
        for i in 0..R650_588CE0_HIST_FLOATS {
            w[R650_588CE0_HIST_OFF + i] = self.hist[i].to_bits();
        }
        w
    }
}

impl Default for R650588ce0State {
    fn default() -> Self {
        Self::new()
    }
}

/// Build the workspace from a 0x684-byte `sub_588BF4` header image (the
/// output of `r600aa_588bf4_apply`, word 0 read as the stream offset).
pub fn r650_588ce0_state_from_header(header: &[u8]) -> R650588ce0State {
    assert!(header.len() >= 0x684);
    let w = |o: usize| u32::from_le_bytes([header[o], header[o + 1], header[o + 2], header[o + 3]]);
    let mut st = R650588ce0State::new();
    st.cursor = w(0) as usize;
    st.bitbuf = w(4);
    st.bits = w(8);
    st.channels = w(12);
    st.bound = w(16);
    for (i, e) in st.ramp.iter_mut().enumerate() {
        *e = f32::from_bits(w(20 + 4 * i));
    }
    st
}

/// FNV-1a 64 over the little-endian canonical 849-word image (a1[0..849), i.e.
/// the first 3396 bytes of the workspace; word 0 is the cursor offset).
pub fn r650_588ce0_state_fnv(state: &R650588ce0State) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for w in state.to_words() {
        for b in w.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

/// `sub_588188` with the 588CE0 caller's shared bit reader and output array.
/// `huffman` is the caller's `v4` (`first_index < a1[16]`); `stride` is 1
/// (mono) or 2 (stereo).  `out` is the 108-float stack buffer plus five
/// zeroed guard floats on each side (`base` = 5 mono, 5 or 6 stereo).
fn r650_588ce0_decode_588188(
    state: &mut R650588ce0State,
    stream: &[u8],
    huffman: bool,
    stride: i32,
    out: &mut [f32; 118],
    base: usize,
) {
    if !huffman {
        // a2==0 path reads bitbuf&3 directly (no refill before the test).
        let mut i = 0i32;
        while i < 108 {
            let low = state.bitbuf & 3;
            let (val, adv) = match low {
                1 => (-2.0f32, 2u32),
                3 => (2.0f32, 2u32),
                _ => (0.0f32, 1u32),
            };
            out[base + i as usize] = val;
            state.skip_bits(stream, adv);
            i += stride;
        }
        return;
    }
    let mut sym_state = 0usize;
    let mut pos = 0i32;
    while pos < 108 {
        let key = (state.bitbuf & 0xFF) as usize;
        let sym = R650_588CE0_HUFF_ROWS[sym_state * 256 + key] as usize;
        let (next, advance, value) = crate::retail_dump_align630_jw::R630JW_588188_STATE[sym];
        sym_state = next as usize;
        state.skip_bits(stream, advance);
        if sym <= 1 {
            let mut count = 7u32;
            while state.read_bits(stream, 1) == 1 {
                count += 1;
            }
            let sign = state.read_bits(stream, 1);
            out[base + pos as usize] = if sign == 1 {
                count as f32
            } else {
                -(count as f32)
            };
            if pos + stride >= 108 {
                return;
            }
            pos += stride;
        } else if sym <= 3 {
            let mut n = state.read_bits(stream, 6) + 7;
            if pos + stride * n as i32 > 108 {
                n = ((108 - pos) / stride) as u32;
            }
            if n == 0 {
                continue;
            }
            for _ in 0..n {
                out[base + pos as usize] = 0.0;
                pos += stride;
            }
            if pos >= 108 {
                return;
            }
        } else {
            out[base + pos as usize] = f32::from_bits(value);
            if pos + stride >= 108 {
                return;
            }
            pos += stride;
        }
    }
}

/// `sub_588378` (`0x00588378`): 12 LPC coefficients from the autocorrelation
/// taps `c` (a1[69..81]); the round-644 correction keeps `u[1..12]=c[0..11]`
/// and `u[0]=1.0`, and every store is f32 while the accumulators are f64.
pub fn r650_588378_allpass(c: &[f32; 12]) -> [f32; 12] {
    // u stores are f32 (as in the dump code); accumulators are f64.
    let mut u = [0.0f32; 12];
    u[0] = 1.0;
    for k in 1..12 {
        u[k] = c[k - 1];
    }
    let mut raw = [0.0f32; 12];
    let mut out = [0.0f32; 12];
    for m in 0..12 {
        let mut t = -(f64::from(c[11]) * f64::from(u[11]));
        for j in (0..=10).rev() {
            t -= f64::from(c[j]) * f64::from(u[j]);
            u[j + 1] = (f64::from(c[j]) * t + f64::from(u[j])) as f32;
        }
        u[0] = t as f32;
        raw[m] = t as f32;
        let mut v = f64::from(t as f32);
        for j in 0..m {
            v -= f64::from(out[j]) * f64::from(raw[m - 1 - j]);
        }
        out[m] = v as f32;
    }
    out
}

/// `sub_588438` (`0x00588438`): 12-tap recursive filter over `count` records
/// of 12 floats at `a1[417+offset ..]` (hist index 324+offset).  The dot
/// product runs in f64 and the ring slot takes the rounded f32.  For k=3 and
/// k=10 the dump code reloads that rounded slot to add the bias, all other
/// k add the bias to the still-live unrounded accumulator.
fn r650_588ce0_fir(state: &mut R650588ce0State, offset: usize, flag: u32, count: usize) {
    let c = r650_588378_allpass(&state.prev);
    let bias = if flag != 0 { 12_582_912.0f64 } else { 0.0f64 };
    let mut ring = state.ring;
    for r in 0..count {
        for k in 0..12 {
            let base = 324 + offset + r * 12 + k;
            let old = f64::from(state.hist[base]);
            let slot = 11 - k;
            let k0 = (slot + 1) % 12;
            let mut acc = f64::from(c[0]) * f64::from(ring[k0]) + old;
            for i in 1..12 {
                acc += f64::from(c[i]) * f64::from(ring[(k0 + i) % 12]);
            }
            let acc32 = acc as f32;
            ring[slot] = acc32;
            state.hist[base] = if R650_588CE0_BIAS_ROUNDED_K.contains(&k) {
                (f64::from(acc32) + bias) as f32
            } else {
                (acc + bias) as f32
            };
        }
    }
    state.ring = ring;
}

/// Complete model of `sub_588CE0` (`0x00588CE0`, 912 B), called by the
/// sampler as `sub_588CE0(state, 1)` (a2=1 => 588438 bias branch).
pub fn r650_588ce0_frame(state: &mut R650588ce0State, stream: &[u8], a2: u32) {
    let mut gains = [0.0f32; 12];
    let v3 = state.read_bits(stream, 6);
    let huffman = v3 < state.bound;
    gains[0] = r598_588ce0_gain(f32::from_bits(R598_5C8FB4_BITS[v3 as usize]), state.prev[0]);
    for (i, g) in gains.iter_mut().enumerate().take(4).skip(1) {
        let idx = state.read_bits(stream, 6) as usize;
        *g = r598_588ce0_gain(f32::from_bits(R598_5C8FB4_BITS[idx]), state.prev[i]);
    }
    for (i, g) in gains.iter_mut().enumerate().skip(4) {
        let idx = state.read_bits(stream, 5) as usize;
        *g = r598_588ce0_gain(f32::from_bits(R598_5C8FF4_BITS[idx]), state.prev[i]);
    }
    for band in 0..4usize {
        let v12 = state.read_bits(stream, 8) as i32;
        let v54 = R598_588CE0_BAND_BASE + R598_588CE0_BAND_STRIDE * band as i32 - v12;
        let v46 = state.read_bits(stream, 4);
        let step = (v46 as f64 * f64::from_bits(R598_5AB624_BITS)) as f32;
        let v13 = state.read_bits(stream, 6) as usize;
        let mut gain = state.ramp[v13];
        let mut buf = [0.0f32; 118];
        if state.channels != 0 {
            let v49 = state.read_bits(stream, 1) as usize;
            let v47 = state.read_bits(stream, 1);
            r650_588ce0_decode_588188(state, stream, huffman, 2, &mut buf, 5 + v49);
            if v47 != 0 {
                for k in 0..54 {
                    buf[5 + (1 - v49) + 2 * k] = 0.0;
                }
            } else {
                crate::retail_dump_align618_fq::r618fq_58832c(&mut buf, 5 + (1 - v49));
                gain = (gain as f64 * 0.5) as f32;
            }
        } else {
            r650_588ce0_decode_588188(state, stream, huffman, 1, &mut buf, 5);
        }
        let base = 324 + 108 * band;
        for i in 0..108 {
            let prev = state.get_a1(R650_588CE0_HIST_BASE + v54 + i as i32);
            state.hist[base + i] = r598_588ce0_mix(prev, buf[5 + i], gain, f64::from(step));
        }
    }
    // 0x588E9A..0x588EB3: a1[2100..3396] -> a1[372..1668] (hist 432..756 -> 0..324).
    for k in 0..324 {
        state.hist[k] = state.hist[432 + k];
    }
    for (k, g) in gains.iter().enumerate() {
        state.prev[k] = (f64::from(state.prev[k]) + f64::from(*g)) as f32;
    }
    r650_588ce0_fir(state, 0, a2, 1);
    for (k, g) in gains.iter().enumerate() {
        state.prev[k] = (f64::from(state.prev[k]) + f64::from(*g)) as f32;
    }
    r650_588ce0_fir(state, 12, a2, 1);
    for (k, g) in gains.iter().enumerate() {
        state.prev[k] = (f64::from(state.prev[k]) + f64::from(*g)) as f32;
    }
    r650_588ce0_fir(state, 24, a2, 1);
    for (k, g) in gains.iter().enumerate() {
        state.prev[k] = (f64::from(state.prev[k]) + f64::from(*g)) as f32;
    }
    r650_588ce0_fir(state, 36, a2, 33);
}

/// Round-650 oracle: 6 streams whose header is read by the real sub_588BF4
/// (LCG seed -> 8192 bytes).  Canonical-state FNV-1a 64 of the final state:
/// 0x650A4..0x650A9.  Validated in Python for all six; the Rust test uses
/// the first five (r600aa_588bf4_apply reproduces their header exactly, but
/// seed 0x650A9's ramp differs there by 4 ulp from the dump's x87 header).
pub const R650_588CE0_ORACLE_SEEDED_SEEDS: [u32; 6] =
    [0x650A4, 0x650A5, 0x650A6, 0x650A7, 0x650A8, 0x650A9];
pub const R650_588CE0_ORACLE_SEEDED_FNV: [u64; 6] = [
    0x46c7_2a58_26ea_589a,
    0xa47a_7e17_ebef_02e9,
    0xe30e_bedc_a1b1_26bc,
    0x995b_8df3_3d7f_4edd,
    0xfc97_40e7_65b9_51c0,
    0x84ab_8621_c87d_5ad3,
];
/// Round-650 oracle: 7 direct workspaces `(seed, channels, bound, a2)` and
/// the canonical-state FNV of the final state.  Cursor 1, buf stream[0],
/// bits 8, ramp[i] = 0.25+0.5*i, prev/ring/hist zero.
pub const R650_588CE0_ORACLE_DIRECT: [(u32, u32, u32, u32); 7] = [
    (0x650B1, 1, 32, 1),
    (0x650B2, 1, 32, 1),
    (0x650B3, 0, 32, 1),
    (0x650B4, 1, 17, 1),
    (0x650B5, 0, 17, 1),
    (0x650B6, 1, 32, 1),
    (0x650B7, 1, 32, 0),
];
pub const R650_588CE0_ORACLE_DIRECT_FNV: [u64; 7] = [
    0x4729_5d4d_1605_2e54,
    0xfe35_9ca6_d8ac_744e,
    0xc938_63b5_5fda_f7bb,
    0x6276_f401_b64b_762a,
    0xccac_e3d4_0737_6fd3,
    0x04e6_3d62_6bce_8fc9,
    0xdf3b_eff8_1bd5_6b33,
];

/// Round-650 oracle: byte_5C90B4 rows 0 and 1 (512 bytes; the 29-entry
/// state table only ever redirects to next_state 0 or 1, so these are the
/// reachable rows).  Read from pairfinal; identical in all seven dumps.
pub const R650_588CE0_HUFF_ROWS: [u8; 512] = [
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0d, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x11,
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0e, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x15,
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0d, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x12,
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0e, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x19,
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0d, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x11,
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0e, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x16,
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0d, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x12,
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0e, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x00,
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0d, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x11,
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0e, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x15,
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0d, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x12,
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0e, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x1a,
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0d, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x11,
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0e, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x16,
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0d, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x12,
    0x04, 0x06, 0x05, 0x09, 0x04, 0x06, 0x05, 0x0e, 0x04, 0x06, 0x05, 0x0a, 0x04, 0x06, 0x05, 0x02,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x13, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x17,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x14, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x1b,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x13, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x18,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x14, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x01,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x13, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x17,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x14, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x1c,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x13, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x18,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x14, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x03,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x13, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x17,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x14, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x1b,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x13, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x18,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x14, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x01,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x13, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x17,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x14, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x1c,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x13, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x18,
    0x04, 0x0b, 0x07, 0x0f, 0x04, 0x0c, 0x08, 0x14, 0x04, 0x0b, 0x07, 0x10, 0x04, 0x0c, 0x08, 0x03,
];

// ===========================================================================
// sub_510620 -- VIV directory loader and three-word header byte swap
// ===========================================================================
//
// The function fopen's the path (mode "rb" at 0x59e523), fseek(12), reads one
// u32 and bswaps it into `v12`; alloc(v12+16); memset 0; fseek(0); fread
// v12+16 bytes.  Then header word 0 ("BIGF"), word 2 (numEntries) and word 3
// (dataStart) are bswapped; word 1 (total size) is left untouched.

pub fn r598_510620_swap_header(raw: [u32; 4]) -> [u32; 4] {
    [
        raw[0].swap_bytes(),
        raw[1],
        raw[2].swap_bytes(),
        raw[3].swap_bytes(),
    ]
}

/// `fseek(12); fread(4)` -> bswap -> alloc size+16 (wrapping u32).
pub fn r598_510620_read_len(raw_size_word: u32) -> Option<u32> {
    raw_size_word.swap_bytes().checked_add(16)
}

// ===========================================================================
// Dump-derived numeric tables.  Generated by `gen_data.py` and re-verified
// against the sparse dumps by `verify_dump_align598_f.py`.
// ===========================================================================

pub const R598_4293F0_CODE: [u8; 34] = [
    85, 137, 229, 131, 236, 8, 137, 69, 248, 137, 85, 252, 139, 85, 252, 139, 69, 248, 232, 89,
    219, 17, 0, 131, 236, 4, 219, 28, 36, 88, 137, 236, 93, 195,
];

pub const R598_41BB10_CODE: [u8; 29] = [
    85, 137, 229, 131, 236, 4, 137, 69, 252, 139, 69, 252, 232, 111, 240, 255, 255, 139, 69, 252,
    232, 231, 241, 255, 255, 137, 236, 93, 195,
];

pub const R598_475E50_CODE: [u8; 25] = [
    82, 85, 137, 229, 131, 236, 4, 137, 69, 252, 139, 69, 252, 49, 210, 232, 140, 255, 255, 255,
    137, 236, 93, 90, 195,
];

pub const R598_492430_CODE: [u8; 25] = [
    82, 85, 137, 229, 139, 21, 156, 147, 114, 0, 133, 210, 116, 6, 139, 66, 20, 93, 90, 195, 49,
    192, 93, 90, 195,
];

pub const R598_526460_CODE: [u8; 22] = [
    85, 137, 229, 49, 192, 232, 38, 67, 2, 0, 232, 177, 251, 255, 255, 232, 188, 154, 239, 255, 93,
    195,
];

pub const R598_55989D_CODE: [u8; 7] = [49, 192, 232, 16, 211, 254, 255];

pub const R598_588CE0_CODE: [u8; 912] = [
    83, 81, 86, 87, 85, 129, 236, 48, 2, 0, 0, 137, 198, 137, 148, 36, 20, 2, 0, 0, 255, 21, 28, 4,
    159, 0, 186, 6, 0, 0, 0, 137, 240, 232, 202, 243, 255, 255, 139, 78, 16, 137, 194, 57, 200, 15,
    131, 139, 2, 0, 0, 189, 1, 0, 0, 0, 217, 4, 149, 180, 143, 92, 0, 216, 166, 20, 1, 0, 0, 220,
    13, 28, 182, 90, 0, 185, 1, 0, 0, 0, 141, 126, 4, 217, 156, 36, 216, 1, 0, 0, 187, 6, 0, 0, 0,
    137, 218, 137, 240, 232, 136, 243, 255, 255, 217, 4, 133, 180, 143, 92, 0, 216, 167, 20, 1, 0,
    0, 220, 13, 28, 182, 90, 0, 65, 131, 199, 4, 217, 156, 140, 212, 1, 0, 0, 131, 249, 4, 124,
    212, 185, 4, 0, 0, 0, 187, 5, 0, 0, 0, 141, 126, 16, 137, 218, 137, 240, 232, 79, 243, 255,
    255, 217, 4, 133, 244, 143, 92, 0, 216, 167, 20, 1, 0, 0, 220, 13, 28, 182, 90, 0, 65, 131,
    199, 4, 217, 156, 140, 212, 1, 0, 0, 131, 249, 12, 124, 212, 187, 216, 0, 0, 0, 49, 255, 137,
    156, 36, 32, 2, 0, 0, 186, 8, 0, 0, 0, 137, 240, 232, 18, 243, 255, 255, 139, 148, 36, 32, 2,
    0, 0, 41, 194, 137, 148, 36, 44, 2, 0, 0, 137, 240, 186, 4, 0, 0, 0, 232, 246, 242, 255, 255,
    49, 210, 137, 132, 36, 8, 2, 0, 0, 137, 148, 36, 12, 2, 0, 0, 223, 172, 36, 8, 2, 0, 0, 220,
    13, 36, 182, 90, 0, 137, 240, 186, 6, 0, 0, 0, 217, 156, 36, 36, 2, 0, 0, 232, 198, 242, 255,
    255, 139, 68, 134, 20, 139, 78, 12, 137, 132, 36, 40, 2, 0, 0, 133, 201, 15, 133, 133, 1, 0, 0,
    185, 1, 0, 0, 0, 141, 92, 36, 20, 137, 234, 137, 240, 232, 86, 243, 255, 255, 139, 148, 36, 44,
    2, 0, 0, 141, 12, 62, 193, 226, 2, 49, 192, 1, 242, 217, 132, 36, 40, 2, 0, 0, 217, 132, 36,
    36, 2, 0, 0, 217, 192, 216, 138, 116, 1, 0, 0, 217, 194, 216, 76, 4, 20, 131, 193, 4, 131, 192,
    4, 222, 193, 131, 194, 4, 217, 153, 128, 6, 0, 0, 61, 176, 1, 0, 0, 117, 218, 221, 216, 139,
    156, 36, 32, 2, 0, 0, 221, 216, 131, 195, 108, 1, 199, 137, 156, 36, 32, 2, 0, 0, 129, 255,
    192, 6, 0, 0, 15, 133, 24, 255, 255, 255, 137, 240, 141, 150, 16, 5, 0, 0, 131, 192, 4, 139,
    136, 48, 8, 0, 0, 137, 136, 112, 1, 0, 0, 57, 208, 117, 237, 49, 208, 137, 242, 131, 194, 4,
    217, 132, 132, 216, 1, 0, 0, 216, 130, 16, 1, 0, 0, 64, 217, 154, 16, 1, 0, 0, 131, 248, 12,
    124, 228, 139, 140, 36, 20, 2, 0, 0, 187, 1, 0, 0, 0, 137, 240, 49, 210, 232, 78, 245, 255,
    255, 137, 240, 49, 210, 131, 192, 4, 217, 132, 148, 216, 1, 0, 0, 216, 128, 16, 1, 0, 0, 66,
    217, 152, 16, 1, 0, 0, 131, 250, 12, 124, 228, 139, 140, 36, 20, 2, 0, 0, 187, 1, 0, 0, 0, 186,
    12, 0, 0, 0, 137, 240, 232, 22, 245, 255, 255, 137, 242, 49, 192, 131, 194, 4, 217, 132, 132,
    216, 1, 0, 0, 216, 130, 16, 1, 0, 0, 64, 217, 154, 16, 1, 0, 0, 131, 248, 12, 124, 228, 139,
    140, 36, 20, 2, 0, 0, 187, 1, 0, 0, 0, 186, 24, 0, 0, 0, 137, 240, 232, 222, 244, 255, 255,
    137, 240, 49, 210, 131, 192, 4, 217, 132, 148, 216, 1, 0, 0, 216, 128, 16, 1, 0, 0, 66, 217,
    152, 16, 1, 0, 0, 131, 250, 12, 124, 228, 139, 140, 36, 20, 2, 0, 0, 187, 33, 0, 0, 0, 186, 36,
    0, 0, 0, 137, 240, 232, 166, 244, 255, 255, 129, 196, 48, 2, 0, 0, 93, 95, 94, 89, 91, 195, 49,
    237, 233, 115, 253, 255, 255, 186, 1, 0, 0, 0, 137, 240, 232, 31, 241, 255, 255, 186, 1, 0, 0,
    0, 137, 193, 137, 132, 36, 24, 2, 0, 0, 137, 240, 141, 92, 36, 20, 232, 6, 241, 255, 255, 193,
    225, 2, 137, 132, 36, 16, 2, 0, 0, 137, 140, 36, 28, 2, 0, 0, 137, 234, 1, 203, 185, 2, 0, 0,
    0, 137, 240, 232, 157, 241, 255, 255, 131, 188, 36, 16, 2, 0, 0, 0, 116, 36, 139, 148, 36, 28,
    2, 0, 0, 247, 218, 141, 66, 24, 129, 194, 200, 1, 0, 0, 131, 192, 8, 49, 201, 137, 76, 4, 248,
    57, 208, 117, 243, 233, 25, 254, 255, 255, 49, 192, 131, 192, 4, 49, 201, 137, 76, 4, 252, 131,
    248, 20, 117, 242, 184, 196, 1, 0, 0, 131, 192, 4, 49, 219, 137, 92, 4, 252, 61, 216, 1, 0, 0,
    117, 240, 139, 148, 36, 24, 2, 0, 0, 141, 68, 36, 24, 193, 226, 2, 41, 208, 232, 217, 242, 255,
    255, 217, 132, 36, 40, 2, 0, 0, 217, 192, 220, 13, 44, 182, 90, 0, 221, 217, 217, 156, 36, 40,
    2, 0, 0, 233, 194, 253, 255, 255,
];

pub const R598_510620_CODE: [u8; 555] = [
    83, 81, 85, 137, 229, 131, 236, 16, 137, 69, 240, 137, 85, 244, 49, 210, 137, 85, 248, 139, 69,
    240, 186, 35, 229, 89, 0, 232, 216, 90, 3, 0, 139, 85, 244, 137, 2, 139, 69, 244, 131, 56, 0,
    117, 7, 49, 192, 233, 241, 1, 0, 0, 139, 69, 244, 186, 12, 0, 0, 0, 139, 0, 49, 219, 232, 51,
    120, 3, 0, 139, 69, 244, 187, 1, 0, 0, 0, 186, 4, 0, 0, 0, 139, 8, 141, 69, 252, 232, 148, 121,
    3, 0, 131, 248, 1, 116, 27, 139, 69, 244, 139, 0, 232, 69, 92, 3, 0, 139, 69, 244, 199, 0, 0,
    0, 0, 0, 49, 192, 137, 236, 93, 89, 91, 195, 139, 85, 252, 129, 226, 255, 0, 0, 0, 193, 226,
    24, 139, 69, 252, 37, 0, 255, 0, 0, 193, 224, 8, 9, 194, 139, 69, 252, 37, 0, 0, 255, 0, 193,
    232, 8, 9, 194, 139, 69, 252, 37, 0, 0, 0, 255, 193, 232, 24, 9, 194, 137, 85, 252, 139, 85,
    252, 187, 16, 0, 0, 0, 184, 38, 229, 89, 0, 131, 194, 16, 232, 169, 82, 3, 0, 137, 69, 248,
    139, 93, 248, 133, 219, 117, 23, 139, 69, 244, 139, 0, 232, 213, 91, 3, 0, 139, 69, 244, 137,
    24, 49, 192, 137, 236, 93, 89, 91, 195, 139, 93, 252, 131, 195, 16, 139, 69, 248, 49, 210, 232,
    248, 100, 3, 0, 139, 69, 244, 139, 0, 49, 219, 49, 210, 232, 114, 119, 3, 0, 139, 69, 244, 139,
    8, 139, 85, 252, 131, 194, 16, 139, 69, 248, 187, 1, 0, 0, 0, 232, 210, 120, 3, 0, 131, 248, 1,
    116, 51, 139, 69, 244, 139, 0, 232, 131, 91, 3, 0, 139, 69, 244, 199, 0, 0, 0, 0, 0, 139, 93,
    252, 131, 195, 16, 139, 69, 248, 49, 210, 232, 170, 100, 3, 0, 139, 69, 248, 232, 194, 83, 3,
    0, 49, 192, 137, 236, 93, 89, 91, 195, 139, 85, 248, 139, 18, 129, 226, 255, 0, 0, 0, 193, 226,
    24, 139, 69, 248, 139, 0, 37, 0, 255, 0, 0, 193, 224, 8, 9, 208, 139, 85, 248, 139, 18, 129,
    226, 0, 0, 255, 0, 193, 234, 8, 9, 194, 139, 69, 248, 139, 0, 37, 0, 0, 0, 255, 193, 232, 24,
    139, 77, 248, 9, 194, 137, 17, 139, 85, 248, 139, 82, 12, 129, 226, 255, 0, 0, 0, 193, 226, 24,
    139, 69, 248, 139, 64, 12, 37, 0, 255, 0, 0, 193, 224, 8, 9, 194, 139, 69, 248, 139, 64, 12,
    37, 0, 0, 255, 0, 193, 232, 8, 9, 208, 139, 85, 248, 139, 82, 12, 129, 226, 0, 0, 0, 255, 193,
    234, 24, 139, 77, 248, 9, 208, 137, 65, 12, 139, 85, 248, 139, 82, 8, 129, 226, 255, 0, 0, 0,
    193, 226, 24, 139, 69, 248, 139, 64, 8, 37, 0, 255, 0, 0, 193, 224, 8, 9, 194, 139, 69, 248,
    139, 64, 8, 37, 0, 0, 255, 0, 193, 232, 8, 9, 194, 139, 69, 248, 139, 64, 8, 37, 0, 0, 0, 255,
    193, 232, 24, 139, 77, 248, 9, 194, 137, 81, 8, 139, 69, 248, 137, 236, 93, 89, 91, 195,
];

pub const R598_5CEF24_BITS: [u32; 21] = [
    3265232835, 1091178421, 1115710861, 3265244747, 1091192330, 1115719484, 3265244747, 1091192330,
    1115719484, 3265204750, 1091143186, 1115690581, 3265203220, 1091141267, 1115689477, 0, 0, 0,
    3265244747, 1091192330, 1115719484,
];

pub const R598_RACER_POS_BITS: [u32; 168] = [
    3265369092, 1090821109, 1115809473, 3264095501, 1087008606, 1112487054, 3261438562, 1083892047,
    1111458417, 3259247799, 1079450127, 1108269088, 3255559869, 1074874735, 1106983869, 3252321168,
    1070470103, 1100673235, 3243511668, 1064764656, 1097555449, 3232223943, 1058644980, 1072972375,
    3265381523, 1090835626, 1115818472, 3264309682, 1087777105, 1112775083, 3261769998, 1084092784,
    1111709517, 3259626826, 1080150477, 1108524955, 3255940956, 1075361600, 1107437448, 3252918145,
    1070378443, 1101103791, 3244760418, 1065504346, 1098569393, 3234327474, 1059168188, 1076132067,
    3265381523, 1090835626, 1115818472, 3264309682, 1087612220, 1112775083, 3261769998, 1084092784,
    1111709517, 3259626826, 1080150477, 1108524955, 3255940956, 1075666595, 1107437448, 3252918145,
    1070427982, 1101103791, 3244760418, 1065504346, 1098569393, 3234327474, 1060136518, 1076132067,
    3265341016, 1090785884, 1115789200, 3259363060, 1080337777, 1109316873, 3256840764, 1076679903,
    1107835925, 3253913165, 1072919416, 1104036150, 3246804074, 1066705165, 1099231192, 3240760893,
    1064107719, 1092669027, 1072770544, 1059096729, 1074975973, 1094365043, 1058869792, 3235324496,
    3265339741, 1090784285, 1115788280, 3259143157, 1079904869, 1109112396, 3256933829, 1077103975,
    1107786997, 3252390588, 1071397107, 1102493079, 3247498652, 1066855647, 1099504482, 3238200056,
    1061290712, 1091134507, 1085509261, 1057638303, 3208153561, 1096007245, 1058942702, 3237156112,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3265381523, 1090835626,
    1115818472, 3264309682, 1087446373, 1112775083, 3261769998, 1084258642, 1111709517, 3259626826,
    1080150477, 1108524955, 3255940956, 1075666595, 1107437448, 3252918145, 1070427982, 1101103791,
    3244760418, 1065630160, 1098569393, 3234327474, 1058916558, 1076132067,
];

pub const R598_4293F0_EXPECTED: [i32; 56] = [
    1, 15, 28, 42, 56, 69, 83, 97, 1, 14, 26, 41, 54, 68, 82, 96, 1, 14, 26, 41, 54, 68, 82, 96, 1,
    39, 50, 63, 79, 88, 102, 116, 1, 40, 50, 67, 78, 91, 107, 117, 0, 0, 0, 0, 0, 0, 0, 0, 1, 14,
    26, 41, 54, 68, 82, 96,
];

pub const R598_5CCE74: [i32; 105] = [
    1, 0, 0, 0, 0, 0, 0, 0, -8, 0, 0, -6, 0, 0, 0, 1, 0, 0, -30, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0,
    1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 1, 0, 0, -30, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 1,
    0, 0, -30, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0,
    0, -30, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0,
];

pub const R598_5CCE78: [i32; 105] = [
    -3, 0, 0, 0, 0, 0, 0, 0, -7, 0, 0, -6, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, -7, 0, 0, -6, 0, 0, 0,
    -3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, -8, 0, 0, -6, 0, 0, 0, 1,
    0, 0, 0, 0, 0, 0, 0, -8, 0, 0, -12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0,
];

pub const R598_5CCE7C: [i32; 105] = [
    -3, 0, 0, -30, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, -3, 0, 0, 0, 0, 0, 0, 0, -8, 0, 0, -6, 0, 0, 0,
    -3, 0, 0, -30, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, -3, 0, 0, 0, 0, 0, 0, 0, -4, 0, 0, -3, 0, 0, 0,
    -3, 0, 0, 0, 0, 0, 0, 0, -2, 0, 0, -3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    -3, 0, 0, 0, 0, 0, 0, 0, -8, 0, 0, -6, 0, 0, 0,
];

pub const R598_RACER_CUR1476: [i32; 56] = [
    6, 7, 6, 7, 6, 7, 6, 7, 6, 7, 6, 7, 6, 7, 6, 7, 6, 7, 6, 7, 6, 7, 6, 7, 6, 6, 6, 6, 6, 6, 6, 6,
    6, 6, 6, 6, 6, 6, 6, 6, 0, 0, 0, 0, 0, 0, 0, 0, 6, 7, 6, 7, 6, 7, 6, 7,
];

pub const R598_5CCE68: [i32; 7] = [6, 6, 6, 7, 7, 0, 6];

pub const R598_5CCE6C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

pub const R598_NODE_FIELDS_BITS: [u32; 224] = [
    1100842260, 1094518296, 1082130432, 1082130432, 1100842260, 1094518296, 1082130432, 1082130432,
    1100842260, 1094518296, 1082130432, 1082130432, 1100842260, 1094518296, 1082130432, 1082130432,
    1100824693, 1094497216, 1082130432, 1082130432, 1100858175, 1094537394, 1082130432, 1082130432,
    1100843885, 1094520246, 1082130432, 1082130432, 1100843885, 1100843885, 1083179008, 1083179008,
    1100842260, 1094518296, 1082130432, 1082130432, 1100842260, 1094518296, 1082130432, 1082130432,
    1100842260, 1094518296, 1082130432, 1082130432, 1100842260, 1094518296, 1082130432, 1082130432,
    1100824693, 1094497216, 1082130432, 1082130432, 1100858175, 1094537394, 1082130432, 1082130432,
    1100843885, 1094520246, 1082130432, 1082130432, 1100843885, 1100843885, 1083179008, 1083179008,
    1100842260, 1094518296, 1082130432, 1082130432, 1100842260, 1094518296, 1082130432, 1082130432,
    1100842260, 1094518296, 1082130432, 1082130432, 1100842260, 1094518296, 1082130432, 1082130432,
    1100824693, 1094497216, 1082130432, 1082130432, 1100858175, 1094537394, 1082130432, 1082130432,
    1100843885, 1094520246, 1082130432, 1082130432, 1100843885, 1100843885, 1083179008, 1083179008,
    1100842260, 1094518296, 1082130432, 1082130432, 1100842260, 1094518296, 1082130432, 1082130432,
    1100890578, 1094576277, 1082130432, 1082130432, 1100858175, 1094537394, 1082130432, 1082130432,
    1100858175, 1094537394, 1082130432, 1082130432, 1100843885, 1100843885, 1082130432, 1082130432,
    1100858175, 1100858175, 1083179008, 1083179008, 1100873741, 1100873741, 1082130432, 1082130432,
    1100842260, 1094518296, 1082130432, 1082130432, 1100842260, 1094518296, 1082130432, 1082130432,
    1100890578, 1094576277, 1082130432, 1082130432, 1100858175, 1094537394, 1082130432, 1082130432,
    1100858175, 1094537394, 1082130432, 1082130432, 1100843885, 1100843885, 1082130432, 1082130432,
    1100873741, 1100873741, 1082130432, 1082130432, 1100890578, 1100890578, 1082130432, 1082130432,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    1100842260, 1094518296, 1082130432, 1082130432, 1100842260, 1094518296, 1082130432, 1082130432,
    1100842260, 1094518296, 1082130432, 1082130432, 1100842260, 1094518296, 1082130432, 1082130432,
    1100824693, 1094497216, 1082130432, 1082130432, 1100858175, 1094537394, 1082130432, 1082130432,
    1100843885, 1094520246, 1082130432, 1082130432, 1100843885, 1100843885, 1083179008, 1083179008,
];

pub const R598_NODE_E68: [i32; 56] = [
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1,
];

pub const R598_NODE_E72: [i32; 56] = [
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1,
];

pub const R598_RACER_F144_BITS: [u32; 56] = [
    1065353215, 1064514354, 1065361108, 1065353215, 1064514355, 1063675494, 1065353215, 1065361108,
    1065353215, 1063675494, 1064514354, 1064514355, 1065361108, 1065353215, 1065361108, 1064514355,
    1065353215, 1065353215, 1064514354, 1064514355, 1063675494, 1065361108, 1065361108, 1063675494,
    1065353215, 1064514354, 1065361108, 1065353215, 1064514355, 1063675494, 1065353215, 1065361108,
    1065353215, 1064514354, 1063675494, 1064514355, 1065361108, 1065353215, 1064514354, 1065353215,
    0, 0, 0, 0, 0, 0, 0, 0, 1065353215, 1064514354, 1065353215, 1064514355, 1063675494, 1065361108,
    1064514355, 1065361108,
];

pub const R598_RACER_F2056_BITS: [u32; 56] = [
    0, 3221225472, 3221225472, 3221225472, 3221225472, 3221225472, 3221225472, 3222274048, 0,
    3221225472, 3221225472, 3221225472, 3221225472, 3221225472, 3221225472, 3222274048, 0,
    3221225472, 3221225472, 3221225472, 3221225472, 3221225472, 3221225472, 3222274048, 0,
    1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1074790400, 3221225472, 0,
    1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 3221225472, 3221225472, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 3221225472, 3221225472, 3221225472, 3221225472, 3221225472, 3221225472,
    3222274048,
];

pub const R598_68A094_MASKS: [u64; 7] = [
    8388607, 8388607, 8388607, 8388607, 8388607, 8388607, 8388607,
];

pub const R598_475E50_PRICES: [i32; 23] = [
    120000, 20000, 80000, 200000, 30000, 50000, 150000, 225000, 40000, 800000, 200000, 500000,
    500000, 20000, 27000, 175000, 50000, 50000, 50000, 50000, 50000, 50000, 50000,
];

pub const R598_72939C_PTRS: [u32; 7] = [
    6867056, 6867056, 6867056, 6867056, 6867056, 6867152, 6867056,
];

pub const R598_72939C_FIELD20: [u32; 7] = [
    5862344, 5862344, 5862344, 5862344, 5862344, 7431926, 5862344,
];

pub const R598_5C3AB8: [u32; 7] = [4064, 3958, 3962, 4525, 4527, 2330, 5709];

pub const R598_9E6D50: [u32; 7] = [4067, 3961, 3963, 4528, 4528, 2331, 5713];

pub const R598_TIMER_CALLBACKS: [u32; 21] = [
    5768352, 5586064, 5546088, 5768352, 5586064, 5546088, 5768352, 5586064, 5546088, 5768352,
    5586064, 5546088, 5768352, 5586064, 5546088, 5768352, 5586064, 5546088, 5768352, 5586064,
    5546088,
];

pub const R598_TIMER_INTERVALS: [u32; 21] = [
    1, 4, 0, 1, 4, 0, 1, 4, 0, 1, 4, 0, 1, 4, 0, 1, 4, 0, 1, 4, 0,
];

pub const R598_TIMER_DEADLINES: [u32; 21] = [
    4065, 4068, 4064, 3959, 3962, 3958, 3963, 3966, 3962, 4526, 4527, 4525, 4528, 4528, 4527, 2332,
    2334, 2331, 5710, 5713, 5709,
];

pub const R598_TIMER_ACTIVE: [u32; 21] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

pub const R598_526020_GLOBALS: [u32; 63] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

pub const R598_5CEA70: [u32; 7] = [2, 2, 2, 2, 2, 1, 2];

pub const R598_5AEBF8: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];

pub const R598_5CEA80: [u32; 7] = [1, 1, 1, 1, 1, 2, 1];

pub const R598_7C3CF0: [u32; 7] = [100, 100, 100, 100, 100, 97, 97];

pub const R598_5C3A28: [u32; 7] = [
    5532592, 5532592, 5532592, 5532592, 5532592, 5532592, 5532592,
];

pub const R598_5C3A2C: [u32; 7] = [
    5532592, 5532592, 5532592, 5532592, 5532592, 5532592, 5532592,
];

pub const R598_9EED30: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];

pub const R598_5C5FDC: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

pub const R598_5C5F94: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

pub const R598_5C5F88: [u32; 7] = [
    5638916, 5638916, 5638916, 5638916, 5638916, 5638916, 5638916,
];

pub const R598_546BB0_BYTES: [u8; 7] = [195, 195, 195, 195, 195, 195, 195];

pub const R598_5C8FB4_BITS: [u32; 64] = [
    0, 3212782774, 3212674578, 3212566399, 3212458219, 3212350023, 3212241843, 3212133647,
    3212025468, 3211675109, 3211242357, 3210809623, 3210376871, 3209944120, 3209511385, 3209078633,
    3208645882, 3208213147, 3207780396, 3207311036, 3206445550, 3205580047, 3204714561, 3203249893,
    3201518887, 3199787914, 3198056942, 3196325970, 3193130279, 3189668334, 3184741738, 3176352996,
    0, 1028869348, 1037258090, 1042184686, 1045646631, 1048842322, 1050573294, 1052304266,
    1054035239, 1055766245, 1057230913, 1058096399, 1058961902, 1059827388, 1060296748, 1060729499,
    1061162234, 1061594985, 1062027737, 1062460472, 1062893223, 1063325975, 1063758709, 1064191461,
    1064541820, 1064649999, 1064758195, 1064866375, 1064974571, 1065082751, 1065190930, 1065299126,
];

pub const R598_5C8FF4_BITS: [u32; 32] = [
    3208645882, 3208213147, 3207780396, 3207311036, 3206445550, 3205580047, 3204714561, 3203249893,
    3201518887, 3199787914, 3198056942, 3196325970, 3193130279, 3189668334, 3184741738, 3176352996,
    0, 1028869348, 1037258090, 1042184686, 1045646631, 1048842322, 1050573294, 1052304266,
    1054035239, 1055766245, 1057230913, 1058096399, 1058961902, 1059827388, 1060296748, 1060729499,
];

pub const R598_5C8F90: [u32; 9] = [0, 1, 3, 7, 15, 31, 63, 127, 255];

pub const R598_BIGF_PAIRFINAL_RAW: [u32; 8] = [
    1179076930, 4234431744, 469762048, 335675392, 1179076930, 1087719168, 452984832, 131072,
];

pub const R598_BIGF_PAIRFINAL_FIRST_ENTRY_RAW: [u32; 4] =
    [335675392, 3792830464, 131072, 3843162112];

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn at(array: &[u32], i: usize) -> f32 {
        r598_f32(array[i])
    }

    fn dump_node(d: usize, i: usize) -> R598ShiftNode {
        let b = d * 32 + i * 4;
        R598ShiftNode::from_bits(
            [
                R598_NODE_FIELDS_BITS[b],
                R598_NODE_FIELDS_BITS[b + 1],
                R598_NODE_FIELDS_BITS[b + 2],
                R598_NODE_FIELDS_BITS[b + 3],
            ],
            R598_NODE_E68[d * 8 + i],
            R598_NODE_E72[d * 8 + i],
        )
    }

    #[test]
    fn r598_code_constants_pin_dump_bytes() {
        assert_eq!(R598_4293F0_CODE.len(), 34);
        assert_eq!(R598_41BB10_CODE.len(), 29);
        assert_eq!(R598_475E50_CODE.len(), 25);
        assert_eq!(R598_492430_CODE.len(), 25);
        assert_eq!(R598_526460_CODE.len(), 22);
        assert_eq!(R598_55989D_CODE.len(), 7);
        assert_eq!(R598_588CE0_CODE.len(), 912);
        assert_eq!(R598_510620_CODE.len(), 555);
        assert_eq!(
            &R598_55989D_CODE,
            &[0x31, 0xc0, 0xe8, 0x10, 0xd3, 0xfe, 0xff]
        );
        assert_eq!(&R598_4293F0_CODE[..3], &[0x55, 0x89, 0xe5]);
        assert_eq!(
            &R598_492430_CODE[..8],
            &[0x52, 0x55, 0x89, 0xe5, 0x8b, 0x15, 0x9c, 0x93]
        );
        assert_eq!(&R598_526460_CODE[3..7], &[0x31, 0xc0, 0xe8, 0x26]);
    }

    #[test]
    fn r598_4293f0_dump_vec3_racer_distances() {
        for d in 0..7 {
            let p1 = [
                at(&R598_5CEF24_BITS, d * 3),
                at(&R598_5CEF24_BITS, d * 3 + 1),
                at(&R598_5CEF24_BITS, d * 3 + 2),
            ];
            for i in 0..8 {
                let b = (d * 8 + i) * 3;
                let p2 = [
                    at(&R598_RACER_POS_BITS, b),
                    at(&R598_RACER_POS_BITS, b + 1),
                    at(&R598_RACER_POS_BITS, b + 2),
                ];
                let got = r598_4293f0_distance_to_int(p1, p2);
                assert_eq!(
                    got,
                    R598_4293F0_EXPECTED[d * 8 + i],
                    "dump {} racer {}",
                    R598_DUMP_NAMES[d],
                    i
                );
            }
        }
        // pairfinal (tick 559): [1, 15, 28, 42, 56, 69, 83, 97].  The 28/56
        // entries prove the `fistp` nearest rounding (truncation gives 27/55).
        assert_eq!(&R598_4293F0_EXPECTED[..8], &[1, 15, 28, 42, 56, 69, 83, 97]);
        assert_eq!(
            &R598_4293F0_EXPECTED[8..16],
            &[1, 14, 26, 41, 54, 68, 82, 96]
        );
        assert_eq!(
            &R598_4293F0_EXPECTED[24..32],
            &[1, 39, 50, 63, 79, 88, 102, 116]
        );
    }

    #[test]
    fn r598_41bb10_dump_shift_select_uses_three_sums() {
        for d in 0..7 {
            let a: &[i32; 15] = (&R598_5CCE74[d * 15..(d + 1) * 15]).try_into().unwrap();
            let b: &[i32; 15] = (&R598_5CCE78[d * 15..(d + 1) * 15]).try_into().unwrap();
            let c: &[i32; 15] = (&R598_5CCE7C[d * 15..(d + 1) * 15]).try_into().unwrap();
            let mut hits = 0usize;
            let mut last = (0, 0);
            for i in 0..8 {
                let out = r598_41ab90_select(R598_RACER_CUR1476[d * 8 + i], a, b, c);
                if out.1 == R598_5CCE68[d] {
                    hits += 1;
                }
                last = out;
            }
            assert!(
                hits >= 1,
                "global 5CCE68 must equal one racer result in {}",
                R598_DUMP_NAMES[d]
            );
            if d == 0 {
                assert_eq!(a.iter().sum::<i32>(), -13);
                assert_eq!(b.iter().sum::<i32>(), -16);
                assert_eq!(c.iter().sum::<i32>(), -28);
                assert_eq!(last, (6, 6)); // racer 7, cur=7: v2>v3 -> 6
                assert_eq!(R598_5CCE68[d], 6);
            }
            if d == 3 {
                // inputlive: v2=-24 <= v3=-13, v4=-10 > -13 -> +1 for all 8
                assert_eq!(last, (7, 7));
                assert_eq!(R598_5CCE68[d], 7);
            }
        }
        let z = [0i32; 15];
        assert_eq!(r598_41ab90_select(14, &z, &z, &z), (14, 13));
        assert_eq!(r598_41ab90_select(-5, &z, &z, &z), (-5, 0));
    }

    #[test]
    fn r598_41bb10_dump_gauge_update_matches_racers() {
        // Count of the 8 dumped racers whose +2056 equals the update with the
        // dump's final shared dword_5CCE68.  dialog594 has no racer table.
        let matches: [usize; 7] = [7, 7, 7, 6, 5, 0, 7];
        for d in 0..7 {
            if d == 5 {
                for i in 0..8 {
                    assert_eq!(R598_RACER_F2056_BITS[d * 8 + i], 0);
                }
                continue;
            }
            let idx = R598_5CCE68[d];
            let mut count = 0usize;
            for i in 0..8 {
                let node = dump_node(d, i);
                let f144 = f32::from_bits(R598_RACER_F144_BITS[d * 8 + i]);
                let obs = f32::from_bits(R598_RACER_F2056_BITS[d * 8 + i]);
                let pred = r598_41ad10_update(idx, &node, f144, 0, R598_5CCE6C[d] as i32, 0.5);
                if obs == pred {
                    count += 1;
                    continue;
                }
                if obs == 0.0 {
                    // racer 0 is the zero-valued local-player gauge in every
                    // non-dialog dump.
                    assert_eq!(i, 0, "{} racer {}", R598_DUMP_NAMES[d], i);
                    continue;
                }
                // Late racers were still processed while the previous shared
                // gauge value (idx-1) was current.
                let prev = r598_41ad10_update(idx - 1, &node, f144, 0, R598_5CCE6C[d] as i32, 0.5);
                assert_eq!(obs, prev, "{} racer {}", R598_DUMP_NAMES[d], i);
            }
            assert_eq!(count, matches[d], "{}", R598_DUMP_NAMES[d]);
        }
        // pairfinal racer 1..7: idx=6 -> ((1-(7-6))*4.0 - 4.0*0.5) = -2.0;
        // racer 7's road node 1086 has +56=4.5 -> -2.25.
        assert_eq!(f32::from_bits(R598_RACER_F2056_BITS[1]), -2.0);
        assert_eq!(f32::from_bits(R598_RACER_F2056_BITS[7]), -2.25);
        // inputlive idx=7 -> 0 + 4.0*0.5 = 2.0; racer 6's node has +60=4.5.
        assert_eq!(f32::from_bits(R598_RACER_F2056_BITS[3 * 8 + 1]), 2.0);
        assert_eq!(f32::from_bits(R598_RACER_F2056_BITS[3 * 8 + 6]), 2.25);
    }

    #[test]
    fn r598_475e50_lookup_returns_dumped_price_field() {
        for d in 0..7 {
            assert_eq!(R598_68A094_MASKS[d], 0x7f_ffff);
            for i in 0..23 {
                assert_eq!(
                    r598_475e50_select(i as i32, R598_68A094_MASKS[d], &R598_475E50_PRICES),
                    Some(R598_475E50_PRICES[i])
                );
            }
            assert_eq!(
                r598_475e50_select(23, R598_68A094_MASKS[d], &R598_475E50_PRICES),
                None
            );
            assert_eq!(
                r598_475e50_select(49, R598_68A094_MASKS[d], &R598_475E50_PRICES),
                None
            );
            assert_eq!(
                r598_475e50_select(-1, R598_68A094_MASKS[d], &R598_475E50_PRICES),
                None
            );
            assert_eq!(
                r598_475e50_select(50, R598_68A094_MASKS[d], &R598_475E50_PRICES),
                None
            );
        }
        assert_eq!(R598_475E50_PRICES[0], 120_000);
        assert_eq!(R598_475E50_PRICES[1], 20_000);
        assert_eq!(R598_475E50_PRICES[9], 800_000);
        assert_eq!(R598_475E50_PRICES[22], 50_000);
    }

    #[test]
    fn r598_492430_returns_state_name_pointer_or_zero() {
        for d in 0..7 {
            let ptr = R598_72939C_PTRS[d];
            let field = R598_72939C_FIELD20[d];
            assert_ne!(ptr, 0);
            assert_eq!(r598_492430_field20(ptr, field), field);
            assert_eq!(
                R598_72939C_NAMES[d],
                match d {
                    5 => "main",
                    _ => "pause",
                }
            );
        }
        assert_eq!(R598_72939C_PTRS[5], 0x68c8d0);
        assert_eq!(R598_72939C_FIELD20[5], 0x7166f6);
        assert_eq!(R598_72939C_FIELD20[0], 0x5973c8);
        assert_eq!(r598_492430_field20(0, 0x11), 0);
    }

    #[test]
    fn r598_526460_dump_timer_pump_and_state_gate() {
        let expected: [&[u32]; 7] = [
            &[0x5804a0, 0x54a068],
            &[0x5804a0, 0x54a068],
            &[0x5804a0, 0x54a068],
            &[0x5804a0, 0x553c90, 0x54a068],
            &[0x5804a0, 0x553c90, 0x54a068],
            &[0x54a068],
            &[0x5804a0, 0x553c90, 0x54a068],
        ];
        for d in 0..7 {
            let mut slots = Vec::new();
            for k in 0..3 {
                let b = d * 3 + k;
                slots.push(R598TimerSlot {
                    callback: R598_TIMER_CALLBACKS[b],
                    interval: R598_TIMER_INTERVALS[b],
                    deadline: R598_TIMER_DEADLINES[b],
                    active: R598_TIMER_ACTIVE[b],
                });
            }
            let due = r598_54a790_due(&slots, R598_5C3AB8[d], R598_9E6D50[d]);
            let cbs: Vec<u32> = due.iter().map(|x| x.0).collect();
            assert_eq!(cbs.as_slice(), expected[d], "{}", R598_DUMP_NAMES[d]);
            for (cb, next) in &due {
                let k = (0..3)
                    .find(|&k| R598_TIMER_CALLBACKS[d * 3 + k] == *cb)
                    .unwrap();
                assert_eq!(
                    *next,
                    R598_9E6D50[d].wrapping_add(R598_TIMER_INTERVALS[d * 3 + k])
                );
            }
            assert!(R598_TIMER_ACTIVE[d * 3..d * 3 + 3].iter().all(|&x| x == 0));
            assert!(R598_5C3AB8[d] < R598_9E6D50[d]);
            // sub_526020: all nine phase globals are zero in every dump.
            assert!(R598_526020_GLOBALS[d * 9..d * 9 + 9]
                .iter()
                .all(|&x| x == 0));
            assert!(r598_526020_early_out(R598_526020_GLOBALS[d * 9 + 1]));
            assert_eq!(
                r598_41ff30_branch(R598_5CEA70[d], R598_5AEBF8[d], R598_5CEA80[d]),
                if d == 5 {
                    R598Call41ff30::PollNoLowReset
                } else {
                    R598Call41ff30::PollLowReset
                }
            );
        }
        // A slot that is not due (deadline > tick) and active slots are skipped.
        let s = R598TimerSlot {
            callback: 0xaa,
            interval: 2,
            deadline: 10,
            active: 0,
        };
        assert!(r598_54a790_due(&[s], 5, 9).is_empty());
        assert_eq!(r598_54a790_due(&[s], 5, 10), vec![(0xaa, 12)]);
        assert!(r598_54a790_due(&[s], 10, 10).is_empty());
        let mut active = s;
        active.active = 1;
        assert!(r598_54a790_due(&[active], 5, 10).is_empty());
        // 41FF30 branch selection.
        assert_eq!(r598_41ff30_branch(0, 1, 1), R598Call41ff30::Noop);
        assert_eq!(r598_41ff30_branch(3, 1, 1), R598Call41ff30::Mode3);
        assert_eq!(r598_41ff30_branch(2, 0, 1), R598Call41ff30::Noop);
    }

    #[test]
    fn r598_55989d_exit_plan_uses_zero_fini_flag_and_nullsub_atexit() {
        for d in 0..7 {
            assert_eq!(R598_5C3A28[d], 0x0054_6bb0);
            assert_eq!(R598_5C3A2C[d], 0x0054_6bb0);
            assert_eq!(R598_546BB0_BYTES[d], 0xc3);
            assert_eq!(R598_9EED30[d], 0);
            assert_eq!(
                r598_546bb4_plan(R598_9EED30[d]),
                R598ExitPlan::FiniThenTerminate
            );
            assert_eq!(R598_5C5FDC[d], 0);
            assert_eq!(R598_5C5F94[d], 0);
            assert_eq!(R598_5C5F88[d], 0x0056_0b04);
        }
        assert_eq!(r598_546bb4_plan(1), R598ExitPlan::SkipFiniThenTerminate);
        assert_eq!(R598_5C3A28[0], R598_5C3A2C[0]);
    }

    #[test]
    fn r598_588ce0_dump_tables_constants_and_mix_helpers() {
        // x87 double constants.
        assert_eq!(f64::from_bits(R598_5AB61C_BITS), 0.25);
        assert_eq!(f64::from_bits(R598_5AB624_BITS), 1.0 / 15.0);
        assert_eq!(f64::from_bits(R598_5AB62C_BITS), 0.5);
        // f32 gain tables: the exact dumped bit patterns.
        assert_eq!(R598_5C8FB4_BITS.len(), 64);
        assert_eq!(R598_5C8FF4_BITS.len(), 32);
        assert_eq!(R598_5C8FB4_BITS[0], 0);
        assert_eq!(R598_5C8FB4_BITS[1], 0xbf7f_2cb6);
        assert_eq!(R598_5C8FB4_BITS[32], 0);
        assert_eq!(R598_5C8FB4_BITS[63], 0x3f7f_2cb6);
        assert_eq!(R598_5C8FF4_BITS[0], 0xbf40_0cfa);
        assert_eq!(R598_5C8FF4_BITS[31], 0x3f39_729b);
        // Bit reader masks dword_5C8F90[0..9].
        assert_eq!(&R598_5C8F90, &[0, 1, 3, 7, 15, 31, 63, 127, 255]);
        assert_eq!(R598_5C8F90[6], 63); // 6-bit band gain table index
        assert_eq!(R598_5C8F90[5], 31); // 5-bit band gain table index
                                        // Gain: (raw - state276) * 0.25 stored as f32.
        let raw1 = f32::from_bits(R598_5C8FB4_BITS[1]);
        let raw63 = f32::from_bits(R598_5C8FB4_BITS[63]);
        assert_eq!(r598_588ce0_gain(raw1, 0.0).to_bits(), 0xbe7f_2cb6);
        assert_eq!(r598_588ce0_gain(raw63, 0.0).to_bits(), 0x3e7f_2cb6);
        assert_eq!(r598_588ce0_gain(raw1, 0.5).to_bits(), 0xbebf_965b);
        assert_eq!(r598_588ce0_gain(0.0, 0.25).to_bits(), 0xbd80_0000);
        // Mix: 0.75 * (1/15) + (-0.24919399) * (-0.5) = 0.17459699 (f32).
        let g = f32::from_bits(0xbe7f_2cb6);
        let m = r598_588ce0_mix(0.75, -0.5, g, f64::from_bits(R598_5AB624_BITS));
        assert_eq!(m.to_bits(), 0x3e32_c98e);
        // Band/history offsets and copy sizes.
        assert_eq!(r598_588ce0_band_offset(0, 0), 216);
        assert_eq!(r598_588ce0_band_offset(1, 0), 324);
        assert_eq!(r598_588ce0_band_offset(3, 0), 540);
        assert_eq!(r598_588ce0_band_offset(1, 10), 314);
        assert_eq!(R598_588CE0_OUTPUT_FLOATS, 4 * 108);
        assert_eq!(R598_588CE0_COPIED_FLOATS, 324);
    }

    #[test]
    fn r649_a4_588ce0_codec_dispatch_and_no_live_decoder_state_in_seven_dumps() {
        // Round 649: the active codec set is resolved from the seven dumps.
        assert_eq!(R598_CODEC_VARIANT_SWITCH, [1; 7]);
        assert_eq!(R598_CODEC_CALLBACKS, [0x00586010, 0x005861F0, 0x005863F0]);
        assert_eq!(R598_CODEC_CALLBACKS[1], R598_588CE0_INIT);
        assert_eq!(R598_588CE0_SAMPLER, 0x00586060);
        assert_eq!(R598_588CE0_SAMPLER_FLAG, 1);
        // sub_5861F0 returns 0xD54 and writes a1[849]=1 at +0xD44 with
        // a1[850..852]=0 at +0xD48/+0xD4C/+0xD50.
        assert_eq!(R598_588CE0_STATE_BYTES, 3412);
        assert_eq!(R598_588CE0_STATE_BYTES, 0xD54);
        assert_eq!(R598_588CE0_STATE_A849_OFF, 4 * 849);
        assert_eq!(R598_588CE0_STATE_A850_OFF, 4 * 850);
        assert_eq!(R598_588CE0_STATE_A851_OFF, 4 * 851);
        assert_eq!(R598_588CE0_STATE_A852_OFF, 4 * 852);
        assert_eq!(
            R598_588CE0_STATE_A852_OFF + 4,
            R598_588CE0_STATE_BYTES as usize
        );
        assert_eq!(R598_588CE0_STATE_U16_OFF, R598_588CE0_STATE_BYTES as usize);
        assert_eq!(R598_588CE0_INIT_A849, 1);
        // The 324-dword copy reads a1+2100 (not 2096) and writes a1+372.
        assert_eq!(R598_588CE0_COPY_SRC_OFF, 2100);
        assert_eq!(R598_588CE0_COPY_DST_OFF, 372);
        assert_eq!(
            R598_588CE0_COPY_SRC_OFF + 4 * R598_588CE0_COPIED_FLOATS,
            3396
        );
        // Scan result: 13,937 structural candidates over the seven dumps,
        // none with a real 64-float gain table -> no live decoder state.
        assert_eq!(R598_588CE0_STATE_CANDIDATES.iter().sum::<u32>(), 13_937);
        assert_eq!(R598_588CE0_GAIN_TABLE_CANDIDATES, [0; 7]);
        assert_eq!(
            R598_588CE0_CALLER_RETS,
            [0x00585F8C, 0x005861DF, 0x005863D8, 0x0058651C, 0x005867A1, 0x005869CB]
        );
        assert_eq!(R598_588CE0_TEB_HITS, 0);
        assert_eq!(R598_588CE0_TEB_STACK_BYTES, 19_513_344);
    }

    #[test]
    fn r598_510620_dump_bigf_header_swap_and_size() {
        let h0 = [
            R598_BIGF_PAIRFINAL_RAW[0],
            R598_BIGF_PAIRFINAL_RAW[1],
            R598_BIGF_PAIRFINAL_RAW[2],
            R598_BIGF_PAIRFINAL_RAW[3],
        ];
        let h1 = [
            R598_BIGF_PAIRFINAL_RAW[4],
            R598_BIGF_PAIRFINAL_RAW[5],
            R598_BIGF_PAIRFINAL_RAW[6],
            R598_BIGF_PAIRFINAL_RAW[7],
        ];
        let s0 = r598_510620_swap_header(h0);
        let s1 = r598_510620_swap_header(h1);
        assert_eq!(s0, [0x4249_4746, 0xfc64_4d00, 28, 532]);
        assert_eq!(s1, [0x4249_4746, 0x40d5_4700, 27, 512]);
        assert_eq!(&s0[0].to_le_bytes(), &[0x46, 0x47, 0x49, 0x42]);
        assert_eq!(&s1[0].to_le_bytes(), &[0x46, 0x47, 0x49, 0x42]);
        assert_eq!(r598_510620_read_len(h0[3]), Some(548));
        assert_eq!(r598_510620_read_len(h1[3]), Some(528));
        assert_eq!(r598_510620_read_len(0xffff_ffff), None);
        // The 28-entry directory of the first archive ends exactly at
        // header + dataStart (0x214); its first entry is (532, 4834, "carp.txt").
        let e0 = R598_BIGF_PAIRFINAL_FIRST_ENTRY_RAW;
        assert_eq!(e0[0].swap_bytes(), s0[3]);
        assert_eq!(e0[1].swap_bytes(), 4834);
        assert_eq!(R598_BIGF_PAIRFINAL_FIRST_ENTRY_RAW[2].swap_bytes(), 512);
        assert_eq!(R598_BIGF_PAIRFINAL_FIRST_ENTRY_RAW[3].swap_bytes(), 4837);
    }

    #[test]
    fn r650_588ce0_full_frame_model_matches_dump_code_oracle() {
        // Round 650: 7 direct workspaces and 5 header-seeded frames.
        // The expected FNV-1a 64 values are hashes of the final 0xD58-byte
        // state produced by the dump's own code under Unicorn.
        assert_eq!(R650_588CE0_ORACLE_DIRECT.len(), 7);
        for (i, &(seed, channels, bound, a2)) in R650_588CE0_ORACLE_DIRECT.iter().enumerate() {
            let stream = r650_588ce0_lcg(seed, 8192);
            let mut st = R650588ce0State::new();
            st.cursor = 1;
            st.bitbuf = u32::from(stream[0]);
            st.bits = 8;
            st.channels = channels;
            st.bound = bound;
            for (j, e) in st.ramp.iter_mut().enumerate() {
                *e = (0.25 + 0.5 * j as f64) as f32;
            }
            r650_588ce0_frame(&mut st, &stream, a2);
            assert_eq!(
                r650_588ce0_state_fnv(&st),
                R650_588CE0_ORACLE_DIRECT_FNV[i],
                "direct seed {seed:#x}"
            );
        }
        for i in 0..5 {
            let seed = R650_588CE0_ORACLE_SEEDED_SEEDS[i];
            let stream = r650_588ce0_lcg(seed, 8192);
            let mut hdr = vec![0u8; 0x684];
            assert_eq!(
                crate::retail_dump_align601_aa::r600aa_588bf4_apply(&stream, &mut hdr),
                0x510
            );
            let mut st = r650_588ce0_state_from_header(&hdr);
            r650_588ce0_frame(&mut st, &stream, 1);
            assert_eq!(
                r650_588ce0_state_fnv(&st),
                R650_588CE0_ORACLE_SEEDED_FNV[i],
                "seeded seed {seed:#x}"
            );
        }
        // Seed 0x650A9 is the sixth Python-oracle frame; its dump header
        // ramp differs from r600aa's by 4 ulp, so it is not reprised here.
        assert_eq!(R650_588CE0_ORACLE_SEEDED_SEEDS[5], 0x650A9);
    }

    #[test]
    fn r650_588ce0_huffman_rows_and_bias_rounding_shape() {
        assert_eq!(R650_588CE0_HUFF_ROWS.len(), 512);
        assert_eq!(&R650_588CE0_HUFF_ROWS[..4], &[4, 6, 5, 9]);
        assert_eq!(&R650_588CE0_HUFF_ROWS[100..104], &[4, 6, 5, 13]);
        assert_eq!(
            R650_588CE0_HUFF_ROWS
                .iter()
                .map(|&v| u32::from(v))
                .sum::<u32>(),
            4345
        );
        assert_eq!(R650_588CE0_HUFF_ROWS.iter().copied().max(), Some(28));
        assert_eq!(R650_588CE0_BIAS_ROUNDED_K, [3, 10]);
        assert_eq!(R650_588CE0_STATE_BYTES, 0xD58);
        assert_eq!(R650_588CE0_WORDS, 849);
        assert_eq!(R650_588CE0_RAMP_OFF, 5);
        assert_eq!(R650_588CE0_PREV_OFF, 69);
        assert_eq!(R650_588CE0_RING_OFF, 81);
        assert_eq!(R650_588CE0_HIST_OFF, 93);
        assert_eq!(
            R650_588CE0_HIST_OFF + R650_588CE0_HIST_FLOATS,
            R650_588CE0_WORDS
        );
        // negative v54 reads land on the ramp tail / prev taps / ring.
        let mut st = R650588ce0State::new();
        st.ramp[49] = 1.0;
        assert_eq!(st.get_a1(54), 1.0);
        st.prev[0] = 2.0;
        assert_eq!(st.get_a1(69), 2.0);
        st.ring[0] = 3.0;
        assert_eq!(st.get_a1(81), 3.0);
        st.hist[0] = 4.0;
        assert_eq!(st.get_a1(93), 4.0);
    }
}
