//! Retail 4.50 alignment batch 209 (`0x00480000..0x00500000`).
//!
//! Every item below is a deterministic Rust restatement of one Hex-Rays body
//! from `re/decompiled/all/*.c` for an entry that was still `untouched`,
//! non-library, non-thunk and `decompiled_ok` in
//! `docs/data/function_inventory.json` when this batch started. Constants
//! quoted as "pairfinal" were read from the `pairfinal.full.bin` memory
//! snapshot at the original virtual address. Tests assert integer/float bit
//! patterns, thresholds, offsets, loop bounds and colour values numerically;
//! no rendered image, MAE or SSIM signal is involved. Functions whose body
//! depends on engine callbacks that this standalone module cannot reproduce
//! are marked `partial` in the ledger and model only their numeric kernel.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Small state transitions / wrapper sequencing
// ---------------------------------------------------------------------------

/// `sub_48E2B0` (0x0048E2B0): audio segment tick teardown.
///
/// Calls `sub_5261D0`, then `sub_52AD90`, stores the common register value in
/// four globals (`dword_728CE0/CD4/CD8/CDC`) and returns 0.
pub fn sub_48e2b0(reset_value: i32, events: &mut Vec<&'static str>) -> [i32; 4] {
    events.push("sub_5261D0");
    events.push("sub_52AD90");
    [reset_value; 4]
}

/// `sub_492690` (0x00492690): preload `count` sound records.
///
/// `sub_492620` runs once; the do/while then advances the table pointer by
/// four bytes and calls `sub_492490` + `sub_4925B0` for every entry. The
/// return value is the last `sub_4925B0` result.
pub fn sub_492690(
    count: usize,
    mut make: impl FnMut(usize) -> i32,
    mut emit: impl FnMut(i64, &'static str),
) -> i32 {
    emit(-1, "sub_492620");
    let mut last = 0;
    for i in 0..count {
        last = make(i);
        emit(i as i64, "sub_4925B0");
    }
    last
}

/// `sub_49A5F0` (0x0049A5F0): close and release the records table.
///
/// Only runs when `flag != 0`: builds `"%srecords.dat"`, optionally chmods the
/// mounted path, flushes (`sub_551720`) and releases handle 0. The original
/// stores the helper's return value in the flag; the numeric evidence here is
/// the path suffix, the mounted gate and the 0 handle.
pub fn sub_49a5f0(
    flag: i32,
    base: &str,
    mounted: bool,
) -> (i32, Option<String>, Vec<&'static str>) {
    if flag == 0 {
        return (0, None, Vec::new());
    }
    let mut events = vec!["sub_4FC9D0", "sprintf:%srecords.dat"];
    if mounted {
        events.push("sub_547DE0!=0");
        events.push("chmod");
    }
    events.push("sub_551720");
    events.push("sub_545B30:0");
    (0, Some(format!("{base}records.dat")), events)
}

/// `sub_49A510` (0x0049A510): open or create the 468620-byte records table.
///
/// The first dword must be 37. A mismatching live header is released and the
/// table is allocated/zeroed. `dword_72B3E8 = base + 10112` and
/// `dword_72B3EC = base + 4` are the two derived pointers.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordsOpen {
    pub flag: i32,
    pub header: Option<i32>,
    pub record_bytes: usize,
    pub derived: (usize, usize),
    pub events: Vec<&'static str>,
}

pub fn sub_49a510(flag: i32, base: &str, mounted: bool, live_header: Option<i32>) -> RecordsOpen {
    let mut events = Vec::new();
    let _ = base;
    if flag != 0 {
        return RecordsOpen {
            flag,
            header: live_header,
            record_bytes: 0,
            derived: (0, 0),
            events,
        };
    }
    events.push("sub_4FC9D0");
    events.push("sprintf:%srecords.dat");
    let mut current = live_header;
    if mounted {
        events.push("sub_547DE0!=0");
        if let Some(v) = live_header {
            events.push("read_header");
            if v != 37 {
                events.push("sub_545B30:header");
                current = None;
            }
        }
    }
    if current.is_none() {
        events.push("sub_545990:468620");
        events.push("sub_547C8C:468620");
        events.push("write_header:37");
        current = Some(37);
    }
    RecordsOpen {
        flag: 0,
        header: current,
        record_bytes: 468_620,
        derived: (10_112, 4),
        events,
    }
}

/// `sub_4D5B60` (0x004D5B60): build the 16-point screen-space quad strip.
///
/// `sub_4CEED0(4, ...)` supplies `[v1,v2,v3,v4]`. The margins are pairfinal
/// `flt_599A6B = 0.0078125` (screen width) and `flt_599A6F = 0.0062500001`
/// (screen height); pairfinal `flt_599A73 = 2.0` and
/// `flt_7CB088 = flt_7CB08C = 4.5` are the double margin and the gap.
#[derive(Debug, Clone, PartialEq)]
pub struct ScreenQuadStrip {
    pub points: [[f32; 2]; 16],
    pub secondary: [[f32; 2]; 16],
    pub draw_args: (u32, u32),
}

pub fn sub_4d5b60(
    active: bool,
    screen_w: f32,
    screen_h: f32,
    rect: [f32; 4],
) -> Option<ScreenQuadStrip> {
    if !active {
        return None;
    }
    let margin_x = screen_w * 0.007_812_5f32;
    let margin_y = screen_h * 0.006_250_000_093_132_257_f32;
    let gap = 4.5f32;
    let x0 = (rect[1] - margin_x) as i32 as f32;
    let y0 = (rect[0] - margin_y) as i32 as f32;
    let width = (rect[3] - rect[1] + margin_x * 2.0 + gap) as i32 as f32;
    let height = (rect[2] - rect[0] + margin_y * 2.0 + gap) as i32 as f32;
    let xa = x0 + margin_x;
    let ya = y0 + margin_y;
    let xb = x0 + width;
    let yb = y0 + height;
    let points = [
        [x0, y0],
        [xa, y0],
        [xa, ya],
        [x0, ya],
        [xb - margin_x, y0],
        [xb, y0],
        [xb, ya],
        [xb - margin_x, ya],
        [xb - margin_x, yb - margin_y],
        [xb, yb - margin_y],
        [xb, yb],
        [xb - margin_x, yb],
        [x0, yb - margin_y],
        [xa, yb - margin_y],
        [xa, yb],
        [x0, yb],
    ];
    const ORDER: [usize; 16] = [1, 4, 7, 2, 13, 8, 11, 14, 3, 2, 13, 12, 7, 6, 9, 8];
    let mut secondary = [[0.0f32; 2]; 16];
    for (dst, &src) in secondary.iter_mut().zip(ORDER.iter()) {
        *dst = points[src];
    }
    Some(ScreenQuadStrip {
        points,
        secondary,
        draw_args: (4, 4),
    })
}

/// `sub_4B19A0` (0x004B19A0): build a dump filename in place.
///
/// Copies the extension after the last path separator; a mounted game uses
/// `qfs` through `sub_553B30`, otherwise `fsh` through `sub_548540`. Then it
/// formats `"%04d"` for five indices and calls `sub_5334F0(3)` each time.
pub fn sub_4b19a0(path: &str, mounted: bool) -> (String, Vec<String>) {
    let ext = if mounted { "qfs" } else { "fsh" };
    let replaced = match path.rfind('.') {
        Some(dot) => format!("{}.{ext}", &path[..dot]),
        None => format!("{path}.{ext}"),
    };
    let mut events = vec![if mounted {
        "sub_553B30".to_string()
    } else {
        "sub_548540".to_string()
    }];
    for i in 0..5 {
        events.push(format!("sprintf:{i:04}"));
        events.push("sub_5334F0:3".to_string());
    }
    (replaced, events)
}

// ---------------------------------------------------------------------------
// Pure numeric kernels
// ---------------------------------------------------------------------------

/// `sub_4CD190` (0x004CD190): screen-quad bounds classification.
///
/// Four corner points share the pairfinal rectangle `x = 0/3840`,
/// `y = 120/2040`; the clip limits are `x = [0, 3840]`, `y = [120, 2040]` and
/// `w = 1.0`. `1.0f32.to_bits() <= 0x3a2ec33e` is false, so the value reads
/// as 1.0; the guard threshold `0x3a2ec33e` is 0.00066666666. Flags are
/// `1/2` for x-outside, `8/4` for y-outside and `16` for disabled
/// classification.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClipLimits {
    pub x_min: f32,
    pub x_max: f32,
    pub y_min: f32,
    pub y_max: f32,
    pub w: f32,
}

impl ClipLimits {
    pub const PAIRFINAL: Self = Self {
        x_min: 0.0,
        x_max: 3840.0,
        y_min: 120.0,
        y_max: 2040.0,
        w: 1.0,
    };
}

pub fn clip_code(x: f32, y: f32, limits: &ClipLimits) -> u8 {
    if limits.w.to_bits() <= 976_143_166 {
        return 16;
    }
    let mut code = 0u8;
    if y < 0.0 || y < limits.y_min {
        code = 8;
    } else if y > limits.y_max {
        code = 4;
    }
    if x < 0.0 || x < limits.x_min {
        code |= 1;
    } else if x > limits.x_max {
        code |= 2;
    }
    code
}

pub fn sub_4cd190(x_min: f32, y_min: f32, x_max: f32, y_max: f32, limits: &ClipLimits) -> [u8; 4] {
    [
        clip_code(x_min, y_min, limits),
        clip_code(x_max, y_min, limits),
        clip_code(x_max, y_max, limits),
        clip_code(x_min, y_max, limits),
    ]
}

/// `sub_4C0960` (0x004C0960): brake input force kernel.
///
/// Every constant is from the decompiled body / pairfinal:
/// `flt_598C18 = 0.125`, `flt_598C20 = 10000.0`, `dword_676140 = 0.0125`,
/// `flt_598C24 = -10000.0`, `flt_598C28 = -0.03`, `flt_598C2C = 128.0`,
/// `flt_598C30 = 14000.0`, `dword_6813BC = 1164`. The result is the 12-entry
/// force table passed to `sub_46EB20`; `v10` is zeroed when
/// `dword_6813BC < dword_741D6C`.
#[derive(Debug, Clone, Copy)]
pub struct BrakeForceInput {
    pub base: f32,
    pub alt_base: Option<f32>,
    pub side_left: f32,
    pub side_right: f32,
    pub pedal_11: i32,
    pub pedal_21: i32,
    pub wheelbase_sum: f32,
    pub clock: i32,
    pub timeout: i32,
    pub flags2: bool,
    pub callback_default: i32,
}

