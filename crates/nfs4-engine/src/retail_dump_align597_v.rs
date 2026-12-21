//! Round 597 Batch V -- dump-numeric alignment of eight high-caller helpers.
//!
//! Evidence is restricted to Hex-Rays decompilation
//! (`re/decompiled/all/<EA>_<name>.c`), the matching x86-32 disassembly of
//! `re/ida/bin/nfs4.exe` (image base `0x400000`), the five sparse full-process
//! dumps `build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2}
//! .full.bin` (virtual addresses resolved through the `.ranges.json` sidecar),
//! `docs/data/pairfinal_state.json`, and the menu-era full dumps in
//! `build/recon/agent_round594/capture_A/attempt6/dialog_snapshot.full.bin` and
//! `build/recon/agent_round595/capture_C/pause_snapshot.full.bin`.  No
//! reference image, MAE, SSIM or pixel metric is used.
//!
//! | function | status | dump observation |
//! |---|---|---|
//! | `sub_4EDF60` | verified | `pairfinal_state.json` `racer_info[i].car_paint_color` for all 8 racers -> `racers[i].paint_hsv_h/s/v`; the same three words are live at `racer_va+0xA20/0xA24/0xA28` (`0x661D98..0x666964`, stride 0xAD4): racer0 `(198,207,210,128)` -> `(139,14,210,128)` |
//! | `sub_448FC0` | verified | all five dumps: `0x7C4CF0=0`, `0x7C4BF4=0`, `0x65A9D0=1087`, `f32@0x67612C=0x3FC00000`, `f32@0x593131=0x3F000000`, `0x853B58=1` in pairfinal/inputlive/inputlive2; pairfinal racers 0..7: road node `1065,1068,...,1086`, flags `5,11,...,11`, `+0x470=0`, `+0x46F=0`, `+0x5B0=0`, pitch f32 bits `[0x41049BF5,...]`; dumped VRoad dots `[-2.4604,2.3922,...]` and surface bytes make `sub_439AB0` false for all eight |
//! | `sub_5751A0` | verified | all five dumps: `dword_5C397C=128` (wait 12, window 25), `0x5C39FC=0`, `0x5C7998=0`, `byte_A11E70[0..32]=0`, `0x9E6D54=4066/3960/3962/4527/4527`; disasm `0x5751A0..0x5752D6` confirms EAX=port, EDX=text, EBX=reset and sends `len` then `1` |
//! | `sub_452C20` | verified | dump table registry `0x5B0734[4..6] = (0xAC,0x6C,0x150)` = 43/27/84 dwords; `0x5B0718[4..6] = (2,1,1)` filter widths; `0x5B07BC+4*i -> "Trophy","TierDef","CircDef"`; live CRT FILE buffers (`0x679664` -> `0x5c45a4`: ptr `0x1c2a40`, count 1080, 11 TierDef rows) and (`0x679668` -> `0x5c458a`: ptr `0x1c1d28`, CircDef ids 1..11 + 64 bytes of id12): every tier count/list and every CircDef class/count below is read from the dump |
//! | `sub_519300` | verified | `0x853B94` -> heap list `0x5c30878` count 56 and `0x853B90` -> `0x5c33a80` count 36 in all five dumps; records are 16-byte `(priority, fn, context, stale_pad)`, priorities nondecreasing; 56/36 triples + their varying 4th words reproduced verbatim |
//! | `sub_4B92C0` | verified | dump f32 words from `pairfinal_state.json`: `light.rho=0x3E19999A`, `render.gamma=0x3F7B9DCF`, `hud.scale_x=0x40900000`, `racer0.speed_mps=0x3E21DAFE`, `racer0.planar_speed=0x3E2091F7`, `racer0.steering_magnitude=0x3C000000`; with dumped `f64 -1.0 @0x5AA268` (the floor wrapper) the exact output bits are asserted; all five dumps also keep the code immediates `0x3F800000`/`0x3F000000` |
//! | `sub_4530B0` | verified | `0x5B0734[3]=0x22B0=8880=2220 dwords`; pairfinal `0x7C4B80=1`, `0x7C4CE0=1`, `0x5B21E4 -> 0x69F44C`, `(u32@(0x69F44C+116)>>16)=0`; dump TierDef row 2 -> `[3,4,5]`, CircDef row 3 has class 0 and count 4; slot test at `+12+sub*512+i*64`, first `-1` wins |
//! | `sub_566348` | verified | `dword_A11230[0]` -> schedule object (`pairfinal 0x536EB20`, `gstatecheck 0x29DEB20`, `gstatecheck2 0x2A8EB20`, `inputlive 0x29FEB20`, `inputlive2 0x29DEB20`), all other slots 0; fields `count=300`, `cursor=136/126/126/192/192`, `active=135/125/125/191/191`, `remaining=120/120/120/121/121`, `bytes_left=176400` (x3)/`177884` (x2), `bytes_done=608/1156/692/912/480`, `callback=0x549D64`, and `bytes_left == cyclic sum(entry[i].size for i=cursor..cursor+remaining-1)` in every dump |
//!
//! Python re-reader: `build/recon/agent_597/batch_v/verify_dump_align597_v.py`.
//! The unit tests inline the dump words; sparse dumps are not in CI.

#![allow(dead_code)]

/// The five read-only race-time full-process captures in the order used by
/// all per-dump constant arrays below.
pub const R597_DUMP_NAMES: [&str; 5] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
];

// ===========================================================================
// 1. sub_4EDF60 @ 0x004EDF60 -- RGB -> 8-bit HSV, with the original rounding
// ===========================================================================
//
// asm 0x4EE11C..0x4EE133: after `*a2 /= 6`, a negative hue word gets
// `inc WORD [out+2]` (i.e. h += 0x10000, fixing signed division truncation),
// then `imul edx, 0x100; shl edx,16; shr eax,16; adc eax,edx`, which is
// `(h*256 + 0x8000) >> 16 == (h + 0x80) >> 8`.  The decompiler's
// `__CFSHR__` expression on line 80 is that 64-bit multiply/round sequence.
//
// Channel comparisons use plain signed i32 (channels are 0..255 in callers).
// The dumped `paint_hsv_h/s/v` words are the clamped outputs, so a match on
// all eight racers validates the max/min, sector, /6, rounding and clamp.

/// `pairfinal_state.json` `instances.racer_info[i].car_paint_color` (RGBA
/// bytes from `byte_7C4D8C`/`racer_info`) paired with the live HSV words at
/// `racer_va + 0xA20/0xA24/0xA28` (same values as `instances.racers[i]
/// .paint_hsv_h/s/v`; racer VAs are `0x661D98 + i*0xAD4`).
pub const R597_4EDF60_PAINT: [([i32; 4], [i32; 3]); 8] = [
    ([198, 207, 210, 128], [139, 14, 210]),
    ([110, 116, 118, 127], [139, 17, 118]),
    ([159, 8, 0, 127], [2, 255, 159]),
    ([178, 146, 1, 127], [35, 254, 178]),
    ([5, 5, 5, 127], [0, 0, 5]),
    ([95, 99, 104, 141], [152, 22, 104]),
    ([30, 34, 100, 127], [168, 179, 100]),
    ([215, 176, 0, 105], [35, 255, 215]),
];

/// `sub_4EDF60`: `input = [r,g,b,a]` -> `out = [hue,saturation,value,alpha]`
/// with all four words clamped to 0..=255; returns the clamped value word.
pub fn r597_4edf60(input: [i32; 4], out: &mut [i32; 4]) -> i32 {
    let (r, g, b, a) = (input[0], input[1], input[2], input[3]);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    out[3] = a;
    out[0] = 0;
    out[1] = 0;
    out[2] = max;
    if max != 0 && delta != 0 {
        out[1] = (delta << 8) / max;
        let raw: i64 = if r == max {
            ((g - b) as i64 * 65536) / delta as i64
        } else if g == max {
            ((b - r) as i64 * 65536) / delta as i64 + 0x20000
        } else {
            ((r - g) as i64 * 65536) / delta as i64 + 0x40000
        };
        let mut h = (raw / 6) as i32;
        if h < 0 {
            h += 0x10000; // inc WORD [out+2]
        }
        out[0] = (h >> 8) + ((h >> 7) & 1); // (h + 0x80) >> 8
    }
    for v in out.iter_mut() {
        *v = (*v).clamp(0, 255);
    }
    out[2]
}

// ===========================================================================
// 2. sub_448FC0 @ 0x00448FC0 -- cyclic track sliding car step
// ===========================================================================
//
// - early out when `*[a1+0x470] != 0` (returns a1), or byte[a1+0x46F] != 0,
//   or `dword_853B58 == 0`.
// - mode (`dword_7C4BF4 == 3`): if flags&0x20 and `*[a1+0x5B0]!=0` and the
//   opponent's flags&1 and `sub_401770(opponent)!=0` the function returns that
//   BOOL (1), not a1; the second gate is `flags&1 && sub_401770(a1)!=0`.
// - pos += (dword_7C4CF0 ? -1 : +1) * delta, one wrap by dword_65A9D0;
//   `sub_448C20(a1,new_pos)`; `sub_439AB0(a1+8, *[a1+0x248], a1+0x248)` selects
//   the half pitch factor `flt_593131`; `+0xC += dword_67612C [* factor]`;
//   zero +0x14/+0x18/+0x1C; call sub_448680; +0x1CC=64; +0x1D0=64; +0x470=32.
//
// `sub_439AB0` reads the road polygon byte at `*(racer+0x13C)+8 & 0x20`, or
// falls back to `sub_4399D0(position, *[racer+0x248])`: a dot product against
// the VRoad record at `dword_64F1A4 + 84*node` and byte[+80]/[+81]==2.
// For the dumped pairfinal racers the polygon byte is 1 and the road bytes are
// 4/4 (racer7: 4/3), so the predicate is false for all eight.

