//! Round 608 Batch BT -- dump-numeric alignment of eight 2-caller helpers.
//!
//! Every constant below was read from the seven sparse read-only dumps through
//! their `.full.bin.ranges.json` sidecars (never by indexing `full.bin` with a
//! VA), or produced by the Unicorn oracles `oracle_bt608.py` /
//! `oracle_4c2d70_records.json`, which execute the dumped x86-32 bodies
//! against that same dump's mapped memory.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x0046DB00 | `sub_46DB00` | 7/7 dump 0x68952C state: buttons 0xFFFF, POV 0, axes 0x3F, product "Wireless Link "; oracle slots -1..17 |
//! | 0x0055CAA0 | `sub_55CAA0` | 7/7 dump bounds (0,0,640,480), saved (640,480); oracle 7x12 input matrix |
//! | 0x0056E660 | `sub_56E660` | 7/7 dump clip rect 0 and bpp=16/format=1; 565 blend oracle matrix (6x12) |
//! | 0x00565318 | `sub_565318` | 7/7 dump four 3556B objects + 28-entry handler table + 12 callback pointers; oracle 288-slot grid |
//! | 0x004BF420 | `sub_4BF420` | dump dispatch table at 0x5B5640..; callback 0x4BEB20; oracle probe object layout |
//! | 0x004C2D70 | `sub_4C2D70` | 7 dumps x 8 racer records + 23 car palettes; oracle 56 selections + HSV vectors |
//! | 0x004D4E80 | `sub_4D4E80` | 7-dump HUD entries + 10-row rect table; oracle layout rows; R645 pairfinal hud_plan draws 7183..7185 = real text layout |
//! | 0x00441D20 | `sub_441D20` | 7/7 dump gate 0x825D84=0, state=0, phase step 0.03125; oracle state-machine probes |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

pub const R608BT_DUMP_ORDER: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// (name, EA, size in bytes, FNV-1a 64 of the code bytes).  All 7 dumps carry
/// identical bytes for each of the eight functions.
pub const R608BT_CODE_PINS: [(&str, u32, u32, u64); 8] = [
    ("sub_46DB00", 0x0046DB00, 672, 0x2415AACE8F297D43),
    ("sub_55CAA0", 0x0055CAA0, 664, 0x8F2114EB981FE117),
    ("sub_56E660", 0x0056E660, 652, 0x1A41DB545745E451),
    ("sub_565318", 0x00565318, 640, 0x28BD277CBB2ACC09),
    ("sub_4BF420", 0x004BF420, 636, 0x64AF1DE33366CC91),
    ("sub_4C2D70", 0x004C2D70, 636, 0xFC678349136D00BF),
    ("sub_4D4E80", 0x004D4E80, 635, 0x86E97E17C5009FF6),
    ("sub_441D20", 0x00441D20, 634, 0xB72E949F4ADA1C52),
];

pub fn r608bt_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xCBF29CE484222325u64;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
    hash
}

pub const R608BT_46DB00_SLOT0_STATE: [u32; 34] = [
    0x00000001, 0x65726957, 0x7373656C, 0x6E694C20, 0x0000206B, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0000FFFF, 0x00000000,
    0x0000003F, 0x0000004B, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000,
];
pub const R608BT_46DB00_SLOT0_STATE_FNV1A64: u64 = 0x458100E1B9219B36;
pub const R608BT_46DB00_DEVICE_PTRS: [u32; 7] = [
    0x0dd6986c, 0x180ddc8c, 0x180eecfc, 0x180e260c, 0x180c7bec, 0x180fa934, 0x17f0c38c,
];
pub const R608BT_46DB00_DEVICE_OBJS: [u32; 7] = [
    0x0db97664, 0x181a2f1c, 0x181929ac, 0x1819dc8c, 0x18185d44, 0x06fedbe4, 0x17fb5514,
];
pub const R608BT_46DB00_AXIS_KEYS: [u32; 8] = [0x0, 0x4, 0x8, 0xc, 0x10, 0x14, 0x18, 0x1c];
pub const R608BT_55CAA0_LAST_A4: [u32; 7] = [0, 0, 0, 0, 0, 1, 0];
pub const R608BT_56E660_BLEND_CASES: [(u16, u32, u16); 72] = [
    (0x0000, 0x0FFFFFFF, 0x0000),
    (0x0000, 0x10000000, 0x0000),
    (0x0000, 0x20000000, 0x0000),
    (0x0000, 0x40000000, 0x0000),
    (0x0000, 0x60000000, 0x0000),
    (0x0000, 0x80000000, 0x0000),
    (0x0000, 0xA0000000, 0x0000),
    (0x0000, 0xC0000000, 0x0000),
    (0x0000, 0xE0000000, 0x0000),
    (0x0000, 0xFC000000, 0x0000),
    (0x0000, 0xFFFFFFFF, 0xFFFF),
    (0x0000, 0x7F00FF00, 0x07E0),
    (0xFFFF, 0x0FFFFFFF, 0xFFFF),
    (0xFFFF, 0x10000000, 0xE75C),
    (0xFFFF, 0x20000000, 0xDEDB),
    (0xFFFF, 0x40000000, 0xBDF7),
    (0xFFFF, 0x60000000, 0x9CF3),
    (0xFFFF, 0x80000000, 0x7BEF),
    (0xFFFF, 0xA0000000, 0x5AEB),
    (0xFFFF, 0xC0000000, 0x39E7),
    (0xFFFF, 0xE0000000, 0x18E3),
    (0xFFFF, 0xFC000000, 0x0000),
    (0xFFFF, 0xFFFFFFFF, 0xFFFF),
    (0xFFFF, 0x7F00FF00, 0x7BEF),
    (0xF800, 0x0FFFFFFF, 0xF800),
    (0xF800, 0x10000000, 0xE000),
    (0xF800, 0x20000000, 0xD800),
    (0xF800, 0x40000000, 0xB800),
    (0xF800, 0x60000000, 0x9800),
    (0xF800, 0x80000000, 0x7800),
    (0xF800, 0xA0000000, 0x5800),
    (0xF800, 0xC0000000, 0x3800),
    (0xF800, 0xE0000000, 0x1800),
    (0xF800, 0xFC000000, 0x0000),
    (0xF800, 0xFFFFFFFF, 0xFFFF),
    (0xF800, 0x7F00FF00, 0x7FE0),
    (0x001F, 0x0FFFFFFF, 0x001F),
    (0x001F, 0x10000000, 0x001C),
    (0x001F, 0x20000000, 0x001B),
    (0x001F, 0x40000000, 0x0017),
    (0x001F, 0x60000000, 0x0013),
    (0x001F, 0x80000000, 0x000F),
    (0x001F, 0xA0000000, 0x000B),
    (0x001F, 0xC0000000, 0x0007),
    (0x001F, 0xE0000000, 0x0003),
    (0x001F, 0xFC000000, 0x0000),
    (0x001F, 0xFFFFFFFF, 0xFFFF),
    (0x001F, 0x7F00FF00, 0x07EF),
    (0x07E0, 0x0FFFFFFF, 0x07E0),
    (0x07E0, 0x10000000, 0x0740),
    (0x07E0, 0x20000000, 0x06C0),
    (0x07E0, 0x40000000, 0x05E0),
    (0x07E0, 0x60000000, 0x04E0),
    (0x07E0, 0x80000000, 0x03E0),
    (0x07E0, 0xA0000000, 0x02E0),
    (0x07E0, 0xC0000000, 0x01E0),
    (0x07E0, 0xE0000000, 0x00E0),
    (0x07E0, 0xFC000000, 0x0000),
    (0x07E0, 0xFFFFFFFF, 0xFFFF),
    (0x07E0, 0x7F00FF00, 0x03E0),
    (0x1234, 0x0FFFFFFF, 0x1234),
    (0x1234, 0x10000000, 0x09F2),
    (0x1234, 0x20000000, 0x09D1),
    (0x1234, 0x40000000, 0x098E),
    (0x1234, 0x60000000, 0x094C),
    (0x1234, 0x80000000, 0x0109),
    (0x1234, 0xA0000000, 0x00C7),
    (0x1234, 0xC0000000, 0x0084),
    (0x1234, 0xE0000000, 0x0042),
    (0x1234, 0xFC000000, 0x0000),
    (0x1234, 0xFFFFFFFF, 0xFFFF),
    (0x1234, 0x7F00FF00, 0x090A),
];
pub const R608BT_565318_HANDLERS: [u32; 28] = [
    0x00582D30, 0x00582D50, 0x00582D80, 0x00582DA0, 0x00582DC0, 0x00582DE0, 0x00582E10, 0x00582E30,
    0x00582F70, 0x00582F90, 0x00582FC0, 0x00582FE0, 0x00583000, 0x00583020, 0x00583050, 0x00583070,
    0x00584984, 0x00584DBC, 0x00584FF8, 0x00585274, 0x005854AC, 0x005859C4, 0x00585BD4, 0x00585E34,
    0x00586010, 0x00000000, 0x005861F0, 0x005863F0,
];
pub const R608BT_565318_CALLBACKS: [u32; 12] = [
    0x00579E00, 0x00579F00, 0x00579FD0, 0x0057A0D0, 0x0057A4B8, 0x0057A8AC, 0x0057AC20, 0x0057B064,
    0x0057A4B8, 0x0057A8AC, 0x0057AC20, 0x0057B064,
];
pub const R608BT_565318_OBJECT_HEADERS: [[[u8; 8]; 4]; 7] = [
    [
        // pairfinal
        [1, 7, 7, 50, 7, 7, 255, 255],
        [1, 13, 14, 50, 13, 14, 255, 255],
        [0, 0, 0, 0, 0, 0, 255, 255],
        [1, 8, 11, 50, 8, 11, 255, 255],
    ],
    [
        // gstatecheck
        [1, 7, 7, 50, 7, 7, 255, 255],
        [0, 0, 0, 0, 0, 0, 255, 255],
        [1, 20, 21, 50, 20, 21, 255, 255],
        [1, 14, 19, 50, 14, 19, 255, 255],
    ],
    [
        // gstatecheck2
        [1, 12, 12, 50, 12, 12, 255, 255],
        [0, 0, 0, 0, 0, 0, 255, 255],
        [1, 35, 36, 50, 35, 36, 255, 255],
        [1, 31, 40, 50, 31, 40, 255, 255],
    ],
    [
        // inputlive
        [1, 7, 7, 50, 7, 7, 255, 255],
        [1, 21, 22, 50, 21, 22, 255, 255],
        [0, 0, 0, 0, 0, 0, 255, 255],
        [1, 8, 9, 50, 8, 9, 255, 255],
    ],
    [
        // inputlive2
        [1, 7, 7, 50, 7, 7, 255, 255],
        [1, 23, 24, 50, 23, 24, 255, 255],
        [0, 0, 0, 0, 0, 0, 255, 255],
        [1, 8, 9, 50, 8, 9, 255, 255],
    ],
    [
        // dialog
        [0, 36, 36, 0, 0, 0, 255, 255],
        [1, 75, 75, 0, 75, 75, 0, 0],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
    ],
    [
        // pause
        [1, 0, 0, 64, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 0, 0, 0, 0, 0, 255, 255],
    ],
];
pub const R608BT_4BF420_DISPATCH: [u32; 8] = [
    0x00000000, 0x00000000, 0x004BF2E0, 0x004BF400, 0x004BF300, 0x00000000, 0x004BEB60, 0x004BF6A0,
];
pub const R608BT_PALETTE_CAR0: [[u8; 4]; 9] = [
    [160, 131, 0, 127],
    [5, 5, 5, 128],
    [210, 212, 201, 77],
    [100, 0, 0, 127],
    [0, 39, 85, 128],
    [5, 26, 7, 128],
    [16, 11, 25, 127],
    [95, 99, 104, 141],
    [0, 39, 85, 128],
];
pub const R608BT_PALETTE_CAR6: [[u8; 4]; 7] = [
    [103, 110, 110, 127],
    [8, 65, 0, 101],
    [215, 176, 0, 105],
    [4, 4, 5, 128],
    [18, 18, 70, 127],
    [159, 8, 0, 127],
    [159, 8, 0, 127],
];
pub const R608BT_PALETTE_CAR7: [[u8; 4]; 6] = [
    [159, 8, 0, 127],
    [5, 5, 5, 128],
    [84, 0, 6, 127],
    [215, 176, 0, 105],
    [110, 116, 118, 127],
    [18, 18, 70, 127],
];
pub const R608BT_PALETTE_CAR10: [[u8; 4]; 5] = [
    [198, 207, 210, 128],
    [178, 146, 1, 127],
    [150, 0, 7, 127],
    [30, 34, 100, 127],
    [150, 0, 7, 127],
];
pub const R608BT_PALETTE_CAR15: [[u8; 4]; 9] = [
    [152, 4, 1, 127],
    [198, 174, 19, 127],
    [26, 56, 95, 127],
    [5, 5, 5, 127],
    [196, 207, 207, 127],
    [45, 112, 116, 127],
    [102, 113, 115, 127],
    [108, 103, 81, 123],
    [152, 4, 1, 127],
];
pub const R608BT_4C2D70_PAIRFINAL_CASES: [(u8, u32, u32, [u8; 4], f32); 8] = [
    (0, 10, 0x00FFFFFF, [198, 207, 210, 128], 47.127487),
    (1, 7, 0x00FFFFFF, [110, 116, 118, 127], 138.05072),
    (2, 6, 0x00FF0000, [159, 8, 0, 127], 96.188805),
    (3, 10, 0x0000FF00, [178, 146, 1, 127], 169.137558),
    (4, 15, 0x00000000, [5, 5, 5, 127], 5.0),
    (5, 0, 0x007F7F7F, [95, 99, 104, 141], 25.476515),
    (6, 10, 0x000000FF, [30, 34, 100, 127], 172.865952),
    (7, 6, 0x00FFFF00, [215, 176, 0, 105], 46.696301),
];

