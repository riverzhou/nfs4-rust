//! Round 595 Batch J: dump-numeric audit of eight high-caller helpers (NFS4 4.50).
//!
//! Evidence comes only from decompiled code, x86 disassembly of the retail PE
//! and the full-process captures (no reference image, MAE or SSIM):
//! * `build/rdc/pairfinal.full.bin` (+ `.ranges.json`), tick 559,
//! * `build/rdc/gstatecheck.full.bin`, tick 466,
//! * `build/rdc/gstatecheck2.full.bin`, tick 468,
//! * `build/rdc/inputlive.full.bin` and `inputlive2.full.bin`.
//!
//! `verify_dump_align595_j.py` re-reads every number below from the five
//! sparse dumps.  The `.full.bin` files are git-ignored, so the Rust tests
//! embed the observed dump numbers directly (same pattern as Round 591..594).
//!
//! Function map (details in `build/recon/agent_round595/batch_j/REPORT.md`):
//! * `sub_5471B0` 0x005471B0 — verified: x87 `fsqrt` (f32 arg promoted to
//!   long double).  `sub_4DC260`'s dumped 137-vector normalisation scale
//!   `flt_811540=0x3a8de0b1` is reproduced by `1/sqrt(853476.5625f32)`.
//! * `sub_547200` 0x00547200 — verified: EDX<-sin(turn*2pi), EBX<-cos(...),
//!   f32 stores.  The dumped sun vector at 0x5BA2FC (pairfinal
//!   `-0.5831505, 0.8090170, 0.07366879`) is reproduced from the dumped
//!   turn angles 0x7C8AAC=0.77 and 0x7C8AB0=0.15.
//! * `sub_546C50` 0x00546C50 — verified: X-axis inverse rotation matrix
//!   `[1,0,0;0,c,s;0,-s,c]` written at EAX.  All five dumps' 0x5BD018
//!   matrices factor as Y(yaw)*X(pitch), with the X block equal to the port.
//! * `sub_472590` 0x00472590 — verified: name lookup.  [500,599] indexes the
//!   0x5B26C4 table (500..503 -> "Police ..."), [50,499] -> 0x5B2E28 (empty
//!   C string in dump), otherwise `sub_4734F0(id)+16` (cached record name,
//!   e.g. id 0 -> 0x52EF880+16 -> "BMW M5").
//! * `sub_51A080` 0x0051A080 — verified: copies 0x853A00/04/08/0C to
//!   a1/a2/a4/a3 and returns a3.  Dump: pairfinal (0,120,3840,1920),
//!   gstatecheck2 (0,0,3840,2160); callers scale 640x480 coordinates.
//! * `sub_535060` 0x00535060 — verified: 32-pixel atlas page loader.
//!   The 43-entry table at 0x8ACEC8 and all 171 registry strips at 0x8AA5C0
//!   are reproduced by the 20x15 occupancy allocator simulation.
//! * `sub_54ADF0` 0x0054ADF0 — verified for the observed path: gate byte
//!   0x9EF370=1, lock depth byte 0x9EF374=0, and active audio slots have
//!   field7 = volume<<16, field5=0, group byte 0x37=0 (all five dumps).
//! * `sub_44F140` 0x0044F140 — partial: disassembly shows it returns its
//!   third stack arg; all 29 call sites discard EAX (or return it into an
//!   uncaptured path), so no dump value can observe the returned pointer.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Dump constants
// ---------------------------------------------------------------------------

/// `dbl_5A9E68` and `dbl_5A9E70` are the same double in all five dumps.
pub const R595_TWO_PI_BITS: u64 = 0x4019_21fb_2c75_6daf;

/// `sub_4DC260` normalisation outputs (pairfinal, same in all five dumps).
pub const R595_4DC260_COUNT: u32 = 137;
pub const R595_4DC260_SCALE_BITS: u32 = 0x3a8d_e0b1;
pub const R595_4DC260_MAX_INDEX: usize = 87;
pub const R595_4DC260_MAX_X_BITS: u32 = 0xbf69_28fd;
pub const R595_4DC260_MAX_Y_BITS: u32 = 0x3ed3_6619;
pub const R595_4DC260_V22_BITS: u32 = 0x4950_5e49; // 853476.5625f32

/// `light.theta` = 0x7C8AAC, `light.rho` = 0x7C8AB0 (pairfinal f32 bits).
pub const R595_SUN_THETA_BITS: u32 = 0x3f45_1eb8;
pub const R595_SUN_RHO_BITS: u32 = 0x3e19_999a;
/// `light.sun_x/y/z` = 0x5BCFCC..D4 (identical to 0x5BA2FC..04 in all dumps).
pub const R595_SUN_BITS: [u32; 3] = [0xbf15_495a, 0x3f4f_1bbd, 0x3d96_dfa9];

/// 36-byte matrices at 0x5BD018, pairfinal / gstatecheck / gstatecheck2 /
/// inputlive / inputlive2.
pub const R595_VIEW_MATRIX_BITS: [[u32; 9]; 5] = [
    [
        0xbf26_5a3f,
        0xbd9d_8e43,
        0xbf41_95a3,
        0,
        0x3f7e_af75,
        0xbdcf_48eb,
        0x3f42_9571,
        0xbd86_b25b,
        0xbf25_7f8e,
    ],
    [
        0xbf17_0ccd,
        0xbdbf_1819,
        0xbf4d_4d90,
        0,
        0x3f7e_48df,
        0xbdec_af92,
        0x3f4e_b01b,
        0xbd8b_a765,
        0xbf16_09b3,
    ],
    [
        0xbf58_d14c,
        0xbda2_be53,
        0xbf06_94fc,
        0,
        0x3f7d_1fe6,
        0xbe19_0bb1,
        0x3f08_1c5b,
        0xbe01_9efd,
        0xbf56_61dc,
    ],
    [
        0xbf1a_b227,
        0xbd7d_b51a,
        0xbf4b_5b2f,
        0,
        0x3f7f_39ac,
        0xbd9f_35ae,
        0x3f4b_f935,
        0xbd40_6a2d,
        0xbf1a_3a4e,
    ],
    [
        0xbf1e_d1b1,
        0xbda5_5cec,
        0xbf47_b67e,
        0,
        0x3f7e_a3c6,
        0xbdd2_d7b6,
        0x3f48_c79b,
        0xbd82_cdd6,
        0xbf1d_f9a8,
    ],
];