/// Known fields of the racer object touched by `sub_448FC0`.
#[derive(Clone, Debug, PartialEq)]
pub struct R597Racer448 {
    /// +0x504 racer flags (`5` for racer0, `0xB` for racers 1..7 in pairfinal).
    pub flags_504: u32,
    /// +0x0F8 road node (YAML `Racer.road_node`).
    pub pos_248: i32,
    /// +0x00C vertical position/pitch word added to by the function.
    pub vertical_12: f32,
    /// +0x014..+0x01C velocity, zeroed by the function.
    pub vel_14: [f32; 3],
    /// +0x470 step counter (0 in all dumps, set to 32 by this function).
    pub busy_470: i32,
    /// +0x46F lock byte.
    pub locked_46f: u8,
    /// +0x5B0 opponent pointer (0 in all dumps).
    pub opponent_5b0: u32,
    /// +0x1CC / +0x1D0, both written 64 (YAML has no names for these gaps).
    pub field_1cc: i32,
    pub field_1d0: i32,
}

impl Default for R597Racer448 {
    fn default() -> Self {
        Self {
            flags_504: 0,
            pos_248: 0,
            vertical_12: 0.0,
            vel_14: [0.0; 3],
            busy_470: 0,
            locked_46f: 0,
            opponent_5b0: 0,
            field_1cc: 0,
            field_1d0: 0,
        }
    }
}

/// `sub_448FC0`; the `opponent_blocking` closure is the original
/// `opponent_flags&1 && sub_401770(opponent)` test and `self_blocking` is
/// `sub_401770(&racer)`.  Both are only reached in mode 3.
///
/// Returns `self_ptr` on the normal/early path, or `1` when a mode-3
/// `sub_401770` gate blocks (the original returns that BOOL in `eax`).
#[allow(clippy::too_many_arguments)]
pub fn r597_448fc0<O, S, M, N>(
    state: &mut R597Racer448,
    self_ptr: i32,
    delta: i32,
    reverse: bool,
    enabled_853b58: bool,
    mode_7c4bf4: i32,
    total_65a9d0: i32,
    pitch_speed_67612c: f32,
    half_593131: f32,
    above_threshold: bool,
    mut opponent_blocking: O,
    mut self_blocking: S,
    mut on_move: M,
    mut on_448680: N,
) -> i32
where
    O: FnMut(u32) -> bool,
    S: FnMut(&R597Racer448) -> bool,
    M: FnMut(i32),
    N: FnMut(),
{
    if state.busy_470 != 0 || state.locked_46f != 0 || !enabled_853b58 {
        return self_ptr;
    }
    if mode_7c4bf4 == 3 {
        if state.flags_504 & 0x20 != 0
            && state.opponent_5b0 != 0
            && opponent_blocking(state.opponent_5b0)
        {
            return 1;
        }
        if state.flags_504 & 1 != 0 && self_blocking(state) {
            return 1;
        }
    }
    let dir = if reverse { -1i32 } else { 1i32 };
    let step = delta.wrapping_mul(dir);
    let raw = state.pos_248.wrapping_add(step);
    let new_pos = if step < 0 {
        if raw < 0 {
            total_65a9d0.wrapping_add(raw)
        } else {
            raw
        }
    } else if raw >= total_65a9d0 {
        raw.wrapping_sub(total_65a9d0)
    } else {
        raw
    };
    on_move(new_pos);
    state.pos_248 = new_pos;
    let pitch = if above_threshold {
        pitch_speed_67612c * half_593131
    } else {
        pitch_speed_67612c
    };
    state.vertical_12 += pitch;
    state.vel_14 = [0.0; 3];
    on_448680();
    state.field_1cc = 64;
    state.field_1d0 = 64;
    state.busy_470 = 32;
    self_ptr
}

/// `sub_448FC0` uses the `sub_439AB0` result to halve `dword_67612C`; the
/// dumped racers' VRoad predicate is computed separately from the dump.  This
/// helper mirrors the decompiled `sub_439AB0` boolean from the three dumped
/// inputs: polygon surface byte (None when the polygon pointer is null), the
/// VRoad dot product, and VRoad byte[+80]/[+81].
pub fn r597_439ab0_predicate(
    polygon_surface_byte: Option<u8>,
    vroad_dot: f32,
    vroad_byte_80: u8,
    vroad_byte_81: u8,
) -> bool {
    if let Some(byte) = polygon_surface_byte {
        if byte & 0x20 != 0 {
            return true;
        }
    }
    if vroad_dot > 0.0 {
        vroad_byte_81 == 2
    } else {
        vroad_byte_80 == 2
    }
}

/// `pairfinal.full.bin` racer fields: road nodes, flags, pitch words (before),
/// pitch words after the modelled `+1.5f` addition, and the expected wrapped
/// road nodes after `delta = 6` with `dword_65A9D0 = 1087`.
pub const R597_448FC0_NODES: [i32; 8] = [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086];
pub const R597_448FC0_FLAGS: [u32; 8] = [5, 11, 11, 11, 11, 11, 11, 11];
pub const R597_448FC0_VERTICAL_BITS: [u32; 8] = [
    0x4104_9BF5,
    0x40CA_6F5E,
    0x409A_E14F,
    0x4057_1A0F,
    0x4011_496F,
    0x3FCE_13D7,
    0x3F77_04F0,
    0x3F19_A3F4,
];
pub const R597_448FC0_EXPECTED_VERTICAL_BITS: [u32; 8] = [
    0x411C_9BF5,
    0x40FA_6F5E,
    0x40CA_E14F,
    0x409B_8D08,
    0x4071_496F,
    0x4047_09EC,
    0x401D_C13C,
    0x4006_68FD,
];
pub const R597_448FC0_EXPECTED_NODES: [i32; 8] = [1071, 1074, 1077, 1080, 1083, 1086, 2, 5];
/// pairfinal VRoad dot products (position - VRoad[i].position) . VRoad[i].forward
/// for the eight racers' current road nodes (printed rounded; sign is asserted).
pub const R597_448FC0_DUMP_DOT: [f32; 8] = [
    -2.4604, 2.3922, -2.4288, 2.4015, -2.4143, 2.4221, -2.4406, 2.6059,
];
pub const R597_448FC0_GLYPH_SURFACE_BYTE: u8 = 1;
pub const R597_448FC0_VROAD_BYTE80: u8 = 4;
pub const R597_448FC0_VROAD_BYTE81_RACER7: u8 = 3;
pub const R597_448FC0_TOTAL_65A9D0: i32 = 1087;
pub const R597_448FC0_PITCH_BITS: u32 = 0x3FC0_0000; // f32 1.5
pub const R597_448FC0_HALF_BITS: u32 = 0x3F00_0000; // f32 0.5
pub const R597_448FC0_RACER_STRIDE: usize = 0xAD4;
pub const R597_448FC0_RACER0_VA: u32 = 0x0066_1D98;

// ===========================================================================
// 3. sub_5751A0 @ 0x005751A0 -- wait for a device response string
// ===========================================================================
//
// asm prologue: `mov ebp,eax; mov [esp],edx; mov edi,edx` => EAX=port,
// EDX=text, EBX=reset flag (Hex-Rays names the string `a1`, but it is EDX).
// `strlen(text) > 49` rejects before any reset.  Optional `sub_575B60(port)`
// reset.  Sticky `dword_5C39FC`, then either main-thread `sub_54A830(t/10)`
// (negative => sticky=1, false) or `SleepEx(t/10,true)`.  `sub_575B40(port)`
// then `sub_575F00(port,len,text)` and `sub_575F00(port,1,"")`.
// Loop: `tick < tick + timeout/5 && !found && !sticky`: read one byte via
// `sub_5764B0(port,1,buf+len,1)`, NUL terminate, `strstr(buf,text)` ->
// `dword_5C7998`.  Returns whether the pointer is non-null.

/// Trace of one `sub_5751A0` call.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R597Wait5751Trace {
    pub reset: bool,
    pub waits: Vec<i32>,
    pub sends: Vec<usize>,
    pub reads: u32,
    pub found: bool,
    pub begin_sends: u32,
}

fn r597_contains(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true; // C strstr(buf, "") returns buf, non-null
    }
    haystack.windows(needle.len()).any(|w| w == needle)
}