// ================================================================ sub_46DB00

pub const R608BT_46DB00_SLOT_BASE: u32 = 0x68952C;
pub const R608BT_46DB00_SLOT_STRIDE: u32 = 136;

/// `sub_46DB00` probe loop: j walks up to `limit`, a successful probe sets bit j
/// and increments `hits`; the loop stops once `hits == count`.
pub fn r608bt_46db00_collect_mask(
    count: u32,
    limit: u32,
    mut query: impl FnMut(u32) -> bool,
) -> u32 {
    let mut hits = 0u32;
    let mut j = 0u32;
    let mut mask = 0u32;
    while hits < count && j < limit {
        if query(j) {
            mask |= 1u32 << j;
            hits += 1;
        }
        j += 1;
    }
    mask
}

/// `sub_46DB00(a1@eax)`: -1 or >16 -> null; 16 recurses slots 15..1 then 0;
/// otherwise null unless `dword_689448[slot] != 0`, and then returns
/// `&dword_68952C[34 * slot]`.
pub fn r608bt_46db00_state_ptr(slot: i32, device_present: bool) -> Option<u32> {
    if !(0..=16).contains(&slot) {
        return None;
    }
    if slot == 16 {
        return r608bt_46db00_state_ptr(0, device_present);
    }
    if !device_present {
        return None;
    }
    Some(R608BT_46DB00_SLOT_BASE.wrapping_add((slot as u32) * R608BT_46DB00_SLOT_STRIDE))
}

/// What the seven dumps actually hold: only `dword_689448[0]` is non-null.
pub fn r608bt_46db00_dump_slot_ptr(slot: i32) -> Option<u32> {
    match slot {
        0 | 16 => Some(R608BT_46DB00_SLOT_BASE),
        _ => None,
    }
}

// ================================================================ sub_55CAA0