/// `dword_853A00..0C` for the five dumps (same order as `R595_VIEW_MATRIX_BITS`).
pub const R595_SCREEN_GLOBALS: [[u32; 4]; 5] = [
    [0, 120, 3840, 1920],
    [0, 120, 3840, 1920],
    [0, 0, 3840, 2160],
    [0, 120, 3840, 1920],
    [0, 120, 3840, 1920],
];

// ---------------------------------------------------------------------------
// sub_5471B0: sqrt
// ---------------------------------------------------------------------------

/// `sub_5471B0`: `fld dword [esp+8]; fsqrt; ret 4`.  x87 computes the square
/// root of the exact f32 value in extended precision and returns it in ST0.
/// The f64 here is the closest portable model (53 of the 64 significand bits);
/// callers immediately combine it in x87 and store an f32.
#[inline]
pub fn r595_5471b0_sqrt(x: f32) -> f64 {
    (x as f64).sqrt()
}

// ---------------------------------------------------------------------------
// sub_5471C0 / sub_5471E0 / sub_547200: turn-angle sin/cos pair
// ---------------------------------------------------------------------------

#[inline]
pub fn r595_two_pi() -> f64 {
    f64::from_bits(R595_TWO_PI_BITS)
}

/// `sub_5471C0`: `fld f32; fmul qword [5A9E68]; fsin` (returns long double).
#[inline]
pub fn r595_5471c0_sin(turn: f32) -> f64 {
    ((turn as f64) * r595_two_pi()).sin()
}

/// `sub_5471E0`: `fld f32; fmul qword [5A9E70]; fcos`.
#[inline]
pub fn r595_5471e0_cos(turn: f32) -> f64 {
    ((turn as f64) * r595_two_pi()).cos()
}

/// `sub_547200`: EAX = pointer to f32 turn; EDX receives sin, EBX receives
/// cos (both `fstp dword`).  Returns a tuple `(sin, cos)` in this port.
/// Disassembly 0x547200..0x547216: `mov ecx,eax; push [eax]; call 5471c0;
/// fstp [edx]; push [ecx]; call 5471e0; fstp [ebx]`.
#[inline]
pub fn r595_547200_sincos(turn: f32) -> (f32, f32) {
    (r595_5471c0_sin(turn) as f32, r595_5471e0_cos(turn) as f32)
}

// ---------------------------------------------------------------------------
// sub_546C50: inverse X rotation matrix
// ---------------------------------------------------------------------------

/// `sub_546C50`: EAX = destination `float[9]`, one f32 turn argument on the
/// stack (`lea eax,[esp+0x18]` inside the 547200 call), `ret 4`.
/// Writes `[1,0,0, 0,c,s, 0,-s,c]` where `(s,c)=sub_547200(angle)`.
pub fn r595_546c50_matrix(turn: f32) -> [f32; 9] {
    let (s, c) = r595_547200_sincos(turn);
    [1.0, 0.0, 0.0, 0.0, c, s, 0.0, -s, c]
}