/// `sub_5751A0`.  `wait(ms, &mut tick)` models `sub_54A830` (return false for
/// a negative result); `recv(&mut buf, &mut tick)` models the one-byte
/// `sub_5764B0(port,1,...)` read and may advance the shared tick.
#[allow(clippy::too_many_arguments)]
pub fn r597_5751a0<R, W, B, S, V>(
    port: i32,
    text: &str,
    reset_flag: bool,
    timeout_5c397c: i32,
    now: &mut i32,
    main_thread: bool,
    sticky_5c39fc: &mut bool,
    mut on_reset: R,
    mut wait: W,
    mut begin_send: B,
    mut send: S,
    mut recv: V,
) -> (bool, R597Wait5751Trace)
where
    R: FnMut(i32),
    W: FnMut(i32, &mut i32) -> bool,
    B: FnMut(i32),
    S: FnMut(i32, usize),
    V: FnMut(&mut Vec<u8>, &mut i32) -> usize,
{
    let mut tr = R597Wait5751Trace::default();
    if text.len() > 49 {
        return (false, tr);
    }
    if reset_flag {
        on_reset(port);
        tr.reset = true;
    }
    if *sticky_5c39fc {
        *sticky_5c39fc = true;
        return (false, tr);
    }
    let wait_ms = timeout_5c397c / 10;
    tr.waits.push(wait_ms);
    let waited_ok = wait(wait_ms, now);
    if main_thread && !waited_ok {
        *sticky_5c39fc = true;
        return (false, tr);
    }
    begin_send(port);
    tr.begin_sends += 1;
    send(port, text.len());
    tr.sends.push(text.len());
    send(port, 1);
    tr.sends.push(1);
    let deadline = *now + timeout_5c397c / 5;
    let mut buf: Vec<u8> = Vec::new();
    while *now < deadline && !tr.found && !*sticky_5c39fc {
        tr.reads += 1;
        let n = recv(&mut buf, now);
        if n == 0 {
            // mirrors sub_5764B0 returning 0 without adding bytes; the call
            // still counts as a strstr iteration.
        }
        if r597_contains(&buf, text.as_bytes()) {
            tr.found = true;
        }
    }
    (tr.found, tr)
}

/// Dump words used by `sub_5751A0` in the five full dumps.
pub const R597_5751A0_TIMEOUT_5C397C: i32 = 128;
pub const R597_5751A0_TICK_9E6D54: [i32; 5] = [4066, 3960, 3962, 4527, 4527];
pub const R597_5751A0_WAIT_MS: i32 = 12; // 0x5C397C / 10
pub const R597_5751A0_WINDOW_TICKS: i32 = 25; // 0x5C397C / 5

// ===========================================================================
// 4. sub_452C20 @ 0x00452C20 -- career table scan (Trophy/TierDef/CircDef)
// ===========================================================================
//
// Table ids (see sub_451120/451090/451150): 5=TierDef, 4=Trophy, 6=CircDef.
// `0x5B0718` = filter field counts (TierDef 1, Trophy 2, CircDef 1);
// `0x5B0734` = row bytes (TierDef 108, Trophy 172, CircDef 336).
// The dump CRT FILE buffers retain real rows.  `sub_453090(&v3)` is called
// with `lea eax,&v3` (asm 0x452C8C), so it returns `v3[1]` (the CircDef class),
// not `v3[0]`; Hex-Rays printing `v3[0]` is wrong.
//
// Final rule: for i in 0..v5[12]:
//   trophy = v4[i+2]; if trophy == -1 -> -1
//   if circ.class != 0 { if trophy != 0 -> -1 }
//   else { v9 = max(v9, trophy) }
// returns v9 (0 when every circ is class != 0).

/// `(id, count, circ_ids[..count])` from the 11 dumped TierDef rows
/// (`pairfinal` FILE buffer, record 1 at 0x1C29D4 then stride 0x6C).
pub const R597_TIERDEF: [(i32, usize, [i32; 5]); 11] = [
    (1, 2, [1, 2, 0, 0, 0]),
    (2, 3, [3, 4, 5, 0, 0]),
    (3, 4, [6, 7, 8, 9, 0]),
    (4, 1, [10, 0, 0, 0, 0]),
    (5, 5, [11, 12, 13, 14, 15]),
    (6, 4, [16, 17, 18, 19, 0]),
    (7, 1, [20, 0, 0, 0, 0]),
    (8, 5, [21, 22, 23, 24, 25]),
    (9, 5, [26, 27, 28, 29, 30]),
    (10, 1, [31, 0, 0, 0, 0]),
    (11, 1, [32, 0, 0, 0, 0]),
];

/// `(id, class = field[1], count = field[3])` for the 11 complete CircDef
/// rows in the `pairfinal` FILE buffer (ids 1..11; id 12 is only 64 bytes).
pub const R597_CIRCDEF: [(i32, i32, usize); 11] = [
    (1, 0, 3),
    (2, 0, 3),
    (3, 0, 4),
    (4, 1, 5),
    (5, 2, 1),
    (6, 0, 2),
    (7, 0, 3),
    (8, 1, 5),
    (9, 2, 1),
    (10, 0, 3),
    (11, 0, 4),
];

/// `sub_453090` on the CircDef row pointer: reads `row[1]` (the class).
pub fn r597_453090_class(row: &[i32; 84]) -> i32 {
    row[1]
}

/// `sub_452C20(a1, a2)` with the dump TierDef/CircDef rows and a
/// caller-supplied Trophy row (keyed by `row[0]==a1 && row[1]==a2`; the live
/// Trophy FILE buffer has count 0 in every dump, so its fields are modelled
/// as an input).  Missing lookups are not reachable with valid rows; the
/// original would leave the stack output uninitialised, modelled as -1 here.
pub fn r597_452c20(
    a1: i32,
    a2: i32,
    tierdef: &[(i32, usize, [i32; 5])],
    circdef: &[(i32, i32, usize)],
    trophy_row: Option<&[i32; 43]>,
) -> i32 {
    let Some(t) = tierdef.iter().find(|t| t.0 == a2) else {
        return -1;
    };
    let Some(row) = trophy_row else {
        return -1;
    };
    if row[0] != a1 || row[1] != a2 {
        return -1;
    }
    let mut v9 = 0i32;
    for i in 0..t.1 {
        let circ_id = t.2[i];
        let Some(c) = circdef.iter().find(|c| c.0 == circ_id) else {
            return -1;
        };
        let trophy = row[i + 2];
        if trophy == -1 {
            return -1;
        }
        if c.1 != 0 {
            if trophy != 0 {
                return -1;
            }
        } else if trophy > v9 {
            v9 = trophy;
        }
    }
    v9
}

// ===========================================================================
// 5. sub_519300 @ 0x00519300 -- sorted insertion into a scheduler callback list
// ===========================================================================
//
// `++*[a1+4]` first; scan i in 0..count for `a3 < rec[i].priority`; on hit
// shift the 16-byte records from `count-1` down to `i+1` (the whole OWORD),
// then write priority/a2/a4 to `[a1+8+16*v7]` / +12 / +16.  The fourth dword
// is never written, which is why it holds stale copied values in the dump.
// `0x853B94`/`0x853B90` are the two live scheduler lists (56 and 36 records).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R597SchedRec {
    pub priority: i32,
    pub func: u32,
    pub context: u32,
    pub pad: u32,
}