impl Default for BrakeForceInput {
    fn default() -> Self {
        Self {
            base: 0.0,
            alt_base: None,
            side_left: 0.0,
            side_right: 0.0,
            pedal_11: 0,
            pedal_21: 0,
            wheelbase_sum: 0.0,
            clock: 1164,
            timeout: 0,
            flags2: false,
            callback_default: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrakeForceOutput {
    pub longitudinal: i32,
    pub vertical: i32,
    pub values: [i32; 12],
    pub callback_v10: i32,
}

pub fn sub_4c0960(input: &BrakeForceInput) -> BrakeForceOutput {
    let v16 = input.alt_base.unwrap_or(input.base);
    let mut v15 = -v16;
    v15 = 10_000.0f32 / 0.0125f32 * v15;
    let raw = v15;
    let v15 = if (raw.to_bits() as i32) <= 1_176_256_512 {
        if raw < -10_000.0 {
            -10_000.0
        } else {
            raw
        }
    } else {
        10_000.0
    };
    let mut v13 = v15 as i32;
    let v20_base = v15 as i32;
    let v14 = 32i32.wrapping_mul(v15 as i32);
    if v14 != 0 {
        let mut v18 = (v14 as f64 * -0.029_999_999_329_447_746 + 128.0) as f32;
        if v18 < 20.0 {
            v18 = 20.0;
        }
        let v19 = v18 as i32 - 1;
        let v17 = input.side_left;
        if v17 != 0.0 {
            let rem = input.clock.rem_euclid(v19);
            v13 += (rem as f64 * (v17 * 14_000.0f32) as f64 / v18 as f64) as i32;
        }
        let v17 = input.side_right;
        if v17 != 0.0 {
            let rem = (input.clock + 64).rem_euclid(v19);
            v13 -= (rem as f64 * (v17 * 14_000.0f32) as f64 / v18 as f64) as i32;
        }
    }
    let mut v20 = v20_base.abs();
    if v20 >= 250 {
        if v20 > 10_000 {
            v20 = 10_000;
        }
    } else {
        v20 = 250;
    }
    let v6 = (input.wheelbase_sum as f64) * 10_000.0f64;
    v20 = ((v20 as f64) - v6) as i32;
    if v20 < -10_000 {
        v20 = -10_000;
    }
    let mut callback_v10 = input.callback_default;
    if input.clock < input.timeout {
        callback_v10 = 0;
    }
    if input.flags2 {
        if (v13 > 0) == (input.pedal_11 > 0) {
            v13 += input.pedal_11 / 2;
        }
        if (v20 > 0) == (input.pedal_21 > 0) {
            v20 += input.pedal_21 / 2;
        }
    }
    BrakeForceOutput {
        longitudinal: v13,
        vertical: v20,
        values: [
            v13,
            v20,
            v20,
            v20,
            v20,
            0,
            input.pedal_11,
            input.pedal_21,
            input.pedal_21,
            input.pedal_21,
            input.pedal_21,
            0,
        ],
        callback_v10,
    }
}

/// `sub_4C0CB0` (0x004C0CB0): throttle/handling force kernel.
///
/// Pairfinal constants: `flt_598C34 = 10000.0`, `flt_598C38 = -0.03`,
/// `flt_598C3C = 128.0`, `flt_598C40 = 7000.0`, `dword_6813BC = 1164`.
/// The switch mirrors `dword_741D68` cases 2/5/13, 3, 6, 8 and 9/15.
#[derive(Debug, Clone, Copy)]
pub struct ThrottleForceInput {
    pub switch_mode: i32,
    pub assist_enabled: bool,
    pub steer_a3: f64,
    pub drag_sum: f32,
    pub bias_bits: u8,
    pub side_a: f32,
    pub side_b: f32,
    pub mode224: i32,
    pub clock: i32,
    pub timeout: i32,
    pub flags2: bool,
    pub bias_13: i32,
    pub bias_14: i32,
}

impl Default for ThrottleForceInput {
    fn default() -> Self {
        Self {
            switch_mode: 0,
            assist_enabled: false,
            steer_a3: 0.0,
            drag_sum: 0.0,
            bias_bits: 0,
            side_a: 0.0,
            side_b: 0.0,
            mode224: 0,
            clock: 1164,
            timeout: 0,
            flags2: false,
            bias_13: 0,
            bias_14: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThrottleForceOutput {
    pub steer: i32,
    pub vertical: i32,
    pub values: [i32; 12],
    pub callback_v15: i32,
}

pub fn sub_4c0cb0(input: &ThrottleForceInput) -> ThrottleForceOutput {
    let v13 = 0i32;
    let v14 = 0i32;
    let mut v15 = 100i32;
    let mut v17 = 10_000i32;
    match input.switch_mode {
        2 | 5 | 13 => {
            v17 -= 2000;
            if v17 < 0 {
                v17 = 0;
            }
        }
        3 => {
            v17 -= 1000;
            if v17 < 0 {
                v17 = 0;
            }
        }
        6 => v17 -= 1000,
        8 => v17 = -(v17 - 2500),
        9 | 15 => v17 = -(v17 - 2000),
        _ => {}
    }
    if input.assist_enabled {
        v17 += if v17 >= 0 { -1500 } else { 1500 };
    }
    let v19 = 32i32.wrapping_mul(input.steer_a3 as i32);
    if v17 >= 0 {
        v17 -= v19;
    } else {
        v17 += v19;
    }
    let v9 = input.drag_sum as f64 * 10_000.0f64;
    v17 = ((v17 as f64) - v9) as i32;
    let mut v18 = 0i32;
    if (input.bias_bits & 3) != 0 && input.bias_bits != 3 {
        v18 = if (input.bias_bits & 1) != 0 {
            -10_000
        } else {
            10_000
        };
    }
    if v19 != 0 {
        let mut v21 = (v19 as f64 * -0.029_999_999_329_447_746 + 128.0) as f32;
        if v21 < 20.0 {
            v21 = 20.0;
        }
        let v22 = v21 as i32 - 1;
        if input.side_a != 0.0 {
            let rem = input.clock.rem_euclid(v22);
            v18 += (rem as f64 * (input.side_a * 7000.0f32) as f64 / v21 as f64) as i32;
        }
        if input.side_b != 0.0 {
            let rem = (input.clock + 64).rem_euclid(v22);
            v18 -= (rem as f64 * (input.side_b * 7000.0f32) as f64 / v21 as f64) as i32;
        }
    }
    if input.mode224 == 1 {
        v17 -= 1000;
    } else if input.mode224 == 2 {
        v17 -= 1000;
        if v17 > 0 {
            v17 = -v17;
        }
    }
    v17 = v17.clamp(-10_000, 10_000);
    if input.clock < input.timeout {
        v15 = 0;
    }
    if input.flags2 {
        if (v18 > 0) == (input.bias_13 > 0) {
            v18 += input.bias_13 / 2;
        }
        if (v17 > 0) == (input.bias_14 > 0) {
            v17 += input.bias_14 / 2;
        }
    }
    ThrottleForceOutput {
        steer: v17,
        vertical: v18,
        values: [v18, v17, v17, v17, v17, 0, v13, v14, v14, v14, v14, 0],
        callback_v15: v15,
    }
}

/// `sub_4B7E20` (0x004B7E20): timeout/transition flags for a menu row.
///
/// The normal reveal delay is `128`; a selected row of kind 8 gets `640` when
/// `id - 5` resolves and the two lookups agree. When `delay + timer < clock`,
/// the timer is refreshed and the row kind (1,2,3,5,8,9,10,11,12,13) is
/// compared with the selected id; a difference sets flag 259. Finally
/// `261 && 259 && !260` promotes 259 into 260 and sets `[ptr264 + 408] = 1`.
#[derive(Debug, Clone, PartialEq)]
pub struct MenuTimeoutState {
    pub kind: i32,
    pub id: i32,
    pub timer: i32,
    pub flag259: bool,
    pub flag260: bool,
    pub flag261: bool,
    pub flag408: bool,
}

pub struct MenuTimeoutEnv {
    pub clock: i32,
    /// Selected ids indexed like the original globals: 1, 2, 5, 8, 9, 10, 12,
    /// 13; slot 11 is the result of `sub_4B7130`.
    pub selected: [i32; 14],
    pub count8: i32,
    pub lookup8_same: bool,
    pub lookup8_usable: bool,
}

pub fn sub_4b7e20(st: &mut MenuTimeoutState, env: &MenuTimeoutEnv) -> i32 {
    let mut delay = 128i32;
    if st.kind == 8 && env.selected[8] != 0 && env.selected[8] < 5 {
        let idx = st.id - 5;
        if idx >= 0 && env.count8 > idx && env.lookup8_same && env.lookup8_usable {
            delay = 640;
        }
    }
    if delay + st.timer < env.clock {
        st.timer = env.clock;
        let trigger = match st.kind {
            1 => env.selected[1] != st.id && !st.flag260,
            2 => env.selected[2] != st.id && !st.flag260,
            3 => !st.flag260 && !st.flag259,
            5 => env.selected[5] != st.id && !st.flag260,
            8 => env.selected[8] != st.id && !st.flag260,
            9 => env.selected[9] != st.id && !st.flag260,
            10 => env.selected[10] != st.id && !st.flag260,
            11 => env.selected[11] != st.id && !st.flag260,
            12 => env.selected[12] != st.id && !st.flag260,
            13 => env.selected[13] != st.id && !st.flag260,
            _ => false,
        };
        if trigger {
            st.flag259 = true;
        }
    }
    if st.flag261 && st.flag259 && !st.flag260 {
        st.flag259 = false;
        st.flag260 = true;
        st.flag408 = true;
    }
    delay
}

/// `sub_4AB6C0` (0x004AB6C0): player tag text/colour decision.
///
/// The two-character tag is `hi` when `a2 != 0`, otherwise `nm`; `word_122`
/// then selects `ki` (1), `hs` (2), `ti` (0 or 3+). Colour is
/// `(flags8 & 1 ? 102 : 255) << 24 | 0xFFFFFF`. `byte_118 == 0xFF` returns the
/// fill colour `0x60010101`; otherwise a present id formats `"A%02d"` with the
/// id clamped to 3 and sets the icon bit when `id > 2` or colour != 255.
#[derive(Debug, Clone, PartialEq)]
pub struct TagUiState {
    pub flags8: u8,
    pub byte118: u8,
    pub word122: u16,
    pub word12: u16,
    pub word14: u16,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TagUiOutput {
    pub text: String,
    pub color: u32,
    pub icon: bool,
    pub icon_pos: (i16, i16),
    pub early_fill: bool,
}

pub fn sub_4ab6c0(st: &TagUiState, is_hi: bool) -> TagUiOutput {
    let pos = (
        (st.word12 as i32 + 54) as i16,
        (st.word14 as i32 - 24) as i16,
    );
    if st.byte118 == 0xFF {
        return TagUiOutput {
            text: String::new(),
            color: 0x6001_0101,
            icon: false,
            icon_pos: pos,
            early_fill: true,
        };
    }
    let text = match st.word122 {
        1 => "ki".to_string(),
        2 => "hs".to_string(),
        _ => "ti".to_string(),
    };
    let _ = is_hi;
    let color = ((if st.flags8 & 1 != 0 { 102u32 } else { 255u32 }) << 24) | 0x00FF_FFFF;
    if st.byte118 == 0xFE {
        return TagUiOutput {
            text,
            color,
            icon: false,
            icon_pos: pos,
            early_fill: false,
        };
    }
    let id = st.byte118.min(3);
    TagUiOutput {
        text: format!("A{id:02}"),
        color,
        icon: st.byte118 > 2 || color != 0xFFFF_FFFF,
        icon_pos: pos,
        early_fill: false,
    }
}

/// `sub_4A0990` (0x004A0990): AI resume state selection.
///
/// Returns 2 when `a1 == 3`, or `a1 == 1 && sub_4819F0() == 3`; a substate of
/// 2 restarts the async load, and substates `<= 1` check `sub_4C1920()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiResumeOutput {
    pub ret: i32,
    pub flag: bool,
    pub events: Vec<&'static str>,
}

pub fn sub_4a0990(
    a1: i32,
    sub_state: u32,
    dword_72b5b8: i32,
    c1920_nonzero: bool,
) -> AiResumeOutput {
    let mut events = Vec::new();
    if a1 == 3 {
        return AiResumeOutput {
            ret: 2,
            flag: true,
            events,
        };
    }
    if a1 != 1 {
        return AiResumeOutput {
            ret: 0,
            flag: false,
            events,
        };
    }
    if sub_state == 3 {
        return AiResumeOutput {
            ret: 2,
            flag: true,
            events,
        };
    }
    if sub_state == 2 {
        events.extend(["sub_484B80", "sub_481A00:2"]);
    } else if dword_72b5b8 == 0 || sub_state <= 1 {
        events.push("sub_4820E0");
        if !c1920_nonzero {
            events.extend(["sub_484B80", "sub_4A06D0:0"]);
            return AiResumeOutput {
                ret: 2,
                flag: false,
                events,
            };
        }
        events.extend(["sub_451930", "sub_481E40:192"]);
    }
    AiResumeOutput {
        ret: 0,
        flag: false,
        events,
    }
}

/// `sub_4EA9F0` (0x004EA9F0): rebuild the eight player-slot descriptors.
///
/// An entry is active when its id is not `0xFFFF` and its slot tag equals the
/// slot index. The 60-byte source is copied as 12-byte name at +12 and extra
/// at +24; the 28-byte bitfield at `unk_8217C4` is split into
/// `(b>>1)&1, (b>>2)&1, (b>>3)&1, (b>>4)&1, b&1`; RGB bytes and three dwords
/// are copied. After the loop the eight 60-byte/15-dword scratch entries are
/// cleared.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerSlotSrc {
    pub present: bool,
    pub slot_tag: u32,
    pub old_id: i32,
    pub strength: u8,
    pub flags59: u8,
    pub word10: u16,
    pub name: String,
    pub extra: String,
    pub bits: u8,
    pub rgb: [u8; 3],
    pub extra3: [u32; 3],
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerSlotDst {
    pub active: bool,
    pub active_id: i32,
    pub strength: u32,
    pub name: String,
    pub extra: String,
    pub word10: u16,
    pub packed_bits: [u32; 5],
    pub rgb: [u8; 3],
    pub extra3: [u32; 3],
    pub slot_tag_cleared: bool,
}

pub fn sub_4ea9f0(src: &[PlayerSlotSrc; 8]) -> ([PlayerSlotDst; 8], usize) {
    let mut dst: [PlayerSlotDst; 8] = std::array::from_fn(|_| PlayerSlotDst::default());
    for i in 0..8 {
        let s = &src[i];
        if !s.present {
            dst[i].active_id = 0;
            dst[i].slot_tag_cleared = s.slot_tag == i as u32;
        } else if s.slot_tag == i as u32 {
            let b = s.bits;
            dst[i] = PlayerSlotDst {
                active: true,
                active_id: s.old_id,
                strength: s.strength as u32,
                name: s.name.clone(),
                extra: s.extra.clone(),
                word10: s.word10,
                packed_bits: [
                    ((b >> 1) & 1) as u32,
                    ((b >> 2) & 1) as u32,
                    ((b >> 3) & 1) as u32,
                    ((b >> 4) & 1) as u32,
                    (b & 1) as u32,
                ],
                rgb: s.rgb,
                extra3: s.extra3,
                slot_tag_cleared: false,
            };
        } else {
            dst[i].active_id = 0;
        }
    }
    // The second loop clears 8 entries of 60 bytes / 15 dwords.
    (dst, 8)
}

/// `sub_4CFBE0` (0x004CFBE0): choose the displayed timing / colour pair.
///
/// `elapsed = dword_853B5C`, `split = dword_853B64`, `total = dword_853B60`.
/// Mode 0 resolves a rival's delta (positive sign for opposite ids 2 vs 1);
/// mode 1/2 take the minimum of `times[1..]`; mode 3 uses `times[count]`;
/// mode 4 uses elapsed-split. The generic default colour is `0xFF808080`;
/// a rival ahead/behind uses `0x9FFA0000`/`0x9F00FA00`. Event mode 3 with
/// `dword_7C4CA0 != 0` computes a repeating 64-frame wave and calls
/// `sub_42E1A0` whenever `value % 64 < 3` in the (0,640) window.
#[derive(Debug, Clone, Copy)]
pub struct TimingInput {
    pub elapsed: i32,
    pub split: i32,
    pub total: i32,
    pub mode: i32,
    pub flags504: u8,
    pub v684: i32,
    pub count: i32,
    pub base560: i32,
    pub times: [i32; 8],
    pub rival_676: i32,
    pub rivals: [(i32, i32); 4],
    pub rival_count: i32,
    pub ref_mode: i32,
    pub ca0: i32,
    pub b28: i32,
}

impl Default for TimingInput {
    fn default() -> Self {
        Self {
            elapsed: 100,
            split: 50,
            total: 200,
            mode: 1,
            flags504: 0,
            v684: 0,
            count: 0,
            base560: 0,
            times: [0; 8],
            rival_676: 0,
            rivals: [(0, 0); 4],
            rival_count: 0,
            ref_mode: 0,
            ca0: 0,
            b28: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimingOutput {
    pub value: i32,
    pub color: i32,
    pub warning: bool,
    pub submit_value: i32,
    pub submit_color: i32,
    pub beep: bool,
}

pub fn sub_4cfbe0(input: &TimingInput) -> TimingOutput {
    let mut v12;
    if input.elapsed >= input.split {
        if input.flags504 & 1 != 0 && input.v684 == 3 {
            v12 = input.times[input.count as usize & 7];
        } else {
            v12 = input.elapsed - input.base560;
        }
    } else {
        v12 = 0;
    }
    if input.ref_mode == 3 && input.ca0 == 1 {
        v12 = input.elapsed - input.split;
    }
    let mut v14: i32 = -8_355_712; // 0xFF808080
    let mut v15 = false;
    let mut v16 = i32::MAX;
    let mut v13 = 0i32;
    match input.mode {
        0 => {
            if input.rival_count > 1 {
                let mut v17 = 0i32;
                if input.rival_676 == 1 {
                    for &(id, t) in input.rivals.iter().take(input.rival_count as usize) {
                        if id == 2 {
                            v17 = -t;
                            break;
                        }
                    }
                } else {
                    for &(id, t) in input.rivals.iter().take(input.rival_count as usize) {
                        if id == 1 {
                            v17 = t;
                            break;
                        }
                    }
                }
                v14 = if v17 > 0 {
                    -1_611_005_952
                } else {
                    -1_627_325_952
                };
                v13 = v17;
            }
        }
        1 | 2 => {
            for k in 0..input.count.max(0) as usize {
                v16 = v16.min(input.times[(k + 1) & 7]);
            }
            let cond_window = (input.count != 0 && input.elapsed - input.base560 < 192)
                || (input.flags504 & 1 != 0 && input.v684 == 3);
            let threshold = if input.mode == 1 { v16 } else { input.b28 };
            if cond_window && v12 <= threshold {
                v15 = true;
            }
            if input.mode == 1 {
                if input.count != 0 {
                    v13 = v16;
                }
            } else if input.b28 != 0 {
                v13 = if input.count != 0 && input.b28 >= v16 {
                    v16
                } else {
                    input.b28
                };
            } else if input.count != 0 {
                v13 = v16;
            }
            if v13 < 2 {
                v13 = 0;
            }
        }
        3 => {
            if input.count != 0 {
                v13 = input.times[input.count as usize & 7];
            }
            if v13 < 2 {
                v13 = 0;
            }
        }
        4 => {
            v13 = input.elapsed - input.split;
            v14 = if input.split >= input.elapsed {
                -1_611_005_952
            } else {
                -8_355_712
            };
        }
        _ => {}
    }
    let mut beep = false;
    if input.ref_mode == 3 {
        v15 = false;
        v14 = -8_355_712;
        if input.ca0 != 0 {
            let v5 = if input.split <= input.elapsed {
                (input.total - input.elapsed).max(0)
            } else {
                input.total - input.split
            };
            v13 = v5;
            if v5 > 0 && v5 < 640 && v5 % 64 < 3 {
                beep = true;
            }
        }
    }
    let (submit_value, submit_color) = if v15 && (input.elapsed & 0x10) != 0 {
        (0, 0)
    } else {
        (v13, v14)
    };
    TimingOutput {
        value: v13,
        color: v14,
        warning: v15,
        submit_value,
        submit_color,
        beep,
    }
}

/// `sub_4E64C0` (0x004E64C0): column layout for the option list.
///
/// For every visible column the original draws four separators with the
/// selected colour pair `(-16641238, -1)` or unselected pair
/// `(-16773338, -13305387)` and three separators with `-16509352`. The first
/// column adds 3 to its x and the last subtracts 3 from its width; the label x
/// is `width / 2 + x` and y is 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListRow {
    pub index: usize,
    pub x: i32,
    pub width: i32,
    pub selected: bool,
    pub bg_color: i32,
    pub fg_color: i32,
    pub label_x: Option<i32>,
    pub label_y: i32,
}

pub fn sub_4e64c0(
    active: bool,
    count: usize,
    selected_index: i32,
    prefix: i32,
    widths: &[u8],
    has_label: &[bool],
) -> Vec<ListRow> {
    if !active {
        return Vec::new();
    }
    let mut rows = Vec::with_capacity(count);
    let mut x = prefix;
    for i in 0..count {
        let mut width = widths.get(i).copied().unwrap_or(0) as i32;
        let mut label_x = x;
        let selected = selected_index == i as i32;
        if i == 0 {
            label_x += 3;
            width -= 3;
        } else if i + 1 == count {
            width -= 3;
        }
        if selected {
            rows.push(ListRow {
                index: i,
                x,
                width,
                selected: true,
                bg_color: -16_641_238,
                fg_color: -1,
                label_x: if has_label.get(i).copied().unwrap_or(false) {
                    Some(width / 2 + label_x)
                } else {
                    None
                },
                label_y: 0,
            });
        } else {
            rows.push(ListRow {
                index: i,
                x,
                width,
                selected: false,
                bg_color: -16_773_338,
                fg_color: -13_305_387,
                label_x: if has_label.get(i).copied().unwrap_or(false) {
                    Some(width / 2 + label_x)
                } else {
                    None
                },
                label_y: 0,
            });
        }
        x += widths.get(i).copied().unwrap_or(0) as i32;
    }
    rows
}

/// `sub_4964F0` (0x00496F40..0x004964F0): load option / high-score integers.
///
/// Flags 0x10 and 0x20 select the `compare.qfs` and `circuit.qfs` override
/// paths. Six defaults (`dword_72ADA0/DA4/DA8/DAC/ADB0/ADF8`) are read first;
/// the circuit branch may replace `ADF8` and `ADA4` when the current circuit
/// name compares equal. Finally sixteen `"hi%02d"` entries (`hi01`..`hi16`)
/// are stored in `dword_72ADB4[0..16]`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OptionValues {
    pub da0: i16,
    pub da4: i16,
    pub da8: i16,
    pub dac: i16,
    pub ada_f8: i32,
    pub ada_b0: i16,
    pub d94: i16,
    pub d98: i16,
    pub d9c: i16,
    pub hi: [i16; 16],
    pub reads: Vec<String>,
    pub events: Vec<&'static str>,
}

pub fn sub_4964f0(
    flags: u8,
    base: &str,
    circuit_matches: bool,
    mut read: impl FnMut(&str) -> i32,
) -> OptionValues {
    let mut out = OptionValues::default();
    let mut events = Vec::new();
    if flags & 0x10 != 0 {
        let path = format!("{base}compare.qfs");
        out.reads.push(path);
        events.push("sub_4922C0:compare.qfs");
        out.reads.push("compare.a".into());
        out.da0 = read("compare.a") as i16;
        out.reads.push("compare.b".into());
        out.da4 = read("compare.b") as i16;
        out.reads.push("compare.c".into());
        out.da8 = read("compare.c") as i16;
    } else {
        out.reads.push("default.a".into());
        out.da0 = read("default.a") as i16;
        out.reads.push("default.b".into());
        out.da4 = read("default.b") as i16;
        out.reads.push("default.c".into());
        out.da8 = read("default.c") as i16;
    }
    out.reads.push("default.d".into());
    out.dac = read("default.d") as i16;
    out.reads.push("default.e".into());
    out.ada_b0 = read("default.e") as i16;
    out.reads.push("default.f".into());
    out.ada_f8 = read("default.f");
    if flags & 0x20 != 0 {
        out.reads.push(format!("{base}circuit.qfs"));
        events.push("sub_4922C0:circuit.qfs");
        out.reads.push("circuit.a".into());
        out.d94 = read("circuit.a") as i16;
        out.reads.push("circuit.b".into());
        out.d98 = read("circuit.b") as i16;
        out.reads.push("circuit.c".into());
        out.d9c = read("circuit.c") as i16;
        events.push("sub_492550");
        if circuit_matches {
            out.reads.push("circuit.f".into());
            out.ada_f8 = read("circuit.f");
            out.reads.push("circuit.g".into());
            out.da4 = read("circuit.g") as i16;
        }
    }
    for i in 0..16 {
        let key = format!("hi{:02}", i + 1);
        out.reads.push(key.clone());
        out.hi[i] = read(&key) as i16;
    }
    out.events = events;
    out
}

/// `sub_4A6DE0` (0x004A6DE0): label text/colour selection.
///
/// With an id (`a6 != 0`) the text gets `"..."` appended and x advances by 19;
/// the colour is `-1` when `a5 != 0`, else `-15041429`. Without an id the
/// colour is `-16032824`, or `(colour & 0xFFFFFF) | 0x66000000` when the glow
/// helper `sub_490430` is non-null. `dword_825D84 != 0` suppresses drawing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelDraw {
    pub text: String,
    pub x: i32,
    pub y: i32,
    pub color: i32,
    pub label_y: i32,
}

pub fn sub_4a6de0(
    a2_id: i32,
    a5: bool,
    a6: u32,
    base_x: i32,
    base_y: i32,
    has_490430: bool,
    d825d84_nonzero: bool,
    current_matches: bool,
    text_of: impl Fn(u32) -> String,
    fallback_text: &str,
) -> Option<LabelDraw> {
    let mut v16 = base_x;
    let color = if a6 != 0 {
        v16 += 19;
        if a5 {
            -1
        } else {
            -15_041_429
        }
    } else if has_490430 {
        (-16_032_824 & 0x00FF_FFFF) | 0x6600_0000
    } else {
        -16_032_824
    };
    if d825d84_nonzero {
        return None;
    }
    if current_matches {
        let text = if a6 != 0 {
            format!("{}...", text_of(a6))
        } else {
            text_of(0)
        };
        Some(LabelDraw {
            text,
            x: v16,
            y: base_y,
            color,
            label_y: 0,
        })
    } else {
        let _ = a2_id;
        Some(LabelDraw {
            text: fallback_text.to_string(),
            x: v16,
            y: base_y,
            color,
            label_y: 0,
        })
    }
}

/// `sub_4F17C0` (0x004F17C0): sort 64-byte records by name.
///
/// The original performs a selection sort over the 64-byte records with
/// `strcmp`; each outer iteration finds the smallest record via a 64-byte
/// temporary and swaps only when the index changed.
pub fn sub_4f17c0(records: &mut Vec<String>) -> usize {
    let mut swaps = 0usize;
    let n = records.len();
    for i in 0..n {
        let mut best = i;
        for j in i..n {
            if records[j] < records[best] {
                best = j;
            }
        }
        if best != i {
            records.swap(i, best);
            swaps += 1;
        }
    }
    swaps
}

/// `sub_49BE40` (0x0049BE40): wire the records-screen widgets.
///
/// Widget flags are byte +8. The two navigation widgets start as `0x80`;
/// screen mode 4 clears that bit. Mode 3 assigns the hp-records sheet the
/// `sub_49AFA0` callback and records sheet word_118 = 3, while mode != 3
/// assigns `sub_49B540` and word_118 = 0. The lap buttons become `0x81` in
/// mode 3 and `&= 0x7E` otherwise; `sub_49AE70` is always installed on
/// record-delete and `sub_477520` as callback word 33.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordsUiWiring {
    pub mode: i32,
    pub mmb00_flags: u8,
    pub mmt00_flags: u8,
    pub mmb00_cb33: i32,
    pub record_delete_cb: i32,
    pub hp_callback: i32,
    pub hp_word118: u16,
    pub records_callback: i32,
    pub records_word118: u16,
    pub lapbut_flags: u8,
    pub lapcas_flags: u8,
    pub b3f0: (u16, u16),
    pub b40c: i32,
    pub events: Vec<&'static str>,
}

pub fn sub_49be40(mode: i32, b40c: i32, two_values: (u16, u16)) -> RecordsUiWiring {
    let mmb_flags = if mode == 4 { 0x00 } else { 0x80 };
    let mut out = RecordsUiWiring {
        mode,
        mmb00_flags: mmb_flags,
        mmt00_flags: mmb_flags,
        mmb00_cb33: 0x477520,
        record_delete_cb: 0x49AE70,
        hp_callback: 0,
        hp_word118: 0,
        records_callback: 0,
        records_word118: 0,
        lapbut_flags: 0,
        lapcas_flags: 0,
        b3f0: (0, 0),
        b40c,
        events: Vec::new(),
    };
    if mode == 3 {
        out.hp_callback = 0x49AFA0;
        out.hp_word118 = 0;
        out.records_word118 = 3;
        out.lapbut_flags |= 0x81;
        out.lapcas_flags |= 0x81;
        out.b3f0 = two_values;
        out.events.extend(["sub_534620:lo", "sub_534620:hi"]);
    } else {
        out.records_callback = 0x49B540;
        out.records_word118 = 0;
        out.hp_word118 = 3;
        out.lapbut_flags &= 0x7E;
        out.lapcas_flags &= 0x7E;
    }
    out
}

/// `sub_4AB2C0` (0x004AB2C0): node drawing mode.
///
/// `glow` always maps to `sub_4A67B0`; when the two early-out globals are not
/// both set, `nfslogo` maps to `sub_487180`. Otherwise word_102 enables the
/// size lookup (zero dimensions become 32), word_100 selects the text colour
/// `(word_98_hi << 24) | 0xFFFFFF` and the fallback is plain text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GlowAction {
    DrawGlow,
    DrawLogo,
    LookupAndDraw(u16, u16),
    ColoredText(u32),
    PlainText,
    None,
}

pub fn sub_4ab2c0(
    tag: &str,
    d825d84_nonzero: bool,
    d661980_nonzero: bool,
    word100: u16,
    word102: u16,
    word98_hi: u16,
    dims: (u16, u16),
) -> GlowAction {
    if tag == "glow" {
        return GlowAction::DrawGlow;
    }
    if d825d84_nonzero && d661980_nonzero {
        return GlowAction::None;
    }
    if tag == "nfslogo" {
        return GlowAction::DrawLogo;
    }
    let mut action = GlowAction::PlainText;
    if word102 != 0 {
        let w = if dims.0 == 0 { 32 } else { dims.0 };
        let h = if dims.1 == 0 { 32 } else { dims.1 };
        action = GlowAction::LookupAndDraw(w, h);
    }
    if word100 != 0 {
        let color = ((word98_hi as u32) << 24).wrapping_add(0x00FF_FFFF);
        return GlowAction::ColoredText(color);
    }
    action
}

/// `main_` (0x004F7DE0): canonical inventory name for the CRT startup entry.
///
/// The inventory lists this function as `main_`; the implementation lives in
/// [`sub_4f7de0`] and keeps the same numeric test.
pub fn main_(precheck_nonzero: bool, args_ok: bool) -> (i32, Vec<&'static str>) {
    sub_4f7de0(precheck_nonzero, args_ok)
}

/// `sub_4F7DE0` (0x004F7DE0): CRT startup sequence.
///
/// `sub_4F7A38() != 0` runs `sub_4F8000`; then `sub_4F7A20`, `atexit`,
/// `sub_566998` and `sub_5047F8` always run. Only when `sub_4F8318()` returns
/// non-zero are `sub_4F7A60`, the `sub_4F8040` exception filter and `fflush`
/// reached. The process result is always 0.
pub fn sub_4f7de0(precheck_nonzero: bool, args_ok: bool) -> (i32, Vec<&'static str>) {
    let mut events = Vec::new();
    if precheck_nonzero {
        events.push("sub_4F8000");
    }
    events.extend(["sub_4F7A20", "atexit", "sub_566998", "sub_5047F8"]);
    if args_ok {
        events.extend(["sub_4F7A60", "sub_453950:4F8040", "fflush"]);
    } else {
        events.push("sub_4F8318:0");
    }
    (0, events)
}

/// `sub_4B2690` (0x004B2690): initialize the showroom car timing block.
///
/// Reads `dword_72B82C` (selected car), builds its path with `sub_4A1950`,
/// runs the file-name normalizer `sub_4B19A0`, clears `dword_5B930C`, stores
/// `sub_475BD0(selected)` in `dword_5B9308`, copies the two floats and returns
/// the incoming `a1`.
#[derive(Debug, Clone, PartialEq)]
pub struct CarSelectionInit {
    pub selected: i32,
    pub path: String,
    pub time_a: i32,
    pub time_b: f32,
    pub f_a: f32,
    pub f_b: f32,
    pub events: Vec<&'static str>,
}

pub fn sub_4b2690(car_id: i32, path: String, time_a: i32, f_a: f32, f_b: f32) -> CarSelectionInit {
    CarSelectionInit {
        selected: car_id,
        path,
        time_a,
        time_b: 0.0,
        f_a,
        f_b,
        events: vec!["sub_4A1950", "sub_4B19A0", "sub_475BD0"],
    }
}

// ---------------------------------------------------------------------------
// Partial kernels (engine callbacks / globals not reproducible standalone)
// ---------------------------------------------------------------------------

/// `sub_4CE480` (0x004CE480), partial: audio mixer initialization constants.
///
/// Writes `dword_7C3CA8[0] = 1`, `dword_7C3CAC = 1`, calls `sub_4CE520`
/// three times, then stores `dword_7C3DC0 = 4`, `dword_7C3DB8 = 2` and the
/// six register-derived words. When `dword_853A98 >= 512` the second argument
/// of the final `sub_4CE870` becomes 0. The helper parameters `v2`, `v4^v3`
/// are register inputs in the decompiled body and are supplied by the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioMixInit {
    pub r7c3ca8: i32,
    pub r7c3cac: i32,
    pub calls: [i32; 3],
    pub r7c3dc0: i32,
    pub r7c3db8: i32,
    pub r7c3d6c: i32,
    pub r7c3d78: i32,
    pub r7c3d7c: i32,
    pub r7c3d70: i32,
    pub r7c3d74: i32,
    pub final_args: (i32, i32),
}

pub fn sub_4ce480(screen_w: i32, call_params: [i32; 3], v5: i32, v6: i32, v7: i32) -> AudioMixInit {
    let final_second = if screen_w >= 512 { 0 } else { v6 };
    AudioMixInit {
        r7c3ca8: 1,
        r7c3cac: 1,
        calls: [1, call_params[1], call_params[2]],
        r7c3dc0: 4,
        r7c3db8: 2,
        r7c3d6c: v6,
        r7c3d78: v6,
        r7c3d7c: v6,
        r7c3d70: v7,
        r7c3d74: v5,
        final_args: (v7, final_second),
    }
}

/// `sub_4C2200` (0x004C2200), partial: synchronize 16 player-slot records.
///
/// Shows re-added slots with `sub_46E160`, copies a changed 136-byte record,
/// calls `sub_547C8C(i, 136)` for empty slots and preserves the `flags & 8`
/// `sub_46E4D0` notification. Global renderer tables are not modelled.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SyncSlot {
    pub id: i32,
    pub flags: u32,
    pub a: [i32; 3],
    pub name: String,
    pub pairs: [i32; 16],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncOutcome {
    pub count: i32,
    pub changed: bool,
    pub copied: Vec<bool>,
    pub events: Vec<String>,
}

pub fn sub_4c2200(old: &mut [SyncSlot; 16], new: &[Option<SyncSlot>; 16]) -> SyncOutcome {
    let mut out = SyncOutcome {
        count: 0,
        changed: false,
        copied: vec![false; 16],
        events: Vec::new(),
    };
    for i in 0..16 {
        let Some(v) = &new[i] else {
            out.events.push(format!("sub_547C8C:{i}:136"));
            continue;
        };
        out.count += 1;
        let same = old[i].id == v.id && old[i].a == v.a && old[i].name == v.name;
        if same {
            for j in 0..8 {
                if (v.flags >> j) & 1 != 0 {
                    let idx = j * 2 + 1;
                    if old[i].pairs[idx] != v.pairs[idx] {
                        out.events.push(format!("sub_46E160:{j}:0"));
                    }
                    if old[i].pairs[idx + 1] != v.pairs[idx + 1] {
                        out.events.push(format!("sub_46E160:{j}:1"));
                    }
                    old[i].pairs[idx] = v.pairs[idx];
                    old[i].pairs[idx + 1] = v.pairs[idx + 1];
                }
            }
        } else {
            out.changed = true;
            old[i] = v.clone();
            out.copied[i] = true;
        }
        if v.flags & 8 != 0 {
            out.events.push(format!("sub_46E4D0:{i}"));
        }
    }
    out.events.push("sub_4BFF10".to_string());
    if out.changed {
        out.events.push("sub_4E0360".to_string());
        out.events.push("sub_4E0360".to_string());
        if old[0].id != 0 {
            out.events.push("clear_7C4B60".to_string());
        }
    }
    out
}

/// `sub_4E94A0` (0x004E94A0), partial: enter the showroom display mode.
///
/// With `dword_825D44 == 0` it joins `base + a1`, takes the mounted engine
/// path (calls 0x552110/0x534590/0x4205E0), fixes the height at 480, chooses
/// stereo flags from `dword_8287C0 & (1|8)`, clamps `dword_5C3AAC - 1` into
/// 1..3 and enables option 1 when the clamped value was <= 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowroomInit {
    pub ret: i32,
    pub path: Option<String>,
    pub level: i32,
    pub flag_first: i32,
    pub stereo: (i32, i32),
    pub height: i32,
    pub events: Vec<&'static str>,
}

pub fn sub_4e94a0(
    d825d44: i32,
    base: &str,
    arg: &str,
    mounted: bool,
    d8287c0: u8,
    d5c3aac: i32,
    v9: i32,
) -> ShowroomInit {
    if d825d44 != 0 {
        return ShowroomInit {
            ret: 1,
            path: None,
            level: 0,
            flag_first: 0,
            stereo: (0, 0),
            height: 0,
            events: Vec::new(),
        };
    }
    let path = format!("{base}{arg}");
    let mut events = Vec::new();
    if mounted {
        events.extend(["sub_552110", "sub_534590", "sub_4205E0"]);
    }
    let (flag_first, stereo_mode) = if d8287c0 & 0b1001 != 0 {
        (1, 0)
    } else {
        (v9, 1)
    };
    let mut level = d5c3aac - 1;
    let mut option_first = 0;
    if level <= 1 {
        level = 1;
        option_first = 1;
    }
    if level > 3 {
        level = 3;
    }
    if mounted {
        events.push("sub_4E8EC0");
        events.push("sub_5345E0");
        events.push("sub_552110");
        events.push("sub_41FD40");
    }
    let _ = option_first;
    ShowroomInit {
        ret: 1,
        path: Some(path),
        level,
        flag_first,
        stereo: (flag_first, stereo_mode),
        height: 480,
        events,
    }
}

/// `sub_4D1950` (0x004D1950), partial: camera matrix scale/multiply kernel.
///
/// `v14` is scaled by pairfinal `dbl_5997FF = 77.0`, the vector by
/// `flt_599807 = -77.0`, then the vector is multiplied by the 3x3 `v15`:
/// `x' = x*v15[0] + y*v15[3] + z*v15[6]` and likewise for y/z.
pub fn sub_4d1950(v14: &mut [f32; 9], v15: &[f32; 9], v17: &mut [f32; 3]) -> [f32; 3] {
    for x in v14.iter_mut() {
        *x *= 77.0f32;
    }
    for x in v17.iter_mut() {
        *x *= -77.0f32;
    }
    let out = [
        v17[0] * v15[0] + v17[1] * v15[3] + v17[2] * v15[6],
        v17[0] * v15[1] + v17[1] * v15[4] + v17[2] * v15[7],
        v17[0] * v15[2] + v17[1] * v15[5] + v17[2] * v15[8],
    ];
    *v17 = out;
    out
}

/// `sub_4F60A0` (0x004F60A0), partial: velocity/steering response.
///
/// Pairfinal: `dbl_59A535 = 0.75`, `flt_59A53D = 0.2`, `dbl_59A545 = 2.0`,
/// `flt_59A54D = 0.03125`. The top block rotates the velocity into the
/// steering basis, subtracts `v29 * v33`, rotates back and then applies
/// friction from the second basis with coefficients 0.004/0.006/0.004 or
/// 0.004/0.006/0.002 when flag 0x10 is set. External helpers are supplied as
/// inputs (matrix, rotated speed); no command buffer is emitted.
#[derive(Debug, Clone, Copy)]
pub struct VelocityResponseInput {
    pub active: bool,
    pub ptr1140_nonzero: bool,
    pub flags504: u8,
    pub speed128: f32,
    pub field412: f32,
    pub drag1400: f32,
    pub ptr516: f32,
    pub v33: f32,
    pub flags505: u8,
    pub low_matrix: [f32; 9],
    pub basis: [f32; 9],
    pub word420: bool,
    pub velocity: [f32; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct VelocityResponse {
    pub velocity: [f32; 3],
    pub v13: f32,
    pub v14: f32,
    pub v29: f32,
    pub changed: bool,
}

pub fn sub_4f60a0(input: &VelocityResponseInput) -> VelocityResponse {
    let mut velocity = input.velocity;
    let mut changed = false;
    let mut v13 = 0.0;
    let mut v14 = 0.0;
    let mut v29 = 0.0;
    if input.active && input.ptr1140_nonzero {
        if input.flags504 & 0x10 == 0
            && input.speed128 > 0.75
            && input.field412.to_bits() as i32 > 0x4120_0000
        {
            v29 = input.ptr516;
            if input.drag1400 != 0.0 {
                let v31 = 1.0f32 - input.drag1400 * 0.2f32;
                v29 *= v31;
            }
            if input.flags505 & 2 != 0 {
                v29 *= 2.0f32;
            }
            let m = &input.low_matrix;
            let raw = velocity;
            let v12 = raw[0] * m[0] + raw[1] * m[3] + raw[2] * m[6];
            v13 = raw[0] * m[1] + raw[1] * m[4] + raw[2] * m[7];
            v14 = raw[0] * m[2] + raw[1] * m[5] + raw[2] * m[8];
            if input.v33 > 0.0 {
                v13 -= v29 * input.v33;
            }
            let b = &input.basis;
            velocity[0] = v12 * b[0] + v13 * b[3] + v14 * b[6];
            velocity[1] = v12 * b[1] + v13 * b[4] + v14 * b[7];
            velocity[2] = v12 * b[2] + v13 * b[5] + v14 * b[8];
            changed = true;
        }
        if input.word420 {
            let saved = velocity;
            let b = input.basis;
            let (c0, c1, c2) = if input.flags504 & 0x10 != 0 {
                (0.0040000002f32, 0.0060000001f32, 0.0040000002f32)
            } else {
                (0.0040000002f32, 0.0060000001f32, 0.0020000001f32)
            };
            let v15 = (c1 * b[3].abs() + c0 * b[0].abs() + c2 * b[6].abs())
                * (saved[0] * saved[0])
                * 0.03125f32;
            let v16 = 0.03125f32
                * ((c1 * b[5].abs() + c0 * b[2].abs() + c2 * b[8].abs()) * (saved[2] * saved[2]));
            velocity[0] += if saved[0] <= 0.0 { v15 } else { -v15 };
            velocity[2] += if saved[2] <= 0.0 { v16 } else { -v16 };
            changed = true;
        }
    }
    VelocityResponse {
        velocity,
        v13,
        v14,
        v29,
        changed,
    }
}

fn transform_chain(
    a3: [f32; 3],
    a5: &[f32; 9],
    a6: [f32; 3],
    a7: &[f32; 9],
    a8: [f32; 3],
) -> [f32; 3] {
    let p = [
        a3[0] * a5[0] + a3[1] * a5[3] + a3[2] * a5[6] + a6[0],
        a3[0] * a5[1] + a3[1] * a5[4] + a3[2] * a5[7] + a6[1],
        a3[0] * a5[2] + a3[1] * a5[5] + a3[2] * a5[8] + a6[2],
    ];
    [
        p[0] * a7[0] + p[1] * a7[3] + p[2] * a7[6] + a8[0],
        p[0] * a7[1] + p[1] * a7[4] + p[2] * a7[7] + a8[1],
        p[0] * a7[2] + p[1] * a7[5] + p[2] * a7[8] + a8[2],
    ]
}

/// `sub_4F1120` (0x004F1120), partial: two-stage 3x3 point transform.
///
/// Computes `p = a3 * a5 + a6`, then `q = p * a7 + a8`; the return is `q`.
/// The original then writes vertex/skinning buffers through `sub_4F04A0` and
/// `sub_4F0580`/`sub_4F0830`; only the pure transform is reproduced here.
pub fn sub_4f1120(
    a3: [f32; 3],
    a5: &[f32; 9],
    a6: [f32; 3],
    a7: &[f32; 9],
    a8: [f32; 3],
) -> [f32; 3] {
    transform_chain(a3, a5, a6, a7, a8)
}

/// `sub_4F0E00` (0x004F0E00), partial: alternate two-stage point transform.
///
/// Same matrix-chain arithmetic as `sub_4F1120`, followed in the original by
/// `sub_4F0860`/`sub_4F0830`, `sub_4F09D0`, `sub_4F0A70` and `sub_4F07E0`.
/// The returned z of the transformed point is the double return value cast
/// back to float.
pub fn sub_4f0e00(
    a3: [f32; 3],
    a5: &[f32; 9],
    a6: [f32; 3],
    a7: &[f32; 9],
    a8: [f32; 3],
) -> [f32; 3] {
    transform_chain(a3, a5, a6, a7, a8)
}

/// `sub_4E3020` (0x004E3020), partial: perspective particle vertex kernel.
///
/// Projects a point through the 26-float matrix `a1` using pairfinal
/// `flt_5B0950 = 1446.8259`, `flt_5B0954 = -1446.8259`,
/// `dword_680F98 = 1920.0`, `dword_680F9C = 1020.0`; accepts only
/// `1.0 < w <= 300.0`, divides by `w` (never zero), computes
/// `z = 1 / (w + a8)` and classifies against the pairfinal box
/// `(0,120)-(3840,2040)` and `z` in `[0,1)`. The quad emission path is not
/// reproduced.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleProjInput {
    pub a1: [f32; 26],
    pub a2: f32,
    pub a3: f32,
    pub a4: f32,
    pub a6: f32,
    pub a7_bits: u32,
    pub a8: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleProj {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
    pub clip: u8,
    pub margin_x: f32,
    pub margin_y: f32,
    pub v43: f32,
}

pub fn sub_4e3020(input: &ParticleProjInput) -> Option<ParticleProj> {
    if input.a6 <= 0.0 {
        return None;
    }
    let a1 = &input.a1;
    let v26 = input.a2 * a1[17] + input.a3 * a1[20] + input.a4 * a1[23];
    let v28 = input.a2 * a1[18] + input.a3 * a1[21] + input.a4 * a1[24];
    let v30 = input.a2 * a1[19] + input.a3 * a1[22] + input.a4 * a1[25];
    let v27 = v26 + a1[14];
    let v29 = v28 + a1[15];
    let mut v31 = v30 + a1[16];
    if (v31.to_bits() as i32) > 1_133_903_872 || (v31.to_bits() as i32) <= 1_065_353_216 {
        return None;
    }
    if v31 == 0.0 {
        v31 = 0.000_015_259_022;
    }
    let inv = 1.0f32 / v31;
    let x = 1446.8259f32 * inv * v27 + 1920.0f32;
    let y = -1446.8259f32 * inv * v29 + 1020.0f32;
    let mut a7 = input.a7_bits;
    if a7 & 0x7FFF_FFFF == 0 {
        a7 = v31.to_bits();
    }
    let v44 = f32::from_bits(a7) + input.a8;
    let z = 1.0f32 / v44;
    let mut clip = 0u8;
    if (z.to_bits() as i32) < 0 || z.to_bits() >= 0x3F80_0000 {
        clip = 16;
    } else {
        if y < 0.0 || y < 120.0 {
            clip = 8;
        } else if y > 2040.0 {
            clip = 4;
        }
        if x < 0.0 {
            clip |= 1;
        } else if x > 3840.0 {
            clip |= 2;
        }
    }
    let v33 = 1.0f32 / v31;
    let v34 = 1446.8259f32 * v33 * input.a6;
    let v35 = -1446.8259f32 * v33 * input.a6;
    let v43 = (v29 * v33 + v27 * v33) * 0.5f32 * 0.25f32;
    Some(ParticleProj {
        x,
        y,
        z,
        w: v31,
        clip,
        margin_x: v34,
        margin_y: v35,
        v43,
    })
}

/// `sub_4FD580` (0x004FD580), partial: steering and yaw state update.
///
/// Pairfinal constants `flt_59BBB8 = 0.5`, `flt_59BBBC = 0.6700000167`,
/// `flt_59BBC0 = 256.0`, `dword_65A9D0 = 1087`. The function compensates
/// yaw (1024 scale), advances `dword_828610` with a 7/8 + 1/8 filter, picks
/// a speed factor from thresholds 604/608/612, clamps the steering input to
/// the 528 value by at most 32 per call, scales `field1128` by 256, and writes
/// the two fade bytes 1104/1105. External table lookups (`sub_4F3C90`,
/// `sub_41C500`) are supplied as inputs.
#[derive(Debug, Clone, Copy)]
pub struct SteeringParams {
    pub p372: i32,
    pub p376: i32,
    pub p604: f32,
    pub p608: f32,
    pub p612: f32,
    pub p616: f32,
    pub p620: f32,
    pub p624: f32,
}

impl Default for SteeringParams {
    fn default() -> Self {
        Self {
            p372: 0,
            p376: 100,
            p604: 100.0,
            p608: 200.0,
            p612: 300.0,
            p616: 0.9,
            p620: 0.8,
            p624: 0.7,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SteeringInput {
    pub heading1100: u8,
    pub heading1101: u8,
    pub field212: i32,
    pub field520: i32,
    pub field248: i32,
    pub field524: i32,
    pub field528: i32,
    pub field1128: i32,
    pub field1084: f32,
    pub field1248: i32,
    pub flip: bool,
    pub track_pos: i32,
    pub track_speed: f32,
    pub gear_speed_gain: f32,
    pub params: SteeringParams,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SteeringOutput {
    pub field524: i32,
    pub field528: i32,
    pub field1128: i32,
    pub byte1104: u8,
    pub byte1105: u8,
    pub wrapped_pos: i32,
}

pub fn sub_4fd580(input: &SteeringInput) -> SteeringOutput {
    const TRACK: i32 = 1087;
    let v18 = if input.flip { -7 } else { 7 };
    let mut v19 = input.heading1100 as i32 + 256 - input.heading1101 as i32;
    let v2 = (input.field212 - input.field520).abs();
    let v3 = if 1024 - v2 >= v2 { v2 } else { 1024 - v2 };
    let _v4 = if v3 <= 256 {
        let mut x = input.field248 + 10;
        if x >= TRACK {
            x -= TRACK;
        }
        x
    } else {
        let mut x = input.field248 - 10;
        if x < 0 {
            x += TRACK;
        }
        x
    };
    let mut v5 = input.track_pos - input.field212;
    if v5 <= 512 {
        if v5 < -512 {
            v5 += 1024;
        }
    } else {
        v5 -= 1024;
    }
    v5 = (7 * input.field524 + v5) / 8;
    let abs_v5 = v5.abs() as f32;
    let mut v26 = 1.0f32;
    if abs_v5 > input.params.p604 {
        if abs_v5 >= input.params.p608 {
            v26 = if abs_v5 >= input.params.p612 {
                input.params.p624
            } else {
                input.params.p620
            };
        } else {
            v26 = input.params.p616;
        }
    }
    let v7 = (input.field248 + v18).rem_euclid(TRACK);
    let v22 = input.track_speed * v26;
    let v25 = v22 - input.field1084;
    if v19 > input.field528 {
        let mut v8 = input.field528 + 32;
        if v8 > v19 {
            v8 = v19;
        }
        v19 = v8;
    } else if v19 < input.field528 {
        let mut v8 = input.field528 - 32;
        if v8 <= v19 {
            v8 = v19;
        }
        v19 = v8;
    }
    let mut s1128 = input.field1128;
    if (v25 < 0.0 && s1128 > 256) || (v25 > 1.0 && s1128 < 256) {
        s1128 = 256;
    }
    let mut v17 = 0i32;
    if v25 <= 1.0 {
        if v25 >= 0.0 {
            if input.field1248 <= input.params.p372 {
                // v27 = 0
                s1128 = 256;
            } else {
                let num = (input.field1084 * input.gear_speed_gain) as i32 - input.params.p372;
                let den = input.params.p376 - input.params.p372;
                let v27 = if den == 0 { 0.0 } else { (num / den) as f32 };
                s1128 = (v27 * 256.0f32) as i32 + 256;
            }
        } else {
            let v24 = (v25 * 0.67f32) as i32;
            v17 = if v24 - 8 <= -24 { -24 } else { v24 - 8 };
        }
    } else {
        let v23 = (v25 * 0.5f32) as i32;
        v17 = if v23 + 4 <= 16 { v23 + 4 } else { 16 };
    }
    if v17 + s1128 <= v19 {
        s1128 += v17;
    } else {
        s1128 = v19;
    }
    if s1128 <= 0 {
        s1128 = 0;
    }
    let (byte1104, byte1105) = if s1128 < 255 {
        let r = s1128 as u8;
        (0, 255u8.wrapping_sub(r))
    } else {
        let v15 = (s1128 - 256).max(0);
        (v15 as u8, 0)
    };
    SteeringOutput {
        field524: v5,
        field528: v19,
        field1128: s1128,
        byte1104,
        byte1105,
        wrapped_pos: v7,
    }
}

/// `sub_4DBC20` (0x004DBC20), partial: projected vehicle segment.
///
/// `flt_599C67 = 10.0`; the two endpoints are
/// `(sign*10*dir.x + base.x, base.y - 10*dir.y)` and
/// `(base.x - sign*10*dir.x, 10*dir.y + base.y)` with `sign = -1` when the
/// mirror flag is set. Without an entry in the map table it emits a quad with
/// colour `-13395627`; with one, both ends are clipped to the
/// `[ymin,xmin,ymax,xmax]` rectangle via `sub_4D0EF0`. The map-table lookup
/// and vertex-store side effects are not reproduced.
pub struct ProjectedSegment {
    pub start: [f32; 2],
    pub end: [f32; 2],
    pub color: i32,
    pub clipped: bool,
    pub simple: bool,
}

fn clip_segment_to_rect(
    mut p: [f32; 2],
    mut q: [f32; 2],
    ymin: f32,
    xmin: f32,
    ymax: f32,
    xmax: f32,
) -> Option<([f32; 2], [f32; 2])> {
    let mut t0 = 0.0f32;
    let mut t1 = 1.0f32;
    let dx = q[0] - p[0];
    let dy = q[1] - p[1];
    for (den, num) in [
        (-dx, p[0] - xmin),
        (dx, xmax - p[0]),
        (-dy, p[1] - ymin),
        (dy, ymax - p[1]),
    ] {
        if den == 0.0 {
            if num < 0.0 {
                return None;
            }
        } else {
            let r = num / den;
            if den < 0.0 {
                if r > t1 {
                    return None;
                }
                if r > t0 {
                    t0 = r;
                }
            } else {
                if r < t0 {
                    return None;
                }
                if r < t1 {
                    t1 = r;
                }
            }
        }
    }
    let start = [p[0] + t0 * dx, p[1] + t0 * dy];
    let end = [p[0] + t1 * dx, p[1] + t1 * dy];
    p = start;
    q = end;
    Some((p, q))
}

pub fn sub_4dbc20(
    a3_nonzero: bool,
    map_present: bool,
    base: [f32; 2],
    dir: [f32; 2],
    mirror: bool,
    rect: [f32; 4],
) -> Option<ProjectedSegment> {
    if !a3_nonzero || !map_present {
        return None;
    }
    let sign = if mirror { -1.0f32 } else { 1.0f32 };
    let start = [sign * 10.0 * dir[0] + base[0], base[1] - 10.0 * dir[1]];
    let end = [base[0] - sign * 10.0 * dir[0], 10.0 * dir[1] + base[1]];
    let (start, end, clipped) = if let Some((s, e)) =
        clip_segment_to_rect(start, end, rect[0], rect[1], rect[2], rect[3])
    {
        let cl = s != start || e != end;
        (s, e, cl)
    } else {
        return None;
    };
    Some(ProjectedSegment {
        start,
        end,
        color: -13_395_627,
        clipped,
        simple: false,
    })
}

/// `sub_4F4F90` (0x004F4F90), partial: transform eight local points.
///
/// Each point `p_i` is multiplied by the 3x3 block at `matrix[13..22]` and
/// translated by `matrix[2..4]`. The original then copies 80 bytes of
/// metadata (`metadata[16] != 0`, `metadata[19] == 0`, low five bits not 0 or
/// 14) and calls `sub_439FE0`/`sub_45B200`. Only the transform plus metadata
/// classification and a caller-supplied hit test are reproduced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollisionMeta {
    pub present: bool,
    pub locked: bool,
    pub kind: u8,
}

pub fn sub_4f4f90(
    points: &[[f32; 3]; 8],
    matrix: &[f32; 22],
    meta: &[CollisionMeta; 8],
    hit: &[bool; 8],
) -> ([[f32; 3]; 8], Vec<usize>) {
    let mut out = [[0.0f32; 3]; 8];
    for i in 0..8 {
        let p = points[i];
        out[i] = [
            p[0] * matrix[13] + p[1] * matrix[16] + p[2] * matrix[19] + matrix[2],
            p[0] * matrix[14] + p[1] * matrix[17] + p[2] * matrix[20] + matrix[3],
            p[0] * matrix[15] + p[1] * matrix[18] + p[2] * matrix[21] + matrix[4],
        ];
    }
    let mut hits = Vec::new();
    for i in 0..8 {
        let kind = if meta[i].present {
            meta[i].kind & 0x1F
        } else {
            1
        };
        if meta[i].present && !meta[i].locked && kind != 0 && kind != 14 && hit[i] {
            hits.push(i);
        }
    }
    (out, hits)
}

/// `sub_4B64F0` (0x004B64F0), partial: per-frame driving dynamics update.
///
/// The damping loop multiplies `field192` by pairfinal `flt_59894E = 0.98`
/// for every elapsed frame when `abs(field132 * 0.0027777778) < abs(field192)`.
/// Integration uses `dbl_598952 = 0.0078125` for fields 176/180/184 (the
/// latter scaled by `field196`). The original also calls AI/audio helpers and
/// a progress callback; only the pure state update is modelled.
#[derive(Debug, Clone, PartialEq)]
pub struct DrivingDynamics {
    pub field132: f32,
    pub field176: f32,
    pub field180: f32,
    pub field184: f32,
    pub field188: f32,
    pub field192: f32,
    pub field196: f32,
    pub byte208: u8,
    pub field216: i32,
    pub copied140: i32,
    pub copied144: i32,
    pub copied148: i32,
    pub src152: i32,
    pub src156: i32,
    pub src160: i32,
}

pub fn sub_4b64f0_step(
    state: &mut DrivingDynamics,
    clock: i32,
    d825d84: bool,
    d66197c: bool,
    txt_color: i32,
) -> Vec<&'static str> {
    let mut events = Vec::new();
    events.push("sub_4B8160");
    if state.byte208 == 0 && !d825d84 {
        // nothing; kept for symmetry with the decompiled branches
    }
    if state.field216 == 0 {
        state.field216 = clock;
    }
    let v11 = clock - state.field216;
    state.field216 = clock;
    events.push("sub_4B4D00");
    if (state.field132 * 0.002_777_777_8f32).abs() < state.field192.abs() {
        for _ in 0..v11 {
            state.field192 *= 0.98f32;
        }
    }
    if d825d84 {
        events.push("sub_537910");
        state.field180 = f32::from_bits(txt_color as u32);
    } else if state.byte208 == 0 {
        state.field176 += v11 as f32 * state.field188 * 0.007_812_5f32;
        state.field180 += v11 as f32 * state.field192 * 0.007_812_5f32;
        state.field184 += 0.007_812_5f32 * (v11 as f32 * state.field196);
    }
    let _ = d66197c;
    state.copied140 = state.src152;
    state.copied144 = state.src156;
    state.copied148 = state.src160;
    events.push("sub_4B6820");
    events
}

/// `sub_4F1F70` (0x004F1F70), partial: online connection packet loop.
///
/// Requires `dword_826518 == 3`; `word_82650C == 0` delegates to
/// `sub_4FBF40`. Otherwise it clears inactive slots with `sub_4F2540`, polls
/// `sub_4E5420` until `sub_4F2EA0` stops, finds the first of 8 free slots,
/// sets `dword_8244D8 = clock + 640`, and on success increments the high word
/// of `dword_826566` and calls `sub_4FC3F0`. The socket/state-machine calls
/// are represented as events and caller-driven round outcomes.
#[derive(Debug, Clone)]
pub struct F1F70Input {
    pub d826518: i32,
    pub word82650c: u16,
    pub d82651c: i32,
    pub slot_occupied: [bool; 8],
    pub inactive_a: [bool; 7],
    pub inactive_b: [bool; 7],
    pub rounds: usize,
    pub accept: bool,
    pub zero_word_result: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct F1F70Output {
    pub ret: i32,
    pub changed: bool,
    pub count_hi: i32,
    pub free_slot: Option<usize>,
    pub events: Vec<&'static str>,
}

pub fn sub_4f1f70(input: &F1F70Input) -> F1F70Output {
    let mut events = Vec::new();
    if input.d826518 != 3 {
        return F1F70Output {
            ret: 0,
            changed: false,
            count_hi: 0,
            free_slot: None,
            events,
        };
    }
    if input.word82650c == 0 {
        events.push("sub_4FBF40");
        return F1F70Output {
            ret: input.zero_word_result,
            changed: false,
            count_hi: 0,
            free_slot: None,
            events,
        };
    }
    let mut changed = false;
    if input.d82651c != 2 {
        for i in 0..7 {
            if input.inactive_a[i] && input.inactive_b[i] {
                events.push("sub_4F2540");
                changed = true;
            }
        }
    }
    let mut count_hi = 0;
    let mut free_slot = None;
    for _ in 0..input.rounds {
        events.push("sub_4E5420");
        let slot = (0..8).find(|&i| !input.slot_occupied[i]);
        events.push("dword_8244D8:=clock+640");
        events.push("sub_4F24A0");
        free_slot = slot;
        if input.d82651c == 2 || input.accept {
            count_hi += 1;
            changed = true;
            events.push("sub_4FC3F0");
        } else {
            events.push("sub_4F2CA0");
        }
        events.push("dword_8244D8:=0xFFFFFFF");
    }
    if changed {
        events.push("sub_4FBBF0");
    }
    F1F70Output {
        ret: i32::from(changed),
        changed,
        count_hi,
        free_slot,
        events,
    }
}

/// `sub_4F77E0` (0x004F77E0), partial: top-level timeline return dispatcher.
///
/// When `sub_4F73B0()` returns non-zero it restores the 6308-byte state and
/// returns 11 or 12 (11 when `a1 == 0`). Otherwise it drains
/// `dword_853B18` via `sub_4F7320`/`sub_54A790`/`sub_429EF0`/`sub_521060`/
/// `sub_51C6D0`, computes `dword_853B38`, calls `sub_4F7720(v8)`, optionally
/// `sub_4A4B50`, `sub_4C2030`, `sub_4974D0`, and returns 10/11/12.
#[derive(Debug, Clone)]
pub struct TimelineFlowInput {
    pub a1: i32,
    pub a2: i32,
    pub f73b0_nonzero: bool,
    pub d7c4bec: i32,
    pub d7c4bf4: i32,
    pub in_b38: i32,
    pub in_b40: i32,
    pub in_b18: i32,
    pub w82650e: u16,
    pub d826518: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineFlowOutput {
    pub ret: i32,
    pub out_b38: i32,
    pub out_b18: i32,
    pub events: Vec<&'static str>,
}

pub fn sub_4f77e0(input: &TimelineFlowInput) -> TimelineFlowOutput {
    let mut events = Vec::new();
    events.push("sub_54753E");
    if input.d7c4bec != 2 && input.d7c4bf4 != 1 {
        events.push("sub_4C6250");
    }
    if input.f73b0_nonzero {
        events.push("sub_4F7720:1");
        if input.d7c4bec > 1 && input.d826518 != 0 {
            return TimelineFlowOutput {
                ret: 11,
                out_b38: input.in_b38,
                out_b18: input.in_b18,
                events,
            };
        }
        if input.a2 != 0 {
            events.push("sub_4C2030");
        }
        return TimelineFlowOutput {
            ret: if input.a1 == 0 { 11 } else { 12 },
            out_b38: input.in_b38,
            out_b18: input.in_b18,
            events,
        };
    }
    let mut b38 = if input.a1 == 1 { 0 } else { 2 };
    let mut b18 = input.in_b18;
    while b18 != 0 {
        b18 = 0;
        events.extend([
            "sub_4F7320",
            "sub_54A790",
            "sub_429EF0",
            "sub_521060",
            "sub_51C6D0",
        ]);
    }
    if input.in_b40 != 0 {
        events.push("store_7C4BE4:=0");
    }
    let v8;
    if b38 != 1 && input.a2 == 0 && input.d7c4bec > 1 && (input.w82650e != 0 || input.d826518 == 0)
    {
        b38 = 2;
        v8 = 1;
    } else if b38 != 1 {
        v8 = 1;
    } else {
        v8 = 0;
    }
    events.push(if v8 != 0 {
        "sub_4F7720:1"
    } else {
        "sub_4F7720:0"
    });
    if input.a2 == 0 && (b38 == 0 || (input.d7c4bf4 == 4 && b38 != 0)) && input.in_b40 == 0 {
        events.push("sub_4A4B50");
    }
    if input.a2 != 0 {
        events.push("sub_4C2030");
    }
    if input.d7c4bf4 == 4 {
        events.push("sub_4974D0");
    }
    let ret = if b38 == 0 {
        if input.d7c4bf4 == 4 {
            11
        } else {
            12
        }
    } else if b38 <= 1 {
        10
    } else if b38 == 2 {
        11
    } else {
        11
    };
    TimelineFlowOutput {
        ret,
        out_b38: b38,
        out_b18: b18,
        events,
    }
}

/// `sub_4EA310` (0x004EA310), partial: rebuild eight network player entries.
///
/// Valid entries copy name (+12) and extra (+24) from the 60-byte record and
/// build the flag byte: bit 1 from byte +8 & 1, bit 2 from byte +59 & 1,
/// bit 3 from bit 6 of byte +59, bit 4 only for index 0. Empty (`0xFFFF`)
/// slots clear `dword_821898[i]`. The original synchronizes under a
/// critical section and calls `sub_4E4FC0`; those side effects are omitted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerSyncSrc {
    pub present: bool,
    pub slot_tag: u32,
    pub strength: u8,
    pub flags59: u8,
    pub word10: u16,
    pub name: String,
    pub extra: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlayerSyncDst {
    pub present: bool,
    pub flags: u8,
    pub name: String,
    pub extra: String,
    pub word10: u16,
    pub active_id: i32,
}

pub fn sub_4ea310(src: &[PlayerSyncSrc; 8]) -> [PlayerSyncDst; 8] {
    std::array::from_fn(|i| {
        let s = &src[i];
        if !s.present {
            return PlayerSyncDst::default();
        }
        if s.slot_tag != i as u32 {
            return PlayerSyncDst::default();
        }
        let mut flags = 0u8;
        if s.strength & 1 != 0 {
            flags |= 2;
        }
        if s.flags59 & 1 != 0 {
            flags |= 4;
        }
        if (((s.flags59 << 6) as u8) >> 7) != 0 {
            flags |= 8;
        }
        if i == 0 {
            flags |= 16;
        }
        PlayerSyncDst {
            present: true,
            flags,
            name: s.name.clone(),
            extra: s.extra.clone(),
            word10: s.word10,
            active_id: 1,
        }
    })
}

/// `sub_4C2030` (0x004C2030), partial: load `config.dat` and validate 6308.
///
/// A 6308-byte file copies to `dword_7C3C04` and clears `dword_741D70`;
/// missing/wrong-size or mismatching option mode sets `dword_741D70 = 1` and
/// rebuilds via `sub_4C1AE0`. `dword_825D6C != 0` forces mode 3, and a pending
/// `dword_5B9A50` calls `sub_4C2200` and clears it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigLoadResult {
    pub loaded: bool,
    pub rebuild_flag: i32,
    pub mode_4bf4: i32,
    pub called_4c2200: bool,
    pub events: Vec<&'static str>,
}

pub fn sub_4c2030(
    exists: bool,
    reported_size: u32,
    config_mode: u32,
    option_mode: u32,
    d825d6c: i32,
    d5b9a50: i32,
) -> ConfigLoadResult {
    let mut events = vec!["GetModuleFileNameA", "sprintf:%sconfig.dat", "sub_54A790"];
    let mut rebuild = 0i32;
    let mut loaded = false;
    if d825d6c == 0 && exists {
        events.push("sub_54D640");
        if reported_size == 6308 {
            events.push("copy_6308");
            events.push("sub_545B30:0");
            loaded = true;
        } else {
            rebuild = 1;
            events.push("sub_551790");
            events.push("sub_4C1AE0");
        }
    } else if d825d6c == 0 {
        rebuild = 1;
        events.push("sub_4C1AE0");
    } else {
        // locate is skipped when dword_825D6C is non-zero
        rebuild = 1;
        events.push("sub_4C1AE0");
    }
    if !loaded && reported_size != 6308 && d825d6c == 0 && exists {
        loaded = false;
    }
    if exists && reported_size != 6308 {
        rebuild = 1;
    }
    if config_mode != option_mode {
        rebuild = 1;
    }
    let mode_4bf4 = if d825d6c != 0 { 3 } else { config_mode } as i32;
    events.extend(["sub_503EF0", "sub_54753E", "sub_4C19C0", "_nmemneed_1"]);
    let called = d5b9a50 != 0;
    if called {
        events.push("sub_4C2200");
    }
    ConfigLoadResult {
        loaded,
        rebuild_flag: rebuild,
        mode_4bf4,
        called_4c2200: called,
        events,
    }
}

/// `sub_48B720` (0x0048B720), partial: main-menu effects init.
///
/// Wide mode (`dword_7C4BEC == 1`) copies two 0x60-byte blocks
/// (`unk_7C3DC8`, `unk_7C3E28`) and formats `"gnbg"`; narrow mode copies one
/// (`unk_7C3D68`) and formats `"gbg2"`. `dword_728CC4 = (v4[1] < 512)`;
/// wide mode additionally runs `sub_48B890(40, a1)` before the normal
/// `sub_48B890(0, a1)` and sets `dword_728B10` to 1 then 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MainEffectsInit {
    pub wide: bool,
    pub copied_blocks: usize,
    pub cc4: bool,
    pub cc8: i32,
    pub ccc: i32,
    pub text: String,
    pub b10: i32,
    pub events: Vec<&'static str>,
}

pub fn sub_48b720(
    d7c4bec: i32,
    v4_1: i32,
    id_7c4b40: i32,
    id_7c4b94: i32,
    lookup: impl Fn(i32) -> i32,
) -> MainEffectsInit {
    let wide = d7c4bec == 1;
    let mut events = Vec::new();
    events.push(if wide {
        "copy:7C3DC8+7C3E28"
    } else {
        "copy:7C3D68"
    });
    events.push("sub_487880");
    events.push("sub_472EA0:7C4B40");
    events.push("sub_472EA0:7C4B94");
    if wide {
        events.push("sub_48B890:40");
        events.push("sub_48B890:0");
    } else {
        events.push("sub_48B890:0");
    }
    events.push("sub_47EE80:MainEffects");
    events.push("sub_4AB490");
    MainEffectsInit {
        wide,
        copied_blocks: if wide { 2 } else { 1 },
        cc4: v4_1 < 512,
        cc8: lookup(id_7c4b40),
        ccc: lookup(id_7c4b94),
        text: if wide { "gnbg" } else { "gbg2" }.to_string(),
        b10: 0,
        events,
    }
}

/// `sub_4F1C50` (0x004F1C50), partial: connection init/accept sequence.
///
/// Sets `byte_826544 = 1`, `word_82650C = 0`, `dword_826518 = 3`,
/// `dword_82651C = 1`, calls `sub_4FB790(-2, a1)`, then branches on the
/// entry flag and `sub_557AE0`/`sub_4FC3F0` to return 1 or 0. The long
/// socket wait loops are reduced to caller-supplied booleans/events.
#[derive(Debug, Clone)]
pub struct ConnectInitInput {
    pub has_entry: bool,
    pub plugin_ready: bool,
    pub accept_ready: bool,
    pub abort: bool,
    pub result_ok: bool,
    pub byte823cb0_nonzero: bool,
    pub ready_appended: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectInitOutput {
    pub ret: i32,
    pub byte826544: u8,
    pub word82650c: u16,
    pub d826518: i32,
    pub d82651c: i32,
    pub d8244d8: i32,
    pub word82650e: u16,
    pub events: Vec<&'static str>,
}

pub fn sub_4f1c50(input: &ConnectInitInput) -> ConnectInitOutput {
    let mut events = vec!["sub_4F2830", "sub_4FB790:-2"];
    let mut out = ConnectInitOutput {
        ret: 0,
        byte826544: 1,
        word82650c: 0,
        d826518: 3,
        d82651c: 1,
        d8244d8: 0,
        word82650e: 0,
        events: Vec::new(),
    };
    if input.has_entry && !input.plugin_ready {
        events.extend(["sub_557170<=0", "sub_481FF0", "sub_4FB790"]);
        out.events = events;
        return out;
    }
    if input.has_entry && input.abort {
        events.extend(["sub_4FBAB0!=0", "sub_4F23A0", "sub_4FB790"]);
        out.events = events;
        return out;
    }
    events.extend(["sub_4FB9C0", "clock+7680", "sub_4F24A0:0"]);
    if input.ready_appended {
        if input.abort {
            events.extend(["sub_4FBAB0!=0", "sub_481FF0", "word82650E:=1", "sub_4FBAE0"]);
            out.d8244d8 = -1;
            out.word82650e = 1;
            out.events = events;
            return out;
        }
        events.push("word8264C2!=0");
        out.d8244d8 = -1;
        if input.result_ok {
            events.push("sub_4FC3F0!=0");
            out.ret = 1;
            out.events = events;
            return out;
        }
        events.push(if input.byte823cb0_nonzero {
            "sub_47C450"
        } else {
            "sub_481FF0"
        });
        events.extend(["word82650E:=1", "sub_4FBAE0"]);
        out.word82650e = 1;
        out.events = events;
        return out;
    }
    events.extend(["sub_481FF0", "sub_4FBAE0"]);
    out.d8244d8 = -1;
    out.word82650e = 1;
    out.events = events;
    out
}

/// `sub_4F1A30` (0x004F1A30), partial: open the connection screen.
///
/// Stores the game name, sets `dword_826518 = 3`,
/// `dword_8244D8 = 0xFFFFFFF`, `byte_826544 = 1`, high word of
/// `dword_826566 = 1`, initializes seven slot words to -1, selects
/// `dword_823D44 = 8` when `dword_82651C != 0` else 2, and chooses the
/// `sub_556FD0` mode 1030 (with `sub_4F2B90`) only when no entry exists.
#[derive(Debug, Clone)]
pub struct ConnectOpenInput {
    pub name: String,
    pub d82651c: i32,
    pub d823e00_was_nonzero: bool,
    pub has_entry: bool,
    pub plugin_ok: bool,
    pub sub_556fd0_ok: bool,
    pub sub_557190_ok: bool,
    pub lookup: fn(i32) -> i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectOpenOutput {
    pub ret: i32,
    pub d826518: i32,
    pub d8244d8: i32,
    pub byte826544: u8,
    pub d82656a: u32,
    pub hiword_826566: i32,
    pub name: String,
    pub d823d44: i32,
    pub d823e00: i32,
    pub d8244d4: i32,
    pub slot_words: [i16; 7],
    pub events: Vec<&'static str>,
}

pub fn sub_4f1a30(input: &ConnectOpenInput) -> ConnectOpenOutput {
    let mut events = vec!["sub_4FB790:3", "sub_4F2E40"];
    let mut out = ConnectOpenOutput {
        ret: 0,
        d826518: 3,
        d8244d8: 0x0FFF_FFFF,
        byte826544: 1,
        d82656a: 0,
        hiword_826566: 1,
        name: input.name.clone(),
        d823d44: if input.d82651c != 0 { 8 } else { 2 },
        d823e00: input.d823e00_was_nonzero as i32,
        d8244d4: 0,
        slot_words: [-1; 7],
        events: Vec::new(),
    };
    if input.d823e00_was_nonzero {
        events.push("sub_557120");
        out.d823e00 = 0;
    }
    let mode = if input.has_entry { 0 } else { 1030 };
    events.push(if mode == 1030 {
        "sub_556FD0:1030"
    } else {
        "sub_556FD0:0"
    });
    if !input.sub_556fd0_ok {
        events.extend(["sub_481FF0", "sub_4FB790"]);
        out.events = events;
        return out;
    }
    out.d823e00 = 1;
    events.push("sub_4FB9C0");
    if input.has_entry {
        events.push("sub_557190");
        if !input.sub_557190_ok {
            events.extend([
                "dword_5C3998:=0",
                "sub_481FF0",
                "sub_557510",
                "sub_4E9E00",
                "sub_4FB790",
            ]);
            out.events = events;
            return out;
        }
    }
    out.d8244d4 = 1;
    out.ret = 1;
    out.events = events;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "{a} != {b}");
    }

    #[test]
    fn sub_48e2b0_resets_four_globals_after_two_calls() {
        let mut events = Vec::new();
        let out = sub_48e2b0(0x1234, &mut events);
        assert_eq!(events, ["sub_5261D0", "sub_52AD90"]);
        assert_eq!(out, [0x1234; 4]);
    }

    #[test]
    fn sub_492690_preloads_count_records() {
        let mut calls = Vec::new();
        let mut seen = Vec::new();
        let last = sub_492690(
            3,
            |i| {
                calls.push(i);
                i as i32 + 5
            },
            |i, what| seen.push((i, what)),
        );
        assert_eq!(calls, [0, 1, 2]);
        assert_eq!(last, 7);
        assert_eq!(
            seen,
            [
                (-1, "sub_492620"),
                (0, "sub_4925B0"),
                (1, "sub_4925B0"),
                (2, "sub_4925B0")
            ]
        );
    }

    #[test]
    fn sub_49a5f0_closes_records_table_when_flag_set() {
        let (flag, path, events) = sub_49a5f0(0, "C:/nfs4/", true);
        assert_eq!(flag, 0);
        assert!(path.is_none());
        assert!(events.is_empty());

        let (flag, path, events) = sub_49a5f0(1, "C:/nfs4/", true);
        assert_eq!(flag, 0);
        assert_eq!(path.as_deref(), Some("C:/nfs4/records.dat"));
        assert_eq!(
            events,
            [
                "sub_4FC9D0",
                "sprintf:%srecords.dat",
                "sub_547DE0!=0",
                "chmod",
                "sub_551720",
                "sub_545B30:0"
            ]
        );
    }

    #[test]
    fn sub_49a510_opens_or_creates_records_table() {
        let opened = sub_49a510(0, "C:/nfs4/", true, Some(36));
        assert_eq!(opened.flag, 0);
        assert_eq!(opened.header, Some(37));
        assert_eq!(opened.record_bytes, 468_620);
        assert_eq!(opened.derived, (10_112, 4));
        assert!(opened.events.contains(&"sub_545B30:header"));
        assert!(opened.events.contains(&"sub_545990:468620"));

        let valid = sub_49a510(0, "C:/nfs4/", true, Some(37));
        assert_eq!(valid.header, Some(37));
        assert!(!valid.events.contains(&"sub_545990:468620"));

        let untouched = sub_49a510(9, "C:/nfs4/", false, None);
        assert_eq!(untouched.flag, 9);
        assert!(untouched.events.is_empty());
        assert_eq!(untouched.record_bytes, 0);
    }

    #[test]
    fn sub_4d5b60_builds_sixteen_quad_points() {
        assert!(sub_4d5b60(false, 3840.0, 2160.0, [0.0; 4]).is_none());
        let strip = sub_4d5b60(true, 3840.0, 2160.0, [100.0, 120.0, 300.0, 500.0]).unwrap();
        assert_eq!(strip.draw_args, (4, 4));
        assert_eq!(strip.points[0], [90.0, 86.0]);
        assert_eq!(strip.points[1], [120.0, 86.0]);
        assert_eq!(strip.points[2], [120.0, 99.5]);
        assert_eq!(strip.points[3], [90.0, 99.5]);
        assert_eq!(strip.points[4], [504.0, 86.0]);
        assert_eq!(strip.points[5], [534.0, 86.0]);
        assert_eq!(strip.points[8], [504.0, 303.5]);
        assert_eq!(strip.points[10], [534.0, 317.0]);
        assert_eq!(strip.points[12], [90.0, 303.5]);
        assert_eq!(strip.points[15], [90.0, 317.0]);
        let order = [1usize, 4, 7, 2, 13, 8, 11, 14, 3, 2, 13, 12, 7, 6, 9, 8];
        for (i, &src) in order.iter().enumerate() {
            assert_eq!(strip.secondary[i], strip.points[src]);
        }
    }

    #[test]
    fn sub_4b19a0_replaces_extension_and_formats_five_indices() {
        let (path, events) = sub_4b19a0("C:/cars/car.bin", true);
        assert_eq!(path, "C:/cars/car.qfs");
        assert_eq!(events.len(), 11);
        assert_eq!(events[0], "sub_553B30");
        assert_eq!(events[1], "sprintf:0000");
        assert_eq!(events[2], "sub_5334F0:3");
        assert_eq!(events.last().unwrap(), "sub_5334F0:3");

        let (path, events) = sub_4b19a0("C:/cars/car", false);
        assert_eq!(path, "C:/cars/car.fsh");
        assert_eq!(events[0], "sub_548540");
    }

    #[test]
    fn sub_4cd190_classifies_quad_corner_clip_flags() {
        let limits = ClipLimits::PAIRFINAL;
        assert_eq!(limits.w.to_bits(), 0x3F80_0000);
        assert_eq!(0x3A2E_C33E, 976_143_166);
        assert_eq!(sub_4cd190(0.0, 120.0, 3840.0, 2040.0, &limits), [0; 4]);
        assert_eq!(
            sub_4cd190(-1.0, 120.0, 3841.0, 100.0, &limits),
            [1, 2, 10, 9]
        );
        let tiny = ClipLimits {
            w: f32::from_bits(976_143_166),
            ..limits
        };
        assert_eq!(clip_code(0.0, 120.0, &tiny), 16);
    }

    #[test]
    fn sub_4c0960_computes_brake_force_table() {
        let zero = sub_4c0960(&BrakeForceInput::default());
        assert_eq!(zero.longitudinal, 0);
        assert_eq!(zero.vertical, 250);
        assert_eq!(zero.values, [0, 250, 250, 250, 250, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(zero.callback_v10, 0);

        let mut input = BrakeForceInput {
            base: 0.001,
            clock: 10,
            timeout: 2000,
            callback_default: 7,
            ..Default::default()
        };
        let plain = sub_4c0960(&input);
        assert_eq!(plain.longitudinal, -800);
        assert_eq!(plain.vertical, 800);
        assert_eq!(plain.callback_v10, 0);

        input.side_left = 1.0;
        input.side_right = 2.0;
        let sides = sub_4c0960(&input);
        assert_eq!(sides.longitudinal, -2956);
        assert_eq!(sides.values[0], -2956);
        assert_eq!(sides.values[6], 0);

        input.timeout = 0;
        input.callback_default = 7;
        assert_eq!(sub_4c0960(&input).callback_v10, 7);
    }

    #[test]
    fn sub_4c0cb0_computes_throttle_force_table() {
        let base = sub_4c0cb0(&ThrottleForceInput::default());
        assert_eq!(base.steer, 10_000);
        assert_eq!(base.vertical, 0);
        assert_eq!(base.callback_v15, 100);
        assert_eq!(
            base.values,
            [0, 10_000, 10_000, 10_000, 10_000, 0, 0, 0, 0, 0, 0, 0]
        );

        let mode3 = sub_4c0cb0(&ThrottleForceInput {
            switch_mode: 3,
            ..Default::default()
        });
        assert_eq!(mode3.steer, 9000);
        let mode8 = sub_4c0cb0(&ThrottleForceInput {
            switch_mode: 8,
            ..Default::default()
        });
        assert_eq!(mode8.steer, -7500);
        let mode9 = sub_4c0cb0(&ThrottleForceInput {
            switch_mode: 9,
            ..Default::default()
        });
        assert_eq!(mode9.steer, -8000);
        let assisted = sub_4c0cb0(&ThrottleForceInput {
            switch_mode: 3,
            assist_enabled: true,
            drag_sum: 0.1,
            mode224: 1,
            ..Default::default()
        });
        assert_eq!(assisted.steer, 5499);
        let timed = sub_4c0cb0(&ThrottleForceInput {
            timeout: 2000,
            ..Default::default()
        });
        assert_eq!(timed.callback_v15, 0);
        assert_eq!(timed.steer, 10_000);
    }

    #[test]
    fn sub_4b7e20_advances_menu_timeout_and_transition_flags() {
        let mut st = MenuTimeoutState {
            kind: 1,
            id: 5,
            timer: 0,
            flag259: false,
            flag260: false,
            flag261: false,
            flag408: false,
        };
        let mut env = MenuTimeoutEnv {
            clock: 1000,
            selected: [0; 14],
            count8: 0,
            lookup8_same: false,
            lookup8_usable: false,
        };
        env.selected[1] = 7;
        assert_eq!(sub_4b7e20(&mut st, &env), 128);
        assert_eq!(st.timer, 1000);
        assert!(st.flag259);
        assert!(!st.flag260);
        st.flag261 = true;
        assert_eq!(sub_4b7e20(&mut st, &env), 128);
        assert!(!st.flag259);
        assert!(st.flag260);
        assert!(st.flag408);

        let mut special = MenuTimeoutState {
            kind: 8,
            id: 7,
            timer: 0,
            flag259: false,
            flag260: false,
            flag261: false,
            flag408: false,
        };
        let mut env8 = MenuTimeoutEnv {
            clock: 1000,
            selected: [0; 14],
            count8: 5,
            lookup8_same: true,
            lookup8_usable: true,
        };
        env8.selected[8] = 2;
        assert_eq!(sub_4b7e20(&mut special, &env8), 640);
        assert!(special.flag259);

        let mut quiet = MenuTimeoutState {
            kind: 1,
            id: 5,
            timer: 0,
            flag259: false,
            flag260: false,
            flag261: false,
            flag408: false,
        };
        env.selected[1] = 5;
        sub_4b7e20(&mut quiet, &env);
        assert!(!quiet.flag259);
        assert_eq!(quiet.timer, 1000);
    }

    #[test]
    fn sub_4ab6c0_selects_tag_text_icon_and_colour() {
        let st = TagUiState {
            flags8: 1,
            byte118: 0xFE,
            word122: 2,
            word12: 10,
            word14: 50,
        };
        let out = sub_4ab6c0(&st, false);
        assert_eq!(out.text, "hs");
        assert_eq!(out.color, 0x66FF_FFFF);
        assert!(!out.icon);
        assert_eq!(out.icon_pos, (64, 26));
        let rounded = TagUiState {
            flags8: 0,
            byte118: 3,
            word122: 2,
            word12: 0,
            word14: 0,
        };
        let out = sub_4ab6c0(&rounded, false);
        assert_eq!(out.text, "A03");
        assert!(out.icon);

        let plain = TagUiState {
            flags8: 0,
            byte118: 1,
            word122: 1,
            word12: 0,
            word14: 30,
        };
        let out = sub_4ab6c0(&plain, true);
        assert_eq!(out.text, "A01");
        assert_eq!(out.color, 0xFFFF_FFFF);
        assert!(!out.icon);
        assert_eq!(out.icon_pos, (54, 6));

        let fill = TagUiState {
            flags8: 0,
            byte118: 0xFF,
            word122: 0,
            word12: 0,
            word14: 0,
        };
        let out = sub_4ab6c0(&fill, false);
        assert!(out.early_fill);
        assert_eq!(out.color, 0x6001_0101);

        let no_id = TagUiState {
            flags8: 0,
            byte118: 0xFE,
            word122: 0,
            word12: 1,
            word14: 2,
        };
        assert_eq!(sub_4ab6c0(&no_id, false).text, "ti");
    }

    #[test]
    fn sub_4a0990_selects_ai_resume_result() {
        assert_eq!(sub_4a0990(3, 0, 0, false).ret, 2);
        assert!(sub_4a0990(3, 0, 0, false).flag);
        let state3 = sub_4a0990(1, 3, 99, false);
        assert_eq!(state3.ret, 2);
        assert!(state3.flag);
        let state2 = sub_4a0990(1, 2, 0, false);
        assert_eq!(state2.ret, 0);
        assert_eq!(state2.events, ["sub_484B80", "sub_481A00:2"]);
        let fail = sub_4a0990(1, 0, 0, false);
        assert_eq!(fail.ret, 2);
        assert!(!fail.flag);
        assert_eq!(fail.events, ["sub_4820E0", "sub_484B80", "sub_4A06D0:0"]);
        let cont = sub_4a0990(1, 0, 0, true);
        assert_eq!(cont.ret, 0);
        assert_eq!(cont.events, ["sub_4820E0", "sub_451930", "sub_481E40:192"]);
        assert_eq!(sub_4a0990(2, 0, 0, true).ret, 0);
    }

    #[test]
    fn sub_4ea9f0_rebuilds_eight_player_slots() {
        let mut src: [PlayerSlotSrc; 8] = std::array::from_fn(|_| PlayerSlotSrc::default());
        src[0] = PlayerSlotSrc {
            present: true,
            slot_tag: 0,
            old_id: 7,
            strength: 5,
            flags59: 0x40,
            word10: 0x1234,
            name: "driver".into(),
            extra: "car".into(),
            bits: 0b10110,
            rgb: [1, 2, 3],
            extra3: [4, 5, 6],
        };
        src[1] = PlayerSlotSrc {
            present: false,
            slot_tag: 1,
            ..Default::default()
        };
        src[2] = PlayerSlotSrc {
            present: true,
            slot_tag: 5,
            old_id: 9,
            ..Default::default()
        };
        let (dst, cleared) = sub_4ea9f0(&src);
        assert_eq!(cleared, 8);
        assert!(dst[0].active);
        assert_eq!(dst[0].active_id, 7);
        assert_eq!(dst[0].name, "driver");
        assert_eq!(dst[0].extra, "car");
        assert_eq!(dst[0].word10, 0x1234);
        assert_eq!(dst[0].packed_bits, [1, 1, 0, 1, 0]);
        assert_eq!(dst[0].rgb, [1, 2, 3]);
        assert_eq!(dst[0].extra3, [4, 5, 6]);
        assert!(!dst[1].active);
        assert_eq!(dst[1].active_id, 0);
        assert!(dst[1].slot_tag_cleared);
        assert!(!dst[2].active);
        assert_eq!(dst[2].active_id, 0);
    }

    #[test]
    fn sub_4cfbe0_selects_timing_value_colour_and_beep() {
        let mut input = TimingInput {
            elapsed: 100,
            split: 50,
            total: 200,
            mode: 1,
            base560: 50,
            count: 2,
            ..Default::default()
        };
        input.times[1] = 30;
        input.times[2] = 80;
        let out = sub_4cfbe0(&input);
        assert_eq!(out.value, 30);
        assert_eq!(out.color, -8_355_712);
        assert!(!out.warning);
        assert_eq!((out.submit_value, out.submit_color), (30, -8_355_712));
        assert!(!out.beep);

        let mut rival = TimingInput {
            elapsed: 100,
            split: 50,
            total: 200,
            mode: 0,
            rival_count: 2,
            rival_676: 1,
            rivals: [(2, 25), (1, 40), (0, 0), (0, 0)],
            ..Default::default()
        };
        let r = sub_4cfbe0(&rival);
        assert_eq!(r.value, -25);
        assert_eq!(r.color, -1_627_325_952);
        rival.rival_676 = 2;
        let r2 = sub_4cfbe0(&rival);
        assert_eq!(r2.value, 40);
        assert_eq!(r2.color, -1_611_005_952);

        let mode4 = sub_4cfbe0(&TimingInput {
            elapsed: 10,
            split: 20,
            total: 100,
            mode: 4,
            ..Default::default()
        });
        assert_eq!(mode4.value, -10);
        assert_eq!(mode4.color, -1_611_005_952);

        let mut mode3 = TimingInput {
            elapsed: 100,
            split: 50,
            total: 200,
            mode: 3,
            count: 2,
            ..Default::default()
        };
        mode3.times[2] = 77;
        assert_eq!(sub_4cfbe0(&mode3).value, 77);

        let mut ref3 = TimingInput {
            elapsed: 100,
            split: 50,
            total: 140,
            mode: 1,
            ref_mode: 3,
            ca0: 1,
            ..Default::default()
        };
        let v = sub_4cfbe0(&ref3);
        assert_eq!(v.value, 40);
        assert!(!v.beep);
        ref3.total = 101;
        let v = sub_4cfbe0(&ref3);
        assert_eq!(v.value, 1);
        assert!(v.beep);

        let mut warning = TimingInput {
            elapsed: 100,
            split: 50,
            total: 200,
            mode: 1,
            base560: 50,
            count: 1,
            ..Default::default()
        };
        warning.times[1] = 30;
        let w = sub_4cfbe0(&warning);
        assert_eq!(w.value, 30);
        assert!(!w.warning);
        warning.times[1] = 80;
        warning.elapsed = 112;
        let w = sub_4cfbe0(&warning);
        assert!(w.warning);
        assert_eq!(w.value, 80);
        assert_eq!((w.submit_value, w.submit_color), (0, 0));
    }

    #[test]
    fn sub_4e64c0_lays_out_option_columns() {
        let rows = sub_4e64c0(true, 3, 1, 10, &[10, 20, 30], &[true, false, true]);
        assert_eq!(rows.len(), 3);
        assert_eq!((rows[0].x, rows[0].width), (10, 7));
        assert_eq!(rows[0].label_x, Some(16));
        assert_eq!(rows[0].bg_color, -16_773_338);
        assert_eq!(rows[0].fg_color, -13_305_387);
        assert_eq!((rows[1].x, rows[1].width), (20, 20));
        assert_eq!(rows[1].label_x, None);
        assert!(rows[1].selected);
        assert_eq!(rows[1].bg_color, -16_641_238);
        assert_eq!(rows[1].fg_color, -1);
        assert_eq!((rows[2].x, rows[2].width), (40, 27));
        assert_eq!(rows[2].label_x, Some(53));
        assert!(sub_4e64c0(false, 3, 1, 10, &[10, 20, 30], &[true; 3]).is_empty());

        let one = sub_4e64c0(true, 1, 0, 0, &[10], &[true]);
        assert_eq!(one[0].width, 7);
        assert_eq!(one[0].label_x, Some(6));
    }

    #[test]
    fn sub_4964f0_reads_defaults_overrides_and_sixteen_scores() {
        let mut counter = 0i32;
        let out = sub_4964f0(0, "", false, |_| {
            let v = counter;
            counter += 10;
            v
        });
        assert_eq!(out.da0, 0);
        assert_eq!(out.da4, 10);
        assert_eq!(out.da8, 20);
        assert_eq!(out.dac, 30);
        assert_eq!(out.ada_b0, 40);
        assert_eq!(out.ada_f8, 50);
        assert_eq!(out.hi[0], 60);
        assert_eq!(out.hi[15], 210);
        assert_eq!(out.reads.len(), 22);
        assert_eq!(out.reads[6], "hi01");
        assert_eq!(out.reads[21], "hi16");

        let mut counter = 0i32;
        let out = sub_4964f0(0x30, "C:/", true, |_| {
            let v = counter;
            counter += 10;
            v
        });
        assert_eq!(out.da0, 0);
        assert_eq!(out.da8, 20);
        assert_eq!(out.dac, 30);
        assert_eq!(out.ada_b0, 40);
        assert_eq!(out.d94, 60);
        assert_eq!(out.d98, 70);
        assert_eq!(out.d9c, 80);
        assert_eq!(out.ada_f8, 90);
        assert_eq!(out.da4, 100);
        assert_eq!(out.hi[0], 110);
        assert_eq!(out.reads.len(), 29);
        assert_eq!(
            out.events,
            [
                "sub_4922C0:compare.qfs",
                "sub_4922C0:circuit.qfs",
                "sub_492550"
            ]
        );
    }

    #[test]
    fn sub_4a6de0_selects_label_text_and_color() {
        let text_of = |id: u32| format!("car{id}");
        let out = sub_4a6de0(3, false, 5, 10, 20, false, false, true, text_of, "x").unwrap();
        assert_eq!(out.text, "car5...");
        assert_eq!((out.x, out.y), (29, 20));
        assert_eq!(out.color, -15_041_429);
        let out = sub_4a6de0(3, true, 5, 10, 20, false, false, true, text_of, "x").unwrap();
        assert_eq!(out.color, -1);
        let out = sub_4a6de0(3, false, 0, 10, 20, true, false, true, text_of, "x").unwrap();
        assert_eq!(out.color, 0x660B_5BC8u32 as i32);
        let out = sub_4a6de0(3, false, 0, 10, 20, false, false, true, text_of, "x").unwrap();
        assert_eq!(out.color, -16_032_824);
        let out = sub_4a6de0(
            3, false, 5, 10, 20, false, false, false, text_of, "fallback",
        )
        .unwrap();
        assert_eq!(out.text, "fallback");
        assert!(sub_4a6de0(3, false, 5, 10, 20, false, true, true, text_of, "x").is_none());
    }

    #[test]
    fn sub_4f17c0_sorts_sixty_four_byte_records() {
        let mut records = vec![
            "delta".to_string(),
            "alpha".to_string(),
            "charlie".to_string(),
            "bravo".to_string(),
        ];
        let swaps = sub_4f17c0(&mut records);
        assert_eq!(records, ["alpha", "bravo", "charlie", "delta"]);
        assert_eq!(swaps, 2);
        assert_eq!(sub_4f17c0(&mut Vec::new()), 0);
        let mut sorted = vec!["a".to_string(), "b".to_string()];
        assert_eq!(sub_4f17c0(&mut sorted), 0);
    }

    #[test]
    fn sub_49be40_wires_records_screen_widgets() {
        let w3 = sub_49be40(3, 77, (11, 22));
        assert_eq!(w3.mode, 3);
        assert_eq!(w3.b40c, 77);
        assert_eq!((w3.mmb00_flags, w3.mmt00_flags), (0x80, 0x80));
        assert_eq!(w3.mmb00_cb33, 0x477520);
        assert_eq!(w3.record_delete_cb, 0x49AE70);
        assert_eq!((w3.hp_callback, w3.hp_word118), (0x49AFA0, 0));
        assert_eq!(w3.records_word118, 3);
        assert_eq!((w3.lapbut_flags, w3.lapcas_flags), (0x81, 0x81));
        assert_eq!(w3.b3f0, (11, 22));
        assert_eq!(w3.events, ["sub_534620:lo", "sub_534620:hi"]);

        let w4 = sub_49be40(4, 0, (0, 0));
        assert_eq!((w4.mmb00_flags, w4.mmt00_flags), (0, 0));
        assert_eq!(w4.records_callback, 0x49B540);
        assert_eq!(w4.records_word118, 0);
        assert_eq!(w4.hp_word118, 3);
        assert_eq!((w4.lapbut_flags, w4.lapcas_flags), (0, 0));
    }

    #[test]
    fn sub_4ab2c0_selects_node_draw_mode() {
        assert_eq!(
            sub_4ab2c0("glow", true, true, 0, 0, 0, (0, 0)),
            GlowAction::DrawGlow
        );
        assert_eq!(
            sub_4ab2c0("nfslogo", false, true, 0, 0, 0, (0, 0)),
            GlowAction::DrawLogo
        );
        assert_eq!(
            sub_4ab2c0("x", true, true, 1, 1, 0, (0, 0)),
            GlowAction::None
        );
        assert_eq!(
            sub_4ab2c0("x", false, false, 0, 1, 0x0A, (0, 0)),
            GlowAction::LookupAndDraw(32, 32)
        );
        assert_eq!(
            sub_4ab2c0("x", false, false, 1, 0, 0x0A, (5, 6)),
            GlowAction::ColoredText(0x0AFF_FFFF)
        );
        assert_eq!(
            sub_4ab2c0("x", false, false, 0, 1, 0, (5, 6)),
            GlowAction::LookupAndDraw(5, 6)
        );
        assert_eq!(
            sub_4ab2c0("x", false, false, 0, 0, 0, (0, 0)),
            GlowAction::PlainText
        );
    }

    #[test]
    fn sub_4f7de0_runs_crt_startup_sequence() {
        let (ret, events) = sub_4f7de0(true, true);
        assert_eq!(ret, 0);
        assert_eq!(
            events,
            [
                "sub_4F8000",
                "sub_4F7A20",
                "atexit",
                "sub_566998",
                "sub_5047F8",
                "sub_4F7A60",
                "sub_453950:4F8040",
                "fflush"
            ]
        );
        let (_, events) = sub_4f7de0(false, false);
        assert_eq!(events[0], "sub_4F7A20");
        assert!(!events.contains(&"sub_4F8000"));
        assert_eq!(events.last().unwrap(), &"sub_4F8318:0");
    }

    #[test]
    fn sub_4b2690_initializes_car_timing_block() {
        let out = sub_4b2690(12, "C:/cars/car12.qfs".into(), 1234, 1.5, 2.5);
        assert_eq!(out.selected, 12);
        assert_eq!(out.path, "C:/cars/car12.qfs");
        assert_eq!(out.time_a, 1234);
        assert_eq!(out.time_b, 0.0);
        assert_eq!(out.f_a, 1.5);
        assert_eq!(out.f_b, 2.5);
        assert_eq!(out.events, ["sub_4A1950", "sub_4B19A0", "sub_475BD0"]);
    }

    #[test]
    fn sub_4ce480_initializes_audio_mixer_constants() {
        let out = sub_4ce480(3840, [0, 7, 9], 3, 5, 11);
        assert_eq!(out.r7c3ca8, 1);
        assert_eq!(out.r7c3cac, 1);
        assert_eq!(out.calls, [1, 7, 9]);
        assert_eq!(out.r7c3dc0, 4);
        assert_eq!(out.r7c3db8, 2);
        assert_eq!(out.r7c3d6c, 5);
        assert_eq!(out.r7c3d78, 5);
        assert_eq!(out.r7c3d7c, 5);
        assert_eq!(out.r7c3d70, 11);
        assert_eq!(out.r7c3d74, 3);
        assert_eq!(out.final_args, (11, 0));
        let small = sub_4ce480(511, [0, 7, 9], 3, 5, 11);
        assert_eq!(small.final_args, (11, 5));
    }

    #[test]
    fn sub_4c2200_syncs_sixteen_player_records() {
        let mut old: [SyncSlot; 16] = std::array::from_fn(|_| SyncSlot::default());
        old[1].id = 42;
        old[1].flags = 1;
        old[1].name = "same".into();
        old[1].pairs[1] = 5;
        let mut new: [Option<SyncSlot>; 16] = std::array::from_fn(|_| None);
        new[0] = Some(SyncSlot {
            id: 7,
            flags: 9,
            a: [1, 2, 3],
            name: "new".into(),
            ..Default::default()
        });
        new[1] = Some(SyncSlot {
            id: 42,
            flags: 1,
            a: [0, 0, 0],
            name: "same".into(),
            pairs: {
                let mut p = [0; 16];
                p[1] = 99;
                p
            },
            ..Default::default()
        });
        let out = sub_4c2200(&mut old, &new);
        assert_eq!(out.count, 2);
        assert!(out.changed);
        assert_eq!(out.copied[0], true);
        assert_eq!(out.copied[1], false);
        assert_eq!(old[0].id, 7);
        assert!(out.events.contains(&"sub_4BFF10".to_string()));
        assert!(out.events.contains(&"sub_46E4D0:0".to_string()));
        assert!(out.events.contains(&"sub_547C8C:2:136".to_string()));
        assert!(out.events.contains(&"sub_4E0360".to_string()));
        let changed_same = sub_4c2200(&mut old, &new);
        assert!(!changed_same.changed);
        assert!(!changed_same.copied[1]);
    }

    #[test]
    fn sub_4e94a0_enters_showroom_display() {
        let off = sub_4e94a0(1, "C:/", "car", true, 0, 5, 2);
        assert_eq!(off.ret, 1);
        assert!(off.path.is_none());
        let on = sub_4e94a0(0, "C:/", "car", true, 0, 5, 2);
        assert_eq!(on.ret, 1);
        assert_eq!(on.path.as_deref(), Some("C:/car"));
        assert_eq!(on.level, 3);
        assert_eq!(on.flag_first, 2);
        assert_eq!(on.stereo, (2, 1));
        assert_eq!(on.height, 480);
        assert!(on.events.contains(&"sub_4E8EC0"));
        assert!(on.events.contains(&"sub_41FD40"));

        let clamped = sub_4e94a0(0, "", "x", false, 1, 2, 2);
        assert_eq!(clamped.level, 1);
        assert_eq!((clamped.flag_first, clamped.stereo), (1, (1, 0)));
        assert_eq!(clamped.events, Vec::<&str>::new());
    }

    #[test]
    fn sub_4d1950_scales_and_transforms_camera_vector() {
        let mut v14 = [1.0f32; 9];
        let identity = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let mut v17 = [1.0f32, 2.0, 3.0];
        let out = sub_4d1950(&mut v14, &identity, &mut v17);
        assert_eq!(v14, [77.0; 9]);
        assert_eq!(out, [-77.0, -154.0, -231.0]);
        assert_eq!(v17, out);
        let perm = [0.0f32, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0];
        let mut v17 = [1.0f32, 2.0, 3.0];
        let out = sub_4d1950(&mut v14, &perm, &mut v17);
        assert_eq!(out, [-231.0, -77.0, -154.0]);
    }

    #[test]
    fn sub_4f60a0_rotates_velocity_and_applies_friction() {
        let identity = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let input = VelocityResponseInput {
            active: true,
            ptr1140_nonzero: true,
            flags504: 0,
            speed128: 1.0,
            field412: 20.0,
            drag1400: 0.5,
            ptr516: 1.0,
            v33: 0.5,
            flags505: 0,
            low_matrix: identity,
            basis: identity,
            word420: false,
            velocity: [0.0, 1.0, 0.0],
        };
        let out = sub_4f60a0(&input);
        assert!(out.changed);
        close(out.velocity[0], 0.0);
        close(out.velocity[1], 0.55);
        close(out.velocity[2], 0.0);
        close(out.v29, 0.9);

        let mut friction = input;
        friction.v33 = 0.0;
        friction.drag1400 = 0.0;
        friction.velocity = [1.0, 0.0, 1.0];
        friction.word420 = true;
        let out = sub_4f60a0(&friction);
        close(out.velocity[0], 1.0 - 0.004f32 * 0.03125f32);
        close(out.velocity[2], 1.0 - 0.002f32 * 0.03125f32);
        let mut moving = friction;
        moving.velocity = [2.0, 0.0, 2.0];
        let out = sub_4f60a0(&moving);
        let minus_x = 0.004f32 * 4.0 * 0.03125f32;
        let minus_z = 0.002f32 * 4.0 * 0.03125f32;
        close(out.velocity[0], 2.0 - minus_x);
        close(out.velocity[2], 2.0 - minus_z);

        let inactive = VelocityResponseInput {
            active: false,
            ..friction
        };
        assert!(!sub_4f60a0(&inactive).changed);
    }

    #[test]
    fn sub_4f1120_transforms_point_through_two_matrices() {
        let identity = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let out = sub_4f1120(
            [1.0, 2.0, 3.0],
            &identity,
            [10.0, 20.0, 30.0],
            &identity,
            [1.0, 1.0, 1.0],
        );
        assert_eq!(out, [12.0, 23.0, 34.0]);
        let scale = [2.0f32, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0];
        let out = sub_4f1120(
            [1.0, 2.0, 3.0],
            &identity,
            [10.0, 20.0, 30.0],
            &scale,
            [1.0, 1.0, 1.0],
        );
        assert_eq!(out, [23.0, 45.0, 67.0]);
    }

    #[test]
    fn sub_4f0e00_transforms_point_through_two_matrices() {
        let identity = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let out = sub_4f0e00(
            [1.0, 2.0, 3.0],
            &identity,
            [10.0, 20.0, 30.0],
            &identity,
            [1.0, 1.0, 1.0],
        );
        assert_eq!(out[0], 12.0);
        assert_eq!(out[1], 23.0);
        assert_eq!(out[2], 34.0);
        let zero = [0.0f32; 9];
        let out = sub_4f0e00(
            [1.0, 2.0, 3.0],
            &zero,
            [4.0, 5.0, 6.0],
            &identity,
            [0.0, 0.0, 0.0],
        );
        assert_eq!(out, [4.0, 5.0, 6.0]);
    }

    #[test]
    fn sub_4e3020_projects_particles_with_clip_flags() {
        let mut a1 = [0.0f32; 26];
        a1[17] = 1.0;
        a1[21] = 1.0;
        a1[25] = 1.0;
        a1[16] = 2.0;
        let mut input = ParticleProjInput {
            a1,
            a2: 0.0,
            a3: 0.0,
            a4: 0.0,
            a6: 1.0,
            a7_bits: 0,
            a8: 0.0,
        };
        let out = sub_4e3020(&input).unwrap();
        close(out.x, 1920.0);
        close(out.y, 1020.0);
        close(out.z, 0.5);
        close(out.w, 2.0);
        assert_eq!(out.clip, 0);
        close(out.margin_x, 723.41296);
        close(out.margin_y, -723.41296);

        input.a1[14] = 4.0;
        let right = sub_4e3020(&input).unwrap();
        assert!(right.x > 3840.0);
        assert_eq!(right.clip, 2);
        input.a1[14] = 0.0;
        input.a1[15] = 4.0;
        let below = sub_4e3020(&input).unwrap();
        assert!(below.y < 0.0);
        assert_eq!(below.clip, 8);

        input.a1[15] = 0.0;
        input.a1[16] = 0.5;
        assert!(sub_4e3020(&input).is_none());
        input.a1[16] = 2.0;
        input.a6 = 0.0;
        assert!(sub_4e3020(&input).is_none());
    }

    #[test]
    fn sub_4fd580_updates_steering_state() {
        let input = SteeringInput {
            heading1100: 0,
            heading1101: 0,
            field212: 100,
            field520: 100,
            field248: 0,
            field524: 0,
            field528: 256,
            field1128: 200,
            field1084: 7.0,
            field1248: 0,
            flip: false,
            track_pos: 10,
            track_speed: 7.0,
            gear_speed_gain: 1.0,
            params: SteeringParams::default(),
        };
        let out = sub_4fd580(&input);
        assert_eq!(out.field524, -11);
        assert_eq!(out.field528, 256);
        assert_eq!(out.field1128, 256);
        assert_eq!((out.byte1104, out.byte1105), (0, 0));
        assert_eq!(out.wrapped_pos, 7);

        let mut neg = input;
        neg.field1084 = 20.0;
        neg.field1128 = 300;
        let out = sub_4fd580(&neg);
        assert_eq!(out.field1128, 240);
        assert_eq!((out.byte1104, out.byte1105), (0, 15));

        let mut positive = input;
        positive.field1084 = 0.5;
        positive.field1128 = 200;
        let out = sub_4fd580(&positive);
        assert_eq!(out.field1128, 256);
        assert_eq!((out.byte1104, out.byte1105), (0, 0));

        let mut moved = input;
        moved.flip = true;
        moved.field248 = 1085;
        let out = sub_4fd580(&moved);
        assert_eq!(out.wrapped_pos, 1078);
    }

    #[test]
    fn sub_4dbc20_projects_and_clips_vehicle_segment() {
        assert!(sub_4dbc20(false, true, [100.0, 100.0], [2.0, 1.0], false, [0.0; 4]).is_none());
        assert!(sub_4dbc20(true, false, [100.0, 100.0], [2.0, 1.0], false, [0.0; 4]).is_none());
        let out = sub_4dbc20(
            true,
            true,
            [100.0, 100.0],
            [2.0, 1.0],
            false,
            [0.0, 0.0, 200.0, 200.0],
        )
        .unwrap();
        assert_eq!(out.start, [120.0, 90.0]);
        assert_eq!(out.end, [80.0, 110.0]);
        assert!(!out.clipped);
        assert_eq!(out.color, -13_395_627);
        let mirror = sub_4dbc20(
            true,
            true,
            [100.0, 100.0],
            [2.0, 1.0],
            true,
            [0.0, 0.0, 200.0, 200.0],
        )
        .unwrap();
        assert_eq!(mirror.start, [80.0, 90.0]);
        assert_eq!(mirror.end, [120.0, 110.0]);
        let clipped = sub_4dbc20(
            true,
            true,
            [100.0, 100.0],
            [2.0, 1.0],
            false,
            [0.0, 0.0, 200.0, 110.0],
        )
        .unwrap();
        assert!(clipped.clipped);
        assert!(clipped.start[0] <= 110.0 + 1e-4 && clipped.end[0] <= 110.0 + 1e-4);
        assert!(sub_4dbc20(
            true,
            true,
            [100.0, 100.0],
            [2.0, 1.0],
            false,
            [0.0, 0.0, 50.0, 50.0]
        )
        .is_none());
    }

    #[test]
    fn sub_4f4f90_transforms_eight_collision_points() {
        let mut points = [[0.0f32; 3]; 8];
        points[0] = [1.0, 2.0, 3.0];
        let mut matrix = [0.0f32; 22];
        matrix[13] = 1.0;
        matrix[17] = 1.0;
        matrix[21] = 1.0;
        matrix[2] = 10.0;
        matrix[3] = 20.0;
        matrix[4] = 30.0;
        let mut meta = [CollisionMeta {
            present: false,
            locked: false,
            kind: 0,
        }; 8];
        meta[0] = CollisionMeta {
            present: true,
            locked: false,
            kind: 5,
        };
        meta[1] = CollisionMeta {
            present: true,
            locked: false,
            kind: 14,
        };
        let hits = [true; 8];
        let (out, hit_indices) = sub_4f4f90(&points, &matrix, &meta, &hits);
        assert_eq!(out[0], [11.0, 22.0, 33.0]);
        assert_eq!(hit_indices, [0]);
        assert_eq!(out[1], [10.0, 20.0, 30.0]);
    }

    #[test]
    fn sub_4b64f0_applies_frame_damping_and_integration() {
        let mut state = DrivingDynamics {
            field132: 1.0,
            field176: 0.0,
            field180: 0.0,
            field184: 0.0,
            field188: 10.0,
            field192: 0.5,
            field196: 2.0,
            byte208: 0,
            field216: 100,
            copied140: 0,
            copied144: 0,
            copied148: 0,
            src152: 1,
            src156: 2,
            src160: 3,
        };
        let events = sub_4b64f0_step(&mut state, 102, false, false, 0);
        assert_eq!(events[0], "sub_4B8160");
        assert!(events.contains(&"sub_4B4D00"));
        close(state.field192, 0.5 * 0.98 * 0.98);
        close(state.field176, 2.0 * 10.0 * 0.007_812_5);
        close(state.field180, 2.0 * (0.5 * 0.98 * 0.98) * 0.007_812_5);
        close(state.field184, 0.007_812_5 * (2.0 * 2.0));
        assert_eq!(
            (state.copied140, state.copied144, state.copied148),
            (1, 2, 3)
        );
        assert_eq!(state.field216, 102);
    }

    #[test]
    fn sub_4f1f70_polls_connection_packet_slots() {
        let input = F1F70Input {
            d826518: 3,
            word82650c: 1,
            d82651c: 0,
            slot_occupied: [true, true, false, false, false, false, false, false],
            inactive_a: [false; 7],
            inactive_b: [false; 7],
            rounds: 1,
            accept: true,
            zero_word_result: 7,
        };
        let out = sub_4f1f70(&input);
        assert_eq!(out.ret, 1);
        assert!(out.changed);
        assert_eq!(out.count_hi, 1);
        assert_eq!(out.free_slot, Some(2));
        assert!(out.events.contains(&"sub_4FC3F0"));
        assert_eq!(out.events.last().unwrap(), &"sub_4FBBF0");

        let mut off = input.clone();
        off.d826518 = 0;
        let out = sub_4f1f70(&off);
        assert_eq!(out.ret, 0);
        assert!(out.events.is_empty());
        let mut zero = input;
        zero.word82650c = 0;
        let out = sub_4f1f70(&zero);
        assert_eq!(out.ret, 7);
        assert_eq!(out.events, ["sub_4FBF40"]);
    }

    #[test]
    fn sub_4f77e0_dispatches_timeline_return_codes() {
        let base = TimelineFlowInput {
            a1: 0,
            a2: 0,
            f73b0_nonzero: false,
            d7c4bec: 0,
            d7c4bf4: 0,
            in_b38: 0,
            in_b40: 0,
            in_b18: 0,
            w82650e: 0,
            d826518: 0,
        };
        let out = sub_4f77e0(&base);
        assert_eq!(out.ret, 11);
        assert_eq!(out.out_b38, 2);
        assert_eq!(out.events[0], "sub_54753E");
        assert!(out.events.contains(&"sub_4F7720:1"));

        let mut mode4 = base.clone();
        mode4.d7c4bf4 = 4;
        let out = sub_4f77e0(&mode4);
        assert_eq!(out.ret, 11);
        assert!(out.events.contains(&"sub_4974D0"));

        let mut only_a1 = base.clone();
        only_a1.a1 = 1;
        let out = sub_4f77e0(&only_a1);
        assert_eq!(out.out_b38, 0);
        assert_eq!(out.ret, 12);
        assert!(out.events.contains(&"sub_4A4B50"));

        let mut early = base.clone();
        early.f73b0_nonzero = true;
        early.a1 = 1;
        assert_eq!(sub_4f77e0(&early).ret, 12);
        early.a1 = 0;
        assert_eq!(sub_4f77e0(&early).ret, 11);
        early.d7c4bec = 2;
        early.d826518 = 1;
        assert_eq!(sub_4f77e0(&early).ret, 11);
    }

    #[test]
    fn sub_4ea310_rebuilds_eight_player_sync_flags() {
        let mut src: [PlayerSyncSrc; 8] = std::array::from_fn(|_| PlayerSyncSrc::default());
        src[0] = PlayerSyncSrc {
            present: true,
            slot_tag: 0,
            strength: 1,
            flags59: 0x43,
            word10: 77,
            name: "p0".into(),
            extra: "x0".into(),
        };
        src[1] = PlayerSyncSrc {
            present: true,
            slot_tag: 1,
            strength: 0,
            flags59: 0,
            word10: 88,
            name: "p1".into(),
            extra: "x1".into(),
        };
        src[2] = PlayerSyncSrc {
            present: false,
            slot_tag: 2,
            ..Default::default()
        };
        let dst = sub_4ea310(&src);
        assert!(dst[0].present);
        assert_eq!(dst[0].flags, 2 | 4 | 8 | 16);
        assert_eq!(dst[0].name, "p0");
        assert_eq!(dst[0].extra, "x0");
        assert_eq!(dst[0].word10, 77);
        assert!(dst[1].present);
        assert_eq!(dst[1].flags, 0);
        assert_eq!(dst[1].active_id, 1);
        assert!(!dst[2].present);
        assert_eq!(dst[2].active_id, 0);
    }

    #[test]
    fn sub_4c2030_loads_and_validates_config() {
        let ok = sub_4c2030(true, 6308, 3, 3, 0, 1);
        assert!(ok.loaded);
        assert_eq!(ok.rebuild_flag, 0);
        assert_eq!(ok.mode_4bf4, 3);
        assert!(ok.called_4c2200);
        assert!(ok.events.contains(&"copy_6308"));
        assert!(ok.events.contains(&"sub_4C2200"));

        let wrong = sub_4c2030(true, 6307, 3, 3, 0, 0);
        assert!(!wrong.loaded);
        assert_eq!(wrong.rebuild_flag, 1);
        assert!(wrong.events.contains(&"sub_4C1AE0"));

        let mismatch = sub_4c2030(true, 6308, 3, 2, 0, 0);
        assert_eq!(mismatch.rebuild_flag, 1);
        let forced = sub_4c2030(true, 6308, 0, 0, 1, 0);
        assert_eq!(forced.mode_4bf4, 3);
        assert_eq!(forced.rebuild_flag, 1);
    }

    #[test]
    fn sub_48b720_initializes_main_effects_blocks() {
        let wide = sub_48b720(1, 100, 3, 4, |x| x * 2);
        assert!(wide.wide);
        assert_eq!(wide.copied_blocks, 2);
        assert!(wide.cc4);
        assert_eq!((wide.cc8, wide.ccc), (6, 8));
        assert_eq!(wide.text, "gnbg");
        assert_eq!(wide.b10, 0);
        assert!(wide.events.contains(&"sub_48B890:40"));
        assert!(wide.events.contains(&"sub_4AB490"));

        let narrow = sub_48b720(0, 600, 3, 4, |x| x * 2);
        assert!(!narrow.wide);
        assert_eq!(narrow.copied_blocks, 1);
        assert!(!narrow.cc4);
        assert_eq!(narrow.text, "gbg2");
        assert!(!narrow.events.contains(&"sub_48B890:40"));
    }

    #[test]
    fn sub_4f1c50_runs_connection_init_branches() {
        let failed = sub_4f1c50(&ConnectInitInput {
            has_entry: true,
            plugin_ready: false,
            accept_ready: false,
            abort: false,
            result_ok: false,
            byte823cb0_nonzero: false,
            ready_appended: false,
        });
        assert_eq!(failed.ret, 0);
        assert_eq!(failed.d826518, 3);
        assert_eq!(failed.byte826544, 1);
        assert!(failed.events.contains(&"sub_557170<=0"));

        let success = sub_4f1c50(&ConnectInitInput {
            has_entry: true,
            plugin_ready: true,
            accept_ready: true,
            abort: false,
            result_ok: true,
            byte823cb0_nonzero: false,
            ready_appended: true,
        });
        assert_eq!(success.ret, 1);
        assert_eq!(success.d82651c, 1);
        assert_eq!(success.d8244d8, -1);
        assert!(success.events.contains(&"sub_4FC3F0!=0"));

        let no_ready = sub_4f1c50(&ConnectInitInput {
            has_entry: false,
            plugin_ready: false,
            accept_ready: false,
            abort: false,
            result_ok: false,
            byte823cb0_nonzero: true,
            ready_appended: false,
        });
        assert_eq!(no_ready.ret, 0);
        assert_eq!(no_ready.word82650e, 1);
        assert_eq!(no_ready.d8244d8, -1);
    }

    #[test]
    fn sub_4f1a30_opens_connection_screen() {
        let input = ConnectOpenInput {
            name: "RACE".into(),
            d82651c: 0,
            d823e00_was_nonzero: false,
            has_entry: false,
            plugin_ok: true,
            sub_556fd0_ok: true,
            sub_557190_ok: true,
            lookup: |_| 0,
        };
        let out = sub_4f1a30(&input);
        assert_eq!(out.ret, 1);
        assert_eq!(out.d826518, 3);
        assert_eq!(out.d8244d8, 0x0FFF_FFFF);
        assert_eq!(out.byte826544, 1);
        assert_eq!(out.d82656a, 0);
        assert_eq!(out.hiword_826566, 1);
        assert_eq!(out.name, "RACE");
        assert_eq!(out.d823d44, 2);
        assert_eq!(out.d8244d4, 1);
        assert_eq!(out.slot_words, [-1; 7]);
        assert!(out.events.contains(&"sub_556FD0:1030"));

        let mut wide = input;
        wide.d82651c = 1;
        wide.has_entry = true;
        let out = sub_4f1a30(&wide);
        assert_eq!(out.d823d44, 8);
        assert!(out.events.contains(&"sub_557190"));

        let mut failed = wide;
        failed.sub_556fd0_ok = false;
        let out = sub_4f1a30(&failed);
        assert_eq!(out.ret, 0);
        assert!(out.events.contains(&"sub_481FF0"));
    }
}