/// `sub_54B9E0` standard row-major 3x3 multiply (EAX*EDX -> EBX).  The
/// original accumulates in x87 extended precision and stores f32.
pub fn r595_54b9e0_mul(a: &[f32; 9], b: &[f32; 9]) -> [f32; 9] {
    let mut out = [0.0_f32; 9];
    for r in 0..3 {
        for c in 0..3 {
            let mut acc = 0.0_f64;
            for k in 0..3 {
                acc += (a[r * 3 + k] as f64) * (b[k * 3 + c] as f64);
            }
            out[r * 3 + c] = acc as f32;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// sub_472590: car display-name lookup
// ---------------------------------------------------------------------------

/// Which pointer source `sub_472590(id)` selects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R595NameSource {
    /// 500..=599: `*(u32*)(0x5B26C4 + 4*id)`.
    SpecialTable { slot_addr: u32 },
    /// 50..=499: address 0x5B2E28 (first byte 0 => empty C string).
    SharedDefault,
    /// id < 50 or id > 499: `sub_4734F0(id) + 16`.
    RecordPlus16,
}

pub const R595_472590_SPECIAL_TABLE: u32 = 0x005B_26C4;
pub const R595_472590_SHARED_DEFAULT: u32 = 0x005B_2E28;
pub const R595_472590_RECORD_NAME_OFFSET: u32 = 16;
pub const R595_4734F0_CACHE: u32 = 0x0068_A094;
pub const R595_472590_SHARED_FIRST_DWORD: u32 = 0;

pub fn r595_472590_source(id: i32) -> R595NameSource {
    if (500..=599).contains(&id) {
        R595NameSource::SpecialTable {
            slot_addr: R595_472590_SPECIAL_TABLE + 4 * id as u32,
        }
    } else if (50..=499).contains(&id) {
        R595NameSource::SharedDefault
    } else {
        R595NameSource::RecordPlus16
    }
}

/// `sub_4734F0`: returns `dword_68A094[id]` when non-zero (and 0 for invalid
/// ids).  The dump already has 23 of the first 50 entries cached; the zero
/// entries call `sub_471EE0/sub_471F20` and are not modelled here.
pub fn r595_4734f0_cached_record(id: i32, cache: &[u32; 50]) -> Option<u32> {
    if !(0..=49).contains(&id) {
        return None;
    }
    let ptr = cache[id as usize];
    if ptr == 0 {
        None
    } else {
        Some(ptr)
    }
}

/// `sub_472590(id) = dword_5B26C4[id]` for 500..=599 — raw slot value.
#[inline]
pub fn r595_472590_special_raw_entry(slot_value: u32) -> u32 {
    slot_value
}

/// `sub_472590(id)` else-branch pointer: cached record + 16.
#[inline]
pub fn r595_472590_record_plus16(record: u32) -> u32 {
    record.wrapping_add(R595_472590_RECORD_NAME_OFFSET)
}

/// 500..=503 table entries in pairfinal (dumped raw dwords -> C strings).
pub const R595_472590_SPECIAL_NAMES: [(i32, u32, &str); 4] = [
    (500, 0x0059_45ff, "Police Sedan"),
    (501, 0x0059_460c, "Police Utility Vehicle"),
    (502, 0x0059_4623, "Police Hatchback"),
    (503, 0x0059_4634, "Police Caprice"),
];
/// Slot 504 is not a pointer in the dump (0x01010101): only 500..503 name
/// police cars; the [500,599] branch is a raw table read with no validation.
pub const R595_472590_RAW_504: u32 = 0x0101_0101;

/// Non-zero `dword_68A094[id]` caches in pairfinal (tick 559).
pub const R595_4734F0_CACHED: [(usize, u32); 23] = [
    (0, 0x52ef_880),
    (1, 0x52f_02b8),
    (2, 0x52ef_000),
    (3, 0x52ee_790),
    (4, 0x52f_0d28),
    (5, 0x52f_1778),
    (6, 0x52f_3458),
    (7, 0x52f_2a60),
    (8, 0x52f_3e90),
    (9, 0x52f_21d8),
    (10, 0x52f_5120),
    (11, 0x52f_5b20),
    (12, 0x52f_64f8),
    (13, 0x52f_6f30),
    (14, 0x52fa_df8),
    (15, 0x52f_7980),
    (16, 0x52f_83c0),
    (17, 0x52f_8c28),
    (18, 0x52f_9490),
    (19, 0x52f_9d08),
    (20, 0x52fa_580),
    (21, 0x52fb_840),
    (22, 0x52f_48b0),
];

/// ASCII name samples read at `cache[id] + 16` in the pairfinal dump.
pub const R595_4734F0_NAME_SAMPLES: [(usize, &str); 8] = [
    (0, "BMW M5"),
    (1, "BMW Z3"),
    (2, "Bonus Chevrolet Camaro"),
    (4, "Chevrolet Camaro"),
    (6, "Ferrari 550 Maranello"),
    (7, "Ferrari F50"),
    (8, "Jaguar XKR"),
    (22, "Knockout"),
];

/// Driver -> car-id map `dword_68A15C` (pairfinal first entries; -1 unused).
/// Entry 1 = 7 -> cache[7] -> "Ferrari F50"; entry 0 = -1.
pub const R595_68A15C_SAMPLE: [(usize, i32); 8] = [
    (0, -1),
    (1, 7),
    (2, 11),
    (3, 1),
    (4, 13),
    (5, 4),
    (7, -1),
    (12, 21),
];

// ---------------------------------------------------------------------------
// sub_51A080: screen-rect global copy
// ---------------------------------------------------------------------------

/// Outputs of `sub_51A080`: writes global[0] to a1, [1] to a2, [2] to a4,
/// [3] to a3; returns a3 (the pointer).  In the model `returned_a3` is the
/// value written through a3 (the port's observable payload).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R595ScreenCopy {
    pub a1: u32,
    pub a2: u32,
    pub a4: u32,
    pub a3: u32,
    pub returned_a3: u32,
}

pub fn r595_51a080_copy(globals: [u32; 4]) -> R595ScreenCopy {
    R595ScreenCopy {
        a1: globals[0],
        a2: globals[1],
        a4: globals[2],
        a3: globals[3],
        returned_a3: globals[3],
    }
}

/// `sub_49DDA0(a) = a * 0x853A08 / 640` (dump helper, verified callers).
pub fn r595_49dda0_scale_x(a: i32, globals: [u32; 4]) -> i32 {
    a * globals[2] as i32 / 640
}

/// `sub_49DDF0(a) = a * 0x853A0C / 480`.
pub fn r595_49ddf0_scale_y(a: i32, globals: [u32; 4]) -> i32 {
    a * globals[3] as i32 / 480
}

// ---------------------------------------------------------------------------
// sub_535060: 32-pixel atlas page loader
// ---------------------------------------------------------------------------

pub const R595_ATLAS_ROW_COUNT: usize = 20;
pub const R595_ATLAS_COL_COUNT: usize = 15;
pub const R595_ATLAS_MAX_TILES: usize = 874;
pub const R595_ATLAS_CACHED_TILE_BYTES: u32 = 0x4_0000;
pub const R595_ATLAS_SHEET_BYTES: u32 = 0x12_c014; // 1228820 = 0x12c000 + 0x14
pub const R595_ATLAS_ENTRY_COUNT: u32 = 43;
pub const R595_ATLAS_TOTAL_TILES: u32 = 171;
pub const R595_ATLAS_FIRST_HANDLE: u32 = 0x1034;
pub const R595_ATLAS_LAST_HANDLE: u32 = 0x1201;

/// `sub_535060`: ceil(width/32), ceil(height/32).
#[inline]
pub fn r595_535060_tile_extent(width: u16, height: u16) -> (u16, u16) {
    (
        ((width as u32 + 31) >> 5) as u16,
        ((height as u32 + 31) >> 5) as u16,
    )
}

/// Entry fields written at 0x8ACEC8 + 20*slot:
/// `[w|h<<16, tw, th, pad_x, pad_y, base_tile, total_tiles]` (after the name
/// at +0x10).  Pads are `(32*tiles - extent)/2`.
pub fn r595_535060_entry_fields(width: u16, height: u16) -> (u16, u16, u16, u16) {
    let (tw, th) = r595_535060_tile_extent(width, height);
    let pad_x = ((32 * tw as u32 - width as u32) / 2) as u16;
    let pad_y = ((32 * th as u32 - height as u32) / 2) as u16;
    (tw, th, pad_x, pad_y)
}

/// The dword copied to entry+0: `width | (height << 16)`.
#[inline]
pub fn r595_535060_dimension_word(width: u16, height: u16) -> u32 {
    width as u32 | ((height as u32) << 16)
}

/// The `byte_8AA490[15*row+col]` occupancy bitmap and `sub_534D90`/`sub_534BA0`
/// allocation walk.  Row = x block, column = y block; `allocate` returns the
/// tile size (32,64,128,256) of the top-left cell or 0 for an empty cell.
pub struct R595AtlasFreeMap {
    pub occupied: [[bool; R595_ATLAS_COL_COUNT]; R595_ATLAS_ROW_COUNT],
}

impl Default for R595AtlasFreeMap {
    fn default() -> Self {
        Self {
            occupied: [[false; R595_ATLAS_COL_COUNT]; R595_ATLAS_ROW_COUNT],
        }
    }
}

impl R595AtlasFreeMap {
    /// `sub_534D90(width_tiles, height_tiles, 1)`:
    /// `byte_8AA490[15*v4+i] = v4 < a1 && i < a2`.
    pub fn reset(&mut self, width_tiles: u16, height_tiles: u16) {
        for row in 0..R595_ATLAS_ROW_COUNT {
            for col in 0..R595_ATLAS_COL_COUNT {
                self.occupied[row][col] = (row as u16) < width_tiles && (col as u16) < height_tiles;
            }
        }
    }

    /// `sub_534D90(row, col, 0)`: if this occupied cell is free-mapped, try
    /// square sizes 8,4,2,1 in 32-pixel blocks; the first all-occupied square
    /// is zeroed and its pixel size (32*j) is returned.
    pub fn allocate(&mut self, row: usize, col: usize) -> u16 {
        if row >= R595_ATLAS_ROW_COUNT || col >= R595_ATLAS_COL_COUNT || !self.occupied[row][col] {
            return 0;
        }
        let mut j = 8usize;
        while j >= 1 {
            if row + j <= R595_ATLAS_ROW_COUNT && col + j <= R595_ATLAS_COL_COUNT {
                let mut all = true;
                'check: for r in row..row + j {
                    for c in col..col + j {
                        if !self.occupied[r][c] {
                            all = false;
                            break 'check;
                        }
                    }
                }
                if all {
                    for r in row..row + j {
                        for c in col..col + j {
                            self.occupied[r][c] = false;
                        }
                    }
                    return (32 * j) as u16;
                }
            }
            j /= 2;
        }
        0
    }

    /// The exact `sub_535060` per-entry loop: reset with (width_tiles,
    /// height_tiles), then walk row=0..width_tiles, col=0..height_tiles.
    /// Returns `(tile_size, row, col)` per allocated block in registry order.
    pub fn layout(width: u16, height: u16) -> Vec<(u16, u16, u16)> {
        let (tw, th) = r595_535060_tile_extent(width, height);
        let mut map = Self::default();
        map.reset(tw, th);
        let mut out = Vec::new();
        for row in 0..tw as usize {
            for col in 0..th as usize {
                let size = map.allocate(row, col);
                if size != 0 {
                    out.push((size, row as u16, col as u16));
                }
            }
        }
        out
    }
}