pub const R597_SCHED_LIST_A_PRIORITIES: [i32; 56] = [
    6, 6, 6, 6, 6, 6, 6, 6, 6, 8, 21, 21, 21, 21, 21, 21, 21, 21, 30, 30, 30, 30, 30, 30, 30, 30,
    30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 40, 40, 40, 40, 40, 40, 40, 40, 40, 50, 50, 50, 50, 50,
    50, 50, 50, 50, 50, 100,
];
pub const R597_SCHED_LIST_A: [(i32, u32, u32, u32); 56] = [
    (6, 0x004F4310, 0x00661D98, 0x07041503),
    (6, 0x004F4310, 0x0066286C, 0x07041503),
    (6, 0x004F4310, 0x00663340, 0x07041503),
    (6, 0x004F4310, 0x00663E14, 0x07041503),
    (6, 0x004F4310, 0x006648E8, 0x07041503),
    (6, 0x004F4310, 0x006653BC, 0x07041503),
    (6, 0x004F4310, 0x00665E90, 0x07041503),
    (6, 0x004F4310, 0x00666964, 0x07041503),
    (6, 0x00430E60, 0x00000000, 0x07041503),
    (8, 0x0044E150, 0x00000000, 0x07041503),
    (21, 0x00448520, 0x00661D98, 0x07070C07),
    (21, 0x00448520, 0x0066286C, 0x1209161A),
    (21, 0x00448520, 0x00663340, 0x1209161A),
    (21, 0x00448520, 0x00663E14, 0x1209161A),
    (21, 0x00448520, 0x006648E8, 0x1209161A),
    (21, 0x00448520, 0x006653BC, 0x1209161A),
    (21, 0x00448520, 0x00665E90, 0x1209161A),
    (21, 0x00448520, 0x00666964, 0x1209161A),
    (30, 0x004F64E0, 0x00661D98, 0x1209161A),
    (30, 0x00502370, 0x00661D98, 0x07070B07),
    (30, 0x004F64E0, 0x0066286C, 0x04081507),
    (30, 0x00502370, 0x0066286C, 0x04081507),
    (30, 0x004F64E0, 0x00663340, 0x04081507),
    (30, 0x00502370, 0x00663340, 0x04081507),
    (30, 0x004F64E0, 0x00663E14, 0x04081507),
    (30, 0x00502370, 0x00663E14, 0x04081507),
    (30, 0x004F64E0, 0x006648E8, 0x04081507),
    (30, 0x00502370, 0x006648E8, 0x04081507),
    (30, 0x004F64E0, 0x006653BC, 0x04081507),
    (30, 0x00502370, 0x006653BC, 0x04081507),
    (30, 0x004F64E0, 0x00665E90, 0x04081507),
    (30, 0x00502370, 0x00665E90, 0x04081507),
    (30, 0x004F64E0, 0x00666964, 0x04081507),
    (30, 0x00502370, 0x00666964, 0x04081507),
    (30, 0x00430ED0, 0x00000000, 0x04081507),
    (30, 0x00431110, 0x00000000, 0x04081507),
    (40, 0x0045E2B0, 0x00661D98, 0x04081507),
    (40, 0x0045E2B0, 0x0066286C, 0x07150407),
    (40, 0x0045E2B0, 0x00663340, 0x07150407),
    (40, 0x0045E2B0, 0x00663E14, 0x07150407),
    (40, 0x0045E2B0, 0x006648E8, 0x07150407),
    (40, 0x0045E2B0, 0x006653BC, 0x07150407),
    (40, 0x0045E2B0, 0x00665E90, 0x07150407),
    (40, 0x0045E2B0, 0x00666964, 0x07150407),
    (40, 0x004310A0, 0x00000000, 0x07150407),
    (50, 0x0044DDD0, 0x00661D98, 0x07150407),
    (50, 0x0044DDD0, 0x0066286C, 0x04150707),
    (50, 0x0044DDD0, 0x00663340, 0x04070707),
    (50, 0x0044DDD0, 0x00663E14, 0x01070301),
    (50, 0x0044DDD0, 0x006648E8, 0x03040703),
    (50, 0x0044DDD0, 0x006653BC, 0x07070707),
    (50, 0x0044DDD0, 0x00665E90, 0x07150104),
    (50, 0x0044DDD0, 0x00666964, 0x07150704),
    (50, 0x004311F0, 0x00000000, 0x1A151502),
    (50, 0x00430F90, 0x00000000, 0x02151504),
    (100, 0x00511660, 0x00000000, 0x10091015),
];
pub const R597_SCHED_LIST_B_PRIORITIES: [i32; 36] = [
    6, 25, 25, 25, 25, 25, 25, 25, 25, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    30, 30, 30, 100, 100, 100, 100, 100, 100, 100, 100, 100,
];
pub const R597_SCHED_LIST_B: [(i32, u32, u32, u32); 36] = [
    (6, 0x00441A00, 0x00000000, 0x010C0704),
    (25, 0x0052B400, 0x00661D98, 0x010C0704),
    (25, 0x0052B400, 0x0066286C, 0x0C03011F),
    (25, 0x0052B400, 0x00663340, 0x0C03011F),
    (25, 0x0052B400, 0x00663E14, 0x0C03011F),
    (25, 0x0052B400, 0x006648E8, 0x0C03011F),
    (25, 0x0052B400, 0x006653BC, 0x0C03011F),
    (25, 0x0052B400, 0x00665E90, 0x0C03011F),
    (25, 0x0052B400, 0x00666964, 0x0C03011F),
    (30, 0x004F6850, 0x00661D98, 0x0C03011F),
    (30, 0x004F7020, 0x00661D98, 0x09011304),
    (30, 0x004F6850, 0x0066286C, 0x09011304),
    (30, 0x004F7020, 0x0066286C, 0x09011304),
    (30, 0x004F6850, 0x00663340, 0x09011304),
    (30, 0x004F7020, 0x00663340, 0x09011304),
    (30, 0x004F6850, 0x00663E14, 0x09011304),
    (30, 0x004F7020, 0x00663E14, 0x09011304),
    (30, 0x004F6850, 0x006648E8, 0x09011304),
    (30, 0x004F7020, 0x006648E8, 0x09011304),
    (30, 0x004F6850, 0x006653BC, 0x09011304),
    (30, 0x004F7020, 0x006653BC, 0x09011304),
    (30, 0x004F6850, 0x00665E90, 0x09011304),
    (30, 0x004F7020, 0x00665E90, 0x09011304),
    (30, 0x004F6850, 0x00666964, 0x09011304),
    (30, 0x004F7020, 0x00666964, 0x09011304),
    (30, 0x00431180, 0x00000000, 0x09011304),
    (30, 0x004391B0, 0x00000000, 0x09011304),
    (100, 0x0044E620, 0x00661D98, 0x09011304),
    (100, 0x0044E620, 0x0066286C, 0x0C0C0C0C),
    (100, 0x0044E620, 0x00663340, 0x040C0C0C),
    (100, 0x0044E620, 0x00663E14, 0x040C0C0E),
    (100, 0x0044E620, 0x006648E8, 0x0C010C1A),
    (100, 0x0044E620, 0x006653BC, 0x0C130C0C),
    (100, 0x0044E620, 0x00665E90, 0x0C040C0C),
    (100, 0x0044E620, 0x00666964, 0x01090C0C),
    (100, 0x00511620, 0x00000000, 0x0C070C13),
];

/// `sub_519300(a1=list, a2=func, a3=priority, a4=context)`: increasing
/// insertion, equal priorities go after the existing ones (strict `<`).
pub fn r597_519300(records: &mut Vec<R597SchedRec>, func: u32, priority: i32, context: u32) -> u32 {
    let old_n = records.len();
    // `++*[a1+4]`: the new slot is counted before the scan.
    records.push(R597SchedRec {
        priority: 0,
        func: 0,
        context: 0,
        pad: 0,
    });
    let mut pos = old_n;
    for (i, rec) in records.iter().enumerate().take(old_n) {
        if priority < rec.priority {
            pos = i;
            break;
        }
    }
    for j in (pos + 1..=old_n).rev() {
        records[j] = records[j - 1];
    }
    records[pos].priority = priority;
    records[pos].func = func;
    records[pos].context = context;
    context
}

// ===========================================================================
// 6. sub_4B92C0 @ 0x004B92C0 -- snap to a step, then clamp to [0,1]
// ===========================================================================
//
// Both compares are signed compares of f32 bits (`cmp [x],0x3f800000; jle`
// and `cmp frac,0x3f000000; jl`), not float compares.  `floor_` at 0x55485D
// is the CRT floor wrapper: modf -> if fractional<0 add -1.0 to the integral
// part (`f64 -1.0` at 0x5AA268); the returned value is stored back as f32.
// `fabs(a1)!=0` is `bits(a1)&0x7fffffff != 0`.

pub fn r597_4b92c0(mut step: f32, value: f32) -> f32 {
    if (step.to_bits() as i32) > 0x3F80_0000 {
        step = 1.0;
    } else if value < 0.0 {
        step = 0.0;
    }
    let mut v5;
    if step.to_bits() & 0x7FFF_FFFF != 0 {
        let ratio = value / step;
        let floored = ratio.floor();
        let frac = (ratio - floored).abs();
        if frac.to_bits() & 0x7FFF_FFFF != 0 {
            let rounded = if (frac.to_bits() as i32) < 0x3F00_0000 {
                floored
            } else {
                floored + 1.0
            };
            v5 = rounded * step;
        } else {
            v5 = value;
        }
    } else {
        v5 = value;
    }
    if (v5.to_bits() as i32) > 0x3F80_0000 {
        v5 = 1.0;
    } else if v5 < 0.0 {
        v5 = 0.0;
    }
    v5
}

/// Dump-sourced `(step_bits, value_bits, expected_result_bits)` triples:
/// value words from `pairfinal_state.json` (`light.rho`, `render.gamma`,
/// `hud.scale_x`, racer0 `speed_mps`/`planar_speed`/`steering_magnitude`),
/// steps 0.01f / 0.1f / 0.05f as used by sub_4BBC50 etc.
pub const R597_4B92C0_CASES: [(u32, u32, u32); 10] = [
    (0x3C23_D70A, 0x3E19_999A, 0x3E19_9999), // 0.01f, light.rho 0.15 -> 0.14999999
    (0x3C23_D70A, 0x3F7B_9DCF, 0x3F7A_E147), // 0.01f, render.gamma -> 0.98
    (0x3D4C_CCCD, 0x3E19_999A, 0x3E19_999A), // 0.05f, light.rho -> 0.15 exact
    (0x3DCC_CCCD, 0x4090_0000, 0x3F80_0000), // 0.1f, hud.scale_x 4.5 -> 1.0
    (0x3D4C_CCCD, 0x3F45_1EB8, 0x3F40_0000), // 0.05f, light.theta -> 0.75
    (0x3C23_D70A, 0xBF15_495A, 0x0000_0000), // 0.01f, negative light.sun_x -> 0
    (0x3C23_D70A, 0x3E21_DAFE, 0x3E23_D70A), // 0.01f, racer0 speed_mps -> 0.16
    (0x3C23_D70A, 0x3E20_91F7, 0x3E23_D70A), // 0.01f, racer0 planar_speed -> 0.16
    (0x3C23_D70A, 0xC01F_EB45, 0x0000_0000), // 0.01f, racer0 lateral_offset -> 0
    (0x3C23_D70A, 0x3C00_0000, 0x3C23_D70A), // 0.01f, racer0 steering_magnitude 0.0078125 -> 0.01
];