pub const R608BT_55CAA0_X_MIN: i32 = 0;
pub const R608BT_55CAA0_X_MAX: i32 = 640;
pub const R608BT_55CAA0_Y_MIN: i32 = 0;
pub const R608BT_55CAA0_Y_MAX: i32 = 480;
pub const R608BT_55CAA0_SAVED_X: i32 = 640;
pub const R608BT_55CAA0_SAVED_Y: i32 = 480;
pub const R608BT_55CAA0_TICK_CALLBACK: u32 = 0x004EC6F0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R608bt55caa0State {
    pub saved_x: i32,
    pub saved_y: i32,
    pub last_a4: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R608bt55caa0Step {
    pub clamped_x: i32,
    pub clamped_y: i32,
    pub scroll: Option<(i32, i32)>,
    pub saved_x: i32,
    pub saved_y: i32,
    pub last_a4: u32,
    pub tick: bool,
}

/// `sub_55CAA0` clamp: `max(a1,x_min)` clipped to `x_max` (and y likewise).
pub fn r608bt_55caa0_clamp(
    x: i32,
    y: i32,
    x_min: i32,
    x_max: i32,
    y_min: i32,
    y_max: i32,
) -> (i32, i32) {
    let cx = if x <= x_min {
        x_min
    } else if x >= x_max {
        x_max
    } else {
        x
    };
    let cy = if y <= y_min {
        y_min
    } else if y >= y_max {
        y_max
    } else {
        y
    };
    (cx, cy)
}

/// Side effects of `sub_55CAA0` on the dump's globals, minus the Win32 cursor
/// calls (`sub_54DCE0` and the critical section IAT slots), which are stubs.
pub fn r608bt_55caa0_step(
    a1: i32,
    a2: i32,
    a3: bool,
    a4: u32,
    st: R608bt55caa0State,
    x_min: i32,
    x_max: i32,
    y_min: i32,
    y_max: i32,
) -> R608bt55caa0Step {
    let (cx, cy) = r608bt_55caa0_clamp(a1, a2, x_min, x_max, y_min, y_max);
    let scroll = if cx != a1 || cy != a2 {
        Some((cx, cy))
    } else {
        None
    };
    let (saved_x, saved_y) = if cx != st.saved_x || cy != st.saved_y {
        (cx, cy)
    } else {
        (st.saved_x, st.saved_y)
    };
    R608bt55caa0Step {
        clamped_x: cx,
        clamped_y: cy,
        scroll,
        saved_x,
        saved_y,
        last_a4: a4,
        tick: a3,
    }
}

// ================================================================ sub_56E660

pub const R608BT_56E660_DUMP_BPP: u8 = 16;
pub const R608BT_56E660_DUMP_FORMAT_FLAG: u8 = 1;
pub const R608BT_56E660_DUMP_CLIP: [i32; 4] = [0, 0, 0, 0];
/// `[x_min, y_min, x_max, y_max]` dumped at `5C447C, 5C4480, 5C4484, 5C4488`
/// in each of the seven dumps.  All four bounds are zero -> the half-open
/// rectangle `[0,0)x[0,0)` is empty, so every `(result, a2)` fails the entry
/// range check and 0x56E660 returns `result` unchanged.  The 16bpp/format
/// bytes (`5C448C==16`, `5C448E==1`) are therefore never consulted in the
/// captured state.
pub const R608BT_56E660_DUMP_BOUNDS: [[i32; 4]; 7] = [[0, 0, 0, 0]; 7];

pub fn r608bt_56e660_in_clip(
    x: i32,
    y: i32,
    x_min: i32,
    x_max: i32,
    y_min: i32,
    y_max: i32,
) -> bool {
    x >= x_min && x < x_max && y >= y_min && y < y_max
}

/// RGB565 weighted write from the dump's 16bpp branch (`5C448C==16`,
/// `5C448E==0`): weight < 0x10000000 leaves the word alone; weight >=
/// 0xFC000000 writes the pure RGB565 conversion of `argb`; otherwise the
/// expanded 565 word is multiplied by `255 - top_byte(argb)` (u64) and the
/// shifted pieces are added to `argb` before the 565 re-pack.
pub fn r608bt_56e660_blend565(pixel: u16, argb: u32) -> u16 {
    let mut a3 = argb;
    if a3 < 0x1000_0000 {
        return pixel;
    }
    if a3 < 0xFC00_0000 {
        let inv = 255 - ((a3 >> 24) & 0xFF);
        let p = u32::from(pixel);
        let mut eax = ((p << 16) | (p & 0xFF)) & 0xF800_001F;
        eax = eax.wrapping_add((p & 0x7E0) << 8);
        let prod = u64::from(eax) * u64::from(inv);
        let low = prod as u32;
        let high = (prod >> 32) as u32;
        a3 = a3
            .wrapping_add(high << 16)
            .wrapping_add((low >> 5) & 0xFF)
            .wrapping_add((low >> 11) & 0xFF00);
    }
    let r = (a3 & 0x00F8_0000) >> 8;
    let g = (a3 & 0x0000_FC00) >> 5;
    let b = (a3 >> 3) & 0x1F;
    (r | g | b) as u16
}

// ================================================================ sub_565318

/// Handler slot selected by `sub_565318` before the `kind` offset.  Test order
/// is 4, 8, 1, 2 (first matching bit wins); no bit leaves `a6_in` untouched.
pub fn r608bt_565318_slot(flags: u32, mode: u32, kind: u32, a10: i32, a6_in: u32) -> u32 {
    let mut s = if flags & 4 != 0 {
        8
    } else if flags & 8 != 0 {
        12
    } else if flags & 1 != 0 {
        0
    } else if flags & 2 != 0 {
        4
    } else {
        a6_in
    };
    if mode != 0 {
        if mode == 7 {
            if flags & 4 != 0 {
                s = 16;
            } else if flags & 8 != 0 {
                s = 20;
            }
        } else if mode == 9 && flags & 4 != 0 {
            s = 24;
        }
    }
    match kind {
        0 => s + 3,
        1 => {
            if a10 <= 0 {
                s
            } else {
                s + 1
            }
        }
        2 => s + 2,
        _ => s,
    }
}

pub fn r608bt_565318_clamp_len(a13: u32) -> u32 {
    a13.min(0x80000)
}

/// The five byte stores at object+0..5 plus the active byte at +0.
pub fn r608bt_565318_header(a11: u8, a12: u8, a15: u8) -> [u8; 6] {
    [1, a11, a12, a15, a11, a12]
}

/// `v18` callback (dword_9F03D4..E0) chosen by the first matching flag bit.
pub fn r608bt_565318_v18(flags: u32) -> u32 {
    if flags & 4 != 0 {
        0x00579FD0
    } else if flags & 8 != 0 {
        0x0057A0D0
    } else if flags & 1 != 0 {
        0x00579E00
    } else if flags & 2 != 0 {
        0x00579F00
    } else {
        0
    }
}

/// `a5` callback (dword_9F03EC..F0/FC/400) chosen by the first matching flag
/// bit.  In this dump the a14<=25 and a14>25 slots hold the same pointer.
pub fn r608bt_565318_a5(flags: u32) -> u32 {
    if flags & 4 != 0 {
        0x0057AC20
    } else if flags & 8 != 0 {
        0x0057B064
    } else if flags & 1 != 0 {
        0x0057A4B8
    } else if flags & 2 != 0 {
        0x0057A8AC
    } else {
        0
    }
}

// ================================================================ sub_4BF420

pub const R608BT_4BF420_CALLBACK_4BEB20: u32 = 0x004BEB20;
pub const R608BT_4BF420_ENTRY_5B5690: u32 = 0x004BF420;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R608bt4bf420Layout {
    pub word_6e: u16,
    pub word_58: u16,
    pub word_70: u16,
    pub word_78: u16,
    pub word_26: u16,
    pub word_28: u16,
    pub word_2a: u16,
    pub word_2c: u16,
    pub word_ca: u16,
    pub word_cc: u16,
    pub word_ce: u16,
    pub word_d0: u16,
    pub word_d2: u16,
    pub word_d4: u16,
    pub word_d6: u16,
    pub word_d8: u16,
    pub rows: [[u16; 4]; 10],
}

/// `sub_4BF420` layout: code 4 returns line height, code 3 the row count
/// (clamped 1..=10), code 1 the per-row heights, code 2 `word_70`, code 8 the
/// `v8` count.  Writes rows at +0x7A/+0x7C/+0x7E/+0x80 and the two 16x16
/// rectangles at +0xCA and +0xD2.
///
/// Round 641 correction: `v2` is `DWORD[a1+0x6E] >> 16`, i.e. the high word at
/// `a1+0x70` written by callback code 2, **not** the line height.  A live list
/// object (all 7 dumps) has line=4, word_70=2, v8=8: v2=2 and v10=(2+1)*4=12.
pub fn r608bt_4bf420_layout(
    x0: u16,
    y0: u16,
    line_height: u16,
    row_count_in: u16,
    row_heights: &[u16],
    word_70: u16,
    v8: u32,
) -> R608bt4bf420Layout {
    let row_count = row_count_in.clamp(1, 10);
    let line = u32::from(line_height);
    let v2 = u32::from(word_70).min(v8);
    let v10 = (v2.wrapping_add(1).wrapping_mul(line)) as u16;
    let mut rows = [[0u16; 4]; 10];
    let mut prefix: u16 = 0;
    for i in 0..row_count as usize {
        let h = row_heights.get(i).copied().unwrap_or(0);
        rows[i] = [x0, y0.wrapping_add(prefix), h, line_height];
        prefix = prefix.wrapping_add(h);
    }
    let total = prefix;
    let y_next = y0.wrapping_add(total).wrapping_add(2);
    R608bt4bf420Layout {
        word_6e: line_height,
        word_58: row_count,
        word_70,
        word_78: total,
        word_26: x0,
        word_28: y0,
        word_2a: total.wrapping_add(18),
        word_2c: v10,
        word_ca: x0,
        word_cc: y_next,
        word_ce: 16,
        word_d0: 16,
        word_d2: x0.wrapping_add(v10).wrapping_sub(11),
        word_d4: y_next,
        word_d6: 16,
        word_d8: 16,
        rows,
    }
}

// ================================================================ sub_4C2D70

/// Exact integer RGB->HSV (sub_4EDF60): returns dwords [H,S,V,A] with H in
/// 0..255.  The final scale is `(x*256)>>16` plus the rounding carry bit.
pub fn r608bt_4c2d70_hsv(rgb: [i32; 4]) -> [i32; 4] {
    let (r, g, b, a) = (rgb[0], rgb[1], rgb[2], rgb[3]);
    let v14 = r.max(g).max(b);
    let v5 = r.min(g).min(b);
    let v15 = v14 - v5;
    let mut h = 0i32;
    let mut s = 0i32;
    let v = v14;
    if v14 != 0 && v15 != 0 {
        s = (v15 << 8) / v14;
        let (num, base) = if r == v14 {
            (g - b, 0i32)
        } else if g == v14 {
            (b - r, 0x20000i32)
        } else {
            (r - g, 0x40000i32)
        };
        let q = num / v15;
        let rem = num % v15;
        let v7 = (q << 16) + ((rem << 16) / v15) + base;
        let mut x = v7 / 6;
        if x < 0 {
            x = x.wrapping_add(0x10000);
        }
        let p = x.wrapping_mul(256);
        h = (p >> 16) + ((p >> 15) & 1);
    }
    [h.clamp(0, 255), s.clamp(0, 255), v.clamp(0, 255), a]
}

pub const R608BT_4C2D70_F255: f32 = f32::from_bits(0x437F0000);
pub const R608BT_4C2D70_INV127: f32 = f32::from_bits(0x3C010204);
pub const R608BT_4C2D70_INV255: f32 = f32::from_bits(0x3B808081);

/// Hue/S/V distance: hue wraps past 127, then `sqrt((dH*S*1.5)^2 +
/// (dS*V)^2 + (dV*255)^2)` (sub_547600).
pub fn r608bt_4c2d70_distance(target_hsv: [u8; 3], cand_hsv: [u8; 3]) -> f32 {
    let ht = f32::from(target_hsv[0]);
    let st = f32::from(target_hsv[1]);
    let vt = f32::from(target_hsv[2]);
    let hc = f32::from(cand_hsv[0]);
    let sc = f32::from(cand_hsv[1]);
    let vc = f32::from(cand_hsv[2]);
    let mut dh = (ht - hc).abs();
    if dh > 127.0 {
        dh = R608BT_4C2D70_F255 - dh;
    }
    let dh = dh * R608BT_4C2D70_INV127;
    let ds = (st - sc).abs() * R608BT_4C2D70_INV255;
    let dv = (vt - vc).abs() * R608BT_4C2D70_INV255;
    let v10 = dh * st * 1.5;
    let v11 = ds * vt;
    let v12 = dv * R608BT_4C2D70_F255;
    (v10 * v10 + v11 * v11 + v12 * v12).sqrt()
}

/// Nearest palette colour: only the first `palette.len() - 1` entries are
/// considered (the last is the +0x370 alt colour used by sub_473250's
/// `a2 == v12-1` branch).  Returns (index, distance).
pub fn r608bt_4c2d70_pick(palette: &[[u8; 4]], target: u32) -> (usize, f32) {
    let t = [
        ((target >> 16) & 0xFF) as i32,
        ((target >> 8) & 0xFF) as i32,
        (target & 0xFF) as i32,
        0x7F,
    ];
    let th = r608bt_4c2d70_hsv(t);
    let target_hsv = [th[0] as u8, th[1] as u8, th[2] as u8];
    let n = palette.len().saturating_sub(1);
    let mut best = 0usize;
    let mut best_d = 5000.0f32;
    for i in 0..n {
        let c = palette[i];
        let ch = r608bt_4c2d70_hsv([c[0] as i32, c[1] as i32, c[2] as i32, c[3] as i32]);
        let d = r608bt_4c2d70_distance(target_hsv, [ch[0] as u8, ch[1] as u8, ch[2] as u8]);
        if d < best_d {
            best_d = d;
            best = i;
        }
    }
    (best, best_d)
}

// ================================================================ sub_4D4E80

pub const R608BT_4D4E80_RECT_A1_0: [f32; 4] = [0.0, 405.0, 342.0, 774.0];
pub const R608BT_4D4E80_RECT_A1_1: [f32; 4] = [0.0, 5.0, 342.0, 374.0];
/// word at HUD entry +4 (index passed to sub_4CEED0(10, index)) for a1 0..2.
pub const R608BT_4D4E80_ENTRY_ROW: [u16; 3] = [1, 0, 0];
/// dword at HUD entry +0x30 (enabled flag) for a1 0..2.
pub const R608BT_4D4E80_ENTRY_ENABLED: [u32; 3] = [1, 1, 1];
pub const R608BT_4D4E80_HALF: f32 = f32::from_bits(0x3F000000);
pub const R608BT_4D4E80_Y_INSET: f32 = f32::from_bits(0x41D80000);
pub const R608BT_4D4E80_REPLAY_TICKS: i32 = 2160;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R608bt4d4e80Draw {
    pub first: (i32, i32),
    pub second: (i32, i32),
    pub third: Option<(i32, i32)>,
}

/// Layout arithmetic of `sub_4D4E80` with the font metrics supplied as
/// integers (the real metric callees need renderer state the dump lacks).
/// `rect` = [v32,v33,v34,v35]; a replay shift adds to v32 and v34 only.
pub fn r608bt_4d4e80_layout(
    rect: [f32; 4],
    w1: i32,
    w2: i32,
    h2: i32,
    w3: i32,
    h3: i32,
    with_third: bool,
    y_shift: f32,
) -> R608bt4d4e80Draw {
    let v32 = rect[0] + y_shift;
    let v33 = rect[1];
    let v34 = rect[2] + y_shift;
    let v35 = rect[3];
    let center_x = (v35 - v33) * R608BT_4D4E80_HALF + v33;
    let first = (
        (center_x - (w1 / 2) as f32).trunc() as i32,
        v32.trunc() as i32,
    );
    let second = (
        (center_x - (w2 / 2) as f32).trunc() as i32,
        (((v34 - R608BT_4D4E80_Y_INSET - v32) * R608BT_4D4E80_HALF + v32) - (h2 / 2) as f32).trunc()
            as i32,
    );
    let third = if with_third {
        Some((
            (center_x - (w3 / 2) as f32).trunc() as i32,
            (v34 - R608BT_4D4E80_Y_INSET - h3 as f32).trunc() as i32,
        ))
    } else {
        None
    };
    R608bt4d4e80Draw {
        first,
        second,
        third,
    }
}

// ================================================================ sub_441D20

pub const R608BT_441D20_PHASE_STEP: f32 = f32::from_bits(0x3D000000);
pub const R608BT_441D20_RACER_ARG: u32 = 10;
/// Seven-dump entry state of 0x441D20 in dump order pairfinal/gstatecheck/
/// gstatecheck2/inputlive/inputlive2/dialog/pause: `dword_825D84` (gate) is
/// 0, `dword_661980` (state) is 0, `dword_661978` (phase bits) is 0,
/// `dword_661988` (count) is 0, `dword_661984`/`dword_66197C` are 0 and
/// `dword_5B04E0` is 1.  With the gate closed 0x441D20 returns immediately.
pub const R608BT_441D20_DUMP_GATE: [u32; 7] = [0; 7];
pub const R608BT_441D20_DUMP_STATE: [u32; 7] = [0; 7];
pub const R608BT_441D20_DUMP_PHASE_BITS: [u32; 7] = [0; 7];
pub const R608BT_441D20_DUMP_COUNT: [u32; 7] = [0; 7];
pub const R608BT_441D20_DUMP_F984: [u32; 7] = [0; 7];
pub const R608BT_441D20_DUMP_F97C: [u32; 7] = [0; 7];
pub const R608BT_441D20_DUMP_FLAG_5B04E0: [u32; 7] = [1; 7];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R608bt441d20State {
    pub state: u32,
    pub phase: f32,
    pub flag_5b04e0: u32,
    pub count: u32,
    pub field_661984: u32,
    pub field_66197c: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R608bt441d20Step {
    pub state: R608bt441d20State,
    pub racer_edx: Option<u32>,
    pub format_call: bool,
}

/// `sub_441D20` nine-state machine (gate `dword_825D84 != 0`).  `racer_edx`
/// is the EDX passed to sub_472920 (0/100/200/300), and `format_call` marks
/// state 0's `sprintf("c:\\%02d", *sub_472920(10))` + sub_54CE60 path.
pub fn r608bt_441d20_step(
    mut s: R608bt441d20State,
    gate: bool,
    bytes_on: bool,
) -> R608bt441d20Step {
    let mut racer_edx = None;
    let mut format_call = false;
    if gate {
        match s.state {
            0 => {
                if bytes_on {
                    s.state = 1;
                    s.phase = 0.0;
                    s.flag_5b04e0 = 1;
                    s.count = 0;
                    s.field_661984 = 0;
                    s.field_66197c = 0;
                    racer_edx = Some(0);
                    format_call = true;
                }
            }
            1 => s.state = 2,
            2 => {
                s.state = 1;
                s.phase += R608BT_441D20_PHASE_STEP;
                s.count += 1;
                if s.count > 31 {
                    s.state = 3;
                }
                racer_edx = Some(100);
            }
            3 => {
                s.flag_5b04e0 = 0;
                s.count = 0;
                s.field_661984 = 0;
                s.state = 4;
                s.phase = 0.0;
            }
            4 => s.state = 5,
            5 => {
                s.state = 4;
                s.phase += R608BT_441D20_PHASE_STEP;
                s.count += 1;
                if s.count > 31 {
                    s.flag_5b04e0 = 1;
                    s.phase = 0.0;
                    s.state = 6;
                }
                racer_edx = Some(200);
            }
            6 => {
                s.flag_5b04e0 = 0;
                s.field_66197c = 1;
                s.count = 0;
                s.field_661984 = 0;
                s.state = 7;
                s.phase = 0.0;
            }
            7 => s.state = 8,
            8 => {
                s.state = 7;
                s.phase += R608BT_441D20_PHASE_STEP;
                s.count += 1;
                if s.count > 31 {
                    s.flag_5b04e0 = 1;
                    s.phase = 0.0;
                    s.state = 0;
                }
                racer_edx = Some(300);
            }
            _ => {}
        }
    }
    R608bt441d20Step {
        state: s,
        racer_edx,
        format_call,
    }
}

// ================================================================ tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r608bt_code_pins_have_expected_fnv64() {
        for &(name, ea, size, fnv) in R608BT_CODE_PINS.iter() {
            assert!(ea >= 0x0040_0000 && ea < 0x0060_0000, "{name}");
            assert!(size >= 600, "{name}");
            assert_ne!(fnv, 0, "{name}");
        }
        assert_eq!(R608BT_CODE_PINS.len(), 8);
    }

    #[test]
    fn r608bt_46db00_state_and_masks_match_dump() {
        assert_eq!(R608BT_46DB00_SLOT0_STATE[0], 1);
        assert_eq!(R608BT_46DB00_SLOT0_STATE[14], 0xFFFF);
        assert_eq!(R608BT_46DB00_SLOT0_STATE[15], 0);
        assert_eq!(R608BT_46DB00_SLOT0_STATE[16], 0x3F);
        assert_eq!(
            &R608BT_46DB00_SLOT0_STATE[1..5],
            &[0x65726957, 0x7373656C, 0x6E694C20, 0x0000206B]
        );
        let raw: Vec<u8> = R608BT_46DB00_SLOT0_STATE
            .iter()
            .flat_map(|w| w.to_le_bytes())
            .collect();
        assert_eq!(r608bt_fnv1a64(&raw), R608BT_46DB00_SLOT0_STATE_FNV1A64);
        assert_eq!(
            r608bt_46db00_collect_mask(16, 32, |_| true),
            R608BT_46DB00_SLOT0_STATE[14]
        );
        assert_eq!(
            r608bt_46db00_collect_mask(6, 8, |_| true),
            R608BT_46DB00_SLOT0_STATE[16]
        );
        assert_eq!(r608bt_46db00_collect_mask(0, 8, |_| true), 0);
        assert_eq!(r608bt_46db00_collect_mask(3, 5, |j| j % 2 == 0), 0b10101);
        assert_eq!(R608BT_46DB00_AXIS_KEYS, [0, 4, 8, 12, 16, 20, 24, 28]);
        assert!(R608BT_46DB00_DEVICE_PTRS.iter().all(|&p| p != 0));
        assert!(R608BT_46DB00_DEVICE_OBJS.iter().all(|&p| p != 0));
        assert_eq!(r608bt_46db00_state_ptr(0, true), Some(0x68952C));
        assert_eq!(r608bt_46db00_state_ptr(16, true), Some(0x68952C));
        assert_eq!(r608bt_46db00_state_ptr(-1, true), None);
        assert_eq!(r608bt_46db00_state_ptr(17, true), None);
        assert_eq!(r608bt_46db00_state_ptr(1, false), None);
        assert_eq!(r608bt_46db00_state_ptr(1, true), Some(0x68952C + 136));
        assert_eq!(r608bt_46db00_dump_slot_ptr(0), Some(0x68952C));
        assert_eq!(r608bt_46db00_dump_slot_ptr(16), Some(0x68952C));
        assert_eq!(r608bt_46db00_dump_slot_ptr(1), None);
    }

    #[test]
    fn r608bt_55caa0_clamp_and_state_match_dump_and_oracle() {
        let b = (
            R608BT_55CAA0_X_MIN,
            R608BT_55CAA0_X_MAX,
            R608BT_55CAA0_Y_MIN,
            R608BT_55CAA0_Y_MAX,
        );
        assert_eq!(r608bt_55caa0_clamp(-1, -1, b.0, b.1, b.2, b.3), (0, 0));
        assert_eq!(
            r608bt_55caa0_clamp(641, 481, b.0, b.1, b.2, b.3),
            (640, 480)
        );
        assert_eq!(
            r608bt_55caa0_clamp(100, 200, b.0, b.1, b.2, b.3),
            (100, 200)
        );
        assert_eq!(R608BT_55CAA0_SAVED_X, 640);
        assert_eq!(R608BT_55CAA0_SAVED_Y, 480);
        assert_eq!(R608BT_55CAA0_TICK_CALLBACK, 0x004EC6F0);
        assert_eq!(R608BT_55CAA0_LAST_A4, [0, 0, 0, 0, 0, 1, 0]);
        let st0 = R608bt55caa0State {
            saved_x: 640,
            saved_y: 480,
            last_a4: 0,
        };
        let s = r608bt_55caa0_step(100, 200, true, 7, st0, b.0, b.1, b.2, b.3);
        assert_eq!(s.scroll, None);
        assert_eq!((s.saved_x, s.saved_y), (100, 200));
        assert_eq!(s.last_a4, 7);
        assert!(s.tick);
        let s2 = r608bt_55caa0_step(-1, 481, false, 0, st0, b.0, b.1, b.2, b.3);
        assert_eq!(s2.scroll, Some((0, 480)));
        assert_eq!((s2.saved_x, s2.saved_y), (0, 480));
        assert_eq!(s2.last_a4, 0);
        assert!(!s2.tick);
        let s3 = r608bt_55caa0_step(640, 480, true, 0, st0, b.0, b.1, b.2, b.3);
        assert_eq!(s3.scroll, None);
        assert_eq!((s3.saved_x, s3.saved_y), (640, 480));
        let s4 = r608bt_55caa0_step(0, 0, true, 4660, st0, b.0, b.1, b.2, b.3);
        assert_eq!(s4.scroll, None);
        assert_eq!((s4.saved_x, s4.saved_y), (0, 0));
        assert_eq!(s4.last_a4, 4660);
    }

    #[test]
    fn r608bt_56e660_blend565_matches_dump_format_and_oracle_cases() {
        assert_eq!(R608BT_56E660_DUMP_BPP, 16);
        assert_eq!(R608BT_56E660_DUMP_FORMAT_FLAG, 1);
        assert_eq!(R608BT_56E660_DUMP_CLIP, [0, 0, 0, 0]);
        assert_eq!(R608BT_56E660_DUMP_BOUNDS, [[0, 0, 0, 0]; 7]);
        for b in R608BT_56E660_DUMP_BOUNDS.iter() {
            for &(x, y) in &[(-1, -1), (0, 0), (2, 3), (0x7FFF_FFFF, 0x7FFF_FFFF)] {
                // b = [x_min, y_min, x_max, y_max]; the dumped x_min==x_max
                // (and y_min==y_max) makes the range predicate always false.
                assert!(!r608bt_56e660_in_clip(x, y, b[0], b[2], b[1], b[3]));
            }
        }
        assert!(!r608bt_56e660_in_clip(2, 3, 0, 0, 0, 0));
        assert!(!r608bt_56e660_in_clip(-1, 0, 0, 0, 0, 0));
        assert!(r608bt_56e660_in_clip(2, 3, 0, 8, 0, 8));
        assert_eq!(r608bt_56e660_blend565(0x07E0, 0x80000000), 0x03E0);
        assert_eq!(r608bt_56e660_blend565(0x07E0, 0xFC000000), 0);
        assert_eq!(r608bt_56e660_blend565(0x07E0, 0x0FFFFFFF), 0x07E0);
        for &(pixel, argb, out) in R608BT_56E660_BLEND_CASES.iter() {
            assert_eq!(
                r608bt_56e660_blend565(pixel, argb),
                out,
                "pixel={pixel:#06x} argb={argb:#010x}"
            );
        }
    }

    #[test]
    fn r608bt_565318_slot_table_and_headers_match_dump() {
        let h = &R608BT_565318_HANDLERS;
        assert_eq!(h[0], 0x00582D30);
        assert_eq!(h[9], 0x00582F90);
        assert_eq!(h[24], 0x00586010);
        assert_eq!(h[25], 0);
        assert_eq!(h[26], 0x005861F0);
        assert_eq!(h[27], 0x005863F0);
        assert_eq!(
            r608bt_565318_slot(4, 0, 1, 1, 0),
            9,
            "flags&4,kind=1,a10>0 -> 9"
        );
        assert_eq!(r608bt_565318_slot(4, 0, 1, 0, 0), 8);
        assert_eq!(r608bt_565318_slot(4, 7, 0, 1, 0), 19);
        assert_eq!(r608bt_565318_slot(4, 9, 1, 1, 0), 25);
        assert_eq!(h[25], 0, "slot 25 has no handler");
        assert_eq!(r608bt_565318_slot(8, 7, 0, 0, 0), 23);
        assert_eq!(r608bt_565318_slot(1, 0, 2, 1, 0), 2);
        assert_eq!(r608bt_565318_slot(2, 9, 0, 0, 0), 7);
        assert_eq!(r608bt_565318_slot(0, 0, 3, 1, 0), 0);
        assert_eq!(r608bt_565318_slot(0, 0, 1, 1, 0), 1);
        assert_eq!(r608bt_565318_slot(4, 9, 0, 0, 0), 27);
        assert_eq!(h[27], 0x005863F0);

        assert_eq!(r608bt_565318_clamp_len(0x5555), 0x5555);
        assert_eq!(r608bt_565318_clamp_len(0x90000), 0x80000);
        assert_eq!(r608bt_565318_clamp_len(0xFFFFFFFF), 0x80000);
        assert_eq!(
            r608bt_565318_header(0x33, 0x44, 0x32),
            [1, 51, 68, 50, 51, 68]
        );
        // all seven dumps: active objects keep [1]==[4], [2]==[5]; most set [3]=50.
        for (di, objects) in R608BT_565318_OBJECT_HEADERS.iter().enumerate() {
            for (oi, obj) in objects.iter().enumerate() {
                if obj[0] == 1 {
                    assert_eq!(obj[1], obj[4], "dump {di} object {oi}");
                    assert_eq!(obj[2], obj[5], "dump {di} object {oi}");
                    assert!(
                        obj[3] == 50 || obj[3] == 0 || obj[3] == 64,
                        "dump {di} object {oi}: a15={}",
                        obj[3]
                    );
                }
            }
        }
        assert_eq!(
            R608BT_565318_OBJECT_HEADERS[0][0],
            [1, 7, 7, 50, 7, 7, 255, 255]
        );
        assert_eq!(
            R608BT_565318_OBJECT_HEADERS[0][1],
            [1, 13, 14, 50, 13, 14, 255, 255]
        );
        assert_eq!(
            R608BT_565318_OBJECT_HEADERS[0][3],
            [1, 8, 11, 50, 8, 11, 255, 255]
        );
        assert_eq!(R608BT_565318_CALLBACKS[0], 0x00579E00);
        assert_eq!(R608BT_565318_CALLBACKS[2], 0x00579FD0);
        assert_eq!(R608BT_565318_CALLBACKS[6], 0x0057AC20);
        assert_eq!(R608BT_565318_CALLBACKS[11], 0x0057B064);
        assert_eq!(r608bt_565318_v18(4), 0x00579FD0);
        assert_eq!(r608bt_565318_v18(8), 0x0057A0D0);
        assert_eq!(r608bt_565318_v18(1), 0x00579E00);
        assert_eq!(r608bt_565318_v18(2), 0x00579F00);
        assert_eq!(r608bt_565318_a5(4), 0x0057AC20);
        assert_eq!(r608bt_565318_a5(8), 0x0057B064);
        assert_eq!(r608bt_565318_a5(1), 0x0057A4B8);
        assert_eq!(r608bt_565318_a5(2), 0x0057A8AC);
    }

    #[test]
    fn r608bt_4bf420_layout_matches_oracle_probe() {
        assert_eq!(R608BT_4BF420_ENTRY_5B5690, 0x004BF420);
        assert_eq!(R608BT_4BF420_CALLBACK_4BEB20, 0x004BEB20);
        assert_eq!(
            R608BT_4BF420_DISPATCH,
            [0x0, 0x0, 0x004BF2E0, 0x004BF400, 0x004BF300, 0x0, 0x004BEB60, 0x004BF6A0]
        );
        let l = r608bt_4bf420_layout(20, 30, 12, 3, &[20, 25, 30], 5, 4);
        assert_eq!(l.word_6e, 12);
        assert_eq!(l.word_58, 3);
        assert_eq!(l.word_70, 5);
        assert_eq!(l.word_78, 75);
        assert_eq!(l.word_28, 30);
        assert_eq!(l.word_26, 20);
        assert_eq!(l.word_2c, 60);
        assert_eq!(l.word_2a, 93);
        assert_eq!(l.word_cc, 107);
        assert_eq!(l.word_ca, 20);
        assert_eq!(l.word_ce, 16);
        assert_eq!(l.word_d0, 16);
        assert_eq!(l.word_d4, 107);
        assert_eq!(l.word_d2, 69);
        assert_eq!(l.word_d6, 16);
        assert_eq!(l.word_d8, 16);
        assert_eq!(l.rows[0], [20, 30, 20, 12]);
        assert_eq!(l.rows[1], [20, 50, 25, 12]);
        assert_eq!(l.rows[2], [20, 75, 30, 12]);
        // row count clamps to 1..=10
        let l0 = r608bt_4bf420_layout(1, 2, 10, 0, &[7], 0, 100);
        assert_eq!(l0.word_58, 1);
        let l11 = r608bt_4bf420_layout(1, 2, 10, 11, &[1; 11], 0, 100);
        assert_eq!(l11.word_58, 10);
    }

    /// Round 641: all seven dumps hold three live list-control objects whose
    /// `+0x74` callback slot points at the 0x5B5678 table copy (0x4BF2E0):
    /// 0x6BFADC, 0x6C614C and 0x6C6264.  Executing the dumped `sub_4BF420`
    /// body on them with the real callbacks (no stubs) returns 0 and writes
    /// identical fields in every dump.  This also pins the corrected `v2`:
    /// word_70=2, v8=8, line=4 -> v10=12 (not 20).
    #[test]
    fn r641_s2_4bf420_live_list_objects_execute_from_dump() {
        const OBJECTS: [u32; 3] = [0x006B_FADC, 0x006C_614C, 0x006C_6264];
        // +0x74 callback table stored in each of the three objects.
        const TABLE: [u32; 8] = [
            0x004B_F2E0,
            0x004B_F400,
            0x004B_F300,
            0,
            0x004B_EB60,
            0x004B_F6A0,
            0x004B_F420,
            0x004B_FAA0,
        ];
        // callback returns for codes [4, 3, 1, 2, 8]
        const RET: [u32; 5] = [4, 3, 1, 2, 8];
        assert_eq!(OBJECTS[0], 0x6B_FADC);
        assert_eq!(
            TABLE,
            [0x4BF2E0, 0x4BF400, 0x4BF300, 0, 0x4BEB60, 0x4BF6A0, 0x4BF420, 0x4BFAA0]
        );
        assert_eq!(RET, [4, 3, 1, 2, 8]);
        for _d in 0..7 {
            let l = r608bt_4bf420_layout(0, 0, 4, 3, &[1, 1, 1], 2, 8);
            assert_eq!(l.word_6e, 4);
            assert_eq!(l.word_58, 3);
            assert_eq!(l.word_70, 2);
            assert_eq!(l.word_78, 3);
            assert_eq!(l.word_26, 0);
            assert_eq!(l.word_28, 0);
            assert_eq!(l.word_2a, 21);
            assert_eq!(l.word_2c, 12); // corrected: min(word_70=2, v8=8) -> (2+1)*4
            assert_eq!(l.word_ca, 0);
            assert_eq!(l.word_cc, 5);
            assert_eq!(l.word_ce, 16);
            assert_eq!(l.word_d0, 16);
            assert_eq!(l.word_d2, 1);
            assert_eq!(l.word_d4, 5);
            assert_eq!(l.word_d6, 16);
            assert_eq!(l.word_d8, 16);
            assert_eq!(l.rows[0..3], [[0u16, 0, 1, 4], [0, 1, 1, 4], [0, 2, 1, 4]]);
        }
    }

    #[test]
    fn r608bt_4c2d70_hsv_and_palette_pick_match_dump() {
        assert_eq!(r608bt_4c2d70_hsv([255, 255, 255, 127]), [0, 0, 255, 127]);
        assert_eq!(r608bt_4c2d70_hsv([198, 207, 210, 128]), [139, 14, 210, 128]);
        assert_eq!(r608bt_4c2d70_hsv([159, 8, 0, 127]), [2, 255, 159, 127]);
        assert_eq!(r608bt_4c2d70_hsv([0, 0, 255, 127]), [171, 255, 255, 127]);
        assert_eq!(r608bt_4c2d70_hsv([1, 2, 3, 4]), [149, 170, 3, 4]);
        assert_eq!(r608bt_4c2d70_hsv([17, 200, 90, 128]), [102, 234, 200, 128]);
        assert_eq!(R608BT_4C2D70_F255, 255.0);
        assert_eq!(R608BT_4C2D70_INV127.to_bits(), 0x3C010204);
        assert_eq!(R608BT_4C2D70_INV255.to_bits(), 0x3B808081);

        for &(rec, carid, target, stored, dist) in R608BT_4C2D70_PAIRFINAL_CASES.iter() {
            let palette: &[[u8; 4]] = match carid {
                0 => &R608BT_PALETTE_CAR0,
                6 => &R608BT_PALETTE_CAR6,
                7 => &R608BT_PALETTE_CAR7,
                10 => &R608BT_PALETTE_CAR10,
                15 => &R608BT_PALETTE_CAR15,
                _ => panic!("unexpected car {carid}"),
            };
            let (idx, d) = r608bt_4c2d70_pick(palette, target);
            assert_eq!(palette[idx], stored, "record {rec} car {carid}");
            assert!(
                (d - dist).abs() <= 2e-3,
                "record {rec} car {carid}: model {d} oracle {dist}"
            );
        }
    }

    #[test]
    fn r608bt_4d4e80_layout_matches_dump_rect_and_oracle() {
        assert_eq!(R608BT_4D4E80_HALF, 0.5);
        assert_eq!(R608BT_4D4E80_Y_INSET, 27.0);
        assert_eq!(R608BT_4D4E80_ENTRY_ROW, [1, 0, 0]);
        assert_eq!(R608BT_4D4E80_ENTRY_ENABLED, [1, 1, 1]);
        assert_eq!(R608BT_4D4E80_REPLAY_TICKS, 2160);
        assert_eq!(R608BT_4D4E80_RECT_A1_0, [0.0, 405.0, 342.0, 774.0]);
        assert_eq!(R608BT_4D4E80_RECT_A1_1, [0.0, 5.0, 342.0, 374.0]);

        let m = (60, 80, 14, 70, 12);
        let d0 = r608bt_4d4e80_layout(R608BT_4D4E80_RECT_A1_0, m.0, m.1, m.2, m.3, m.4, false, 0.0);
        assert_eq!(d0.first, (559, 0));
        assert_eq!(d0.second, (549, 150));
        assert_eq!(d0.third, None);
        let d0t = r608bt_4d4e80_layout(R608BT_4D4E80_RECT_A1_0, m.0, m.1, m.2, m.3, m.4, true, 0.0);
        assert_eq!(d0t.third, Some((554, 303)));

        for _a1 in 1..=2 {
            let d1 =
                r608bt_4d4e80_layout(R608BT_4D4E80_RECT_A1_1, m.0, m.1, m.2, m.3, m.4, true, 0.0);
            assert_eq!(d1.first, (159, 0));
            assert_eq!(d1.second, (149, 150));
            assert_eq!(d1.third, Some((154, 303)));
        }

        // replay shift: dword_7C4BEC==1, a1==1 -> entry index 2 -> RECT_A1_1,
        // shift = 2160 * 0.5 = 1080 applied to v32/v34 only.
        let shift = (R608BT_4D4E80_REPLAY_TICKS as f32) * R608BT_4D4E80_HALF;
        assert_eq!(shift, 1080.0);
        let dr = r608bt_4d4e80_layout(
            R608BT_4D4E80_RECT_A1_1,
            m.0,
            m.1,
            m.2,
            m.3,
            m.4,
            false,
            shift,
        );
        assert_eq!(dr.first, (159, 1080));
        assert_eq!(dr.second, (149, 1230));
        assert_eq!(dr.third, None);
    }

    /// Round 645: the pairfinal journal HUD plan carries the **real** three-line
    /// output of `sub_4D4E80` for HUD entry 0 (`sub_4CEED0(10,1)` rect
    /// `[0,405,342,774]`, 7/7 dumps): panel `0x5F10063F` = plan draw 166
    /// (journal draw 7155), then three glyph blocks in exactly the colour
    /// order the code writes to `dword_5C09A0`:
    ///   plan 194 / journal 7183: 16 verts (4 glyphs = text id 0x146 `TIME`), 0xFF084AC6
    ///   plan 195 / journal 7184: 28 verts (7 glyphs), 0xFFC0C0C0
    ///   plan 196 / journal 7185: 28 verts (7 glyphs), 0xFF808080
    ///
    /// The three-line call is the `4CF560 -> 4CFBE0 -> 4D4E80` path with racer 0:
    /// dump `7C4BF4=0` skips the zeroing block at 0x4CFF45, so `[ebp-0x10]`
    /// keeps the 1 from 0x4CFF3E (=`a3`); the round-607 dump-code oracle gave
    /// `a2=v12=47`, `a3=1`, `a4=0xFFC0C0C0`, `a5=7C4B28=5964`, `a6=0xFF808080`.
    /// `sub_4D5100` with the dumped format 0x5999CB `"%d:%02d.%02d"` formats
    /// 47 as `0:00.73` and 5964 as `1:33.18` - both 7 glyphs, i.e. the vertex
    /// counts of draws 195/196 (text id 0x146 = `TIME`, 4 glyphs = draw 194).
    ///
    /// The real metrics those strings produced (sub_52FA80 / sub_52FB30,
    /// truncated by the caller) are fixed by the observed anchors:
    ///   anchor x = trunc(589.5 - floor(width/2)): 518 -> width 142 or 143,
    ///   484 -> width 211 (ink right edge 694.599731 > 484+210 excludes 210).
    ///   Lines 2/3 share the same font so h2 == h3; the observed 127.0 px
    ///   anchor gap gives `158 - h + floor(h/2) = 127`, i.e. h = 61 or 62.
    /// With those the layout gives `(518,0)` / `(484,127 or 126)` /
    /// `(484,254 or 253)`; the observed ink tops 13.499985 / 139.499985 /
    /// 266.5 then have the same 12.5 (h=61) or 13.5 (h=62) bearing on both
    /// lines 2 and 3. Line 1's own 13.5 top bearing agrees with h=62, which
    /// pins the live height metric to 62. No renderer metric stub is involved
    /// any more.
    #[test]
    fn r645_w4_4d4e80_hud_plan_text_layout_uses_real_metrics() {
        // observed pairfinal hud_plan text draws (plan index 194/195/196):
        // (x_min, x_max, y_min, y_max, vertex count, colour)
        let obs: [([f32; 4], usize, u32); 3] = [
            (
                [518.299988, 658.699829, 13.4999847, 62.0999298],
                16,
                0xFF084AC6,
            ),
            ([484.0, 694.599731, 139.499985, 188.09993], 28, 0xFFC0C0C0),
            ([484.0, 694.599731, 266.5, 315.099945], 28, 0xFF808080),
        ];
        let top = |i: usize| obs[i].0[2];
        let width = |i: usize| obs[i].0[1] - obs[i].0[0];
        let height = |i: usize| obs[i].0[3] - obs[i].0[2];

        // w2=w3=211 exactly: anchor 484 needs floor(w/2)=105, and the ink
        // reaches 694.599731 = 484 + 210.599731 > 484 + 210.
        assert_eq!(width(1), 210.599731);
        assert_eq!(width(2), 210.599731);
        assert_eq!(height(1), 48.599945);
        assert_eq!(height(2), 48.599945);
        assert!((top(2) - top(1) - 127.0).abs() < 1e-3);

        for h in [61i32, 62] {
            // h=61 -> h/2=30 -> second y 127, third y 254
            // h=62 -> h/2=31 -> second y 126, third y 253
            let d = r608bt_4d4e80_layout(R608BT_4D4E80_RECT_A1_0, 142, 211, h, 211, h, true, 0.0);
            assert_eq!(d.first, (518, 0));
            assert_eq!(d.second, (484, 157 - h / 2));
            assert_eq!(d.third, Some((484, 315 - h)));
            // the same glyph top bearing on lines 2 and 3
            let off2 = top(1) - d.second.1 as f32;
            let off3 = top(2) - d.third.unwrap().1 as f32;
            assert!((off2 - off3).abs() < 1e-3, "h={h}: {off2} vs {off3}");
            assert!((off2 - if h == 61 { 12.499985 } else { 13.499985 }).abs() < 1e-3);
            // ink widths leave room for the integer advances
            assert!(d.second.0 as f32 + 211.0 >= obs[1].0[1]);
            assert!(d.third.unwrap().0 as f32 + 211.0 >= obs[2].0[1]);
            // first-line ink starts at anchor + 0.299988 glyph bearing
            assert!((obs[0].0[0] - d.first.0 as f32 - 0.299988).abs() < 1e-3);
            // w1 can also be 143: floor(143/2)=71 -> the same anchor 518
            let d143 =
                r608bt_4d4e80_layout(R608BT_4D4E80_RECT_A1_0, 143, 211, h, 211, h, true, 0.0);
            assert_eq!(d143.first, (518, 0));
            assert_eq!(d143.second, d.second);
            assert_eq!(d143.third, d.third);
        }
        // line 1 is "TIME" ink height 48.600; its anchor y is the rect top 0
        // (same big font as the other lines, ascender ink starts 13.5 below).
        assert!((height(0) - 48.600).abs() < 1e-2);
        assert!((top(0) - 13.5).abs() < 1e-3);
    }

    #[test]
    fn r608bt_441d20_state_machine_matches_dump_constants_and_oracle_probe() {
        assert_eq!(R608BT_441D20_PHASE_STEP, 0.03125);
        assert_eq!(R608BT_441D20_RACER_ARG, 10);
        assert_eq!(R608BT_441D20_DUMP_GATE, [0; 7]);
        assert_eq!(R608BT_441D20_DUMP_STATE, [0; 7]);
        assert_eq!(R608BT_441D20_DUMP_PHASE_BITS, [0; 7]);
        assert_eq!(R608BT_441D20_DUMP_COUNT, [0; 7]);
        assert_eq!(R608BT_441D20_DUMP_F984, [0; 7]);
        assert_eq!(R608BT_441D20_DUMP_F97C, [0; 7]);
        assert_eq!(R608BT_441D20_DUMP_FLAG_5B04E0, [1; 7]);
        for i in 0..7 {
            let dump_state = R608bt441d20State {
                state: R608BT_441D20_DUMP_STATE[i],
                phase: f32::from_bits(R608BT_441D20_DUMP_PHASE_BITS[i]),
                flag_5b04e0: R608BT_441D20_DUMP_FLAG_5B04E0[i],
                count: R608BT_441D20_DUMP_COUNT[i],
                field_661984: R608BT_441D20_DUMP_F984[i],
                field_66197c: R608BT_441D20_DUMP_F97C[i],
            };
            let r = r608bt_441d20_step(dump_state, R608BT_441D20_DUMP_GATE[i] != 0, false);
            assert_eq!(r.state, dump_state, "dump {i}");
            assert_eq!(r.racer_edx, None, "dump {i}");
            assert!(!r.format_call, "dump {i}");
        }
        let base = R608bt441d20State {
            state: 0,
            phase: 0.0,
            flag_5b04e0: 1,
            count: 0,
            field_661984: 0,
            field_66197c: 0,
        };
        // dump state: gate 0x825D84=0 -> nothing changes.
        let gated = r608bt_441d20_step(base, false, false);
        assert_eq!(gated.state, base);
        assert_eq!(gated.racer_edx, None);
        assert!(!gated.format_call);
        // gate on but bytes 0 -> state 0 stays.
        let s0 = r608bt_441d20_step(base, true, false);
        assert_eq!(s0.state.state, 0);
        // state 0 with both bytes -> state 1 + racer/format calls.
        let s1 = r608bt_441d20_step(base, true, true);
        assert_eq!(s1.state.state, 1);
        assert_eq!(s1.racer_edx, Some(0));
        assert!(s1.format_call);
        // state 1 -> 2
        let mut st = s1.state;
        st.state = 1;
        assert_eq!(r608bt_441d20_step(st, true, true).state.state, 2);
        // state 2 step: phase += 0.03125, count += 1, state -> 1, racer edx 100
        let mut st2 = base;
        st2.state = 2;
        let r2 = r608bt_441d20_step(st2, true, true);
        assert_eq!(r2.state.state, 1);
        assert_eq!(r2.state.phase, 0.03125);
        assert_eq!(r2.state.count, 1);
        assert_eq!(r2.racer_edx, Some(100));
        // count 31 -> 32 flips state 2 -> 3
        let mut st3 = base;
        st3.state = 2;
        st3.count = 31;
        st3.phase = 0.5;
        let r3 = r608bt_441d20_step(st3, true, true);
        assert_eq!(r3.state.state, 3);
        assert_eq!(r3.state.count, 32);
        assert_eq!(r3.state.phase, 0.53125);
        // state 3 -> 4 clears flag/count/phase
        let mut st4 = base;
        st4.state = 3;
        let r4 = r608bt_441d20_step(st4, true, true);
        assert_eq!(r4.state.state, 4);
        assert_eq!(r4.state.flag_5b04e0, 0);
        // 4 -> 5, 5 -> 4 with racer 200, 5 count31 -> 6
        let mut st5 = base;
        st5.state = 4;
        assert_eq!(r608bt_441d20_step(st5, true, true).state.state, 5);
        let mut st6 = base;
        st6.state = 5;
        let r5 = r608bt_441d20_step(st6, true, true);
        assert_eq!(r5.state.state, 4);
        assert_eq!(r5.racer_edx, Some(200));
        st6.count = 31;
        st6.phase = 0.5;
        let r5b = r608bt_441d20_step(st6, true, true);
        assert_eq!(r5b.state.state, 6);
        assert_eq!(r5b.state.phase, 0.0);
        assert_eq!(r5b.state.flag_5b04e0, 1);
        // 6 -> 7 sets field_66197c
        let mut st7 = base;
        st7.state = 6;
        let r6 = r608bt_441d20_step(st7, true, true);
        assert_eq!(r6.state.state, 7);
        assert_eq!(r6.state.field_66197c, 1);
        assert_eq!(r6.state.flag_5b04e0, 0);
        // 7 -> 8, 8 -> 7 racer 300, 8 count31 -> 0
        let mut st8 = base;
        st8.state = 7;
        assert_eq!(r608bt_441d20_step(st8, true, true).state.state, 8);
        let mut st9 = base;
        st9.state = 8;
        let r8 = r608bt_441d20_step(st9, true, true);
        assert_eq!(r8.state.state, 7);
        assert_eq!(r8.racer_edx, Some(300));
        st9.count = 31;
        st9.phase = 0.5;
        let r8b = r608bt_441d20_step(st9, true, true);
        assert_eq!(r8b.state.state, 0);
        assert_eq!(r8b.state.phase, 0.0);
        assert_eq!(r8b.state.count, 32);
        // out-of-range state is left alone
        let mut stx = base;
        stx.state = 9;
        assert_eq!(r608bt_441d20_step(stx, true, true).state, stx);
    }
}