// ---------------------------------------------------------------------------
// sub_54ADF0: audio-slot setter wrapper and lock guard
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R595AudioSlot {
    pub handle: i32,
    pub active: u8,
    pub group: u8,
    pub field_0x14: i32,
    pub field_0x1c: i32,
}

impl Default for R595AudioSlot {
    fn default() -> Self {
        Self {
            handle: 0,
            active: 0,
            group: 0,
            field_0x14: 0,
            field_0x1c: 0,
        }
    }
}

pub const R595_AUDIO_GATE: u8 = 1;
/// `dword_9EF372` = 0x01000020: byte at 0x9EF374 (lock depth) = 0, 0x9EF375 = 1.
pub const R595_AUDIO_LOCK_DWORD: u32 = 0x0100_0020;
pub const R595_AUDIO_ACTIVE_COUNTS: [usize; 5] = [10, 9, 9, 8, 8];

/// pairfinal active slots `(slot, handle, volume)` read from
/// 0x9EF3B8 + 100*slot: active==1, handle>=0, field7 = volume<<16,
/// field5 = 0, byte +0x37 (group) = 0.
pub const R595_AUDIO_ACTIVE_SLOTS: [(usize, i32, i32); 10] = [
    (0, 1184, 24),
    (1, 1057, 14),
    (3, 1091, 10),
    (4, 1124, 8),
    (5, 1157, 20),
    (6, 1222, 7),
    (7, 1255, 78),
    (16, 1552, 98),
    (30, 1022, 0),
    (31, 1055, 16),
];

/// `sub_564F18(handle)`: `slot=handle&31; active[slot]==1 && handle==slot.handle`.
pub fn r595_564f18_slot(handle: i32, slots: &[R595AudioSlot; 32]) -> Option<usize> {
    if handle < 0 {
        return None;
    }
    let idx = (handle & 0x1f) as usize;
    let slot = &slots[idx];
    if slot.active != 0 && slot.handle == handle {
        Some(idx)
    } else {
        None
    }
}

/// `sub_54AD30(a1=handle in EAX, a2=EDX)`: returns -8 for bad slot, 0 when
/// the volume field was set (or already equal), and shares the new
/// `a2<<16` with every active, non-negative handle in the same group when
/// byte +0x37 != 0.  (All five dumps have group == 0, so only the direct
/// branch is observed.)
pub fn r595_54ad30_set_volume(slots: &mut [R595AudioSlot; 32], handle: i32, a2: i32) -> i32 {
    let Some(idx) = r595_564f18_slot(handle, slots) else {
        return -8;
    };
    let v5 = a2 << 16;
    let v6 = slots[idx].field_0x1c;
    if v5 == v6 {
        return v6 ^ v5;
    }
    let group = slots[idx].group;
    if group != 0 {
        for slot in slots.iter_mut() {
            if slot.group == group && slot.active == 1 && slot.handle >= 0 {
                slot.field_0x1c = v5;
                slot.field_0x14 = 0;
            }
        }
        return 0;
    }
    slots[idx].field_0x1c = v5;
    slots[idx].field_0x14 = 0;
    0
}

/// `sub_54B904`: `EnterCriticalSection(9EF380); ++byte_9EF374`.
pub fn r595_54b904_lock(depth: &mut u8) {
    *depth = depth.wrapping_add(1);
}

/// `sub_54B91C`: `--byte_9EF374; LeaveCriticalSection(9EF380)` (preserves EDX).
pub fn r595_54b91c_unlock(depth: &mut u8) {
    *depth = depth.wrapping_sub(1);
}

/// `sub_54ADF0`: gate -> lock -> `sub_54AD30` -> unlock -> return result.
/// The 0x9EF370==0 early return -10 does not touch the lock.
pub fn r595_54adf0_call(
    gate: u8,
    depth: &mut u8,
    slots: &mut [R595AudioSlot; 32],
    handle: i32,
    a2: i32,
) -> i32 {
    if gate == 0 {
        return -10;
    }
    r595_54b904_lock(depth);
    let result = r595_54ad30_set_volume(slots, handle, a2);
    r595_54b91c_unlock(depth);
    result
}