// ===========================================================================
// 7. sub_4530B0 @ 0x004530B0 -- scan Tiers record for first empty sub-slot
// ===========================================================================
//
// a1 is an 8880-byte Tiers record (`0x22B0 == 2220 dwords`, table 3):
//   a1[1] = TierDef id (passed to sub_451120 as `&a1[1]`)
//   a1[2] = sub-index into that TierDef row (`-1` early out)
//   count = v2[3] = CircDef row count; circ id = v3[a1[2]+13]
//   slot(i) = *(i32*)(a1 + 12 + (a1[2]<<9) + i*64); first `-1` wins.
// Caller 0x462BA0 fills the Tiers record via sub_451060(&0x7C4B80,
// &0x7C4CE0, ...); in pairfinal those keys are 1/1 and `(*(u32*)(0x5B21E4+
// 116)>>16)=0` is the sub-index.

pub const R597_TIERS_DWORDS: usize = 2220;
pub const R597_TIERS_BYTES: usize = 8880;
pub const R597_TIERS_STRIDE_BYTES: usize = 512;
pub const R597_TIERS_SLOT_BYTES: usize = 64;
pub const R597_TIERS_HEADER_BYTES: usize = 12;

pub fn r597_4530b0(
    tiers: &[i32; R597_TIERS_DWORDS],
    tierdef: &[(i32, usize, [i32; 5])],
    circdef: &[(i32, i32, usize)],
) -> i32 {
    let sub_index = tiers[2];
    if sub_index == -1 {
        return -1;
    }
    let tier_id = tiers[1];
    let Some(t) = tierdef.iter().find(|t| t.0 == tier_id) else {
        return -1;
    };
    if sub_index < 0 || (sub_index as usize) >= t.1 {
        return -1;
    }
    let circ_id = t.2[sub_index as usize];
    let Some(c) = circdef.iter().find(|c| c.0 == circ_id) else {
        return -1;
    };
    for i in 0..c.2 {
        let slot = 3 + (sub_index as usize) * 128 + i * 16;
        if tiers[slot] == -1 {
            return i as i32;
        }
    }
    -1
}

// ===========================================================================
// 8. sub_566348 @ 0x00566348 -- dequeue the next audio schedule entry
// ===========================================================================
//
// `dword_A11230[a1]` is the schedule object (only slot 0 is non-null in all
// five dumps).  Layout: +8 i16 count, +10 cursor, +12 active, +14 remaining,
// +16 remaining bytes, +20 bytes-done accumulator, +28 callback, +40 entries
// of 12 bytes `(id, size, data_ptr)`.
// If active>=0: active=-1 and call callback(a3) when non-null.  If remaining
// ==0 -> return 0.  Else active=cursor; copy entry[cursor].size to *out;
// remaining--; cursor=(cursor+1)%count; bytes_done += size; bytes_left -=
// size; return entry[cursor_old].data_ptr.

#[derive(Clone, Copy, Debug)]
pub struct R597AudioSchedDump {
    pub name: &'static str,
    pub object_va: u32,
    pub count: i16,
    pub cursor: i16,
    pub active: i16,
    pub remaining: i16,
    pub bytes_left: u32,
    pub bytes_done: u32,
    pub callback: u32,
    pub cursor_entry_id: u32,
    pub cursor_entry_size: u32,
    pub cursor_entry_ptr: u32,
}

