//! Retail 4.50 alignment batch 187 (`0x00500000..0x00590000`).
//!
//! Functions were selected from `docs/data/function_inventory.json` rows that
//! are still `untouched`, non-library, non-thunk and have Hex-Rays output in
//! `re/decompiled/all/`.  Numeric constants tagged "pairfinal" were read from
//! the process-memory dump (`build/rdc/pairfinal.full.bin` via the range map
//! in `build/rdc/pairfinal.full.bin.ranges.json`); the virtual address of the
//! original global is kept in the comments.  Every item carries numeric
//! assertions; no rendering metric was used.

use crate::retail_align_batch184::sub_523340_bucket_index;
use crate::retail_state_ops23::{sub_53cf80, sub_53cfc0};
use crate::retail_state_ops39::sub_53d000;

// ---------------------------------------------------------------------------
// 0x00539CF0 — four-stage weighted blend value and abort flag
// ---------------------------------------------------------------------------

/// pairfinal `flt_5BCEFC..flt_5BCF0C` (0.25, 0.25, 0.5, 1.0, 20.0).
pub const SUB_539CF0_TERMS: [f32; 5] = [0.25, 0.25, 0.5, 1.0, 20.0];
/// pairfinal `dbl_5A9778..dbl_5A9790` (0.2, 0.3, 0.8, 0.9).
pub const SUB_539CF0_WEIGHTS: [f64; 4] = [0.2, 0.3, 0.8, 0.9];

/// `sub_539CF0` stage value: `0.25 + 0.25 + 0.5 + 1.0 + 20.0 * weight[stage]`.
///
/// The decompiled expression mixes `float` terms with one `double` product, so
/// the sum is evaluated in `f64` and only then narrowed to `f32` for the
/// `sub_4E7B80` argument.
pub fn sub_539cf0_stage_sum(stage: usize) -> f32 {
    let base = f64::from(SUB_539CF0_TERMS[0])
        + f64::from(SUB_539CF0_TERMS[1])
        + f64::from(SUB_539CF0_TERMS[2])
        + f64::from(SUB_539CF0_TERMS[3]);
    (base + f64::from(SUB_539CF0_TERMS[4]) * SUB_539CF0_WEIGHTS[stage]) as f32
}

/// `sub_539CF0` control flow: four stages, each followed by the
/// `dword_82581C != 0` abort check.
///
/// The stage-specific presentation calls (`sub_438AC0`, `sub_438610`,
/// `sub_511580`) and the common `sub_4F7340` call are external callbacks; the
/// closure models the abort check which is the only value that flows back.
/// Returns 1 when a stage aborted, 0 when all four stages completed.
pub fn sub_539cf0_run(mut aborted: impl FnMut(usize) -> bool) -> i32 {
    for stage in 0..4 {
        if aborted(stage) {
            return 1;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00527F60 — projectile fade scaling
// ---------------------------------------------------------------------------

/// pairfinal `flt_59EF3D` = 0.01 (`0x3c23d70a`).
pub const SUB_527F60_NORM_SCALE: f32 = 0.01;
/// pairfinal `dbl_59EF45` = 0.25 (`0x3fd0000000000000`).
pub const SUB_527F60_FIELD72_BASE: f64 = 0.25;
/// pairfinal `dbl_59EF4D` = 0.1 (`0x3fb999999999999a`).
pub const SUB_527F60_FIELD68_SCALE: f64 = 0.1;
/// pairfinal `dbl_59EF55` = 2.0 (`0x4000000000000000`).
pub const SUB_527F60_FIELD52_BASE: f64 = 2.0;
/// pairfinal `flt_59EF5D` = -1.0 (`0xbf800000`).
pub const SUB_527F60_FLIP: f32 = -1.0;
/// pairfinal `flt_59EF61` = 2.2351501 (`0x400f0cb3`).
pub const SUB_527F60_OFFSET: f32 = 2.2351501;

/// `sub_527F60` alpha pair: `v5 = clamp(norm * 0.01, 0, 1)` and
/// `v16 = (1 - v5) * a5` (the `v16` is stored as `float`).
pub fn sub_527f60_weights(norm: f32, a5: f32) -> (f64, f32) {
    let raw = norm * SUB_527F60_NORM_SCALE;
    let v5 = if raw < 0.0 {
        0.0
    } else if f64::from(raw) > 1.0 {
        1.0
    } else {
        f64::from(raw)
    };
    // `v16 = 1.0 - v5;` stores a float, then `v16 = v16 * a5;` multiplies
    // two floats (the decompiled step keeps both stores).
    let v16 = ((1.0 - v5) as f32) * a5;
    (v5, v16)
}

/// Fields of the object written by `sub_527F60` (only the ones with numeric
/// formulas are kept).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub527f60Scaled {
    pub speed: i32,
    pub field24: f32,
    pub field32: f32,
    pub field52: f32,
    pub field68: f32,
    pub field72: f32,
}

/// `sub_527F60` output scaling after `sub_5277D0` returned an object.
///
/// `spawned == false` mirrors `sub_5277D0` returning null: nothing is written.
pub fn sub_527f60_scale(
    norm: f32,
    a5: f32,
    flip52: bool,
    flip68: bool,
    src: Sub527f60Scaled,
    spawned: bool,
) -> Option<Sub527f60Scaled> {
    if !spawned {
        return None;
    }
    let (_, v16) = sub_527f60_weights(norm, a5);
    let v = f64::from(v16);
    let mut out = src;
    out.speed = (f64::from(src.speed) * v) as i32;
    out.field72 = ((1.0 - v) * SUB_527F60_FIELD72_BASE) as f32;
    out.field68 = (v * SUB_527F60_FIELD68_SCALE) as f32;
    out.field52 = ((SUB_527F60_FIELD52_BASE - v) * f64::from(src.field52)) as f32;
    if flip52 {
        out.field52 *= SUB_527F60_FLIP;
    }
    if flip68 {
        out.field68 *= SUB_527F60_FLIP;
    }
    out.field24 += SUB_527F60_OFFSET;
    out.field32 += SUB_527F60_OFFSET;
    Some(out)
}

// ---------------------------------------------------------------------------
// 0x00564F70 — triple scaled by fixed-point constants
// ---------------------------------------------------------------------------

/// pairfinal `dbl_5AAA44` = 1.52587890625e-05 (`0x3ef0000000000000`).
pub const SUB_564F70_SCALE: f64 = 1.52587890625e-05;
/// pairfinal `dbl_5AAA4C` = -1.0 (`0xbff0000000000000`).
pub const SUB_564F70_DIRECTION: f64 = -1.0;

/// `sub_564F70`: from `v4..v7` produce the three scaled values.
///
/// `v2[0] = v6*v5*scale`, `v2[1] = v7*direction`, `v2[2] = scale*(v6*v4)`.
/// The decompiled function writes through a pointer that Hex-Rays did not
/// surface in the signature, so the numerical content is exposed as a value.
pub fn sub_564f70_scaled(v4: i32, v5: i32, v6: i32, v7: i32) -> [f32; 3] {
    let k = SUB_564F70_SCALE;
    [
        (f64::from(v6) * f64::from(v5) * k) as f32,
        (f64::from(v7) * SUB_564F70_DIRECTION) as f32,
        (k * (f64::from(v6) * f64::from(v4))) as f32,
    ]
}

// ---------------------------------------------------------------------------
// 0x0052C270 — timer string
// ---------------------------------------------------------------------------

/// pairfinal `dbl_59F0A8` = 1.5625 (`0x3ff9000000000000`).
pub const SUB_52C270_TICK_SCALE: f64 = 1.5625;
/// pairfinal `byte_5BFC10[dword_7C3C10]` = ':' (58) and
/// `byte_5BFC18[dword_7C3C10]` = '.' (46) with `dword_7C3C10 == 0`.
pub const SUB_52C270_SEPARATORS: [u8; 2] = [b':', b'.'];

/// `sub_52C270`: format `a1 * 1.5625` as `M:SS.cc` split into 6000 units.
///
/// The division constants are literal in the decompiled code: one minute is
/// 6000 units, one hundredth is 100 units.
pub fn sub_52c270_format(a1: i32) -> String {
    let total = (f64::from(a1) * SUB_52C270_TICK_SCALE) as i32;
    let minutes = total / 6000;
    let remainder = total - 6000 * minutes;
    let hundredths_block = remainder / 100;
    let tail = remainder % 6000 - 100 * hundredths_block;
    format!(
        "{minutes}{}{hundredths_block:02}{}{tail:02}",
        SUB_52C270_SEPARATORS[0] as char, SUB_52C270_SEPARATORS[1] as char
    )
}

// ---------------------------------------------------------------------------
// 0x005223F0 — per-particle angle offsets
// ---------------------------------------------------------------------------

/// pairfinal `dbl_59ED3E` = 2.0 (`0x4000000000000000`).
pub const SUB_5223F0_STEP: f64 = 2.0;
/// The decompiled index is `dword_65A9D0 - 10` with pairfinal `dword_65A9D0`
/// = 1087, i.e. record 1077 in the 84-byte array.
pub const SUB_5223F0_RECORD_OFFSET: i32 = 10;

/// `sub_5223F0`: first offset uses the 84-byte record at `dword_65A9D0 - 10`
/// (`int@72 * float@60 + 2.0`), second offset is `2.0 * i`.
pub fn sub_5223f0_offsets(record_i32_at_72: i32, record_f32_at_60: f32, i: i32) -> (f32, f32) {
    let first =
        (f64::from(record_i32_at_72) * f64::from(record_f32_at_60) + SUB_5223F0_STEP) as f32;
    let second = (SUB_5223F0_STEP * f64::from(i)) as f32;
    (first, second)
}

// ---------------------------------------------------------------------------
// 0x0053CAB0 / 0x0053BEA0 — comparator dispatchers
// ---------------------------------------------------------------------------

/// Comparator chosen by `sub_53CAB0` from pairfinal `dword_8AF2D8 == 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub53cab0Comparator {
    /// mode 0: `sub_53CF80` string order (Equal→0, Less→1, Greater→-1).
    Text,
    /// modes 1..=5: `sub_53CFC0` integer order (Equal→0, a<=b→1, else -1).
    Integer,
    /// any other mode: 0.
    None,
}

/// `sub_53CAB0` dispatch table; pairfinal `dword_8AF2D8` is 0 → `Text`.
pub fn sub_53cab0_select(mode: i32) -> Sub53cab0Comparator {
    match mode {
        0 => Sub53cab0Comparator::Text,
        1..=5 => Sub53cab0Comparator::Integer,
        _ => Sub53cab0Comparator::None,
    }
}

/// Comparator chosen by `sub_53BEA0` from pairfinal `dword_8AF098 == 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub53bea0Comparator {
    /// modes 0, 2, 5 → `sub_53CFC0`.
    Integer,
    /// modes 1, 3 → `sub_53CF80`.
    Text,
    /// mode 4 → `sub_53D000` four-byte lexicographic order.
    Bytes,
    /// other modes → 0.
    None,
}

/// `sub_53BEA0` dispatch table; pairfinal `dword_8AF098` is 0 → `Integer`.
pub fn sub_53bea0_select(mode: i32) -> Sub53bea0Comparator {
    match mode {
        0 | 2 | 5 => Sub53bea0Comparator::Integer,
        1 | 3 => Sub53bea0Comparator::Text,
        4 => Sub53bea0Comparator::Bytes,
        _ => Sub53bea0Comparator::None,
    }
}

/// Apply the comparator chosen by `sub_53BEA0` to a pair of integers.
pub fn sub_53bea0_int(mode: i32, a: u32, b: u32) -> i32 {
    match sub_53bea0_select(mode) {
        Sub53bea0Comparator::Integer => sub_53cfc0(a, b),
        _ => 0,
    }
}

/// Apply the comparator chosen by `sub_53BEA0` to a pair of strings.
pub fn sub_53bea0_str(mode: i32, a: &str, b: &str) -> i32 {
    match sub_53bea0_select(mode) {
        Sub53bea0Comparator::Text => sub_53cf80(a, b),
        _ => 0,
    }
}