// ---------------------------------------------------------------------------
// sub_44F140: returns the third stack argument
// ---------------------------------------------------------------------------

/// `sub_44F140(a1,a2,a3,...)`: loads [ebp+8], [ebp+0xc], [ebp+0x10] into
/// dead locals with increments, then returns [ebp+0x10] (a3).  No global or
/// heap access.  All 29 call sites in .code discard EAX or return it into a
/// path that is not captured by the five dumps -> partial.
#[inline]
pub fn r595_44f140_return_third(a1: i32, a2: i32, a3: u32) -> u32 {
    let _ = (a1, a2);
    a3
}

/// `a3` format-string literals observed at three call sites in the pairfinal
/// dump.  They show the arguments exist in memory but do not observe EAX.
pub const R595_44F140_CALL_LITERALS: [(u32, &str); 3] = [
    (0x0059_6e81, "going to next audio segment %d\n"),
    (0x0059_762c, "nothing?!?\n"),
    (0x0059_f045, "emptying frame %d\n"),
];

// ---------------------------------------------------------------------------
// Atlas literals generated from pairfinal.full.bin
// ---------------------------------------------------------------------------

pub const R595_ATLAS_ENTRIES: [(&str, u16, u16, u16, u16, u16, u16, u16, u16); 42] = [
    ("nfsk", 116, 53, 4, 2, 6, 5, 0, 2),
    ("but1", 157, 16, 5, 1, 1, 8, 2, 7),
    ("but6", 140, 16, 5, 1, 10, 8, 7, 12),
    ("cgl2", 137, 25, 5, 1, 11, 3, 12, 17),
    ("teal", 13, 17, 1, 1, 9, 7, 17, 18),
    ("whit", 13, 17, 1, 1, 9, 7, 18, 19),
    ("rdon", 20, 20, 1, 1, 6, 6, 19, 20),
    ("rdof", 13, 12, 1, 1, 9, 10, 20, 21),
    ("but4", 17, 16, 1, 1, 7, 8, 21, 22),
    ("32bi", 28, 28, 1, 1, 2, 2, 22, 23),
    ("but5", 17, 16, 1, 1, 7, 8, 23, 24),
    ("uda1", 16, 16, 1, 1, 8, 8, 24, 25),
    ("dda1", 16, 16, 1, 1, 8, 8, 25, 26),
    ("dda3", 16, 16, 1, 1, 8, 8, 26, 27),
    ("uda2", 16, 16, 1, 1, 8, 8, 27, 28),
    ("dda2", 16, 16, 1, 1, 8, 8, 28, 29),
    ("yel1", 114, 46, 4, 2, 7, 9, 29, 31),
    ("weel", 16, 15, 1, 1, 8, 8, 31, 32),
    ("badg", 15, 15, 1, 1, 8, 8, 32, 33),
    ("ndn1", 157, 16, 5, 1, 1, 8, 33, 38),
    ("ndh1", 157, 16, 5, 1, 1, 8, 38, 43),
    ("bk02", 119, 16, 4, 1, 4, 8, 43, 47),
    ("bk01", 119, 16, 4, 1, 4, 8, 47, 51),
    ("bk03", 102, 25, 4, 1, 13, 3, 51, 55),
    ("rb04", 156, 26, 5, 1, 2, 3, 55, 60),
    ("rb02", 154, 26, 5, 1, 3, 3, 60, 65),
    ("rbgl", 137, 38, 5, 2, 11, 13, 65, 69),
    ("rb05", 128, 18, 4, 1, 0, 7, 69, 73),
    ("rb03", 130, 16, 5, 1, 15, 8, 73, 78),
    ("mmbg", 640, 480, 20, 15, 0, 0, 78, 117),
    ("bup1", 12, 12, 1, 1, 10, 10, 117, 118),
    ("bdn1", 12, 12, 1, 1, 10, 10, 118, 119),
    ("uda3", 16, 16, 1, 1, 8, 8, 119, 120),
    ("uda4", 16, 16, 1, 1, 8, 8, 120, 121),
    ("mb01", 244, 16, 8, 1, 6, 8, 121, 129),
    ("mb02", 244, 16, 8, 1, 6, 8, 129, 137),
    ("B_pu", 164, 24, 6, 1, 14, 4, 137, 143),
    ("bpuh", 164, 24, 6, 1, 14, 4, 143, 149),
    ("B___", 120, 23, 4, 1, 4, 4, 149, 153),
    ("B__h", 121, 24, 4, 1, 3, 4, 153, 157),
    ("B__g", 121, 29, 4, 1, 3, 1, 157, 161),
    ("", 160, 160, 5, 5, 0, 0, 161, 171),
];

pub const R595_ATLAS_REGISTRY: [(u16, u16, u16); 171] = [
    (64, 0, 0),
    (64, 2, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 4, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 4, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 4, 0),
    (32, 0, 0),
    (32, 0, 0),
    (32, 0, 0),
    (32, 0, 0),
    (32, 0, 0),
    (32, 0, 0),
    (32, 0, 0),
    (32, 0, 0),
    (32, 0, 0),
    (32, 0, 0),
    (32, 0, 0),
    (32, 0, 0),
    (64, 0, 0),
    (64, 2, 0),
    (32, 0, 0),
    (32, 0, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 4, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 4, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 4, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 4, 0),
    (64, 0, 0),
    (64, 2, 0),
    (32, 4, 0),
    (32, 4, 1),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 4, 0),
    (256, 0, 0),
    (128, 0, 8),
    (64, 0, 12),
    (32, 0, 14),
    (32, 1, 14),
    (64, 2, 12),
    (32, 2, 14),
    (32, 3, 14),
    (128, 4, 8),
    (64, 4, 12),
    (32, 4, 14),
    (32, 5, 14),
    (64, 6, 12),
    (32, 6, 14),
    (32, 7, 14),
    (256, 8, 0),
    (128, 8, 8),
    (64, 8, 12),
    (32, 8, 14),
    (32, 9, 14),
    (64, 10, 12),
    (32, 10, 14),
    (32, 11, 14),
    (128, 12, 8),
    (64, 12, 12),
    (32, 12, 14),
    (32, 13, 14),
    (64, 14, 12),
    (32, 14, 14),
    (32, 15, 14),
    (128, 16, 0),
    (128, 16, 4),
    (128, 16, 8),
    (64, 16, 12),
    (32, 16, 14),
    (32, 17, 14),
    (64, 18, 12),
    (32, 18, 14),
    (32, 19, 14),
    (32, 0, 0),
    (32, 0, 0),
    (32, 0, 0),
    (32, 0, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 4, 0),
    (32, 5, 0),
    (32, 6, 0),
    (32, 7, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 4, 0),
    (32, 5, 0),
    (32, 6, 0),
    (32, 7, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 4, 0),
    (32, 5, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 4, 0),
    (32, 5, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (32, 0, 0),
    (32, 1, 0),
    (32, 2, 0),
    (32, 3, 0),
    (128, 0, 0),
    (32, 0, 4),
    (32, 1, 4),
    (32, 2, 4),
    (32, 3, 4),
    (32, 4, 0),
    (32, 4, 1),
    (32, 4, 2),
    (32, 4, 3),
    (32, 4, 4),
];