pub const R597_566348_SCHED: [R597AudioSchedDump; 5] = [
    R597AudioSchedDump {
        name: "pairfinal",
        object_va: 0x0536_EB20,
        count: 300,
        cursor: 136,
        active: 135,
        remaining: 120,
        bytes_left: 176400,
        bytes_done: 608,
        callback: 0x0054_9D64,
        cursor_entry_id: 0x88,
        cursor_entry_size: 0x5CC,
        cursor_entry_ptr: 0x0537_6440,
    },
    R597AudioSchedDump {
        name: "gstatecheck",
        object_va: 0x029D_EB20,
        count: 300,
        cursor: 126,
        active: 125,
        remaining: 120,
        bytes_left: 176400,
        bytes_done: 1156,
        callback: 0x0054_9D64,
        cursor_entry_id: 0x7E,
        cursor_entry_size: 0x5CC,
        cursor_entry_ptr: 0x029E_25E8,
    },
    R597AudioSchedDump {
        name: "gstatecheck2",
        object_va: 0x02A8_EB20,
        count: 300,
        cursor: 126,
        active: 125,
        remaining: 120,
        bytes_left: 176400,
        bytes_done: 692,
        callback: 0x0054_9D64,
        cursor_entry_id: 0x7E,
        cursor_entry_size: 0x5CC,
        cursor_entry_ptr: 0x02A9_25E8,
    },
    R597AudioSchedDump {
        name: "inputlive",
        object_va: 0x029F_EB20,
        count: 300,
        cursor: 192,
        active: 191,
        remaining: 121,
        bytes_left: 177884,
        bytes_done: 912,
        callback: 0x0054_9D64,
        cursor_entry_id: 0xC0,
        cursor_entry_size: 0x5CC,
        cursor_entry_ptr: 0x02A1_C160,
    },
    R597AudioSchedDump {
        name: "inputlive2",
        object_va: 0x029D_EB20,
        count: 300,
        cursor: 192,
        active: 191,
        remaining: 121,
        bytes_left: 177884,
        bytes_done: 480,
        callback: 0x0054_9D64,
        cursor_entry_id: 0xC0,
        cursor_entry_size: 0x5CC,
        cursor_entry_ptr: 0x029F_C160,
    },
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R597AudioSchedule {
    pub count: i16,
    pub cursor: i16,
    pub active: i16,
    pub remaining: i16,
    pub bytes_left: u32,
    pub bytes_done: u32,
    pub callback: u32,
    pub entries: Vec<(u32, u32, u32)>,
}

/// `sub_566348`; returns the data pointer of the dequeued entry (0 when the
/// queue is exhausted).  `on_callback` receives `a3` for the previously
/// active entry.
pub fn r597_566348(
    s: &mut R597AudioSchedule,
    out_size: &mut u32,
    context: u32,
    mut on_callback: impl FnMut(u32),
) -> u32 {
    if s.active >= 0 {
        s.active = -1;
        if s.callback != 0 {
            on_callback(context);
        }
    }
    if s.remaining == 0 {
        return 0;
    }
    s.active = s.cursor;
    let idx = s.cursor as usize;
    let (_, size, ptr) = s.entries[idx];
    *out_size = size;
    s.remaining -= 1;
    s.cursor += 1;
    s.bytes_done += size;
    s.bytes_left -= size;
    if s.cursor >= s.count {
        s.cursor = 0;
    }
    ptr
}

// ===========================================================================
// Tests -- every number below is transcribed from the dumps named above.
// ===========================================================================
#[cfg(test)]
mod tests {
    #![allow(clippy::field_reassign_with_default, clippy::bool_assert_comparison)]
    use super::*;

    #[test]
    fn r597_4edf60_pairfinal_racer_rgb_to_dumped_paint_hsv() {
        for (i, (rgb, hsv)) in R597_4EDF60_PAINT.iter().enumerate() {
            let mut out = [0i32; 4];
            let ret = r597_4edf60(*rgb, &mut out);
            assert_eq!(ret, hsv[2], "racer {i} value");
            assert_eq!(
                out,
                [hsv[0], hsv[1], hsv[2], rgb[3]],
                "racer {i} hsv memory"
            );
        }
        // hue rounding identity from asm 0x4EE11C..0x4EE133
        for h in 0..=0x10000i32 {
            assert_eq!((h >> 8) + ((h >> 7) & 1), (h + 0x80) >> 8);
        }
        // rounding branches not covered by the eight cars
        let mut out = [0i32; 4];
        assert_eq!(r597_4edf60([255, 0, 0, 7], &mut out), 255);
        assert_eq!(out, [0, 255, 255, 7]);
        assert_eq!(r597_4edf60([0, 0, 255, 9], &mut out), 255);
        assert_eq!(out, [171, 255, 255, 9]);
        assert_eq!(r597_4edf60([100, 150, 200, 255], &mut out), 200);
        assert_eq!(out, [149, 128, 200, 255]);
        assert_eq!(r597_4edf60([0, 0, 0, 0], &mut out), 0);
        assert_eq!(out, [0, 0, 0, 0]);
    }

    #[test]
    fn r597_448fc0_pairfinal_racer_state_and_dump_predicate() {
        assert_eq!(f32::from_bits(R597_448FC0_PITCH_BITS), 1.5);
        assert_eq!(f32::from_bits(R597_448FC0_HALF_BITS), 0.5);
        assert_eq!(R597_448FC0_TOTAL_65A9D0, 1087);
        for i in 0..8 {
            let predicate = r597_439ab0_predicate(
                Some(R597_448FC0_GLYPH_SURFACE_BYTE),
                R597_448FC0_DUMP_DOT[i],
                R597_448FC0_VROAD_BYTE80,
                if i == 7 {
                    R597_448FC0_VROAD_BYTE81_RACER7
                } else {
                    4
                },
            );
            assert!(!predicate, "racer {i} sub_439AB0 must be false");

            let self_ptr =
                R597_448FC0_RACER0_VA as i32 + i as i32 * R597_448FC0_RACER_STRIDE as i32;
            let before = R597Racer448 {
                flags_504: R597_448FC0_FLAGS[i],
                pos_248: R597_448FC0_NODES[i],
                vertical_12: f32::from_bits(R597_448FC0_VERTICAL_BITS[i]),
                vel_14: [0.25, 0.5, 0.75],
                busy_470: 0,
                locked_46f: 0,
                opponent_5b0: 0,
                field_1cc: 7,
                field_1d0: 9,
            };
            let mut st = before.clone();
            let mut moved = Vec::new();
            let mut on680 = 0u32;
            let ret = r597_448fc0(
                &mut st,
                self_ptr,
                6,
                false,
                true,
                0,
                R597_448FC0_TOTAL_65A9D0,
                f32::from_bits(R597_448FC0_PITCH_BITS),
                f32::from_bits(R597_448FC0_HALF_BITS),
                false,
                |_| false,
                |_| false,
                |p| moved.push(p),
                || on680 += 1,
            );
            assert_eq!(ret, self_ptr);
            assert_eq!(moved, vec![R597_448FC0_EXPECTED_NODES[i]]);
            assert_eq!(st.pos_248, R597_448FC0_EXPECTED_NODES[i]);
            assert_eq!(
                st.vertical_12.to_bits(),
                R597_448FC0_EXPECTED_VERTICAL_BITS[i],
                "racer {i} pitch word"
            );
            assert_eq!(st.vel_14, [0.0; 3]);
            assert_eq!(st.field_1cc, 64);
            assert_eq!(st.field_1d0, 64);
            assert_eq!(st.busy_470, 32);
            assert_eq!(on680, 1);
        }
    }

    #[test]
    fn r597_448fc0_early_outs_wrap_reverse_and_mode3_blocks() {
        let mut st = R597Racer448::default();
        st.pos_248 = 1086;
        let mut st2 = st;
        let r = r597_448fc0(
            &mut st2,
            0x1234,
            6,
            false,
            true,
            0,
            1087,
            1.5,
            0.5,
            false,
            |_| false,
            |_| false,
            |_| {},
            || {},
        );
        assert_eq!(r, 0x1234);
        assert_eq!(st2.pos_248, 5); // 1092 - 1087
        st2.busy_470 = 0; // previous call set it to 32; clear between steps
                          // reverse direction: 5 - 6 < 0 -> 1086
        let r = r597_448fc0(
            &mut st2,
            0x1234,
            6,
            true,
            true,
            0,
            1087,
            1.5,
            0.5,
            false,
            |_| false,
            |_| false,
            |_| {},
            || {},
        );
        assert_eq!(r, 0x1234);
        assert_eq!(st2.pos_248, 1086);

        // busy / locked / disabled early-outs return a1 and change nothing
        for mutate in 0..3 {
            let mut s = R597Racer448::default();
            s.pos_248 = 100;
            s.vertical_12 = 1.0;
            match mutate {
                0 => s.busy_470 = 1,
                1 => s.locked_46f = 1,
                _ => {}
            }
            let enabled = mutate != 2;
            let ret = r597_448fc0(
                &mut s,
                0xABCD,
                6,
                false,
                enabled,
                0,
                1087,
                1.5,
                0.5,
                false,
                |_| false,
                |_| false,
                |_| {},
                || {},
            );
            assert_eq!(ret, 0xABCD);
            assert_eq!(s.pos_248, 100);
            assert_eq!(s.vertical_12, 1.0);
        }

        // mode 3: opponent/self gate returns the sub_401770 BOOL (1)
        let mut s = R597Racer448::default();
        s.pos_248 = 100;
        s.flags_504 = 0x21;
        s.opponent_5b0 = 0x5678;
        let ret = r597_448fc0(
            &mut s,
            0xAA,
            6,
            false,
            true,
            3,
            1087,
            1.5,
            0.5,
            false,
            |op| {
                assert_eq!(op, 0x5678);
                true
            },
            |_| false,
            |_| panic!("must not move when blocked"),
            || panic!("must not call 448680 when blocked"),
        );
        assert_eq!(ret, 1);
        assert_eq!(s.pos_248, 100);

        let ret = r597_448fc0(
            &mut s,
            0xAA,
            6,
            false,
            true,
            3,
            1087,
            1.5,
            0.5,
            false,
            |_| false,
            |_| true,
            |_| panic!("must not move when blocked"),
            || panic!("must not call 448680 when blocked"),
        );
        assert_eq!(ret, 1);
        assert_eq!(s.pos_248, 100);

        // with both gates clear mode 3 takes the main path
        let ret = r597_448fc0(
            &mut s,
            0xAA,
            6,
            false,
            true,
            3,
            1087,
            1.5,
            0.5,
            false,
            |_| false,
            |_| false,
            |_| {},
            || {},
        );
        assert_eq!(ret, 0xAA);
        assert_eq!(s.pos_248, 106);

        // half pitch when sub_439AB0 is true
        let mut s = R597Racer448::default();
        s.vertical_12 = 1.0;
        let ret = r597_448fc0(
            &mut s,
            0x10,
            1,
            false,
            true,
            0,
            1087,
            1.5,
            0.5,
            true,
            |_| false,
            |_| false,
            |_| {},
            || {},
        );
        assert_eq!(ret, 0x10);
        assert_eq!(s.vertical_12.to_bits(), (1.0f32 + 0.75f32).to_bits());
        assert_eq!(r597_439ab0_predicate(Some(0x20), -1.0, 0, 0), true);
        assert_eq!(r597_439ab0_predicate(Some(0x01), -1.0, 2, 0), true);
        assert_eq!(r597_439ab0_predicate(None, 1.0, 0, 2), true);
        assert_eq!(r597_439ab0_predicate(None, 1.0, 2, 0), false);
    }

    #[test]
    fn r597_5751a0_dump_timeout_tick_and_sends() {
        assert_eq!(R597_5751A0_TIMEOUT_5C397C / 10, R597_5751A0_WAIT_MS);
        assert_eq!(R597_5751A0_TIMEOUT_5C397C / 5, R597_5751A0_WINDOW_TICKS);
        for &tick in R597_5751A0_TICK_9E6D54.iter() {
            let mut now = tick;
            let mut sticky = false;
            let events = std::cell::RefCell::new(Vec::<String>::new());
            let (ok, tr) = r597_5751a0(
                0,
                "OK",
                true,
                R597_5751A0_TIMEOUT_5C397C,
                &mut now,
                true,
                &mut sticky,
                |p| events.borrow_mut().push(format!("reset{p}")),
                |ms, _tick| {
                    events.borrow_mut().push(format!("wait{ms}"));
                    true
                },
                |p| events.borrow_mut().push(format!("begin{p}")),
                |p, n| events.borrow_mut().push(format!("send{p}:{n}")),
                |buf, _tick| {
                    let b = if buf.is_empty() { b'O' } else { b'K' };
                    buf.push(b);
                    1
                },
            );
            assert!(ok);
            assert_eq!(tr.sends, vec![2, 1]);
            assert_eq!(tr.waits, vec![12]);
            assert_eq!(tr.reads, 2);
            assert!(tr.reset);
            assert_eq!(tr.begin_sends, 1);
            assert!(!sticky);
            assert_eq!(now, tick);
            assert_eq!(
                *events.borrow(),
                vec![
                    "reset0".to_string(),
                    "wait12".to_string(),
                    "begin0".to_string(),
                    "send0:2".to_string(),
                    "send0:1".to_string()
                ]
            );
        }

        // deadline is tick + timeout/5 (25): reads that advance tick by 10
        // stop after now reaches 4096.
        let mut now = 4066;
        let mut sticky = false;
        let (ok, tr) = r597_5751a0(
            0,
            "OK",
            false,
            R597_5751A0_TIMEOUT_5C397C,
            &mut now,
            true,
            &mut sticky,
            |_| {},
            |_ms, _tick| true,
            |_| {},
            |_, _| {},
            |buf, tick| {
                buf.push(b'x');
                *tick += 10;
                1
            },
        );
        assert!(!ok);
        assert_eq!(tr.reads, 3);
        assert_eq!(now, 4096);

        // sticky timeout returns false after a reset, before wait/send
        let mut now = 4066;
        let mut sticky = true;
        let mut reset = 0;
        let (ok, tr) = r597_5751a0(
            3,
            "OK",
            true,
            128,
            &mut now,
            true,
            &mut sticky,
            |p| {
                assert_eq!(p, 3);
                reset += 1
            },
            |_, _| panic!("no wait after sticky"),
            |_| panic!("no begin_send after sticky"),
            |_, _| panic!("no send after sticky"),
            |_, _| panic!("no recv after sticky"),
        );
        assert!(!ok);
        assert!(sticky);
        assert_eq!(reset, 1);
        assert_eq!(tr.waits.len(), 0);

        // length > 49 rejects before reset / wait / send
        let long = "x".repeat(50);
        let mut now = 4066;
        let mut sticky = false;
        let (ok, tr) = r597_5751a0(
            0,
            &long,
            true,
            128,
            &mut now,
            true,
            &mut sticky,
            |_| panic!("must reject before reset"),
            |_, _| panic!("must reject before wait"),
            |_| panic!("must reject before send"),
            |_, _| panic!("must reject before send"),
            |_, _| panic!("must reject before recv"),
        );
        assert!(!ok);
        assert!(tr.waits.is_empty());

        // failed main-thread wait sets the sticky flag and stops
        let mut now = 4066;
        let mut sticky = false;
        let (ok, tr) = r597_5751a0(
            0,
            "OK",
            false,
            128,
            &mut now,
            true,
            &mut sticky,
            |_| {},
            |_, _| false,
            |_| panic!("must not send after failed wait"),
            |_, _| panic!("must not send after failed wait"),
            |_, _| panic!("must not recv after failed wait"),
        );
        assert!(!ok);
        assert!(sticky);
        assert_eq!(tr.waits, vec![12]);

        // non-main-thread path ignores the wait result (SleepEx), and the
        // empty needle is found by strstr after the first read.
        let mut now = 4066;
        let mut sticky = false;
        let (ok, _tr) = r597_5751a0(
            0,
            "",
            false,
            128,
            &mut now,
            false,
            &mut sticky,
            |_| {},
            |_, _| false,
            |_| {},
            |_, _| {},
            |buf, _| {
                buf.push(b'z');
                1
            },
        );
        assert!(ok);
        assert!(!sticky);
    }

    #[test]
    fn r597_452c20_uses_dumped_tierdef_and_circdef_classtable() {
        // Dump registry facts and constants.
        assert_eq!(R597_TIERDEF[1], (2, 3, [3, 4, 5, 0, 0]));
        assert_eq!(R597_CIRCDEF[2], (3, 0, 4));
        assert_eq!(R597_CIRCDEF[3], (4, 1, 5));
        assert_eq!(R597_CIRCDEF[4], (5, 2, 1));
        for (id, _class, count) in R597_CIRCDEF {
            assert!(count >= 1, "circ {id} count");
        }

        let mut row = [0i32; 43];
        row[0] = 1;
        row[1] = 2;
        // tier 2: ids [3(class0),4(class1),5(class2)]
        row[2] = 7;
        assert_eq!(
            r597_452c20(1, 2, &R597_TIERDEF, &R597_CIRCDEF, Some(&row)),
            7
        );
        row[2] = 0;
        row[3] = 2;
        row[4] = 0;
        assert_eq!(
            r597_452c20(1, 2, &R597_TIERDEF, &R597_CIRCDEF, Some(&row)),
            -1
        );
        row[3] = 0;
        row[4] = 2;
        assert_eq!(
            r597_452c20(1, 2, &R597_TIERDEF, &R597_CIRCDEF, Some(&row)),
            -1
        );
        row[4] = -1;
        assert_eq!(
            r597_452c20(1, 2, &R597_TIERDEF, &R597_CIRCDEF, Some(&row)),
            -1
        );

        // tier 3: ids [6,7,8,9] classes [0,0,1,2]
        let mut row3 = [0i32; 43];
        row3[0] = 1;
        row3[1] = 3;
        row3[2] = 4;
        row3[3] = 1;
        row3[4] = 0;
        row3[5] = 0;
        assert_eq!(
            r597_452c20(1, 3, &R597_TIERDEF, &R597_CIRCDEF, Some(&row3)),
            4
        );
        row3[2] = 0;
        assert_eq!(
            r597_452c20(1, 3, &R597_TIERDEF, &R597_CIRCDEF, Some(&row3)),
            1
        );

        // tier 4: single circ 10, class 0
        let mut row4 = [0i32; 43];
        row4[0] = 1;
        row4[1] = 4;
        row4[2] = 5;
        assert_eq!(
            r597_452c20(1, 4, &R597_TIERDEF, &R597_CIRCDEF, Some(&row4)),
            5
        );

        // tier 1: ids [1,2], both class 0
        let mut row1 = [0i32; 43];
        row1[0] = 1;
        row1[1] = 1;
        row1[2] = 5;
        row1[3] = 2;
        assert_eq!(
            r597_452c20(1, 1, &R597_TIERDEF, &R597_CIRCDEF, Some(&row1)),
            5
        );

        assert_eq!(
            r597_452c20(1, 99, &R597_TIERDEF, &R597_CIRCDEF, Some(&row1)),
            -1
        );
        assert_eq!(r597_452c20(1, 2, &R597_TIERDEF, &R597_CIRCDEF, None), -1);
        let wrong_key = {
            let mut r = [0i32; 43];
            r[0] = 2;
            r[1] = 2;
            r
        };
        assert_eq!(
            r597_452c20(1, 2, &R597_TIERDEF, &R597_CIRCDEF, Some(&wrong_key)),
            -1
        );

        // sub_453090(&row) returns row[1] (asm lea &v3 at 0x452C8C)
        let mut raw = [0i32; 84];
        raw[0] = 3;
        raw[1] = 2;
        assert_eq!(r597_453090_class(&raw), 2);
    }

    #[test]
    fn r597_519300_inserts_into_dumped_scheduler_lists() {
        for list in [R597_SCHED_LIST_A.as_slice(), R597_SCHED_LIST_B.as_slice()] {
            let mut prev = i32::MIN;
            for (i, (pri, _, _, _)) in list.iter().enumerate() {
                assert!(*pri >= prev, "list priority sorted at {i}");
                prev = *pri;
            }
        }
        assert_eq!(
            R597_SCHED_LIST_A.iter().map(|r| r.0).collect::<Vec<_>>(),
            R597_SCHED_LIST_A_PRIORITIES.to_vec()
        );
        assert_eq!(
            R597_SCHED_LIST_B.iter().map(|r| r.0).collect::<Vec<_>>(),
            R597_SCHED_LIST_B_PRIORITIES.to_vec()
        );
        assert_eq!(
            R597_SCHED_LIST_A[0],
            (6, 0x004F4310, 0x00661D98, 0x07041503)
        );
        assert_eq!(
            R597_SCHED_LIST_A[36],
            (40, 0x0045E2B0, 0x00661D98, 0x04081507)
        );
        assert_eq!(R597_SCHED_LIST_A[55], (100, 0x00511660, 0, 0x10091015));
        assert_eq!(R597_SCHED_LIST_B[0], (6, 0x00441A00, 0, 0x010C0704));
        assert_eq!(
            R597_SCHED_LIST_B[1],
            (25, 0x0052B400, 0x00661D98, 0x010C0704)
        );
        assert_eq!(R597_SCHED_LIST_B[35], (100, 0x00511620, 0, 0x0C070C13));

        let to_vec = |list: &[(i32, u32, u32, u32)]| -> Vec<R597SchedRec> {
            list.iter()
                .map(|&(priority, func, context, pad)| R597SchedRec {
                    priority,
                    func,
                    context,
                    pad,
                })
                .collect()
        };
        let mut a = to_vec(&R597_SCHED_LIST_A);
        // priority 30 lands before the first 40 (index 36); whole 16-byte
        // records shift, so the new record inherits old rec[36].pad.
        assert_eq!(
            r597_519300(&mut a, 0x1234_5678, 30, 0xCAFE_BABE),
            0xCAFE_BABE
        );
        assert_eq!(a.len(), 57);
        assert_eq!(
            a[36],
            R597SchedRec {
                priority: 30,
                func: 0x1234_5678,
                context: 0xCAFE_BABE,
                pad: 0x04081507
            }
        );
        assert_eq!(
            a[37],
            R597SchedRec {
                priority: 40,
                func: 0x0045E2B0,
                context: 0x00661D98,
                pad: 0x04081507
            }
        );
        for w in a.windows(2) {
            assert!(w[0].priority <= w[1].priority);
        }

        let mut b = to_vec(&R597_SCHED_LIST_B);
        // equal priority must go after the existing equal entries: 6 -> idx 1
        assert_eq!(
            r597_519300(&mut b, 0xAAAA_BBBB, 6, 0xCCCC_DDDD),
            0xCCCC_DDDD
        );
        assert_eq!(b.len(), 37);
        assert_eq!(
            b[1],
            R597SchedRec {
                priority: 6,
                func: 0xAAAA_BBBB,
                context: 0xCCCC_DDDD,
                pad: 0x010C0704
            }
        );
        assert_eq!(
            b[2],
            R597SchedRec {
                priority: 25,
                func: 0x0052B400,
                context: 0x00661D98,
                pad: 0x010C0704
            }
        );

        let mut c = to_vec(&R597_SCHED_LIST_A);
        r597_519300(&mut c, 0x11, 0, 0x22);
        assert_eq!(c[0].priority, 0);
        let mut d = to_vec(&R597_SCHED_LIST_A);
        r597_519300(&mut d, 0x33, 101, 0x44);
        assert_eq!(d[56].priority, 101);
        assert_eq!(d[56].func, 0x33);
        assert_eq!(d[56].context, 0x44);
    }

    #[test]
    fn r597_4b92c0_matches_dumped_float_cases_and_edges() {
        for (i, &(step_bits, value_bits, want_bits)) in R597_4B92C0_CASES.iter().enumerate() {
            let got = r597_4b92c0(f32::from_bits(step_bits), f32::from_bits(value_bits));
            assert_eq!(got.to_bits(), want_bits, "case {i}");
        }
        // asm bit thresholds (5 dumps keep 0x3F800000/0x3F000000 in .code)
        assert_eq!(0x3F80_0000u32, 1.0f32.to_bits());
        assert_eq!(0x3F00_0000u32, 0.5f32.to_bits());
        assert_eq!(f64::from_bits(0xBFF0_0000_0000_0000), -1.0);

        assert_eq!(r597_4b92c0(0.25, 0.6).to_bits(), 0.5f32.to_bits());
        assert_eq!(r597_4b92c0(0.25, 0.625).to_bits(), 0.75f32.to_bits());
        assert_eq!(r597_4b92c0(0.0, 0.7).to_bits(), 0.7f32.to_bits());
        assert_eq!(r597_4b92c0(2.0, 2.0).to_bits(), 1.0f32.to_bits());
        assert_eq!(r597_4b92c0(0.01, -0.5).to_bits(), 0.0f32.to_bits());
        assert_eq!(r597_4b92c0(0.5, 0.25).to_bits(), 0.5f32.to_bits());
        assert_eq!(r597_4b92c0(0.1, 0.05).to_bits(), 0.1f32.to_bits());
        assert_eq!(r597_4b92c0(-0.25, 0.6).to_bits(), 0.5f32.to_bits());
        // NaN step bits > 1.0 => clamped to 1.0; ratio 0.3 has frac 0.3 < 0.5 so
        // the rounded value is 0 * 1.0 = 0.0.
        assert_eq!(
            r597_4b92c0(f32::from_bits(0x7FC0_0000), 0.3).to_bits(),
            0.0f32.to_bits()
        );
    }

    #[test]
    fn r597_4530b0_uses_dumped_tierdef_circdef_and_first_empty_slot() {
        assert_eq!(R597_TIERS_DWORDS * 4, R597_TIERS_BYTES);
        assert_eq!(R597_TIERS_BYTES, 0x22B0);
        let mut t = vec![0i32; R597_TIERS_DWORDS];
        // tier id 2 -> TierDef (2,3,[3,4,5]); sub-index 0 -> CircDef 3 (class0,count4)
        t[1] = 2;
        t[2] = 0;
        t[3] = -5;
        t[3 + 16] = -1;
        t[3 + 32] = -7;
        t[3 + 48] = -9;
        let arr: &[i32; R597_TIERS_DWORDS] = t.as_slice().try_into().unwrap();
        assert_eq!(r597_4530b0(arr, &R597_TIERDEF, &R597_CIRCDEF), 1);

        let mut t2 = t.clone();
        t2[3] = -1;
        let arr2: &[i32; R597_TIERS_DWORDS] = t2.as_slice().try_into().unwrap();
        assert_eq!(r597_4530b0(arr2, &R597_TIERDEF, &R597_CIRCDEF), 0);

        let mut t3 = t.clone();
        for i in 0..4 {
            t3[3 + i * 16] = i as i32;
        }
        let arr3: &[i32; R597_TIERS_DWORDS] = t3.as_slice().try_into().unwrap();
        assert_eq!(r597_4530b0(arr3, &R597_TIERDEF, &R597_CIRCDEF), -1);

        let mut t4 = t.clone();
        t4[2] = -1;
        let arr4: &[i32; R597_TIERS_DWORDS] = t4.as_slice().try_into().unwrap();
        assert_eq!(r597_4530b0(arr4, &R597_TIERDEF, &R597_CIRCDEF), -1);

        let mut t5 = t.clone();
        t5[2] = 3; // >= TierDef(2).count == 3
        let arr5: &[i32; R597_TIERS_DWORDS] = t5.as_slice().try_into().unwrap();
        assert_eq!(r597_4530b0(arr5, &R597_TIERDEF, &R597_CIRCDEF), -1);

        let mut t6 = t.clone();
        t6[1] = 999; // no such TierDef
        let arr6: &[i32; R597_TIERS_DWORDS] = t6.as_slice().try_into().unwrap();
        assert_eq!(r597_4530b0(arr6, &R597_TIERDEF, &R597_CIRCDEF), -1);

        // tier 3, sub-index 2 -> ids [6,7,8,9] -> circ 8 (class1, count5)
        let mut t7 = vec![0i32; R597_TIERS_DWORDS];
        t7[1] = 3;
        t7[2] = 2;
        t7[3 + 2 * 128 + 16 * 4] = -1;
        let arr7: &[i32; R597_TIERS_DWORDS] = t7.as_slice().try_into().unwrap();
        assert_eq!(r597_4530b0(arr7, &R597_TIERDEF, &R597_CIRCDEF), 4);
    }

    #[test]
    fn r597_566348_dequeues_dump_schedules_and_notifies_previous() {
        assert_eq!(R597_566348_SCHED.len(), 5);
        assert_eq!(R597_DUMP_NAMES.len(), 5);
        for (di, d) in R597_566348_SCHED.iter().enumerate() {
            assert_eq!(d.name, R597_DUMP_NAMES[di]);
            assert_eq!(d.count, 300);
            assert_eq!(d.cursor_entry_size, 0x5CC);
            assert!(d.remaining > 0);
            let mut s = R597AudioSchedule {
                count: d.count,
                cursor: d.cursor,
                active: d.active,
                remaining: d.remaining,
                bytes_left: d.bytes_left,
                bytes_done: d.bytes_done,
                callback: d.callback,
                entries: vec![(0, 0, 0); d.count as usize],
            };
            s.entries[d.cursor as usize] =
                (d.cursor_entry_id, d.cursor_entry_size, d.cursor_entry_ptr);
            let mut out = 0u32;
            let mut calls = Vec::new();
            let ret = r597_566348(&mut s, &mut out, 0x0066_1D98, |c| calls.push(c));
            assert_eq!(calls, vec![0x0066_1D98], "{di} callback");
            assert_eq!(ret, d.cursor_entry_ptr, "{di} entry ptr");
            assert_eq!(out, d.cursor_entry_size, "{di} out size");
            assert_eq!(s.active, d.cursor, "{di} active becomes old cursor");
            assert_eq!(
                s.cursor,
                (d.cursor + 1) % d.count,
                "{di} cursor advances and wraps"
            );
            assert_eq!(s.remaining, d.remaining - 1, "{di} remaining");
            assert_eq!(
                s.bytes_left,
                d.bytes_left - d.cursor_entry_size,
                "{di} bytes_left"
            );
            assert_eq!(
                s.bytes_done,
                d.bytes_done + d.cursor_entry_size,
                "{di} bytes_done"
            );
        }

        // exhausted queue: active entry still gets its completion callback,
        // active=-1, out untouched, return 0
        let mut s = R597AudioSchedule {
            count: 2,
            cursor: 0,
            active: 1,
            remaining: 0,
            bytes_left: 0,
            bytes_done: 0,
            callback: 0x1234,
            entries: vec![(0, 0, 0); 2],
        };
        let mut out = 99u32;
        let mut calls = Vec::new();
        let ret = r597_566348(&mut s, &mut out, 0x77, |c| calls.push(c));
        assert_eq!(ret, 0);
        assert_eq!(out, 99);
        assert_eq!(calls, vec![0x77]);
        assert_eq!(s.active, -1);
        assert_eq!(s.remaining, 0);

        // previously inactive -> no callback; queue wraps cursor to 0
        let mut s2 = R597AudioSchedule {
            count: 2,
            cursor: 1,
            active: -1,
            remaining: 1,
            bytes_left: 100,
            bytes_done: 5,
            callback: 0x1234,
            entries: vec![(0, 0, 0), (7, 100, 0x2000)],
        };
        let mut out = 0u32;
        let mut calls = Vec::new();
        let ret = r597_566348(&mut s2, &mut out, 0x77, |c| calls.push(c));
        assert_eq!(ret, 0x2000);
        assert_eq!(out, 100);
        assert!(calls.is_empty());
        assert_eq!(s2.cursor, 0);
        assert_eq!(s2.active, 1);
        assert_eq!(s2.remaining, 0);
        assert_eq!(s2.bytes_left, 0);
        assert_eq!(s2.bytes_done, 105);
        // next call notifies the still-active dequeued entry and returns 0
        let ret = r597_566348(&mut s2, &mut out, 0x77, |c| calls.push(c));
        assert_eq!(ret, 0);
        assert_eq!(calls, vec![0x77]);
        assert_eq!(s2.active, -1);
        // now inactive + remaining==0: returns 0 without callback
        let ret = r597_566348(&mut s2, &mut out, 0x77, |_| panic!("inactive no callback"));
        assert_eq!(ret, 0);
        assert_eq!(s2.active, -1);
    }
}