/// Apply the comparator chosen by `sub_53BEA0` to a pair of four-byte keys.
pub fn sub_53bea0_bytes(mode: i32, a: &[u8; 4], b: &[u8; 4]) -> i32 {
    match sub_53bea0_select(mode) {
        Sub53bea0Comparator::Bytes => sub_53d000(a, b),
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// 0x00515E40 — descending field comparator with string fallback
// ---------------------------------------------------------------------------

/// The three key layouts read by `sub_515E40` from the record pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub515e40Key {
    /// mode 1: unsigned word at offset 50.
    Word50(u16),
    /// mode 2: unsigned byte at offset 828.
    Byte828(u8),
    /// mode 3: unsigned word at offset 48.
    Word48(u16),
}

fn sub_515e40_desc(a: u32, b: u32) -> i32 {
    if a == b {
        0
    } else if a > b {
        -1
    } else {
        1
    }
}

/// `sub_515E40`: compare record fields selected by `*(u16*)(a4+156)`.
///
/// Modes 1/2/3 compare the word at +50, byte at +828 and word at +48 in
/// descending order.  Equal values return 0; any other mode (or missing a4)
/// falls back to `strcmp(a3, a2)` with the same inverted sign.
pub fn sub_515e40_compare(
    mode: i32,
    a: Sub515e40Key,
    b: Sub515e40Key,
    a_text: &str,
    b_text: &str,
) -> i32 {
    let ordered = match (mode, a, b) {
        (1, Sub515e40Key::Word50(x), Sub515e40Key::Word50(y)) => {
            Some(sub_515e40_desc(u32::from(x), u32::from(y)))
        }
        (2, Sub515e40Key::Byte828(x), Sub515e40Key::Byte828(y)) => {
            Some(sub_515e40_desc(u32::from(x), u32::from(y)))
        }
        (3, Sub515e40Key::Word48(x), Sub515e40Key::Word48(y)) => {
            Some(sub_515e40_desc(u32::from(x), u32::from(y)))
        }
        _ => None,
    };
    if let Some(value) = ordered {
        return value;
    }
    match a_text.cmp(b_text) {
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => -1,
        std::cmp::Ordering::Less => 1,
    }
}

// ---------------------------------------------------------------------------
// 0x00514C90 — timer text for modes 1 and 2
// ---------------------------------------------------------------------------

/// pairfinal `flt_59E69B` = 0.01 (`0x3c23d70a`).
pub const SUB_514C90_MIN_DIFF: f32 = 0.01;
/// pairfinal `dbl_59E69F` = 1.1574074074074073e-05 (`0x3ee845c8a0ce5129`).
pub const SUB_514C90_SCALE: f64 = 1.157_407_407_407_407_3e-05;

/// `sub_514C90`: produces the `%.0f` text of the timer for modes 1 and 2.
///
/// * `a2 >= 9` returns `None` (the decompiled early `return 0`).
/// * mode 1: `diff < 0.01` is replaced by 1.0; then `diff * 1/86400`, and a
///   value below 1.0 becomes 0.0.
/// * mode 2: `diff < 0.01` is replaced by 0.01; then `diff * 1/86400`.
/// * mode 0 draws a static label without a number; other modes draw nothing,
///   so both give `None` here.
pub fn sub_514c90_elapsed_text(a2: u32, mode: i32, diff_seconds: f64) -> Option<String> {
    if a2 >= 9 {
        return None;
    }
    match mode {
        1 => {
            let mut v = diff_seconds;
            if v < f64::from(SUB_514C90_MIN_DIFF) {
                v = 1.0;
            }
            let mut scaled = v * SUB_514C90_SCALE;
            if scaled < 1.0 {
                scaled = 0.0;
            }
            Some(format!("{scaled:.0}"))
        }
        2 => {
            let mut v = diff_seconds;
            if v < f64::from(SUB_514C90_MIN_DIFF) {
                v = 0.01;
            }
            Some(format!("{:.0}", v * SUB_514C90_SCALE))
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x0053F260 — radar/axis strip rectangles
// ---------------------------------------------------------------------------

/// Colour word used by the 402653184 argument in the first and fourth loops.
pub const SUB_53F260_COLOR_DARK: u32 = 402_653_184;
/// Colour word 1342177312 used by the second/third loops.
pub const SUB_53F260_COLOR_LIGHT: u32 = 1_342_177_312;
/// pairfinal `dbl_5A9981` = 520.0 (`0x4080400000000000`).
pub const SUB_53F260_TOP: f64 = 520.0;
/// pairfinal `dbl_5A9989` = -60.0 (`0xc04e000000000000`).
pub const SUB_53F260_EXTRA: f64 = -60.0;

/// One `sub_5378D0` call, in decompiled argument order `(a0, a1, a2, a3, c)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub53f260Rect {
    pub a0: i32,
    pub a1: i32,
    pub a2: i32,
    pub a3: i32,
    pub color: u32,
}

/// Globals that steer `sub_53F260`; pairfinal values are noted per field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub53f260State {
    /// `dword_8287C0 & 1`; pairfinal `dword_8287C0 == 8` → false.
    pub low_flag_set: bool,
    /// pairfinal `dword_8B0F7C == 1`.
    pub dword_8b0f7c: i32,
    /// `HIWORD(dword_5C37DE)`; pairfinal value is 2.
    pub hiword_5c37de: u16,
    /// pairfinal `dword_5C37E8 == 360`.
    pub base: i32,
    /// pairfinal `dword_5C37EC == 0`.
    pub extra: i32,
}

impl Sub53f260State {
    /// The exact pairfinal memory values for the steered globals.
    pub const PAIRFINAL: Self = Self {
        low_flag_set: false,
        dword_8b0f7c: 1,
        hiword_5c37de: 2,
        base: 360,
        extra: 0,
    };
}

/// `sub_53F260`: enumerate the `sub_5378D0` rectangle calls.
pub fn sub_53f260_rects(state: &Sub53f260State) -> Vec<Sub53f260Rect> {
    let mut out = Vec::new();
    let push = |out: &mut Vec<Sub53f260Rect>, a0, a1, a2, a3, color| {
        out.push(Sub53f260Rect {
            a0,
            a1,
            a2,
            a3,
            color,
        });
    };
    if !state.low_flag_set {
        let mut i = 249;
        while i < 633 {
            push(
                &mut out,
                i,
                60,
                state.base + 60,
                i + 2,
                SUB_53F260_COLOR_DARK,
            );
            i += 5;
        }
    }
    if state.dword_8b0f7c == 0 || state.hiword_5c37de == 2 {
        let mut j = 345;
        while j < 633 {
            push(
                &mut out,
                j,
                60,
                state.base + 60,
                j + 2,
                SUB_53F260_COLOR_LIGHT,
            );
            j += 96;
        }
        let mut k = 150;
        while state.base + 60 >= k {
            push(&mut out, 249, k - 1, k + 1, 633, SUB_53F260_COLOR_LIGHT);
            k += 90;
        }
    }
    if state.extra != 0 {
        let v = SUB_53F260_TOP - f64::from(state.base) + SUB_53F260_EXTRA;
        let mut m = 249;
        while m < 633 {
            push(&mut out, m, 520, v as i32, m + 2, SUB_53F260_COLOR_DARK);
            m += 5;
        }
        let mut n = 345;
        while n < 633 {
            push(&mut out, n, 520, v as i32, n + 2, SUB_53F260_COLOR_LIGHT);
            n += 96;
        }
        let mut ii = v as i32;
        while f64::from(ii) <= SUB_53F260_TOP {
            push(&mut out, 249, ii, ii + 2, 633, SUB_53F260_COLOR_LIGHT);
            ii += 90;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0053EE80 — two-mode strip layout calls (`sub_536D50`)
// ---------------------------------------------------------------------------

/// pairfinal `dbl_5A9969` = 520.0.
pub const SUB_53EE80_TOP: f64 = 520.0;
/// pairfinal `dbl_5A9971` = -60.0.
pub const SUB_53EE80_EXTRA_TOP: f64 = -60.0;
/// pairfinal `dbl_5A9979` = -30.0.
pub const SUB_53EE80_EXTRA_BOTTOM: f64 = -30.0;
/// `dword_8B1B78` in the pairfinal dump.
pub const SUB_53EE80_TARGET_A: u32 = 4553;
/// `dword_8B1B7C` in the pairfinal dump.
pub const SUB_53EE80_TARGET_B: u32 = 4554;
/// The constant ninth argument (`0xF0FFFFFF`).
pub const SUB_53EE80_COLOR: i32 = -251_658_241;

/// One `sub_536D50` call: `(target, a2, a3, a4, a5, a6, a7, a8, color)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub53ee80Call {
    pub target: u8,
    pub a2: i32,
    pub a3: i32,
    pub a4: i32,
    pub a5: i32,
    pub a6: i32,
    pub a7: i32,
    pub a8: i32,
    pub color: i32,
}

impl Sub53ee80Call {
    const fn new(target: u8, a: [i32; 8]) -> Self {
        Self {
            target,
            a2: a[0],
            a3: a[1],
            a4: a[2],
            a5: a[3],
            a6: a[4],
            a7: a[5],
            a8: a[6],
            color: a[7],
        }
    }
}

/// `sub_53EE80`: the `sub_536D50` argument lists for both HIWORD modes.
///
/// `target` is 0 for `dword_8B1B78` and 1 for `dword_8B1B7C` (the actual
/// pointer values are 4553/4554 in the pairfinal dump).  The missing arguments
/// in the Hex-Rays text for the `dword_5C37EC != 0` block were recovered from
/// the disassembly at `0x0053F094..0x0053F245`.
pub fn sub_53ee80_calls(hiword_5c37de: u16, base: i32, extra: i32) -> Vec<Sub53ee80Call> {
    let c = SUB_53EE80_COLOR;
    let mut out = Vec::new();
    const A: u8 = 0;
    const B: u8 = 1;
    if hiword_5c37de == 2 {
        out.push(Sub53ee80Call::new(B, [249, 384, 60, 32, 0, 0, 1, c]));
        out.push(Sub53ee80Call::new(B, [249, 384, base + 28, 32, 1, 0, 1, c]));
        out.push(Sub53ee80Call::new(B, [249, 32, 60, base, 0, 0, 0, c]));
        out.push(Sub53ee80Call::new(B, [601, 32, 60, base, 1, 0, 0, c]));
    } else {
        out.push(Sub53ee80Call::new(A, [249, 32, 60, 32, 0, 0, 0, c]));
        out.push(Sub53ee80Call::new(A, [601, 32, 60, 32, 1, 0, 0, c]));
        out.push(Sub53ee80Call::new(A, [249, 32, base + 28, 32, 0, 1, 0, c]));
        out.push(Sub53ee80Call::new(A, [601, 32, base + 28, 32, 1, 1, 0, c]));
        out.push(Sub53ee80Call::new(B, [281, 320, 60, 32, 0, 0, 1, c]));
        out.push(Sub53ee80Call::new(B, [281, 320, base + 28, 32, 1, 0, 1, c]));
        out.push(Sub53ee80Call::new(B, [249, 32, 92, base - 64, 0, 0, 0, c]));
        out.push(Sub53ee80Call::new(B, [601, 32, 92, base - 64, 1, 0, 0, c]));
    }
    if extra != 0 {
        let v1 = (SUB_53EE80_TOP - f64::from(base) + SUB_53EE80_EXTRA_TOP) as i32;
        let v2 = (SUB_53EE80_TOP - f64::from(base) + SUB_53EE80_EXTRA_BOTTOM) as i32;
        out.push(Sub53ee80Call::new(A, [249, 32, 460, 32, 1, 0, 0, c]));
        out.push(Sub53ee80Call::new(A, [601, 32, 460, 32, 1, 1, 0, c]));
        out.push(Sub53ee80Call::new(A, [249, 32, v1, 32, 0, 0, 0, c]));
        out.push(Sub53ee80Call::new(A, [601, 32, v1, 32, 1, 0, 0, c]));
        out.push(Sub53ee80Call::new(B, [281, 320, 460, 32, 1, 0, 1, c]));
        out.push(Sub53ee80Call::new(B, [281, 320, v1, 32, 0, 0, 1, c]));
        out.push(Sub53ee80Call::new(B, [249, 32, v2, base + 60, 0, 0, 0, c]));
        out.push(Sub53ee80Call::new(B, [601, 32, v2, base + 60, 1, 0, 0, c]));
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0052B100 — speed/distance milestone timers
// ---------------------------------------------------------------------------

/// pairfinal `flt_59F058` = 0.5 (`0x3f000000`).
pub const SUB_52B100_MIN_SPEED: f32 = 0.5;
/// Raw `float` bit patterns compared as signed ints at 26.79, 27.738, 44.64
/// and 44.38 (hex 0x41d651ec, 0x41dde76d, 0x42328f5c, 0x4231851f).
pub const SUB_52B100_SPEED_BITS: [u32; 4] =
    [1_104_564_716, 1_105_061_741, 1_110_609_756, 1_110_541_599];
/// Distance thresholds in the decompiled order: +620=402.29999, +624=400.0,
/// +628=1609.3, +632=1000.0.
pub const SUB_52B100_DIST_620: f32 = 402.299_99;
pub const SUB_52B100_DIST_624: f32 = 400.0;
pub const SUB_52B100_DIST_628: f32 = 1609.3;
pub const SUB_52B100_DIST_632: f32 = 1000.0;

/// The four speed timer slots written at offsets 604, 608, 612 and 616.
pub const SUB_52B100_SPEED_TIMER_OFFSETS: [usize; 4] = [604, 608, 612, 616];
/// The four distance timer slots written at offsets 620, 624, 628 and 632.
pub const SUB_52B100_DISTANCE_TIMER_OFFSETS: [usize; 4] = [620, 624, 628, 632];
/// Base timestamp field at offset 600.
pub const SUB_52B100_BASE_TIMESTAMP_OFFSET: usize = 600;

/// Fields touched by `sub_52B100`; the empty value is all zeroes (the pairfinal
/// dump has all of the timers zero with `dword_853B5C == 559`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub52b100State {
    /// `*(u8*)(a1 + 504)`; bit 1 delegates to `sub_52B360`.
    pub flags_504: u8,
    /// `dword` at +600, the start timestamp.
    pub field_600: u32,
    /// `dword`s at +604/+608/+612/+616 (speed milestones).
    pub speed_time: [u32; 4],
    /// `dword`s at +620/+624/+628/+632 (distance milestones).
    pub distance_time: [u32; 4],
    /// `float` at +672, the accumulated distance.
    pub field_672: f32,
    /// `dword` at +684, an "inactive" flag.
    pub field_684: u32,
    /// `float` at +1084, the speed whose bits are compared.
    pub speed_1084: f32,
}

/// `sub_52B100` timer update.
///
/// Returns `false` when the `flags_504 & 2` branch would call the external
/// `sub_52B360` without touching this state; returns `true` otherwise.
/// `distance_step` is the `sub_547600()` result after the `sub_546F20(0.03125)`
/// scaling (the decompiled code adds `sub_547600()` to +672).
pub fn sub_52b100_update(state: &mut Sub52b100State, tick: u32, distance_step: f32) -> bool {
    if state.flags_504 & 2 != 0 {
        return false;
    }
    if state.field_684 != 0 {
        return true;
    }
    if state.speed_1084.abs() < SUB_52B100_MIN_SPEED {
        state.field_600 = tick;
        return true;
    }
    let speed_bits = state.speed_1084.to_bits() as i32;
    for (timer, &threshold) in state
        .speed_time
        .iter_mut()
        .zip(SUB_52B100_SPEED_BITS.iter())
    {
        if speed_bits >= threshold as i32 && *timer == 0 {
            *timer = tick.wrapping_sub(state.field_600);
        }
    }
    state.field_672 += distance_step;
    let distance = f64::from(state.field_672);
    if distance >= f64::from(SUB_52B100_DIST_620) && state.distance_time[0] == 0 {
        state.distance_time[0] = tick.wrapping_sub(state.field_600);
    }
    if distance >= f64::from(SUB_52B100_DIST_624) && state.distance_time[1] == 0 {
        state.distance_time[1] = tick.wrapping_sub(state.field_600);
    }
    if distance >= f64::from(SUB_52B100_DIST_628) && state.distance_time[2] == 0 {
        state.distance_time[2] = tick.wrapping_sub(state.field_600);
    }
    if distance >= f64::from(SUB_52B100_DIST_632) && state.distance_time[3] == 0 {
        state.distance_time[3] = tick.wrapping_sub(state.field_600);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00526B10 — particle weighted lifetime
// ---------------------------------------------------------------------------

/// pairfinal `flt_59EEB9` = 0.3 (`0x3e99999a`).
pub const SUB_526B10_WEIGHT: f32 = 0.3;
/// pairfinal `flt_59EEBD` = 0.5 (`0x3f000000`).
pub const SUB_526B10_LIFETIME_STEP: f32 = 0.5;
/// pairfinal `dbl_59EEC5` = 4.0 (`0x4010000000000000`).
pub const SUB_526B10_LIFETIME_SCALE: f64 = 4.0;

/// `sub_526B10`: `v23 = (int68*float56 + int72*float60) * 0.3`.
pub fn sub_526b10_weighted(int68: i32, float56: f32, int72: i32, float60: f32) -> f32 {
    let sum = f64::from(int68) * f64::from(float56) + f64::from(int72) * f64::from(float60);
    (sum * f64::from(SUB_526B10_WEIGHT)) as f32
}

/// `sub_526B10`: `flt_87F3AC[20*i] = v23 * 4.0`.
pub fn sub_526b10_lifetime(weighted: f32) -> f32 {
    (f64::from(weighted) * SUB_526B10_LIFETIME_SCALE) as f32
}

/// `sub_526B10`: the two `flt_87F36C`/`flt_87F378` accumulators both get +0.5.
///
/// Returns the weighted lifetime written to `flt_87F3AC`.
pub fn sub_526b10_accumulate(lifetime_a: &mut f32, lifetime_b: &mut f32, weighted: f32) -> f32 {
    *lifetime_a += SUB_526B10_LIFETIME_STEP;
    *lifetime_b += SUB_526B10_LIFETIME_STEP;
    sub_526b10_lifetime(weighted)
}

// ---------------------------------------------------------------------------
// 0x00526DC0 — particle quad spawn filter and colour layers
// ---------------------------------------------------------------------------

/// pairfinal `dbl_59EECD` = 150.0 (`0x4062c00000000000`).
pub const SUB_526DC0_MAX_AGE: f64 = 150.0;
/// `flt` components of the four 8-float colour blocks: `[r6, r7, r4]`.
pub const SUB_526DC0_ALPHA_FIRST: f32 = 0.02;
pub const SUB_526DC0_ALPHA_LAST: f32 = 0.98;

/// One of the four 8-float colour blocks copied into the particle buffer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub526dc0Layer {
    pub r6: f32,
    pub r7: f32,
    pub r4: u32,
}

/// `sub_526DC0`: the quad is eligible when the entry is active, the tick gate
/// passes, the age is at most 150.0 and the OR of the vertex flag bytes is 0.
pub fn sub_526dc0_eligible(active: bool, tick: u32, start: u32, age: f32, vertex_mask: u8) -> bool {
    active
        && (tick >= start || (start.wrapping_sub(tick) & 0x10) == 0)
        && f64::from(age) <= SUB_526DC0_MAX_AGE
        && vertex_mask == 0
}

/// `sub_526DC0`: the four colour blocks written to the particle buffer.
///
/// `accent` is `flt_87F3AC[20*i]`.  Block 0 has `r4 = NAN` (`0x7fc00000`),
/// blocks 1..3 have `r4 = -1`; the alphas are the four literal bit patterns
/// 1017370378, 1017370378, 1065353216 and 1065017672.
pub fn sub_526dc0_layers(accent: f32) -> [Sub526dc0Layer; 4] {
    [
        Sub526dc0Layer {
            r6: 0.0,
            r7: SUB_526DC0_ALPHA_FIRST,
            r4: 0x7fc0_0000,
        },
        Sub526dc0Layer {
            r6: accent,
            r7: SUB_526DC0_ALPHA_FIRST,
            r4: 0xffff_ffff,
        },
        Sub526dc0Layer {
            r6: accent,
            r7: 1.0,
            r4: 0xffff_ffff,
        },
        Sub526dc0Layer {
            r6: 0.0,
            r7: SUB_526DC0_ALPHA_LAST,
            r4: 0xffff_ffff,
        },
    ]
}

// ---------------------------------------------------------------------------
// 0x00528090 — 48-tick spawn cadence
// ---------------------------------------------------------------------------

/// `dword_853B5C % 48` period.
pub const SUB_528090_PERIOD: u32 = 48;
/// `dword_853B5C % 48 < 8` short window.
pub const SUB_528090_SHORT_WINDOW: u32 = 8;
/// pairfinal `dbl_59EF65` = 1/48 (`0x3f95555555555555`).
pub const SUB_528090_PHASE_SCALE: f64 = 0.020_833_333_333_333_332;
/// pairfinal `flt_59EF6D` = 0.5 (`0x3f000000`).
pub const SUB_528090_RADIUS_SCALE: f32 = 0.5;

/// `sub_528090`: first gate is `tick % 48 < 8`.
pub fn sub_528090_short_window(tick: u32) -> bool {
    tick % SUB_528090_PERIOD < SUB_528090_SHORT_WINDOW
}

/// `sub_528090`: the first random spawn also needs `rand & 1 != 0`.
pub fn sub_528090_short_spawn(tick: u32, rand: u32) -> bool {
    sub_528090_short_window(tick) && rand & 1 != 0
}

/// `sub_528090`: `v19 = (tick % 48) * 1/48` when `rand & 7 != 0`.
pub fn sub_528090_spawn_phase(tick: u32, rand: u32) -> Option<f32> {
    if rand & 7 == 0 {
        None
    } else {
        Some(((tick % SUB_528090_PERIOD) as f64 * SUB_528090_PHASE_SCALE) as f32)
    }
}

/// `sub_528090`: the spread vector is scaled by `flt_59EF6D` = 0.5.
pub fn sub_528090_scale_vec(v: [f32; 3]) -> [f32; 3] {
    [
        v[0] * SUB_528090_RADIUS_SCALE,
        v[1] * SUB_528090_RADIUS_SCALE,
        v[2] * SUB_528090_RADIUS_SCALE,
    ]
}

// ---------------------------------------------------------------------------
// 0x0053B290 — rectangle built from a 6-dword table row and a common base
// ---------------------------------------------------------------------------

/// pairfinal `dword_8AF420` first row: `[275, 123, 614, 137, 339, 14]`.
pub const SUB_53B290_FIRST_ROW: [i32; 6] = [275, 123, 614, 137, 339, 14];
/// pairfinal `dword_8AF538` = 0.
pub const SUB_53B290_DEFAULT_BASE: i32 = 0;

/// `sub_53B290`: argument tuple for `sub_5374F0`.
///
/// `flat_mode` is `(dword_8287C0 & 1) != 0`; pairfinal `dword_8287C0 == 8`
/// selects the second branch (both colour words 553648127).
pub fn sub_53b290_rect(
    entry: [i32; 6],
    base: i32,
    flat_mode: bool,
) -> (i32, i32, i32, i32, u32, u32) {
    let (c0, c1) = if flat_mode {
        (0x3fff_ffff_u32, 16_250_847_u32)
    } else {
        (553_648_127, 553_648_127)
    };
    (
        base + entry[0] + 1,
        entry[1] + 1,
        entry[3],
        base + entry[2] - 1,
        c0,
        c1,
    )
}

// ---------------------------------------------------------------------------
// 0x0053FBD0 — 4x4 cell quadrant initialisation
// ---------------------------------------------------------------------------

/// pairfinal `dword_5C3804..dword_5C3810` are all 4.
pub const SUB_53FBD0_IDS: [u32; 4] = [4, 4, 4, 4];

/// One 9-dword cell: flag at +0, word at +14, cleared field at +20, id at +24.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub53fbd0Cell {
    pub flag: u32,
    pub word14: u16,
    pub field20: u32,
    pub id: u32,
}

/// `sub_53FBD0`: set a 2x2 quadrant of the 4x4 grid for `selector` 1..=4.
///
/// * selector 1 → rows 0..2, columns 0..2, id `ids[0]`
/// * selector 2 → rows 2..4, columns 0..2, id `ids[1]`
/// * selector 3 → rows 0..2, columns 2..4, id `ids[2]`
/// * selector 4 → rows 2..4, columns 2..4, id `ids[3]`
///
/// Every written cell is `{flag: 1, word14: 0, field20: 0, id}`.  An
/// out-of-range selector returns `None` (the switch default returns without
/// writing).
pub fn sub_53fbd0_quadrant(selector: i32, ids: [u32; 4]) -> Option<[Sub53fbd0Cell; 16]> {
    let (row_base, col_base, id_index) = match selector {
        1 => (0usize, 0usize, 0usize),
        2 => (2, 0, 1),
        3 => (0, 2, 2),
        4 => (2, 2, 3),
        _ => return None,
    };
    let mut cells = [Sub53fbd0Cell::default(); 16];
    for row in row_base..row_base + 2 {
        for col in col_base..col_base + 2 {
            cells[row * 4 + col] = Sub53fbd0Cell {
                flag: 1,
                word14: 0,
                field20: 0,
                id: ids[id_index],
            };
        }
    }
    Some(cells)
}

// ---------------------------------------------------------------------------
// 0x00511120 — two weight constants selected by mode
// ---------------------------------------------------------------------------

/// pairfinal `flt_5B0834` = 0.2 (`0x3e4ccccd`) and `flt_5B0830` = 0.8
/// (`0x3f4ccccd`).
pub const SUB_511120_WEIGHT_B: f32 = 0.2;
pub const SUB_511120_WEIGHT_A: f32 = 0.800_000_01;

/// `sub_511120`: returns `(flt_5B0834, flt_5B0830)`.
///
/// `which == 0`: (0.2, 0.80000001) when the probe is non-zero, otherwise
/// (0.0, 1.0).  `which == 1`: (0.0, 0.2).  Other values leave the globals
/// untouched (`None`).
pub fn sub_511120_weights(which: i32, probe_nonzero: bool) -> Option<(f32, f32)> {
    match which {
        0 => Some(if probe_nonzero {
            (SUB_511120_WEIGHT_B, SUB_511120_WEIGHT_A)
        } else {
            (0.0, 1.0)
        }),
        1 => Some((0.0, SUB_511120_WEIGHT_B)),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x0050F4F0 / 0x0050F3C0 — timeout table lookup and gate
// ---------------------------------------------------------------------------

/// Pairfinal `flt_5BEC78` values sampled with `dword_7C3D2C == 0`:
/// `table[12*key + 4*sel]` for key/sel 0..2.  The full 36-float table is in
/// the dump; the entries used by the two callers are these nine values.
pub const SUB_50F4F0_TIMEOUT_TABLE: [[f32; 3]; 3] = [
    [300.0, 200.0, 150.0],
    [150.0, 100.0, 75.0],
    [25.0, 10.0, 10.0],
];

/// `sub_50F4F0` / `sub_50F3C0`: `flt_5BEC78[12 * key + 4 * sel]` with
/// pairfinal `dword_7C3D2C == 0`.
pub fn sub_50f4f0_timeout(key: usize, sel: usize) -> Option<f32> {
    SUB_50F4F0_TIMEOUT_TABLE.get(key)?.get(sel).copied()
}

/// Shared gate: `byte4 != 0 && time <= (double)threshold`.
pub fn sub_50f4f0_gate(active: bool, time: f64, threshold: f32) -> bool {
    active && time <= f64::from(threshold)
}

/// `sub_50F4F0`: after `*(a1+492) = 1`, states 0..=3 call `sub_522AD0`.
pub fn sub_50f4f0_spawns(transition_state: i32) -> bool {
    (0..=3).contains(&transition_state)
}

/// `sub_50F3C0`: `sub_50EF80` result 0/1 calls `sub_461B40`, 2/3 calls
/// `sub_461B70`, anything else calls neither.
pub fn sub_50f3c0_handler(result_state: i32) -> Option<u8> {
    match result_state {
        0 | 1 => Some(0),
        2 | 3 => Some(1),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x00524F80 — 16.16 fixed point fields and wrap-around index
// ---------------------------------------------------------------------------

/// pairfinal `flt_59EDDA` = 2^-16 (`0x37800000`).
pub const SUB_524F80_FIXED_SCALE: f32 = 1.525_878_906_25e-5;
/// pairfinal `dword_65A9D0` = 1087 (the wrap modulo).
pub const SUB_524F80_WRAP_COUNT: i32 = 1087;

/// `sub_524F80`: `v6[i] = (double)(4 * (signed)word[i]) * 2^-16`.
///
/// The four words come from the packed fields at byte offsets +21, +23, +25
/// and +27 (each is the high half of a dword read at +19, +21, +23, +25).
pub fn sub_524f80_scale_words(words: [u16; 4]) -> [f32; 4] {
    let mut out = [0.0_f32; 4];
    for (i, &word) in words.iter().enumerate() {
        let scaled = 4_i32 * i32::from(word);
        out[i] = (f64::from(scaled) * f64::from(SUB_524F80_FIXED_SCALE)) as f32;
    }
    out
}

/// `sub_524F80`: `idx = abs(value) % count`, mirrored to `count - 1 - idx`
/// when `neg_flag != (value < 0)`.
pub fn sub_524f80_wrap_index(value: i32, count: i32, neg_flag: bool) -> i32 {
    let mut v = value;
    if v <= 0 {
        v = -v;
    }
    let mut idx = v % count;
    if neg_flag != (value < 0) {
        idx = count - 1 - idx;
    }
    idx
}

// ---------------------------------------------------------------------------
// 0x00502370 — world-space gravity and basis-vector transforms
// ---------------------------------------------------------------------------

/// Literal `-9.8100004` from the decompiled x87 store into `v10[10]`.
pub const SUB_502370_GRAVITY: f32 = -9.810_000_4;

/// `sub_502370`: `(0, -9.8100004, 0)` transformed by the rotation matrix.
///
/// The decompiled stores are `0*R[0] + g*R[3] + 0*R[6]`, i.e. the second
/// column of a row-major 3x3 matrix R (indices 3, 4, 5).
pub fn sub_502370_gravity(rotation: &[f32; 9]) -> [f32; 3] {
    let g = f64::from(SUB_502370_GRAVITY);
    [
        (g * f64::from(rotation[3])) as f32,
        (g * f64::from(rotation[4])) as f32,
        (g * f64::from(rotation[5])) as f32,
    ]
}

/// `sub_502370`: row-vector times row-major matrix (`out[j] = sum_k v[k]*R[3k+j]`).
pub fn sub_502370_rotate(vector: [f32; 3], rotation: &[f32; 9]) -> [f32; 3] {
    let mut out = [0.0_f32; 3];
    for (j, slot) in out.iter_mut().enumerate() {
        let sum = f64::from(vector[0]) * f64::from(rotation[j])
            + f64::from(vector[1]) * f64::from(rotation[3 + j])
            + f64::from(vector[2]) * f64::from(rotation[6 + j]);
        *slot = sum as f32;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0057CA4C — four ring weights with geometric decay and their inverses
// ---------------------------------------------------------------------------

/// Initial stack float `0x3dcccccd` = 0.1.
pub const SUB_57CA4C_INITIAL: f32 = 0.1;
/// pairfinal `dbl_5AB474` = 0.7 (`0x3fe6666666666666`).
pub const SUB_57CA4C_DECAY: f64 = 0.7;

/// `sub_57CA4C`: the loop runs with `edx = 4, 8, 12, 16` (four entries, from
/// the disassembly at `0x0057CA5F..0x0057CAE6`) and decays `v11` by 0.7.
pub fn sub_57ca4c_weights() -> [f32; 4] {
    let mut v = SUB_57CA4C_INITIAL;
    let mut out = [0.0_f32; 4];
    for slot in &mut out {
        *slot = v;
        v = (f64::from(v) * SUB_57CA4C_DECAY) as f32;
    }
    out
}

/// `sub_57CA4C`: `flt_5C7B8C[d] = 1.0 - flt_5C7B7C[d]` for dwords 1..=4.
pub fn sub_57ca4c_invert(prev: &[f32; 4]) -> [f32; 4] {
    let mut out = [0.0_f32; 4];
    for (slot, &value) in out.iter_mut().zip(prev.iter()) {
        *slot = (1.0 - f64::from(value)) as f32;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0053D740 / 0x0053D7E0 / 0x0053DD40 — slot bank population, sync, copy
// ---------------------------------------------------------------------------

/// `memset_(bank, 0, 0x708)` in the disassembly at `0x0053D768..0x0053D772`.
pub const SUB_53D740_BANK_BYTES: usize = 1800;
/// Record stride (`36 * a2` at `0x0053D6C4`).
pub const SUB_53D740_SLOT_BYTES: usize = 36;
/// Slot limit `0x32`.
pub const SUB_53D740_SLOT_LIMIT: usize = 50;
/// The 28 bytes copied from pairfinal `flt_5BA268`: floats
/// `[1.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0]`.
pub const SUB_53D740_TEMPLATE: [u8; 28] = [
    0x00, 0x00, 0x80, 0x3f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x3f, 0x00, 0x00, 0x80, 0x3f,
    0x00, 0x00, 0x80, 0x3f, 0x00, 0x00, 0x80, 0x3f, 0x00, 0x00, 0x80, 0x3f,
];

fn sub_53d740_read_u32(bytes: &[u8]) -> u32 {
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

/// `sub_53D740`: clear the bank, then copy up to 50 registry ids into slots.
///
/// Each filled slot gets the template payload at +8, id at +4 and enabled
/// byte +0 = 1.  Returns the filled slot count.
pub fn sub_53d740_fill(bank: u32, bytes: &mut [u8; 3600], ids: &[u32]) -> usize {
    let base = if bank == 1 { SUB_53D740_BANK_BYTES } else { 0 };
    bytes[base..base + SUB_53D740_BANK_BYTES].fill(0);
    let mut filled = 0usize;
    for &id in ids {
        if filled >= SUB_53D740_SLOT_LIMIT {
            break;
        }
        let off = base + SUB_53D740_SLOT_BYTES * filled;
        bytes[off + 4..off + 8].copy_from_slice(&id.to_le_bytes());
        bytes[off + 8..off + 36].copy_from_slice(&SUB_53D740_TEMPLATE);
        bytes[off] = 1;
        filled += 1;
    }
    filled
}

/// `sub_53D7E0`: drop expired slots, then add missing registry ids.
///
/// `expired(id)` is `sub_473450(slot+4) == -1`.  Returns true when anything
/// changed (the decompiled `v8` flag).
pub fn sub_53d7e0_sync(
    bank: u32,
    bytes: &mut [u8; 3600],
    registry: &[u32],
    mut expired: impl FnMut(u32) -> bool,
) -> bool {
    let base = if bank == 1 { SUB_53D740_BANK_BYTES } else { 0 };
    let mut changed = false;
    for slot in 0..SUB_53D740_SLOT_LIMIT {
        let off = base + SUB_53D740_SLOT_BYTES * slot;
        if bytes[off] != 0 {
            let id = sub_53d740_read_u32(&bytes[off + 4..off + 8]);
            if expired(id) {
                bytes[off + 4..off + 8].fill(0);
                bytes[off + 8..off + 36].fill(0);
                bytes[off] = 0;
                changed = true;
            }
        }
    }
    for &id in registry {
        let present = (0..SUB_53D740_SLOT_LIMIT).any(|slot| {
            let off = base + SUB_53D740_SLOT_BYTES * slot;
            bytes[off] != 0 && sub_53d740_read_u32(&bytes[off + 4..off + 8]) == id
        });
        if present {
            continue;
        }
        if let Some(slot) =
            (0..SUB_53D740_SLOT_LIMIT).find(|&slot| bytes[base + SUB_53D740_SLOT_BYTES * slot] == 0)
        {
            let off = base + SUB_53D740_SLOT_BYTES * slot;
            bytes[off + 4..off + 8].copy_from_slice(&id.to_le_bytes());
            bytes[off + 8..off + 36].copy_from_slice(&SUB_53D740_TEMPLATE);
            bytes[off] = 1;
            changed = true;
        }
    }
    changed
}

/// `sub_53DD40`: copy 28 bytes from the payload found for each bank, using the
/// pairfinal `flt_5BA268` template when the lookup fails.
///
/// The two destinations are `0x7C4B64` and `0x7C4BB8`; both hold exactly the
/// template bytes in the pairfinal dump.
pub fn sub_53dd40_copy(found0: Option<[u8; 28]>, found1: Option<[u8; 28]>) -> ([u8; 28], [u8; 28]) {
    (
        found0.unwrap_or(SUB_53D740_TEMPLATE),
        found1.unwrap_or(SUB_53D740_TEMPLATE),
    )
}

// ---------------------------------------------------------------------------
// 0x005360A0 — table-function selection keyed by dword_8287C0 bit 0
// ---------------------------------------------------------------------------

/// The four pairfinal table addresses (floats 3648.0, 3840.0, 3840.0, 3648.0).
pub const SUB_5360A0_TABLE: [u32; 4] = [0x5C2EBC, 0x5C2EDC, 0x5C2EFC, 0x5C2F1C];
/// `sub_469170(0x2BF, …)` argument.
pub const SUB_5360A0_STATE: u32 = 0x2BF;

/// `sub_5360A0`: result of the dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5360a0Route {
    pub args: [u32; 4],
    /// `Some((before, after))` for the `dword_9E7FEC`/`sub_469170` branch.
    pub state_pair: Option<(u32, u32)>,
}

/// `sub_5360A0`: pairfinal `dword_8287C0 == 8` takes the direct branch.
pub fn sub_5360a0_route(low_bit_set: bool) -> Sub5360a0Route {
    if low_bit_set {
        Sub5360a0Route {
            args: [
                SUB_5360A0_TABLE[0],
                SUB_5360A0_TABLE[1],
                SUB_5360A0_TABLE[2],
                SUB_5360A0_TABLE[3],
            ],
            state_pair: Some((SUB_5360A0_STATE, 0)),
        }
    } else {
        Sub5360a0Route {
            args: [
                SUB_5360A0_TABLE[0],
                SUB_5360A0_TABLE[1],
                SUB_5360A0_TABLE[3],
                SUB_5360A0_TABLE[2],
            ],
            state_pair: None,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00529F00 — mode-gated particle list update
// ---------------------------------------------------------------------------

/// pairfinal `dword_7C3D44 == 0` (so the update path is taken) and
/// `flt_86FA98 == 0.0` (`0x00000000`).
pub const SUB_529F00_MODE: i32 = 0;
pub const SUB_529F00_FALLBACK_FLOAT: f32 = 0.0;

/// `sub_529F00`: only `dword_7C3D44 != 2` runs the `sub_529E60`/`sub_529580`
/// update and then `sub_523340(v1, flt_86FA98)`.
pub fn sub_529f00_update_needed(mode: i32) -> bool {
    mode != 2
}

/// `sub_529F00`: the bucket index `sub_523340` computes for a particle whose
/// height float is at +28, using pairfinal `flt_59ED9A == 8.0`.
pub fn sub_529f00_bucket(height: f32) -> usize {
    sub_523340_bucket_index(height)
}

// ---------------------------------------------------------------------------
// 0x00522AD0 — finish-of-frame handle store and low-field trigger
// ---------------------------------------------------------------------------

/// pairfinal `dbl_59ED5E` = 15.0 (`0x402e000000000000`).
pub const SUB_522AD0_LOW_LIMIT: f64 = 15.0;

/// `sub_522AD0`: stores the `sub_4F13E0` result in `field_496`, and returns
/// whether `field_220 < 15.0` selects the `sub_522A70` follow-up.
pub fn sub_522ad0_finish(field_496: &mut f32, computed: f32, field_220: f32) -> bool {
    *field_496 = computed;
    f64::from(field_220) < SUB_522AD0_LOW_LIMIT
}

// ---------------------------------------------------------------------------
// 0x00539090 — direction vectors and count-limited spawn attempts
// ---------------------------------------------------------------------------

/// `sub_539090`: `v4 = [cos, 0, sin]`, `v5 = [sin, 0, cos]` / the `sub_5277D0`
/// loop runs at most `count` times and stops at the first null result.
pub fn sub_539090_axes(angle_turns: f32) -> ([f32; 3], [f32; 3]) {
    let (sin, cos) = nfs4_engine::retail_math::retail_sincos_turns(angle_turns);
    ([cos, 0.0, sin], [sin, 0.0, cos])
}

/// `sub_539090`: number of `sub_5277D0` attempts actually made.
pub fn sub_539090_attempts(mut count: i32, mut spawn: impl FnMut(usize) -> bool) -> usize {
    let mut made = 0usize;
    loop {
        count -= 1;
        if count == -1 {
            break;
        }
        made += 1;
        if !spawn(made) {
            break;
        }
    }
    made
}

// ---------------------------------------------------------------------------
// 0x00519BC0 — frame counter and audio re-arm branch
// ---------------------------------------------------------------------------

/// The pairfinal callee fields used by the predicate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub519bc0State {
    /// pairfinal `dword_853A28 == 3840`.
    pub field_853a28: i32,
    /// pairfinal `dword_8539CC == 4294966810`.
    pub counter_8539cc: u32,
    /// pairfinal `dword_8539F8 == 3840`.
    pub threshold_8539f8: i32,
    /// pairfinal `dword_7C3D5C == 1`.
    pub field_7c3d5c: i32,
    /// pairfinal `dword_7C4BEC == 0`.
    pub mode_7c4bec: i32,
    /// pairfinal `dword_8287C8 == 1`.
    pub flag_8287c8: i32,
}

impl Sub519bc0State {
    /// Exact pairfinal dump values for the six globals.
    pub const PAIRFINAL: Self = Self {
        field_853a28: 3840,
        counter_8539cc: 4_294_966_810,
        threshold_8539f8: 3840,
        field_7c3d5c: 1,
        mode_7c4bec: 0,
        flag_8287c8: 1,
    };
}

/// Outcome of one `sub_519BC0` step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub519bc0Outcome {
    /// No branch taken: returns the first input unchanged.
    Keep(i32),
    /// The counter is decremented; the two `sub_469170(1/4, 0)` calls run,
    /// the `dword_9E7FD0` volume is 2 when mode is 1 else 4, and the final
    /// `sub_469170(4, dword_8287C8)` returns `flag_8287c8`.
    Silence { volume: u32, final_state: i32 },
}

/// `sub_519BC0`: decrement `dword_8539CC` and evaluate the silence predicate.
pub fn sub_519bc0_step(state: &mut Sub519bc0State) -> Sub519bc0Outcome {
    state.counter_8539cc = state.counter_8539cc.wrapping_sub(1);
    let branch = state.field_853a28 < state.threshold_8539f8
        || (state.field_7c3d5c != 0 && state.mode_7c4bec != 1);
    if branch {
        let volume = if state.mode_7c4bec == 1 { 2 } else { 4 };
        Sub519bc0Outcome::Silence {
            volume,
            final_state: state.flag_8287c8,
        }
    } else {
        Sub519bc0Outcome::Keep(state.field_853a28)
    }
}

// ---------------------------------------------------------------------------
// 0x005063A0 — copy six presentation floats into the global table
// ---------------------------------------------------------------------------

/// The six `flt_5BEB64..flt_5BEB78` values present in the pairfinal dump.
pub const SUB_5063A0_PAIRFINAL_TARGET: [f32; 6] =
    [1.25, -1.0, 7.5, -0.027_777_778, 0.833_333_3, 0.0];

/// `sub_5063A0`: copies the six source floats to the six target slots.
///
/// The pairfinal dump has the source (`dword_741B84..`) as all zero while the
/// targets are non-zero (the values above), so the copy itself is only
/// bit-preservation evidence; the caller-side state machine stays partial.
pub fn sub_5063a0_copy(src: [f32; 6], dst: &mut [f32; 6]) {
    *dst = src;
}

// ---------------------------------------------------------------------------
// 0x0054B4F4 — 500 attempt counter
// ---------------------------------------------------------------------------

/// The `++dword_9E7F90 < 500` guard.
pub const SUB_54B4F4_ATTEMPT_LIMIT: i32 = 500;

/// `sub_54B4F4`: increments the global counter and reports whether the body
/// runs.  Pairfinal `dword_9E7F90 == 1655` → 1656 and false (exhausted).
pub fn sub_54b4f4_attempt(counter: &mut i32) -> bool {
    *counter += 1;
    *counter < SUB_54B4F4_ATTEMPT_LIMIT
}

// ---------------------------------------------------------------------------
// 0x00522780 — particle node allocation from the compact array
// ---------------------------------------------------------------------------

/// Stride of the node array (`956 * dword_86FA88`).
pub const SUB_522780_NODE_STRIDE: usize = 956;
/// pairfinal `flt_5BF288[0]` = 0.85000002 (bits `0x3f59999a`).
pub const SUB_522780_FIELD44: f32 = 0.850_000_02;
/// pairfinal `dword_86FA88 == 0` (next index) and `dword_86FA60 == 0`.
pub const SUB_522780_NEXT_INDEX: u32 = 0;

/// One node produced by `sub_522780`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub522780Node {
    pub index: u32,
    pub owner: u32,
    pub link_122: i32,
    pub field_44: f32,
}

/// `sub_522780`: allocate `count` nodes starting at `*next_index`.
/// `link` is the `sub_5226D0(owner)` result stored at node dword 122.
pub fn sub_522780_allocate(
    next_index: &mut u32,
    count: usize,
    owner: u32,
    link: i32,
) -> Vec<Sub522780Node> {
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let index = *next_index;
        out.push(Sub522780Node {
            index,
            owner,
            link_122: link,
            field_44: SUB_522780_FIELD44,
        });
        *next_index = index.wrapping_add(1);
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0057BDFC / 0x0057B9CC / 0x0057BEDC — fixed point sample interpolation
// ---------------------------------------------------------------------------

/// pairfinal `dbl_5AB434` / `dbl_5AB41C` / `dbl_5AB43C` all have bits
/// `0x3eefff938d54d68b`.
pub const SUB_57BDFC_FRAC_SCALE: f64 = 1.525_8e-5;

/// `sub_57BDFC`: one channel interpolation with raw u32 fraction.
pub fn sub_57bdfc_interp(frac_raw: u32, sample_lo: f32, sample_hi: f32) -> f32 {
    let frac = f64::from(frac_raw) * SUB_57BDFC_FRAC_SCALE;
    (frac * f64::from(sample_hi) + (1.0 - frac) * f64::from(sample_lo)) as f32
}

/// `sub_57B9CC`: two-channel interpolation with the same fraction scale.
pub fn sub_57b9cc_interp(frac_raw: u32, lo: [f32; 2], hi: [f32; 2]) -> [f32; 2] {
    let frac = f64::from(frac_raw) * SUB_57BDFC_FRAC_SCALE;
    [
        (frac * f64::from(hi[0]) + (1.0 - frac) * f64::from(lo[0])) as f32,
        (frac * f64::from(hi[1]) + (1.0 - frac) * f64::from(lo[1])) as f32,
    ]
}

/// `sub_57BEDC`: one channel interpolation with the same fraction scale; the
/// wrap-around flags of the original state machine are not modelled here.
pub fn sub_57bedc_interp(frac_raw: u32, sample_lo: f32, sample_hi: f32) -> f32 {
    let frac = f64::from(frac_raw) * SUB_57BDFC_FRAC_SCALE;
    (frac * f64::from(sample_hi) + (1.0 - frac) * f64::from(sample_lo)) as f32
}

// ---------------------------------------------------------------------------
// 0x00567DA0 — note index / sample scaling
// ---------------------------------------------------------------------------

/// pairfinal `flt_5AAA6C` = 2^-12 = 0.000244140625.
pub const SUB_567DA0_RATIO: f32 = 0.000_244_140_625;
/// pairfinal `dbl_5AAA74` = 65536.0 (`0x40f0000000000000`).
pub const SUB_567DA0_FIXED_ONE: f64 = 65536.0;
/// Low word of pairfinal `dword_9E6D70` = 22050.
pub const SUB_567DA0_SAMPLE_RATE: u16 = 22050;
/// pairfinal note table entry 0: word at +0 is 22050, mode byte at +5 is 2.
pub const SUB_567DA0_NOTE0_WORD: u16 = 22050;
pub const SUB_567DA0_NOTE0_MODE: u8 = 2;

/// `sub_567DA0`: mode ≤ 2 scales by `a2 * 2^-12 * word / divisor * 65536`;
/// mode 3 returns the truncated `a2 * 2^-12 * word`; other modes return -7.
pub fn sub_567da0_note(mode: u8, word_value: u16, a2: i32, divisor: u16) -> Result<i64, i32> {
    if mode <= 2 {
        let value = f64::from(a2) * f64::from(SUB_567DA0_RATIO) * f64::from(word_value)
            / f64::from(divisor)
            * SUB_567DA0_FIXED_ONE;
        Ok(value as i64)
    } else if mode == 3 {
        let value = f64::from(a2) * f64::from(SUB_567DA0_RATIO) * f64::from(word_value);
        Ok((value as i32) as i64)
    } else {
        Err(-7)
    }
}

// ---------------------------------------------------------------------------
// 0x00527BC0 — normalise-only-when-non-zero and random scale
// ---------------------------------------------------------------------------

/// pairfinal `dbl_59EF05` = 0.75 and `dbl_59EF0D` = 0.25.
pub const SUB_527BC0_RAND_SCALE: f64 = 0.75;
pub const SUB_527BC0_RAND_BIAS: f64 = 0.25;

/// `sub_527BC0`: the branch tests `(bits & 0x7fffffff) != 0` on three floats.
pub fn sub_527bc0_nonzero(vector: &[f32; 3]) -> bool {
    vector
        .iter()
        .any(|value| value.to_bits() & 0x7fff_ffff != 0)
}

/// `sub_527BC0`: `v2 = rand * 0.75 + 0.25` (a `float` after the double math).
pub fn sub_527bc0_scale(rand: f64) -> f32 {
    (rand * SUB_527BC0_RAND_SCALE + SUB_527BC0_RAND_BIAS) as f32
}

// ---------------------------------------------------------------------------
// 0x0052C020 — frame-start mode probe and latching
// ---------------------------------------------------------------------------

/// The three probe calls selected by `dword_7C4BF4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub52c020Probe {
    /// modes 0, 1, 4 → `sub_52BCA0`.
    Bca0,
    /// mode 2 → `sub_52BBD0`.
    Bbd0,
    /// mode 3 → `sub_52BD50`.
    Bd50,
}

/// Dwords that drive `sub_52C020`; pairfinal values are noted per field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub52c020State {
    /// pairfinal `dword_853B1C == 0`.
    pub field_853b1c: i32,
    /// pairfinal `dword_7C4BF4 == 0`.
    pub mode_7c4bf4: i32,
    /// pairfinal `byte_7C4CB3 == 0`.
    pub byte_7c4cb3: u8,
    /// pairfinal `dword_853B5C == 559`.
    pub tick_853b5c: i32,
    /// pairfinal `dword_853B60 == 0`.
    pub gate_853b60: i32,
    /// pairfinal `dword_7C4BE4 == 0`.
    pub flag_7c4be4: i32,
    /// pairfinal `dword_853B38 == 2`.
    pub field_853b38: i32,
}

impl Sub52c020State {
    /// Exact pairfinal dump values for the seven globals.
    pub const PAIRFINAL: Self = Self {
        field_853b1c: 0,
        mode_7c4bf4: 0,
        byte_7c4cb3: 0,
        tick_853b5c: 559,
        gate_853b60: 0,
        flag_7c4be4: 0,
        field_853b38: 2,
    };
}

/// What `sub_52C020` did after a successful probe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub52c020Actions {
    pub called_52bae0: bool,
    pub cleared_853b38: bool,
}

/// `sub_52C020`: probe function selection (None in the switch default).
pub fn sub_52c020_probe(mode: i32) -> Option<Sub52c020Probe> {
    match mode {
        0 | 1 | 4 => Some(Sub52c020Probe::Bca0),
        2 => Some(Sub52c020Probe::Bbd0),
        3 => Some(Sub52c020Probe::Bd50),
        _ => None,
    }
}

/// `sub_52C020` step.  `probe_result` is the result of the probe selected by
/// `mode` (the caller passes 0 when there is no probe).
pub fn sub_52c020_step(state: &mut Sub52c020State, probe_result: i32) -> Option<Sub52c020Actions> {
    if state.field_853b1c != 0 {
        return None;
    }
    let value = if sub_52c020_probe(state.mode_7c4bf4).is_some() {
        probe_result
    } else {
        0
    };
    if value == 0 {
        return None;
    }
    state.field_853b1c = 1;
    let called_52bae0 =
        state.mode_7c4bf4 != 3 || state.byte_7c4cb3 == 0 || state.gate_853b60 >= state.tick_853b5c;
    let cleared_853b38 = if state.flag_7c4be4 == 0 {
        state.field_853b38 = 0;
        true
    } else {
        false
    };
    Some(Sub52c020Actions {
        called_52bae0,
        cleared_853b38,
    })
}

// ---------------------------------------------------------------------------
// 0x0052BAE0 — racer state normalisation
// ---------------------------------------------------------------------------

/// The two racer fields touched by `sub_52BAE0`: signed byte +504 and dword
/// +684.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub52bae0Racer {
    pub field_504: i8,
    pub field_684: i32,
}

/// `sub_52BAE0`: normalise the two racer lists.
///
/// * first list (`dword_661B88`): non-negative +504 with state outside 2..=5
///   writes 1 and clears the "all were unchanged" flag `v5`; negative +504
///   writes `a1`.
/// * second list (`dword_661BC8`): state outside 2..=5 calls `sub_52B7C0`
///   (the `reset` callback) and then writes 3 when `v5` is still set, else
///   writes `a1`.
///
/// Returns the number of second-list entries visited (the decompiled loop's
/// final `j`, i.e. `dword_661A74` on the real data where pairfinal has 7).
pub fn sub_52bae0_update(
    a1: i32,
    first: &mut [Sub52bae0Racer],
    second: &mut [Sub52bae0Racer],
    mut reset: impl FnMut(&mut Sub52bae0Racer),
) -> usize {
    let mut v5 = true;
    for racer in first.iter_mut() {
        if racer.field_504 >= 0 {
            if !(2..=5).contains(&racer.field_684) {
                racer.field_684 = 1;
                v5 = false;
            }
        } else {
            racer.field_684 = a1;
        }
    }
    let mut count = 0usize;
    for racer in second.iter_mut() {
        count += 1;
        if !(2..=5).contains(&racer.field_684) {
            reset(racer);
            racer.field_684 = if v5 { 3 } else { a1 };
        }
    }
    count
}

// ---------------------------------------------------------------------------
// 0x00534F80 — first-active-mode parser dispatch
// ---------------------------------------------------------------------------

/// State assigned to `*a3` by `sub_534F80` when it was initially 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub534f80Step {
    /// `'x'`, `'{'`, `'~'` → 3.
    Three,
    /// `'}'` → 7.
    Seven,
}

/// `sub_534F80`: dispatch the first byte when `*a3 == 0`.
///
/// Returning `Err(())` is the decompiled `return -1` default.  `Ok(None)`
/// means the switch was skipped because `*a3 != 0` or because a matched case
/// already ran; in both cases the common tail (`sub_532920` + word copies) is
/// unaffected.  `'x'` additionally calls `sub_534C50(a2, 1)`.
pub fn sub_534f80_dispatch(state: i32, first_byte: u8) -> Result<Option<Sub534f80Step>, ()> {
    if state != 0 {
        return Ok(None);
    }
    match first_byte {
        b'x' => Ok(Some(Sub534f80Step::Three)),
        b'{' | b'~' => Ok(Some(Sub534f80Step::Three)),
        b'}' => Ok(Some(Sub534f80Step::Seven)),
        _ => Err(()),
    }
}

// ---------------------------------------------------------------------------
// 0x00515F80 — audio handler selection
// ---------------------------------------------------------------------------

/// `sub_515F80`: `a3 == 0/1/2` selects the three handlers, other values keep
/// `a3` as the return value without calling one.
pub fn sub_515f80_handler(a3: i32) -> Option<u8> {
    match a3 {
        0 => Some(0),
        1 => Some(1),
        2 => Some(2),
        _ => None,
    }
}

/// `sub_515F80`: a non-zero `*a2` triggers the `sub_4E4F10` reset first.
pub fn sub_515f80_resets(a2_head: u32) -> bool {
    a2_head != 0
}

// ---------------------------------------------------------------------------
// 0x00580560 — output sink selection
// ---------------------------------------------------------------------------

/// Output sink selected by the `a1` switch in `sub_580560`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub580560Sink {
    /// case 0 → `sub_4010E0`.
    EngineLog,
    /// case 2 → `printf_`.
    Printf,
    /// case 3 → `OutputDebugStringA`.
    DebugString,
    /// any other value → early return.
    None,
}

/// `sub_580560`: sink selection.
pub fn sub_580560_select(a1: i32) -> Sub580560Sink {
    match a1 {
        0 => Sub580560Sink::EngineLog,
        2 => Sub580560Sink::Printf,
        3 => Sub580560Sink::DebugString,
        _ => Sub580560Sink::None,
    }
}

// ---------------------------------------------------------------------------
// 0x00567E60 — note event dispatch by the new mode byte
// ---------------------------------------------------------------------------

/// Branch selected by `sub_567E60` (the byte at `entry[5]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub567e60Branch {
    /// mode 3 → `dword_9E6DA8(a1, a2, a3)` and return.
    Table9e6da8,
    /// mode 1 → `sub_57C7F0(entry[8], entry[9])`, then `sub_565774`.
    Mix57c7f0,
    /// modes 0/2 → `sub_57C980`, then `sub_565774`.
    Ramp57c980,
    /// other modes → `sub_565774` only.
    Default,
}

/// pairfinal `byte_9E6DC0[0..16]` mode byte at +5 is 2.
pub const SUB_567E60_NOTE0_MODE: u8 = 0x02;

/// `sub_567E60`: mode dispatch.
pub fn sub_567e60_dispatch(mode: u8) -> Sub567e60Branch {
    match mode {
        3 => Sub567e60Branch::Table9e6da8,
        1 => Sub567e60Branch::Mix57c7f0,
        0 | 2 => Sub567e60Branch::Ramp57c980,
        _ => Sub567e60Branch::Default,
    }
}

/// `sub_567E60`: mode 1 passes the two bytes at +8 and +9 of the 16-byte entry
/// (the decompiled `*(int*)(v4+5) >> 24` and `*(int*)(v4+6) >> 24` reads).
pub fn sub_567e60_mix_args(entry: &[u8; 16]) -> (u8, u8) {
    (entry[8], entry[9])
}

// ---------------------------------------------------------------------------
// 0x00516BC0 — 40-byte configuration packet
// ---------------------------------------------------------------------------

/// The globals read by `sub_516BC0`; `PAIRFINAL` holds the exact dump values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub516bc0Config {
    pub dword_7c4bf4: u32,
    pub dword_7c4c9c: u32,
    pub dword_7c4ce4: u32,
    pub dword_7c4cec: u32,
    pub dword_7c4cf0: u32,
    pub dword_7c4cf4: u32,
    pub dword_7c4cf8: u32,
    pub dword_7c4cfc: u32,
    pub dword_7c4d38: u32,
    pub dword_7c4d3c: u32,
    pub dword_8527c4: u32,
}

impl Sub516bc0Config {
    /// The values read from pairfinal memory (note `dword_7C4D04` was 2 and
    /// `dword_7C4D10` was 1 before the call; both are outputs below).
    pub const PAIRFINAL: Self = Self {
        dword_7c4bf4: 0,
        dword_7c4c9c: 0,
        dword_7c4ce4: 0,
        dword_7c4cec: 2,
        dword_7c4cf0: 0,
        dword_7c4cf4: 0,
        dword_7c4cf8: 0,
        dword_7c4cfc: 0,
        dword_7c4d38: 4,
        dword_7c4d3c: 0,
        dword_8527c4: 0,
    };
}

/// Result of `sub_516BC0`: the 40-byte packet plus the derived dwords.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub516bc0Output {
    pub bytes: [u8; 40],
    pub dword_7c4d04: u32,
    pub dword_7c4d10: u32,
    pub dword_7c4d0c: u32,
    pub dword_7c4d00: u32,
}

/// `sub_516BC0`: build the 40-byte packet and the derived dwords.
pub fn sub_516bc0_encode(cfg: &Sub516bc0Config) -> Sub516bc0Output {
    let dword_7c4d04 = match cfg.dword_7c4d38 {
        1 => 2,
        2 => 3,
        3 => 4,
        _ => 1,
    };
    let dword_7c4d10 = if cfg.dword_7c4c9c <= 1 {
        cfg.dword_7c4c9c
    } else {
        2
    };
    let mut bytes = [0u8; 40];
    bytes[0] = 4;
    let mut flags = 0u8;
    flags |= ((cfg.dword_7c4cf4 & 1) as u8) << 1;
    flags |= ((cfg.dword_7c4cfc & 1) as u8) << 2;
    flags |= ((cfg.dword_7c4cf8 & 1) as u8) << 3;
    flags |= ((cfg.dword_7c4cf0 & 1) as u8) << 4;
    flags |= ((cfg.dword_7c4d3c & 1) as u8) << 5;
    flags |= ((cfg.dword_8527c4 & 1) as u8) << 6;
    bytes[1] = flags;
    bytes[2] = cfg.dword_7c4bf4 as u8;
    bytes[3] = cfg.dword_7c4ce4 as u8;
    bytes[4] = cfg.dword_7c4d38 as u8;
    bytes[5] = cfg.dword_7c4cec as u8;
    bytes[6] = dword_7c4d04 as u8;
    bytes[8] = 7;
    bytes[16] = cfg.dword_7c4c9c as u8;
    Sub516bc0Output {
        bytes,
        dword_7c4d04,
        dword_7c4d10,
        dword_7c4d0c: 0,
        dword_7c4d00: 7,
    }
}

// ---------------------------------------------------------------------------
// 0x0057C5F4 — waveform format decode, sample scale, volume clamp
// ---------------------------------------------------------------------------

/// pairfinal `flt_5AB464` = 2^-12 = 0.000244140625.
pub const SUB_57C5F4_RATIO: f32 = 0.000_244_140_625;
/// pairfinal `dbl_5AB46C` = 65536.0.
pub const SUB_57C5F4_FIXED_ONE: f64 = 65536.0;
/// Low word of pairfinal `dword_9E6D70` = 22050.
pub const SUB_57C5F4_SAMPLE_RATE: u16 = 22050;

/// `sub_57C5F4`: decode the format word into `(bits, channels)`.
///
/// The masked word (`word & 0xFFFC`) must be 0, 8, 0x0C or 0x10; the first
/// three non-zero cases select bits 8/16.  Unknown masked values give -15,
/// and formats outside (16,1),(16,2),(8,1),(8,2) give -7.
pub fn sub_57c5f4_format(word: u16) -> Result<(u8, u8), i32> {
    let channels = (word & 3) as u8;
    let (bits, _extra) = match word & 0xfffc {
        0x0c => (16u8, 7u8),
        0x10 => (16, 9),
        8 => (8, 0),
        0 => (16, 0),
        _ => return Err(-15),
    };
    let valid = matches!((bits, channels), (16, 1) | (16, 2) | (8, 1) | (8, 2));
    if valid {
        Ok((bits, channels))
    } else {
        Err(-7)
    }
}

/// `sub_57C5F4`: `((double)a3 * 2^-12 * sample_word / 22050) * 65536`.
pub fn sub_57c5f4_scaled(a3: i32, sample_word: u16) -> i64 {
    let value = f64::from(a3) * f64::from(SUB_57C5F4_RATIO) * f64::from(sample_word)
        / f64::from(SUB_57C5F4_SAMPLE_RATE)
        * SUB_57C5F4_FIXED_ONE;
    value as i64
}

/// `sub_57C5F4`: `v10 = HIWORD(dword_9E6D70) + a5` clamped to 0..=100.
pub fn sub_57c5f4_volume(a5: i32, rate_high: u16) -> i32 {
    (i32::from(rate_high) + a5).clamp(0, 100)
}

// ---------------------------------------------------------------------------
// 0x0056BEE0 — tagged audio chunk copy dispatch
// ---------------------------------------------------------------------------

/// Tag dispatch in `sub_56BEE0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub56bee0Branch {
    /// first byte 42 (`'*'`): the payload pointer is returned directly.
    Asterisk,
    /// `'$'` → `sub_577AE0`.
    Str577ae0,
    /// `')'` → `sub_56BBC0`.
    Str56bbc0,
    /// `'-'` → `sub_56BB50`.
    Str56bb50,
    /// `','` → `sub_56BD50`.
    Str56bd50,
    /// `'.'` → `sub_56BCD0`.
    Str56bcd0,
    /// `'"'` → `sub_5779E0`.
    Str5779e0,
    /// `'#'` → `sub_568EC4`, then `sub_56BB50`.
    Hex,
    /// any other tag: the destination buffer is returned unchanged.
    Unchanged,
}

/// `sub_56BEE0`: tag dispatch on the first byte of the value returned by
/// `sub_5553A0` (null gives the default buffer; pairfinal `dword_A1133C == 0`).
pub fn sub_56bee0_dispatch(first_byte: u8) -> Sub56bee0Branch {
    match first_byte {
        42 => Sub56bee0Branch::Asterisk,
        b'$' => Sub56bee0Branch::Str577ae0,
        b')' => Sub56bee0Branch::Str56bbc0,
        b'-' => Sub56bee0Branch::Str56bb50,
        b',' => Sub56bee0Branch::Str56bd50,
        b'.' => Sub56bee0Branch::Str56bcd0,
        b'"' => Sub56bee0Branch::Str5779e0,
        b'#' => Sub56bee0Branch::Hex,
        _ => Sub56bee0Branch::Unchanged,
    }
}

// ---------------------------------------------------------------------------
// 0x0051D380 — audio event switch
// ---------------------------------------------------------------------------

/// Action selected by `sub_51D380` from `*(a2+4)` and `word_82650C`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub51d380Action {
    /// case 0 with host mode on: send the capture event.
    Capture,
    /// case 0 with host mode off: reuse the pointer at `a2+8`.
    ReusePointer,
    /// case 1 with host mode on: set `dword_855458 = 1`.
    SetBusy458,
    /// cases 1/2/3 host-mode-off: set `word_8264CE` to 9/10/11.
    SetMode(u16),
    /// case 3 with host mode on: report slot error `word_8264EC[v8] = 11`.
    SlotError(u16),
    /// default: nothing.
    None,
}

/// `sub_51D380`: `word_82650C` is 1 in the pairfinal dump.
pub fn sub_51d380_dispatch(event: u32, host_mode: bool) -> Sub51d380Action {
    match event {
        0 => {
            if host_mode {
                Sub51d380Action::Capture
            } else {
                Sub51d380Action::ReusePointer
            }
        }
        1 => {
            if host_mode {
                Sub51d380Action::SetBusy458
            } else {
                Sub51d380Action::SetMode(9)
            }
        }
        2 => Sub51d380Action::SetMode(10),
        3 => {
            if host_mode {
                Sub51d380Action::SlotError(11)
            } else {
                Sub51d380Action::SetMode(11)
            }
        }
        _ => Sub51d380Action::None,
    }
}

// ---------------------------------------------------------------------------
// 0x00588BF4 — bitstream header decode and geometric ramp
// ---------------------------------------------------------------------------

/// pairfinal `dbl_5AB604` = 8.0, `dbl_5AB60C` = 0.001, `dbl_5AB614` = 1.04.
pub const SUB_588BF4_RATE_STEP: f64 = 8.0;
pub const SUB_588BF4_RAMP_STEP: f64 = 0.001;
pub const SUB_588BF4_RAMP_BIAS: f64 = 1.04;
/// Number of floats rewritten by the running multiplication loop.
pub const SUB_588BF4_RAMP_FLOATS: usize = 63;
/// Zeroed dword counts: first two 12-dword runs, then a 323-dword run.
pub const SUB_588BF4_ZERO_FIRST: usize = 12;
pub const SUB_588BF4_ZERO_LAST: usize = 323;

/// `sub_588BF4`: header field at +16 is `32 - parsed_4_bits`; +20 becomes
/// `(parsed_4_bits + 1) * 8.0`.
pub fn sub_588bf4_width(four_bit_value: u32) -> i32 {
    32 - four_bit_value as i32
}

/// `sub_588BF4`: `(double)(parsed_4_bits + 1) * 8.0` stored as float.
pub fn sub_588bf4_rate(four_bit_value: u32) -> f32 {
    ((f64::from(four_bit_value) + 1.0) * SUB_588BF4_RATE_STEP) as f32
}

/// `sub_588BF4`: shared ramp factor `parsed_6_bits * 0.001 + 1.04`.
pub fn sub_588bf4_ramp_factor(six_bit_value: u32) -> f64 {
    f64::from(six_bit_value) * SUB_588BF4_RAMP_STEP + SUB_588BF4_RAMP_BIAS
}

/// `sub_588BF4`: the running `v8 = *(float*)(v6+16)*v7; *(float*)(v6+20)=v8`
/// is cumulative: every next float multiplies the previously written float
/// by `v7`.  `initial` is the +20 float set from the parsed 4-bit value.
pub fn sub_588bf4_ramp(initial: f32, six_bit_value: u32) -> [f32; SUB_588BF4_RAMP_FLOATS] {
    let factor = sub_588bf4_ramp_factor(six_bit_value);
    let mut out = [0.0_f32; SUB_588BF4_RAMP_FLOATS];
    let mut last = initial;
    for slot in &mut out {
        last = (f64::from(last) * factor) as f32;
        *slot = last;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(actual: f32, expected: f32, eps: f32) -> bool {
        (actual - expected).abs() <= eps
    }

    fn near64(actual: f64, expected: f64, eps: f64) -> bool {
        (actual - expected).abs() <= eps
    }

    #[test]
    fn sub_539cf0_stage_sums_are_weighted_dump_values() {
        assert_eq!(SUB_539CF0_WEIGHTS[0].to_bits(), 0x3fc9_9999_9999_999a);
        assert_eq!(SUB_539CF0_WEIGHTS[1].to_bits(), 0x3fd3_3333_3333_3333);
        assert_eq!(SUB_539CF0_WEIGHTS[2].to_bits(), 0x3fe9_9999_9999_999a);
        assert_eq!(SUB_539CF0_WEIGHTS[3].to_bits(), 0x3fec_cccc_cccc_cccd);
        assert_eq!(SUB_539CF0_TERMS, [0.25, 0.25, 0.5, 1.0, 20.0]);
        let stages: Vec<f32> = (0..4).map(sub_539cf0_stage_sum).collect();
        assert_eq!(stages, vec![6.0, 8.0, 18.0, 20.0]);
        let mut visited = 0usize;
        let result = sub_539cf0_run(|stage| {
            visited += 1;
            stage == 1
        });
        assert_eq!((result, visited), (1, 2));
        assert_eq!(sub_539cf0_run(|_| false), 0);
    }

    #[test]
    fn sub_527f60_scaling_and_direction_flip_follow_alpha() {
        assert_eq!(SUB_527F60_NORM_SCALE.to_bits(), 0x3c23_d70a);
        assert_eq!(SUB_527F60_FIELD72_BASE.to_bits(), 0x3fd0_0000_0000_0000);
        assert_eq!(SUB_527F60_FIELD68_SCALE.to_bits(), 0x3fb9_9999_9999_999a);
        assert_eq!(SUB_527F60_FIELD52_BASE.to_bits(), 0x4000_0000_0000_0000);
        assert_eq!(SUB_527F60_FLIP, -1.0);
        assert_eq!(SUB_527F60_OFFSET.to_bits(), 0x400f_0cb3);

        let (v5, v16) = sub_527f60_weights(50.0, 0.5);
        assert!(near64(v5, 0.5, 1e-5));
        assert!(near(v16, 0.25, 1e-5));
        let (v5, v16) = sub_527f60_weights(1000.0, 0.5);
        assert_eq!((v5, v16), (1.0, 0.0));
        let (v5, v16) = sub_527f60_weights(-5.0, 0.4);
        assert_eq!(v5, 0.0);
        assert!(near(v16, 0.4, 1e-6));

        let src = Sub527f60Scaled {
            speed: 100,
            field24: 0.5,
            field32: 0.25,
            field52: 1.0,
            field68: 0.5,
            field72: 0.0,
        };
        let out = sub_527f60_scale(50.0, 0.5, false, false, src, true).unwrap();
        assert_eq!(out.speed, 25);
        assert!(near(out.field72, 0.1875, 1e-5));
        assert!(near(out.field68, 0.025, 1e-6));
        assert!(near(out.field52, 1.75, 1e-5));
        assert!(near(out.field24, 2.7351501, 1e-5));
        assert!(near(out.field32, 2.4851501, 1e-5));
        let flipped = sub_527f60_scale(50.0, 0.5, true, true, src, true).unwrap();
        assert!(near(flipped.field52, -1.75, 1e-5));
        assert!(near(flipped.field68, -0.025, 1e-6));
        let capped = sub_527f60_scale(1000.0, 0.5, false, false, src, true).unwrap();
        assert_eq!(capped.speed, 0);
        assert_eq!(capped.field68, 0.0);
        assert_eq!(capped.field72, 0.25);
        assert!(near(capped.field52, 2.0, 1e-6));
        assert!(sub_527f60_scale(50.0, 0.5, false, false, src, false).is_none());
    }

    #[test]
    fn sub_564f70_and_5223f0_use_fixed_point_constants_and_offsets() {
        assert_eq!(SUB_564F70_SCALE.to_bits(), 0x3ef0_0000_0000_0000);
        assert_eq!(SUB_564F70_DIRECTION.to_bits(), 0xbff0_0000_0000_0000);
        let out = sub_564f70_scaled(2, 3, 4, 5);
        assert_eq!(out[0], 12.0 * SUB_564F70_SCALE as f32);
        assert_eq!(out[1], -5.0);
        assert_eq!(out[2], 8.0 * SUB_564F70_SCALE as f32);
        assert_eq!(out[0], 0.000_183_105_468_75_f32);
        assert_eq!(out[2], 0.000_122_070_312_5_f32);

        assert_eq!(SUB_5223F0_STEP.to_bits(), 0x4000_0000_0000_0000);
        assert_eq!(sub_5223f0_offsets(100, 0.25, 3), (27.0, 6.0));
        assert_eq!(sub_5223f0_offsets(0, 0.0, 0), (2.0, 0.0));
        assert_eq!(sub_5223f0_offsets(7, 0.5, 1), (5.5, 2.0));
        assert_eq!(SUB_5223F0_RECORD_OFFSET, 10);
    }

    #[test]
    fn comparator_dispatchers_select_decompiled_functions() {
        assert_eq!(sub_53cab0_select(0), Sub53cab0Comparator::Text);
        for mode in 1..=5 {
            assert_eq!(sub_53cab0_select(mode), Sub53cab0Comparator::Integer);
        }
        assert_eq!(sub_53cab0_select(6), Sub53cab0Comparator::None);
        assert_eq!(sub_53cab0_select(-1), Sub53cab0Comparator::None);

        assert_eq!(sub_53cf80("a", "a"), 0);
        assert_eq!(sub_53cf80("a", "b"), 1);
        assert_eq!(sub_53cf80("b", "a"), -1);
        assert_eq!(sub_53cfc0(5, 5), 0);
        assert_eq!(sub_53cfc0(4, 5), 1);
        assert_eq!(sub_53cfc0(6, 5), -1);

        assert_eq!(sub_53bea0_select(0), Sub53bea0Comparator::Integer);
        assert_eq!(sub_53bea0_select(2), Sub53bea0Comparator::Integer);
        assert_eq!(sub_53bea0_select(5), Sub53bea0Comparator::Integer);
        assert_eq!(sub_53bea0_select(1), Sub53bea0Comparator::Text);
        assert_eq!(sub_53bea0_select(3), Sub53bea0Comparator::Text);
        assert_eq!(sub_53bea0_select(4), Sub53bea0Comparator::Bytes);
        assert_eq!(sub_53bea0_select(6), Sub53bea0Comparator::None);
        assert_eq!(sub_53bea0_int(0, 5, 5), 0);
        assert_eq!(sub_53bea0_int(5, 4, 5), 1);
        assert_eq!(sub_53bea0_int(2, 6, 5), -1);
        assert_eq!(sub_53bea0_int(1, 4, 5), 0);
        assert_eq!(sub_53bea0_str(1, "a", "b"), 1);
        assert_eq!(sub_53bea0_str(3, "b", "a"), -1);
        assert_eq!(sub_53bea0_str(0, "a", "b"), 0);
        assert_eq!(sub_53bea0_bytes(4, &[1, 2, 3, 4], &[1, 2, 3, 4]), 0);
        assert_eq!(sub_53bea0_bytes(4, &[1, 2, 3, 4], &[1, 2, 3, 5]), 1);
        assert_eq!(sub_53bea0_bytes(4, &[1, 2, 4, 4], &[1, 2, 3, 5]), -1);
        assert_eq!(sub_53bea0_bytes(0, &[1, 2, 3, 4], &[1, 2, 3, 5]), 0);
    }

    #[test]
    fn sub_515e40_field_order_and_fallback() {
        let w = Sub515e40Key::Word50;
        assert_eq!(sub_515e40_compare(1, w(10), w(20), "", ""), 1);
        assert_eq!(sub_515e40_compare(1, w(20), w(10), "", ""), -1);
        assert_eq!(sub_515e40_compare(1, w(10), w(10), "", ""), 0);
        let b = Sub515e40Key::Byte828;
        assert_eq!(sub_515e40_compare(2, b(5), b(7), "", ""), 1);
        assert_eq!(sub_515e40_compare(2, b(255), b(0), "", ""), -1);
        let h = Sub515e40Key::Word48;
        assert_eq!(sub_515e40_compare(3, h(300), h(100), "", ""), -1);
        assert_eq!(sub_515e40_compare(3, h(300), h(300), "", ""), 0);
        // Fallback: strcmp sign is inverted; mixed-key modes fall through.
        assert_eq!(sub_515e40_compare(0, w(1), w(2), "a", "b"), 1);
        assert_eq!(sub_515e40_compare(0, w(1), w(2), "b", "a"), -1);
        assert_eq!(sub_515e40_compare(0, w(1), w(2), "x", "x"), 0);
        assert_eq!(sub_515e40_compare(1, w(1), b(2), "z", "a"), -1);
    }

    #[test]
    fn sub_514c90_timer_minimum_and_text_rounding() {
        assert_eq!(SUB_514C90_MIN_DIFF.to_bits(), 0x3c23_d70a);
        assert_eq!(SUB_514C90_SCALE.to_bits(), 0x3ee8_45c8_a0ce_5129);
        assert_eq!(sub_514c90_elapsed_text(9, 1, 100.0), None);
        assert_eq!(
            sub_514c90_elapsed_text(0, 1, 172_800.0).as_deref(),
            Some("2")
        );
        assert_eq!(
            sub_514c90_elapsed_text(0, 1, 86_400.0).as_deref(),
            Some("1")
        );
        assert_eq!(sub_514c90_elapsed_text(0, 1, 0.001).as_deref(), Some("0"));
        assert_eq!(sub_514c90_elapsed_text(8, 1, -5.0).as_deref(), Some("0"));
        assert_eq!(
            sub_514c90_elapsed_text(5, 2, 86_400.0).as_deref(),
            Some("1")
        );
        assert_eq!(sub_514c90_elapsed_text(5, 2, 0.001).as_deref(), Some("0"));
        assert_eq!(sub_514c90_elapsed_text(0, 0, 100.0), None);
        assert_eq!(sub_514c90_elapsed_text(0, 3, 100.0), None);
    }

    #[test]
    fn sub_53f260_rect_enumeration_matches_pairfinal_bounds() {
        let rects = sub_53f260_rects(&Sub53f260State::PAIRFINAL);
        assert_eq!(rects.len(), 84);
        let first = Sub53f260Rect {
            a0: 249,
            a1: 60,
            a2: 420,
            a3: 251,
            color: SUB_53F260_COLOR_DARK,
        };
        assert_eq!(rects[0], first);
        assert_eq!(rects[76].a0, 629);
        assert_eq!(rects[76].a1, 60);
        assert_eq!(rects[76].a2, 420);
        assert_eq!(rects[76].a3, 631);
        assert_eq!(rects[77].color, SUB_53F260_COLOR_LIGHT);
        assert_eq!((rects[77].a0, rects[79].a0), (345, 537));
        assert_eq!(
            rects[80],
            Sub53f260Rect {
                a0: 249,
                a1: 149,
                a2: 151,
                a3: 633,
                color: SUB_53F260_COLOR_LIGHT,
            }
        );
        assert_eq!(
            rects[83],
            Sub53f260Rect {
                a0: 249,
                a1: 419,
                a2: 421,
                a3: 633,
                color: SUB_53F260_COLOR_LIGHT,
            }
        );

        let none_state = Sub53f260State {
            low_flag_set: true,
            dword_8b0f7c: 1,
            hiword_5c37de: 0,
            base: 0,
            extra: 0,
        };
        assert!(sub_53f260_rects(&none_state).is_empty());

        let extra_state = Sub53f260State {
            low_flag_set: true,
            dword_8b0f7c: 1,
            hiword_5c37de: 2,
            base: 360,
            extra: 1,
        };
        let extra = sub_53f260_rects(&extra_state);
        assert_eq!(extra.len(), 92);
        assert_eq!(
            extra[7],
            Sub53f260Rect {
                a0: 249,
                a1: 520,
                a2: 100,
                a3: 251,
                color: SUB_53F260_COLOR_DARK,
            }
        );
        assert_eq!((extra[91].a1, extra[91].a2), (460, 462));
        assert_eq!(SUB_53F260_TOP, 520.0);
        assert_eq!(SUB_53F260_EXTRA, -60.0);
    }

    #[test]
    fn sub_53ee80_call_lists_match_pairfinal_and_extra_block() {
        let c = SUB_53EE80_COLOR;
        let pair = sub_53ee80_calls(2, 360, 0);
        assert_eq!(pair.len(), 4);
        assert_eq!(
            pair[0],
            Sub53ee80Call::new(1, [249, 384, 60, 32, 0, 0, 1, c])
        );
        assert_eq!(
            pair[1],
            Sub53ee80Call::new(1, [249, 384, 388, 32, 1, 0, 1, c])
        );
        assert_eq!(
            pair[2],
            Sub53ee80Call::new(1, [249, 32, 60, 360, 0, 0, 0, c])
        );
        assert_eq!(
            pair[3],
            Sub53ee80Call::new(1, [601, 32, 60, 360, 1, 0, 0, c])
        );

        let normal = sub_53ee80_calls(0, 360, 0);
        assert_eq!(normal.len(), 8);
        assert_eq!(normal[0].target, 0);
        assert_eq!(
            normal[0],
            Sub53ee80Call::new(0, [249, 32, 60, 32, 0, 0, 0, c])
        );
        assert_eq!(
            normal[7],
            Sub53ee80Call::new(1, [601, 32, 92, 296, 1, 0, 0, c])
        );

        let with_extra = sub_53ee80_calls(2, 360, 1);
        assert_eq!(with_extra.len(), 12);
        assert_eq!(
            with_extra[4],
            Sub53ee80Call::new(0, [249, 32, 460, 32, 1, 0, 0, c])
        );
        assert_eq!(
            with_extra[9],
            Sub53ee80Call::new(1, [281, 320, 100, 32, 0, 0, 1, c])
        );
        assert_eq!(
            with_extra[11],
            Sub53ee80Call::new(1, [601, 32, 130, 420, 1, 0, 0, c])
        );
        assert_eq!(SUB_53EE80_TARGET_B - SUB_53EE80_TARGET_A, 1);
    }

    #[test]
    fn sub_52b100_timer_milestones_and_speed_flags() {
        assert_eq!(26.79_f32.to_bits(), SUB_52B100_SPEED_BITS[0]);
        assert_eq!(27.738_f32.to_bits(), SUB_52B100_SPEED_BITS[1]);
        assert_eq!(44.64_f32.to_bits(), SUB_52B100_SPEED_BITS[2]);
        assert_eq!(44.38_f32.to_bits(), SUB_52B100_SPEED_BITS[3]);
        assert_eq!(SUB_52B100_MIN_SPEED.to_bits(), 0x3f00_0000);

        let mut state = Sub52b100State {
            field_600: 600,
            speed_1084: 30.0,
            ..Sub52b100State::default()
        };
        assert!(sub_52b100_update(&mut state, 1000, 0.0));
        assert_eq!(state.speed_time, [400, 400, 0, 0]);
        assert_eq!(state.distance_time, [0, 0, 0, 0]);
        let mut fastest = Sub52b100State {
            field_600: 600,
            speed_1084: f32::from_bits(SUB_52B100_SPEED_BITS[2]),
            ..Sub52b100State::default()
        };
        assert!(sub_52b100_update(&mut fastest, 1000, 0.0));
        assert_eq!(fastest.speed_time, [400, 400, 400, 400]);
        let mut third = Sub52b100State {
            field_600: 600,
            speed_1084: f32::from_bits(SUB_52B100_SPEED_BITS[3]),
            ..Sub52b100State::default()
        };
        assert!(sub_52b100_update(&mut third, 1000, 0.0));
        assert_eq!(third.speed_time, [400, 400, 0, 400]);

        let mut boundary = Sub52b100State {
            field_600: 600,
            speed_1084: f32::from_bits(SUB_52B100_SPEED_BITS[0]),
            ..Sub52b100State::default()
        };
        assert!(sub_52b100_update(&mut boundary, 1000, 0.0));
        assert_eq!(boundary.speed_time, [400, 0, 0, 0]);
        let mut below = Sub52b100State {
            field_600: 600,
            speed_1084: f32::from_bits(SUB_52B100_SPEED_BITS[0] - 1),
            ..Sub52b100State::default()
        };
        assert!(sub_52b100_update(&mut below, 1000, 0.0));
        assert_eq!(below.speed_time, [0, 0, 0, 0]);

        let mut slow = Sub52b100State {
            field_600: 600,
            speed_1084: 0.49,
            ..Sub52b100State::default()
        };
        assert!(sub_52b100_update(&mut slow, 1000, 123.0));
        assert_eq!(slow.field_600, 1000);
        assert_eq!(slow.field_672, 0.0);

        let mut distance = Sub52b100State {
            field_600: 600,
            speed_1084: 1.0,
            ..Sub52b100State::default()
        };
        assert!(sub_52b100_update(&mut distance, 1000, 400.0));
        assert_eq!(distance.distance_time, [0, 400, 0, 0]);
        assert!(sub_52b100_update(&mut distance, 1000, 3.0));
        assert_eq!(distance.distance_time, [400, 400, 0, 0]);
        assert!(sub_52b100_update(&mut distance, 1000, 997.0));
        assert_eq!(distance.distance_time, [400, 400, 0, 400]);
        assert!(sub_52b100_update(&mut distance, 1000, 300.0));
        assert_eq!(distance.distance_time, [400, 400, 400, 400]);

        let mut delegated = Sub52b100State {
            flags_504: 2,
            field_600: 77,
            ..Sub52b100State::default()
        };
        assert!(!sub_52b100_update(&mut delegated, 1000, 10.0));
        assert_eq!(delegated.field_600, 77);
        let mut inactive = Sub52b100State {
            field_684: 1,
            ..Sub52b100State::default()
        };
        assert!(sub_52b100_update(&mut inactive, 1000, 10.0));
        assert_eq!(inactive.field_672, 0.0);
    }

    #[test]
    fn sub_526b10_weighted_and_lifetime_accumulators() {
        assert_eq!(SUB_526B10_WEIGHT.to_bits(), 0x3e99_999a);
        assert_eq!(SUB_526B10_LIFETIME_STEP.to_bits(), 0x3f00_0000);
        assert_eq!(SUB_526B10_LIFETIME_SCALE.to_bits(), 0x4010_0000_0000_0000);
        let weighted = sub_526b10_weighted(100, 0.5, 200, 0.25);
        assert!(near(weighted, 30.0, 1e-5));
        assert!(near(sub_526b10_weighted(10, 0.1, 20, 0.2), 1.5, 1e-5));
        assert!(near(sub_526b10_lifetime(weighted), 120.0, 1e-4));
        assert!(near(sub_526b10_lifetime(1.5), 6.0, 1e-5));
        let (mut a, mut b) = (0.0_f32, 0.0_f32);
        let lifetime = sub_526b10_accumulate(&mut a, &mut b, weighted);
        assert_eq!((a, b), (0.5, 0.5));
        assert!(near(lifetime, 120.0, 1e-4));
        let lifetime = sub_526b10_accumulate(&mut a, &mut b, 1.5);
        assert_eq!((a, b), (1.0, 1.0));
        assert!(near(lifetime, 6.0, 1e-5));
    }

    #[test]
    fn sub_526dc0_eligibility_and_colour_layers() {
        assert_eq!(SUB_526DC0_MAX_AGE.to_bits(), 0x4062_c000_0000_0000);
        assert_eq!(SUB_526DC0_ALPHA_FIRST.to_bits(), 1_017_370_378);
        assert_eq!(SUB_526DC0_ALPHA_LAST.to_bits(), 1_065_017_672);
        assert_eq!(1.0_f32.to_bits(), 1_065_353_216);
        assert!(sub_526dc0_eligible(true, 559, 560, 100.0, 0));
        assert!(!sub_526dc0_eligible(true, 559, 580, 100.0, 0));
        assert!(!sub_526dc0_eligible(false, 559, 560, 100.0, 0));
        assert!(sub_526dc0_eligible(true, 559, 560, 150.0, 0));
        assert!(!sub_526dc0_eligible(true, 559, 560, 150.01, 0));
        assert!(!sub_526dc0_eligible(true, 559, 560, 100.0, 1));
        assert!(sub_526dc0_eligible(true, 560, 560, 0.0, 0));

        let layers = sub_526dc0_layers(0.75);
        assert_eq!(layers[0].r6, 0.0);
        assert_eq!(layers[1].r6, 0.75);
        assert_eq!(layers[2].r6, 0.75);
        assert_eq!(layers[3].r6, 0.0);
        let alphas: Vec<u32> = layers.iter().map(|layer| layer.r7.to_bits()).collect();
        assert_eq!(
            alphas,
            vec![1_017_370_378, 1_017_370_378, 1_065_353_216, 1_065_017_672]
        );
        assert_eq!(layers[0].r4, 0x7fc0_0000);
        assert_eq!(layers[1].r4, 0xffff_ffff);
        assert_eq!(layers[2].r4, 0xffff_ffff);
        assert_eq!(layers[3].r4, 0xffff_ffff);
    }

    #[test]
    fn sub_528090_cadence_phase_and_radius_scale() {
        assert_eq!(SUB_528090_PHASE_SCALE.to_bits(), 0x3f95_5555_5555_5555);
        assert_eq!(SUB_528090_RADIUS_SCALE.to_bits(), 0x3f00_0000);
        assert!(sub_528090_short_window(0));
        assert!(sub_528090_short_window(7));
        assert!(!sub_528090_short_window(8));
        assert!(!sub_528090_short_window(47));
        assert!(sub_528090_short_window(48));
        assert!(!sub_528090_short_window(559));
        assert!(!sub_528090_short_spawn(7, 0));
        assert!(sub_528090_short_spawn(7, 1));
        assert!(!sub_528090_short_spawn(8, 1));
        assert!(near(
            sub_528090_spawn_phase(559, 1).unwrap(),
            31.0 / 48.0,
            1e-6
        ));
        assert_eq!(sub_528090_spawn_phase(559, 8), None);
        assert_eq!(sub_528090_spawn_phase(48, 1), Some(0.0));
        assert_eq!(sub_528090_scale_vec([2.0, -4.0, 6.0]), [1.0, -2.0, 3.0]);
    }

    #[test]
    fn sub_53b290_table_row_and_mode_colours() {
        assert_eq!(
            sub_53b290_rect(SUB_53B290_FIRST_ROW, SUB_53B290_DEFAULT_BASE, false),
            (276, 124, 137, 613, 553_648_127, 553_648_127)
        );
        assert_eq!(
            sub_53b290_rect(SUB_53B290_FIRST_ROW, 10, false),
            (286, 124, 137, 623, 553_648_127, 553_648_127)
        );
        assert_eq!(
            sub_53b290_rect([10, 20, 30, 40, 0, 0], 100, true),
            (111, 21, 40, 129, 0x3fff_ffff, 16_250_847)
        );
        assert_eq!(SUB_53B290_FIRST_ROW, [275, 123, 614, 137, 339, 14]);
    }

    #[test]
    fn sub_53fbd0_quadrants_cover_all_cells_once() {
        let ids = [11, 22, 33, 44];
        let expected_id = [11u32, 22, 33, 44];
        let indices: [&[usize]; 4] = [
            &[0, 1, 4, 5],
            &[8, 9, 12, 13],
            &[2, 3, 6, 7],
            &[10, 11, 14, 15],
        ];
        let mut seen = [0u8; 16];
        for selector in 1..=4 {
            let cells = sub_53fbd0_quadrant(selector, ids).unwrap();
            for (cell_index, cell) in cells.iter().enumerate() {
                let should = indices[(selector - 1) as usize].contains(&cell_index);
                if should {
                    assert_eq!(cell.flag, 1);
                    assert_eq!(cell.word14, 0);
                    assert_eq!(cell.field20, 0);
                    assert_eq!(cell.id, expected_id[(selector - 1) as usize]);
                    seen[cell_index] += 1;
                } else {
                    assert_eq!(*cell, Sub53fbd0Cell::default());
                }
            }
        }
        assert!(seen.iter().all(|&count| count == 1));
        assert!(sub_53fbd0_quadrant(0, ids).is_none());
        assert!(sub_53fbd0_quadrant(5, ids).is_none());
        let dumped = sub_53fbd0_quadrant(1, SUB_53FBD0_IDS).unwrap();
        assert_eq!(dumped[0].id, 4);
        assert_eq!(SUB_53FBD0_IDS, [4, 4, 4, 4]);
    }

    #[test]
    fn sub_511120_weight_bits_and_modes() {
        assert_eq!(SUB_511120_WEIGHT_B.to_bits(), 0x3e4c_cccd);
        assert_eq!(SUB_511120_WEIGHT_A.to_bits(), 0x3f4c_cccd);
        let (b, a) = sub_511120_weights(0, true).unwrap();
        assert_eq!(b.to_bits(), 0x3e4c_cccd);
        assert_eq!(a.to_bits(), 0x3f4c_cccd);
        assert_eq!(sub_511120_weights(0, false), Some((0.0, 1.0)));
        assert_eq!(sub_511120_weights(1, true), Some((0.0, 0.2)));
        assert_eq!(sub_511120_weights(1, false), Some((0.0, 0.2)));
        assert_eq!(sub_511120_weights(2, true), None);
    }

    #[test]
    fn sub_50f4f0_timeout_table_and_handlers() {
        assert_eq!(sub_50f4f0_timeout(0, 0), Some(300.0));
        assert_eq!(sub_50f4f0_timeout(0, 1), Some(200.0));
        assert_eq!(sub_50f4f0_timeout(0, 2), Some(150.0));
        assert_eq!(sub_50f4f0_timeout(1, 0), Some(150.0));
        assert_eq!(sub_50f4f0_timeout(1, 1), Some(100.0));
        assert_eq!(sub_50f4f0_timeout(1, 2), Some(75.0));
        assert_eq!(sub_50f4f0_timeout(2, 0), Some(25.0));
        assert_eq!(sub_50f4f0_timeout(2, 1), Some(10.0));
        assert_eq!(sub_50f4f0_timeout(2, 2), Some(10.0));
        assert_eq!(sub_50f4f0_timeout(3, 0), None);
        assert_eq!(sub_50f4f0_timeout(0, 3), None);
        assert!(sub_50f4f0_gate(true, 300.0, 300.0));
        assert!(!sub_50f4f0_gate(true, 300.000_1, 300.0));
        assert!(!sub_50f4f0_gate(false, 0.0, 300.0));
        for state in 0..=3 {
            assert!(sub_50f4f0_spawns(state));
        }
        assert!(!sub_50f4f0_spawns(4));
        assert!(!sub_50f4f0_spawns(-1));
        assert_eq!(sub_50f3c0_handler(0), Some(0));
        assert_eq!(sub_50f3c0_handler(1), Some(0));
        assert_eq!(sub_50f3c0_handler(2), Some(1));
        assert_eq!(sub_50f3c0_handler(3), Some(1));
        assert_eq!(sub_50f3c0_handler(4), None);
        assert_eq!(sub_50f3c0_handler(-1), None);
    }

    #[test]
    fn sub_524f80_fixed_point_and_wrap_direction() {
        assert_eq!(SUB_524F80_FIXED_SCALE.to_bits(), 0x3780_0000);
        assert_eq!(SUB_524F80_WRAP_COUNT, 1087);
        let scaled = sub_524f80_scale_words([16384, 8192, 4096, 0]);
        assert_eq!(scaled, [1.0, 0.5, 0.25, 0.0]);
        let small = sub_524f80_scale_words([1, 2, 3, 4]);
        for (i, &value) in small.iter().enumerate() {
            let expected = ((4 * (i as i32 + 1)) as f32) / 65536.0;
            assert_eq!(value.to_bits(), expected.to_bits());
        }
        assert_eq!(sub_524f80_wrap_index(1500, 1087, false), 413);
        assert_eq!(sub_524f80_wrap_index(-413, 1087, false), 673);
        assert_eq!(sub_524f80_wrap_index(-1, 1087, false), 1085);
        assert_eq!(sub_524f80_wrap_index(413, 1087, true), 673);
        assert_eq!(sub_524f80_wrap_index(0, 1087, false), 0);
        assert_eq!(sub_524f80_wrap_index(0, 1087, true), 1086);
    }

    #[test]
    fn sub_502370_gravity_rotation_and_basis_transform() {
        assert_eq!(SUB_502370_GRAVITY.to_bits(), 0xc11c_f5c3);
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(sub_502370_gravity(&identity), [0.0, -9.81, 0.0]);
        assert_eq!(
            sub_502370_rotate([1.0, 2.0, 3.0], &identity),
            [1.0, 2.0, 3.0]
        );
        let quarter = [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(
            sub_502370_rotate([1.0, 0.0, 0.0], &quarter),
            [0.0, -1.0, 0.0]
        );
        assert_eq!(sub_502370_gravity(&quarter), [-9.81, 0.0, 0.0]);
        let tilted = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -1.0, 0.0];
        assert_eq!(sub_502370_gravity(&tilted), [0.0, 0.0, -9.81]);
        assert_eq!(sub_502370_rotate([0.0, 1.0, 0.0], &tilted), [0.0, 0.0, 1.0]);
    }

    #[test]
    fn sub_57ca4c_weights_and_dump_inverse_values() {
        assert_eq!(SUB_57CA4C_DECAY.to_bits(), 0x3fe6_6666_6666_6666);
        let weights = sub_57ca4c_weights();
        let expected_bits = [0x3dcc_cccd, 0x3d8f_5c29, 0x3d48_b439, 0x3d0c_7e28];
        for (slot, &bits) in weights.iter().zip(expected_bits.iter()) {
            assert_eq!(slot.to_bits(), bits);
        }
        let inverted = sub_57ca4c_invert(&[0.0, 0.75, 0.0, 0.75]);
        assert_eq!(inverted, [1.0, 0.25, 1.0, 0.25]);
    }

    #[test]
    fn slot_bank_population_sync_and_copy() {
        let mut bytes = [0xaa_u8; 3600];
        let filled = sub_53d740_fill(0, &mut bytes, &[0x11, 0x22, 0x33]);
        assert_eq!(filled, 3);
        assert_eq!(bytes[0], 1);
        assert_eq!(sub_53d740_read_u32(&bytes[4..8]), 0x11);
        assert_eq!(&bytes[8..36], &SUB_53D740_TEMPLATE);
        assert_eq!(bytes[36], 1);
        assert_eq!(sub_53d740_read_u32(&bytes[40..44]), 0x22);
        assert_eq!(bytes[36 * 3], 0);

        let mut both = [0u8; 3600];
        assert_eq!(sub_53d740_fill(1, &mut both, &[7, 8]), 2);
        assert_eq!(both[0], 0);
        assert_eq!(both[1800], 1);
        assert_eq!(sub_53d740_read_u32(&both[1804..1808]), 7);
        assert_eq!(sub_53d740_read_u32(&both[1840..1844]), 8);

        let ids: Vec<u32> = (0..60).collect();
        assert_eq!(sub_53d740_fill(0, &mut both, &ids), 50);
        assert_eq!(both[36 * 49], 1);
        let mut only = [0u8; 3600];
        assert_eq!(sub_53d740_fill(0, &mut only, &ids), 50);
        assert_eq!(sub_53d740_read_u32(&only[36 * 49 + 4..36 * 49 + 8]), 49);
        assert_eq!(only[1800], 0);

        let mut synced = [0u8; 3600];
        sub_53d740_fill(0, &mut synced, &[1, 2, 3]);
        assert!(sub_53d7e0_sync(0, &mut synced, &[2, 3, 4], |id| id == 1));
        let surviving: Vec<u32> = (0..3)
            .filter(|&slot| synced[36 * slot] != 0)
            .map(|slot| sub_53d740_read_u32(&synced[36 * slot + 4..36 * slot + 8]))
            .collect();
        assert_eq!(surviving, vec![4, 2, 3]);
        assert!(!sub_53d7e0_sync(0, &mut synced, &[2, 3, 4], |_| false));

        let (first, second) = sub_53dd40_copy(None, None);
        assert_eq!(first, SUB_53D740_TEMPLATE);
        assert_eq!(second, SUB_53D740_TEMPLATE);
        let (first, second) = sub_53dd40_copy(Some([7u8; 28]), None);
        assert_eq!(first, [7u8; 28]);
        assert_eq!(second, SUB_53D740_TEMPLATE);
    }

    #[test]
    fn sub_5360a0_and_529f00_and_522ad0() {
        let direct = sub_5360a0_route(false);
        assert_eq!(direct.args, [0x5C2EBC, 0x5C2EDC, 0x5C2F1C, 0x5C2EFC]);
        assert_eq!(direct.state_pair, None);
        let indirect = sub_5360a0_route(true);
        assert_eq!(indirect.args, SUB_5360A0_TABLE);
        assert_eq!(indirect.state_pair, Some((0x2BF, 0)));

        assert!(sub_529f00_update_needed(0));
        assert!(sub_529f00_update_needed(1));
        assert!(!sub_529f00_update_needed(2));
        assert_eq!(sub_529f00_bucket(10.0), 80);
        assert_eq!(sub_529f00_bucket(-1.0), 0);
        assert_eq!(sub_529f00_bucket(1000.0), 1599);
        assert_eq!(SUB_529F00_FALLBACK_FLOAT.to_bits(), 0);

        let mut field_496 = 0.0_f32;
        assert!(!sub_522ad0_finish(&mut field_496, 3.5, 15.0));
        assert_eq!(field_496, 3.5);
        assert!(sub_522ad0_finish(&mut field_496, 2.25, 14.999));
        assert_eq!(field_496, 2.25);
        assert_eq!(SUB_522AD0_LOW_LIMIT.to_bits(), 0x402e_0000_0000_0000);
    }

    #[test]
    fn sub_539090_axes_and_attempts() {
        let (a, b) = sub_539090_axes(0.0);
        assert_eq!(a, [1.0, 0.0, 0.0]);
        assert_eq!(b, [0.0, 0.0, 1.0]);
        let (a, b) = sub_539090_axes(0.25);
        assert!(a[0].abs() < 1e-6);
        assert_eq!(a[1], 0.0);
        assert!((a[2] - 1.0).abs() < 1e-6);
        assert!((b[0] - 1.0).abs() < 1e-6);
        assert_eq!(b[1], 0.0);
        assert!(b[2].abs() < 1e-6);

        assert_eq!(sub_539090_attempts(3, |_| true), 3);
        assert_eq!(sub_539090_attempts(3, |made| made < 2), 2);
        assert_eq!(sub_539090_attempts(0, |_| true), 0);
    }

    #[test]
    fn sub_519bc0_pairfinal_state_silences_and_keeps() {
        let mut state = Sub519bc0State::PAIRFINAL;
        assert_eq!(
            sub_519bc0_step(&mut state),
            Sub519bc0Outcome::Silence {
                volume: 4,
                final_state: 1
            }
        );
        assert_eq!(state.counter_8539cc, 4_294_966_809);

        let mut keep = Sub519bc0State {
            field_853a28: 4000,
            counter_8539cc: 10,
            threshold_8539f8: 3840,
            field_7c3d5c: 0,
            mode_7c4bec: 0,
            flag_8287c8: 0,
        };
        assert_eq!(sub_519bc0_step(&mut keep), Sub519bc0Outcome::Keep(4000));
        assert_eq!(keep.counter_8539cc, 9);

        let mut mode_one = Sub519bc0State {
            field_853a28: 10,
            counter_8539cc: 0,
            threshold_8539f8: 3840,
            field_7c3d5c: 0,
            mode_7c4bec: 1,
            flag_8287c8: 0,
        };
        assert_eq!(
            sub_519bc0_step(&mut mode_one),
            Sub519bc0Outcome::Silence {
                volume: 2,
                final_state: 0
            }
        );
        assert_eq!(mode_one.counter_8539cc, u32::MAX);

        let mut suppressed = Sub519bc0State {
            field_853a28: 5000,
            counter_8539cc: 5,
            threshold_8539f8: 3840,
            field_7c3d5c: 1,
            mode_7c4bec: 1,
            flag_8287c8: 0,
        };
        assert_eq!(
            sub_519bc0_step(&mut suppressed),
            Sub519bc0Outcome::Keep(5000)
        );
    }

    #[test]
    fn sub_5063a0_copy_and_54b4f4_attempt_limit() {
        let mut dst = [0.0_f32; 6];
        sub_5063a0_copy(SUB_5063A0_PAIRFINAL_TARGET, &mut dst);
        assert_eq!(dst, SUB_5063A0_PAIRFINAL_TARGET);
        assert_eq!(dst[0].to_bits(), 0x3fa0_0000);
        assert_eq!(dst[1].to_bits(), 0xbf80_0000);
        assert_eq!(dst[2].to_bits(), 0x40f0_0000);
        assert_eq!(
            SUB_5063A0_PAIRFINAL_TARGET[3].to_bits(),
            (-1.0_f32 / 36.0).to_bits()
        );

        let mut counter = 1655;
        assert!(!sub_54b4f4_attempt(&mut counter));
        assert_eq!(counter, 1656);
        let mut counter = 498;
        assert!(sub_54b4f4_attempt(&mut counter));
        assert_eq!(counter, 499);
        assert!(!sub_54b4f4_attempt(&mut counter));
        assert_eq!(counter, 500);
        assert!(!sub_54b4f4_attempt(&mut counter));
        assert_eq!(counter, 501);
    }

    #[test]
    fn sub_522780_allocate_and_fixed_point_interpolation() {
        let mut next = SUB_522780_NEXT_INDEX;
        let nodes = sub_522780_allocate(&mut next, 3, 7, 0x1234);
        assert_eq!(next, 3);
        assert_eq!(nodes.len(), 3);
        assert_eq!(nodes[0].index, 0);
        assert_eq!(nodes[1].index, 1);
        assert_eq!(nodes[2].index, 2);
        assert_eq!(nodes[0].owner, 7);
        assert_eq!(nodes[0].link_122, 0x1234);
        assert_eq!(nodes[0].field_44.to_bits(), 0x3f59_999a);

        assert_eq!(sub_57bdfc_interp(0, 10.0, 20.0), 10.0);
        assert!(near(
            sub_57bdfc_interp(32768, 10.0, 20.0),
            14.999_741_5,
            1e-4
        ));
        assert!(near(sub_57bdfc_interp(65536, 10.0, 20.0), 19.999_483, 1e-4));
        let two = sub_57b9cc_interp(32768, [0.0, 10.0], [100.0, 20.0]);
        assert!(near(two[0], 49.997_414, 1e-3));
        assert!(near(two[1], 14.999_741_5, 1e-4));
        assert_eq!(sub_57b9cc_interp(0, [3.0, 4.0], [8.0, 9.0]), [3.0, 4.0]);
        assert_eq!(sub_57bedc_interp(0, 5.0, 25.0), 5.0);
        assert!(near(
            sub_57bedc_interp(32768, 5.0, 25.0),
            14.999_482_9,
            1e-4
        ));
        assert_eq!(
            sub_57bedc_interp(0, 5.0, 25.0),
            sub_57bdfc_interp(0, 5.0, 25.0)
        );
    }

    #[test]
    fn sub_567da0_note_modes_and_dump_table_entry() {
        assert_eq!(SUB_567DA0_RATIO.to_bits(), 0x3980_0000);
        assert_eq!(SUB_567DA0_FIXED_ONE.to_bits(), 0x40f0_0000_0000_0000);
        assert_eq!(SUB_567DA0_SAMPLE_RATE, 22050);
        assert_eq!(SUB_567DA0_NOTE0_WORD, 22050);
        assert_eq!(SUB_567DA0_NOTE0_MODE, 2);
        assert_eq!(sub_567da0_note(2, 22050, 4096, 22050), Ok(65536));
        assert_eq!(sub_567da0_note(0, 22050, 4096, 22050), Ok(65536));
        assert_eq!(sub_567da0_note(3, 22050, 4096, 22050), Ok(22050));
        assert_eq!(sub_567da0_note(4, 22050, 4096, 22050), Err(-7));
        assert_eq!(sub_567da0_note(2, 1, 4096, 22050), Ok(2));
        assert_eq!(sub_567da0_note(2, 1, -4096, 22050), Ok(-2));
    }

    #[test]
    fn sub_527bc0_scale_and_gating() {
        assert_eq!(SUB_527BC0_RAND_SCALE.to_bits(), 0x3fe8_0000_0000_0000);
        assert_eq!(SUB_527BC0_RAND_BIAS.to_bits(), 0x3fd0_0000_0000_0000);
        assert!(!sub_527bc0_nonzero(&[-0.0, 0.0, 0.0]));
        assert!(sub_527bc0_nonzero(&[0.0, 1e-30, 0.0]));
        assert!(sub_527bc0_nonzero(&[f32::NAN, 0.0, 0.0]));
        assert_eq!(sub_527bc0_scale(0.0), 0.25);
        assert_eq!(sub_527bc0_scale(1.0), 1.0);
        assert_eq!(sub_527bc0_scale(0.5), 0.625);
    }

    #[test]
    fn sub_52c020_state_machine() {
        assert_eq!(sub_52c020_probe(0), Some(Sub52c020Probe::Bca0));
        assert_eq!(sub_52c020_probe(1), Some(Sub52c020Probe::Bca0));
        assert_eq!(sub_52c020_probe(4), Some(Sub52c020Probe::Bca0));
        assert_eq!(sub_52c020_probe(2), Some(Sub52c020Probe::Bbd0));
        assert_eq!(sub_52c020_probe(3), Some(Sub52c020Probe::Bd50));
        assert_eq!(sub_52c020_probe(7), None);

        let mut state = Sub52c020State::PAIRFINAL;
        assert_eq!(sub_52c020_step(&mut state, 0), None);
        assert_eq!(state.field_853b1c, 0);
        assert_eq!(
            sub_52c020_step(&mut state, 1),
            Some(Sub52c020Actions {
                called_52bae0: true,
                cleared_853b38: true
            })
        );
        assert_eq!((state.field_853b1c, state.field_853b38), (1, 0));
        assert_eq!(sub_52c020_step(&mut state, 1), None);

        let mut mode3 = Sub52c020State {
            field_853b1c: 0,
            mode_7c4bf4: 3,
            byte_7c4cb3: 1,
            tick_853b5c: 559,
            gate_853b60: 0,
            flag_7c4be4: 1,
            field_853b38: 2,
        };
        assert_eq!(
            sub_52c020_step(&mut mode3, 1),
            Some(Sub52c020Actions {
                called_52bae0: false,
                cleared_853b38: false
            })
        );
        assert_eq!((mode3.field_853b1c, mode3.field_853b38), (1, 2));

        let mut mode3_gate = Sub52c020State {
            field_853b1c: 0,
            mode_7c4bf4: 3,
            byte_7c4cb3: 1,
            tick_853b5c: 559,
            gate_853b60: 600,
            flag_7c4be4: 1,
            field_853b38: 2,
        };
        assert_eq!(
            sub_52c020_step(&mut mode3_gate, 1),
            Some(Sub52c020Actions {
                called_52bae0: true,
                cleared_853b38: false
            })
        );

        let mut no_probe = Sub52c020State {
            field_853b1c: 0,
            mode_7c4bf4: 9,
            byte_7c4cb3: 0,
            tick_853b5c: 559,
            gate_853b60: 0,
            flag_7c4be4: 0,
            field_853b38: 2,
        };
        assert_eq!(sub_52c020_step(&mut no_probe, 1), None);
        assert_eq!(no_probe.field_853b1c, 0);
    }

    #[test]
    fn sub_52bae0_update_normalises_racers() {
        let racer = |field_504: i8, field_684: i32| Sub52bae0Racer {
            field_504,
            field_684,
        };
        let mut first = [racer(0, 0), racer(-1, 0), racer(1, 3), racer(2, 5)];
        let mut second = [racer(0, 3), racer(0, 1)];
        let mut reset_calls = 0usize;
        let visited = sub_52bae0_update(9, &mut first, &mut second, |_| reset_calls += 1);
        assert_eq!(visited, 2);
        assert_eq!(reset_calls, 1);
        assert_eq!(first[0].field_684, 1);
        assert_eq!(first[1].field_684, 9);
        assert_eq!(first[2].field_684, 3);
        assert_eq!(first[3].field_684, 5);
        assert_eq!(second[0].field_684, 3);
        assert_eq!(second[1].field_684, 9);

        let mut first = [racer(0, 2)];
        let mut second = [racer(0, 0)];
        let mut reset_calls = 0usize;
        let visited = sub_52bae0_update(9, &mut first, &mut second, |_| reset_calls += 1);
        assert_eq!(visited, 1);
        assert_eq!(reset_calls, 1);
        assert_eq!(first[0].field_684, 2);
        assert_eq!(second[0].field_684, 3);
    }

    #[test]
    fn sub_534f80_dispatch_and_audio_switches() {
        assert_eq!(sub_534f80_dispatch(0, b'x'), Ok(Some(Sub534f80Step::Three)));
        assert_eq!(sub_534f80_dispatch(0, b'{'), Ok(Some(Sub534f80Step::Three)));
        assert_eq!(sub_534f80_dispatch(0, b'~'), Ok(Some(Sub534f80Step::Three)));
        assert_eq!(sub_534f80_dispatch(0, b'}'), Ok(Some(Sub534f80Step::Seven)));
        assert_eq!(sub_534f80_dispatch(0, b'a'), Err(()));
        assert_eq!(sub_534f80_dispatch(1, b'x'), Ok(None));

        assert_eq!(sub_515f80_handler(0), Some(0));
        assert_eq!(sub_515f80_handler(1), Some(1));
        assert_eq!(sub_515f80_handler(2), Some(2));
        assert_eq!(sub_515f80_handler(3), None);
        assert!(!sub_515f80_resets(0));
        assert!(sub_515f80_resets(1));

        assert_eq!(sub_580560_select(0), Sub580560Sink::EngineLog);
        assert_eq!(sub_580560_select(2), Sub580560Sink::Printf);
        assert_eq!(sub_580560_select(3), Sub580560Sink::DebugString);
        assert_eq!(sub_580560_select(1), Sub580560Sink::None);
        assert_eq!(sub_580560_select(-1), Sub580560Sink::None);
    }

    #[test]
    fn sub_567e60_and_sub_516bc0_packet() {
        assert_eq!(sub_567e60_dispatch(3), Sub567e60Branch::Table9e6da8);
        assert_eq!(sub_567e60_dispatch(1), Sub567e60Branch::Mix57c7f0);
        assert_eq!(sub_567e60_dispatch(0), Sub567e60Branch::Ramp57c980);
        assert_eq!(sub_567e60_dispatch(2), Sub567e60Branch::Ramp57c980);
        assert_eq!(sub_567e60_dispatch(7), Sub567e60Branch::Default);
        let note0: [u8; 16] = [
            0x22, 0x56, 0x10, 0x02, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xc8, 0x44,
            0x00, 0x00,
        ];
        assert_eq!(note0[5], SUB_567E60_NOTE0_MODE);
        assert_eq!(sub_567e60_mix_args(&note0), (0, 0));
        assert_eq!(u16::from_le_bytes([note0[0], note0[1]]), 22050);

        let out = sub_516bc0_encode(&Sub516bc0Config::PAIRFINAL);
        let mut expected = [0u8; 40];
        expected[0] = 4;
        expected[4] = 4;
        expected[5] = 2;
        expected[6] = 1;
        expected[8] = 7;
        assert_eq!(out.bytes, expected);
        assert_eq!(out.dword_7c4d04, 1);
        assert_eq!(out.dword_7c4d10, 0);
        assert_eq!(out.dword_7c4d0c, 0);
        assert_eq!(out.dword_7c4d00, 7);

        let mut cfg = Sub516bc0Config::PAIRFINAL;
        cfg.dword_7c4cf4 = 1;
        cfg.dword_7c4cfc = 1;
        cfg.dword_7c4cf8 = 1;
        cfg.dword_7c4cf0 = 1;
        cfg.dword_7c4d3c = 1;
        cfg.dword_8527c4 = 1;
        cfg.dword_7c4c9c = 5;
        cfg.dword_7c4d38 = 1;
        cfg.dword_7c4bf4 = 9;
        cfg.dword_7c4ce4 = 8;
        cfg.dword_7c4cec = 7;
        let out = sub_516bc0_encode(&cfg);
        assert_eq!(out.bytes[0], 4);
        assert_eq!(out.bytes[1], 0x7e);
        assert_eq!(out.bytes[2], 9);
        assert_eq!(out.bytes[3], 8);
        assert_eq!(out.bytes[4], 1);
        assert_eq!(out.bytes[5], 7);
        assert_eq!(out.bytes[6], 2);
        assert_eq!(out.bytes[16], 5);
        assert_eq!(out.dword_7c4d04, 2);
        assert_eq!(out.dword_7c4d10, 2);
        for (selector, expected_04) in [(2, 3), (3, 4), (0, 1)] {
            cfg.dword_7c4d38 = selector;
            assert_eq!(sub_516bc0_encode(&cfg).dword_7c4d04, expected_04);
        }
    }

    #[test]
    fn sub_57c5f4_format_scaling_and_volume() {
        assert_eq!(sub_57c5f4_format(0x000d), Ok((16, 1)));
        assert_eq!(sub_57c5f4_format(0x000e), Ok((16, 2)));
        assert_eq!(sub_57c5f4_format(0x0009), Ok((8, 1)));
        assert_eq!(sub_57c5f4_format(0x000a), Ok((8, 2)));
        assert_eq!(sub_57c5f4_format(0x0001), Ok((16, 1)));
        assert_eq!(sub_57c5f4_format(0x0002), Ok((16, 2)));
        assert_eq!(sub_57c5f4_format(0x0011), Ok((16, 1)));
        assert_eq!(sub_57c5f4_format(0x0008), Err(-7));
        assert_eq!(sub_57c5f4_format(0x000c), Err(-7));
        assert_eq!(sub_57c5f4_format(0x0010), Err(-7));
        assert_eq!(sub_57c5f4_format(0x0005), Err(-15));
        assert_eq!(sub_57c5f4_format(0x0000), Err(-7));
        assert_eq!(sub_57c5f4_format(0x0004), Err(-15));
        assert_eq!(sub_57c5f4_scaled(4096, 22050), 65536);
        assert_eq!(sub_57c5f4_scaled(1, 22050), 16);
        assert_eq!(sub_57c5f4_scaled(4096, 1), 2);
        assert_eq!(sub_57c5f4_volume(37, 0), 37);
        assert_eq!(sub_57c5f4_volume(-5, 0), 0);
        assert_eq!(sub_57c5f4_volume(101, 0), 100);
        assert_eq!(sub_57c5f4_volume(37, 5), 42);
        assert_eq!(sub_57c5f4_volume(99, 5), 100);
    }

    #[test]
    fn sub_56bee0_tags_and_sub_51d380_events() {
        assert_eq!(sub_56bee0_dispatch(42), Sub56bee0Branch::Asterisk);
        assert_eq!(sub_56bee0_dispatch(b'$'), Sub56bee0Branch::Str577ae0);
        assert_eq!(sub_56bee0_dispatch(b')'), Sub56bee0Branch::Str56bbc0);
        assert_eq!(sub_56bee0_dispatch(b'-'), Sub56bee0Branch::Str56bb50);
        assert_eq!(sub_56bee0_dispatch(b','), Sub56bee0Branch::Str56bd50);
        assert_eq!(sub_56bee0_dispatch(b'.'), Sub56bee0Branch::Str56bcd0);
        assert_eq!(sub_56bee0_dispatch(b'"'), Sub56bee0Branch::Str5779e0);
        assert_eq!(sub_56bee0_dispatch(b'#'), Sub56bee0Branch::Hex);
        assert_eq!(sub_56bee0_dispatch(b'?'), Sub56bee0Branch::Unchanged);
        assert_eq!(sub_56bee0_dispatch(0), Sub56bee0Branch::Unchanged);

        assert_eq!(sub_51d380_dispatch(0, true), Sub51d380Action::Capture);
        assert_eq!(sub_51d380_dispatch(0, false), Sub51d380Action::ReusePointer);
        assert_eq!(sub_51d380_dispatch(1, true), Sub51d380Action::SetBusy458);
        assert_eq!(sub_51d380_dispatch(1, false), Sub51d380Action::SetMode(9));
        assert_eq!(sub_51d380_dispatch(2, true), Sub51d380Action::SetMode(10));
        assert_eq!(sub_51d380_dispatch(2, false), Sub51d380Action::SetMode(10));
        assert_eq!(sub_51d380_dispatch(3, true), Sub51d380Action::SlotError(11));
        assert_eq!(sub_51d380_dispatch(3, false), Sub51d380Action::SetMode(11));
        assert_eq!(sub_51d380_dispatch(4, true), Sub51d380Action::None);
    }

    #[test]
    fn sub_588bf4_header_and_cumulative_ramp() {
        assert_eq!(SUB_588BF4_RATE_STEP.to_bits(), 0x4020_0000_0000_0000);
        assert_eq!(sub_588bf4_width(0), 32);
        assert_eq!(sub_588bf4_width(15), 17);
        assert_eq!(sub_588bf4_rate(0).to_bits(), 0x4100_0000);
        assert_eq!(sub_588bf4_rate(3).to_bits(), 0x4200_0000);
        assert_eq!(sub_588bf4_ramp_factor(0).to_bits(), 0x3ff0_a3d7_0a3d_70a4);
        assert_eq!(sub_588bf4_ramp_factor(200).to_bits(), 0x3ff3_d70a_3d70_a3d7);
        let ramp = sub_588bf4_ramp(8.0, 0);
        assert_eq!(SUB_588BF4_RAMP_FLOATS, 63);
        assert_eq!(ramp.len(), 63);
        assert!(near(ramp[0], 8.32, 1e-6));
        assert!(near(ramp[1], 8.652_8, 1e-5));
        assert!(near(ramp[2], 8.998_912, 1e-4));
        assert!(near(ramp[3], 9.358_869, 1e-3));
        assert_eq!(ramp[0], f32::from_bits(0x4105_1eb8));
        assert_eq!(SUB_588BF4_ZERO_FIRST, 12);
        assert_eq!(SUB_588BF4_ZERO_LAST, 323);
    }

    #[test]
    fn sub_52c270_format_splits_6000_unit_minutes_and_hundredths() {
        assert_eq!(SUB_52C270_TICK_SCALE.to_bits(), 0x3ff9_0000_0000_0000);
        assert_eq!(SUB_52C270_SEPARATORS, [b':', b'.']);
        assert_eq!(sub_52c270_format(0), "0:00.00");
        assert_eq!(sub_52c270_format(640), "0:10.00");
        assert_eq!(sub_52c270_format(3840), "1:00.00");
        assert_eq!(sub_52c270_format(6000), "1:33.75");
        assert_eq!(sub_52c270_format(7680), "2:00.00");
    }
}