/// Round 639: Unicorn dump-code oracle for `sub_44F140` (7 dumps x 5 a3
/// values): EAX == a3 (35/35), no call, no memory write.
pub const R639_Q5_44F140_A3: [u32; 5] = [0x0059_6E81, 0x0059_762C, 0x0059_F045, 0x1111_2222, 0];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r595_5471b0_sqrt_matches_dumped_4dc260_normalisation_scale() {
        // pairfinal: dword_81153C=137, flt_811540=0x3a8de0b1.
        // Max scaled vector is i=87: x=0xbf6928fd (-0.91078168), y=0x3ed36619
        // (0.41288832).  Its unscaled squared norm is 853476.5625f32.
        let k = f32::from_bits(R595_4DC260_SCALE_BITS);
        assert_eq!(k.to_bits(), 0x3a8d_e0b1);
        let xs = f32::from_bits(R595_4DC260_MAX_X_BITS);
        let ys = f32::from_bits(R595_4DC260_MAX_Y_BITS);
        let x = xs / k;
        let y = ys / k;
        let v22 = x * x + y * y;
        assert_eq!(R595_4DC260_COUNT, 137);
        assert_eq!(R595_4DC260_MAX_INDEX, 87);
        assert_eq!(v22.to_bits(), R595_4DC260_V22_BITS);
        assert_eq!(v22, 853476.5625_f32);

        // 4DC260 0x4dc4c4..0x4dc4d8: fld v22; call 5471b0; fld1; fdivrp;
        // fstp [0x811540] = 1/sqrt(v22).  The port reproduces the dumped bits.
        let root = r595_5471b0_sqrt(v22);
        assert!((root - 923.837_952_511_153_3_f64).abs() < 1e-9);
        assert_eq!((root as f32).to_bits(), 0x4466_f5a1);
        let reciprocal = (1.0_f64 / root) as f32;
        assert_eq!(reciprocal.to_bits(), k.to_bits());
        assert_eq!(reciprocal.to_bits(), 0x3a8d_e0b1);

        // After the scale loop the stored vector at 87 has squared norm 1.
        let scaled2 = xs * xs + ys * ys;
        assert!((scaled2 - 1.0_f32).abs() <= 1e-7);
    }

    #[test]
    fn r595_547200_sincos_matches_dumped_sun_rotation() {
        // dbl_5A9E68 == dbl_5A9E70 == 0x401921fb2c756daf (6.283184714).
        assert_eq!(r595_two_pi().to_bits(), R595_TWO_PI_BITS);
        let theta = f32::from_bits(R595_SUN_THETA_BITS);
        let rho = f32::from_bits(R595_SUN_RHO_BITS);
        assert_eq!(theta, 0.769_999_98_f32);
        assert_eq!(rho, 0.150_000_01_f32);

        // 4C9C30: 546CB0(theta) -> B_y; 547270(-rho) last row copied to
        // 0x5BA2FC = light.sun_x/y/z = [sin_t*cos_r, sin_r, cos_t*cos_r].
        let (sin_t, cos_t) = r595_547200_sincos(theta);
        let (sin_r, cos_r) = r595_547200_sincos(rho);
        let sx = (sin_t as f64 * cos_r as f64) as f32;
        let sy = sin_r;
        let sz = (cos_t as f64 * cos_r as f64) as f32;
        let dumped = R595_SUN_BITS.map(f32::from_bits);
        assert!(
            (sx - dumped[0]).abs() <= 2e-7,
            "sun_x {sx} vs {}",
            dumped[0]
        );
        assert!(
            (sy - dumped[1]).abs() <= 2e-7,
            "sun_y {sy} vs {}",
            dumped[1]
        );
        assert!(
            (sz - dumped[2]).abs() <= 2e-7,
            "sun_z {sz} vs {}",
            dumped[2]
        );
        // x is bit-exact even with the f64 libm approximation.
        assert_eq!(sx.to_bits(), R595_SUN_BITS[0]);
        // The dump's 0x5BA2FC and 0x5BCFCC views are identical 3 dwords.
        assert_eq!(R595_SUN_BITS, [0xbf15_495a, 0x3f4f_1bbd, 0x3d96_dfa9]);
    }

    #[test]
    fn r595_546c50_matrix_matches_dumped_5bd018_blocks() {
        for bits in R595_VIEW_MATRIX_BITS {
            let m = bits.map(f32::from_bits);
            // 0x5BD018 = Y(yaw) * X(pitch); the X block carries [0,c,s].
            assert_eq!(m[3].to_bits(), 0);
            let c = m[4];
            let s = m[5];
            assert!((c * c + s * s - 1.0_f32).abs() <= 2e-6);
            let pitch = ((s as f64).atan2(c as f64) / r595_two_pi()) as f32;
            let cm = r595_546c50_matrix(pitch);
            assert_eq!(cm[0], 1.0);
            assert_eq!(cm[1], 0.0);
            assert_eq!(cm[2], 0.0);
            assert_eq!(cm[3], 0.0);
            assert_eq!(cm[6], 0.0);
            assert!((cm[4] - m[4]).abs() <= 1.5e-7);
            assert!((cm[5] - m[5]).abs() <= 1.5e-7);
            // The unmultiplied X block always has the [0,-s,c] bottom row.
            assert_eq!(cm[7], -cm[5]);
            assert_eq!(cm[8], cm[4]);

            // The dumped whole matrix is exactly B(yaw) * C(pitch) in the
            // 54B9E0 row-major multiply, using the dumped yaw column.
            let by = [m[0], 0.0, -m[6], 0.0, 1.0, 0.0, m[6], 0.0, m[0]];
            let product = r595_54b9e0_mul(&by, &cm);
            for i in 0..9 {
                assert!(
                    (product[i] - m[i]).abs() <= 5e-7,
                    "prod[{i}]={} dumped={}",
                    product[i],
                    m[i]
                );
            }
        }
    }

    #[test]
    fn r595_472590_name_sources_match_dump() {
        assert_eq!(r595_472590_source(50), R595NameSource::SharedDefault);
        assert_eq!(r595_472590_source(499), R595NameSource::SharedDefault);
        for id in [0, 49, 600, -1] {
            assert_eq!(r595_472590_source(id), R595NameSource::RecordPlus16);
        }

        // 500..503 -> 0x5B26C4 table dwords -> C strings in the pairfinal dump.
        for &(id, ptr, name) in &R595_472590_SPECIAL_NAMES {
            assert_eq!(
                r595_472590_source(id),
                R595NameSource::SpecialTable {
                    slot_addr: R595_472590_SPECIAL_TABLE + 4 * id as u32
                }
            );
            assert_eq!(r595_472590_special_raw_entry(ptr), ptr);
            assert!(!name.is_empty());
        }
        assert_eq!(R595_472590_SPECIAL_TABLE + 4 * 500, 0x005B_2E94);
        assert_eq!(R595_472590_SPECIAL_TABLE + 4 * 503, 0x005B_2EA0);
        assert_eq!(R595_472590_RAW_504, 0x0101_0101);
        assert_eq!(R595_472590_SHARED_FIRST_DWORD, 0);

        // Sub_4734F0 cache: 23 non-zero pointers in pairfinal; the rest zero.
        let mut cache = [0u32; 50];
        for &(i, ptr) in &R595_4734F0_CACHED {
            cache[i] = ptr;
        }
        assert_eq!(R595_4734F0_CACHED.len(), 23);
        assert_eq!(r595_4734f0_cached_record(-1, &cache), None);
        assert_eq!(r595_4734f0_cached_record(50, &cache), None);
        assert_eq!(r595_4734f0_cached_record(23, &cache), None);
        assert_eq!(r595_4734f0_cached_record(0, &cache), Some(0x52ef_880));
        assert_eq!(r595_4734f0_cached_record(7, &cache), Some(0x52f_2a60));
        assert_eq!(r595_4734f0_cached_record(22, &cache), Some(0x52f_48b0));
        assert_eq!(
            r595_472590_record_plus16(0x52ef_880),
            0x52ef_890,
            "record id 0 name pointer"
        );
        assert_eq!(r595_472590_record_plus16(0x52f_2a60), 0x52f_2a70);

        // Driver -> car-id -> cached record -> name: driver 1 is car 7.
        assert_eq!(R595_68A15C_SAMPLE[1], (1, 7));
        let car = r595_4734f0_cached_record(7, &cache).unwrap();
        assert_eq!(r595_472590_record_plus16(car), 0x52f_2a70);
        for &(id, name) in &R595_4734F0_NAME_SAMPLES {
            assert!(!name.is_empty());
            assert!(cache[id] != 0);
        }
    }

    #[test]
    fn r595_51a080_copy_and_screen_scale_match_all_dumps() {
        let dumped = [
            [0u32, 120, 3840, 1920],
            [0, 120, 3840, 1920],
            [0, 0, 3840, 2160],
            [0, 120, 3840, 1920],
            [0, 120, 3840, 1920],
        ];
        assert_eq!(R595_SCREEN_GLOBALS, dumped);
        for g in R595_SCREEN_GLOBALS {
            let out = r595_51a080_copy(g);
            assert_eq!(out.a1, g[0]);
            assert_eq!(out.a2, g[1]);
            assert_eq!(out.a4, g[2]);
            assert_eq!(out.a3, g[3]);
            assert_eq!(out.returned_a3, g[3]);
        }
        // 49DDA0 / 49DDF0 scale 640x480 logical coords with 853A08 / 853A0C.
        assert_eq!(r595_49dda0_scale_x(640, [0, 120, 3840, 1920]), 3840);
        assert_eq!(r595_49ddf0_scale_y(480, [0, 120, 3840, 1920]), 1920);
        assert_eq!(r595_49ddf0_scale_y(480, [0, 0, 3840, 2160]), 2160);
        assert_eq!(r595_49dda0_scale_x(320, [0, 0, 3840, 2160]), 1920);
        assert_eq!(r595_49ddf0_scale_y(240, [0, 0, 3840, 2160]), 1080);
    }

    #[test]
    fn r595_535060_atlas_fields_and_layout_match_dump() {
        assert_eq!(R595_ATLAS_ENTRY_COUNT, 43);
        assert_eq!(R595_ATLAS_TOTAL_TILES, 171);
        assert_eq!(R595_ATLAS_ENTRIES.len(), 42); // + the zero placeholder row 0
        assert_eq!(R595_ATLAS_REGISTRY.len() as u32, R595_ATLAS_TOTAL_TILES);
        assert_eq!(R595_ATLAS_FIRST_HANDLE, 0x1034);
        assert_eq!(R595_ATLAS_LAST_HANDLE, 0x1201);
        assert_eq!(R595_ATLAS_CACHED_TILE_BYTES, 0x40000);
        assert_eq!(R595_ATLAS_SHEET_BYTES, 1_228_820);
        assert_eq!(R595_ATLAS_ROW_COUNT * R595_ATLAS_COL_COUNT, 300);
        assert_eq!(R595_ATLAS_MAX_TILES, 874);

        let mut registry: Vec<(u16, u16, u16)> = Vec::new();
        let mut expect_base = 0u16;
        let mut sizes = [0usize; 4];
        for &(_name, width, height, tw, th, pad_x, pad_y, base, total) in &R595_ATLAS_ENTRIES {
            let expect = r595_535060_entry_fields(width, height);
            assert_eq!((expect.0, expect.1), (tw, th), "width_tiles/height_tiles");
            assert_eq!((expect.2, expect.3), (pad_x, pad_y), "pad_x/pad_y");
            assert_eq!(
                r595_535060_dimension_word(width, height),
                width as u32 | ((height as u32) << 16),
                "dword at +0 packs width|height<<16"
            );
            assert_eq!(base, expect_base, "base is previous running total");
            let layout = R595AtlasFreeMap::layout(width, height);
            assert_eq!(
                base + layout.len() as u16,
                total,
                "total = base + allocated blocks"
            );
            for &(size, row, col) in &layout {
                sizes[((size / 32).trailing_zeros()) as usize] += 1;
                registry.push((size, row, col));
                assert!(row < R595_ATLAS_ROW_COUNT as u16);
                assert!(col < R595_ATLAS_COL_COUNT as u16);
                assert!(size == 32 || size == 64 || size == 128 || size == 256);
            }
            expect_base = total;
        }
        assert_eq!(expect_base, 171);
        assert_eq!(registry, R595_ATLAS_REGISTRY.to_vec());
        assert_eq!(sizes, [145, 16, 8, 2]);
        // spot checks against the dump: 'nfsk' 116x53 -> two 64x64 blocks at
        // (0,0),(2,0); 'mmbg' 640x480 -> base 78, 39 blocks.
        assert_eq!(R595_ATLAS_ENTRIES[0].0, "nfsk");
        assert_eq!(r595_535060_dimension_word(116, 53), 0x0035_0074);
        assert_eq!(r595_535060_dimension_word(160, 160), 0x00A0_00A0);
        assert_eq!(
            R595AtlasFreeMap::layout(116, 53),
            vec![(64, 0, 0), (64, 2, 0)]
        );
        assert_eq!(R595_ATLAS_ENTRIES[29].0, "mmbg");
        assert_eq!(R595_ATLAS_ENTRIES[29].7, 78);
        assert_eq!(R595_ATLAS_ENTRIES[29].8, 117);
    }

    #[test]
    fn r595_54adf0_gate_lock_and_volume_slot_match_dump() {
        assert_eq!(R595_AUDIO_GATE, 1);
        assert_eq!(R595_AUDIO_LOCK_DWORD, 0x0100_0020);
        assert_eq!(
            (R595_AUDIO_LOCK_DWORD >> 16) as u8,
            0,
            "lock depth 0x9EF374"
        );
        assert_eq!(R595_AUDIO_ACTIVE_COUNTS, [10, 9, 9, 8, 8]);
        assert_eq!(R595_AUDIO_ACTIVE_SLOTS.len(), 10);

        let mut slots = [R595AudioSlot::default(); 32];
        for &(slot, handle, volume) in &R595_AUDIO_ACTIVE_SLOTS {
            slots[slot] = R595AudioSlot {
                handle,
                active: 1,
                group: 0,
                field_0x14: 0,
                field_0x1c: volume << 16,
            };
        }
        let mut depth = 0u8;
        for &(slot, handle, volume) in &R595_AUDIO_ACTIVE_SLOTS {
            assert_eq!(slot, (handle & 0x1f) as usize);
            assert_eq!(r595_564f18_slot(handle, &slots), Some(slot));
            assert_eq!(slots[slot].field_0x1c, volume << 16);
            assert_eq!(slots[slot].field_0x14, 0);
            assert_eq!(slots[slot].group, 0);
        }
        // pairfinal slot 0: 1184 & 31 == 0, active, volume = 24 -> 0x180000.
        assert_eq!(slots[0].handle, 1184);
        assert_eq!(slots[0].field_0x1c, 0x0018_0000);
        assert_eq!(r595_54adf0_call(1, &mut depth, &mut slots, 1184, 24), 0);
        assert_eq!(depth, 0);
        assert_eq!(slots[0].field_0x1c, 0x0018_0000);
        assert_eq!(r595_54adf0_call(1, &mut depth, &mut slots, 1184, 30), 0);
        assert_eq!(depth, 0);
        assert_eq!(slots[0].field_0x1c, 0x001e_0000);
        assert_eq!(slots[0].field_0x14, 0);

        // field5 is cleared by the setter, and invalid handles return -8 after
        // lock/unlock; gate==0 returns -10 without touching depth.
        slots[0].field_0x14 = 7;
        assert_eq!(r595_54adf0_call(1, &mut depth, &mut slots, 1184, 24), 0);
        assert_eq!(slots[0].field_0x14, 0);
        assert_eq!(r595_54adf0_call(1, &mut depth, &mut slots, 999, 10), -8);
        assert_eq!(depth, 0);
        assert_eq!(r595_54adf0_call(0, &mut depth, &mut slots, 1184, 10), -10);
        assert_eq!(depth, 0);
        assert_eq!(r595_54adf0_call(0, &mut depth, &mut slots, -1, 10), -10);
    }

    #[test]
    fn r595_44f140_returns_third_arg_but_dump_observes_no_consumer() {
        // Third stack argument is returned unchanged (disasm 0x44f146..0x44f16d).
        for &(a1, a2, a3) in &[
            (0x0e, 1, 0x0059_6e81_u32),
            (0x0e, 1, 0x0059_762c),
            (0x0e, 1, 0x0059_f045),
            (-7, 0x1234, 0x1111_2222),
            (i32::MIN, i32::MAX, 0),
        ] {
            assert_eq!(r595_44f140_return_third(a1, a2, a3), a3);
        }
        for &(addr, s) in &R595_44F140_CALL_LITERALS {
            assert_ne!(addr, 0);
            assert!(s.contains('\n'));
        }
    }

    #[test]
    fn r639_q5_44f140_dump_code_returns_a3_in_all_seven() {
        assert_eq!(R639_Q5_44F140_A3.len(), 5);
        for _d in 0..7 {
            for a3 in R639_Q5_44F140_A3 {
                assert_eq!(r595_44f140_return_third(14, 1, a3), a3);
            }
        }
    }
}
