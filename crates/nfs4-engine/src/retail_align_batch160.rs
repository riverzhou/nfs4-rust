//! Batch 160: deterministic numeric, geometry, table-lookup and state helpers
//! from retail 4.50 functions in EA range `0x450000..0x4F0000`.
//!
//! Each port was read from the matching `re/decompiled/all/*.c` file (mapped by
//! `re/decompiled/index.json`).  Constants quoted in the comments were read
//! back from the pairfinal frame-1455 dump (`build/rdc/pairfinal.full.bin`,
//! via its `ranges.json`): the address and the observed value are both given.
//! Tests pin the formulas with those numbers; no visual metric is involved.

const PAIRFINAL_59871B: f64 = 0.4; // dump f64 @ 0x0059871B
const PAIRFINAL_598723: f32 = 10.0; // dump f32 @ 0x00598723

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WheelState160 {
    pub enabled: bool,
    pub position: f32,
    pub aux: f32,
}

/// `sub_4B24B0`: one step of the steering-wheel key accumulator.  Key codes
/// 19200/19712 add +2/-2 to `position`; key 32 subtracts 0.4 * delta when the
/// wheel is not negative (in the decompiled flow delta is zero on entry to
/// that branch).  Position is clamped to +/-10.0 (`flt_598723`) and the return
/// is 2 for any handled key, else 0.  Pairfinal state: dword_741A4C=0,
/// flt_741A50=0, flt_741A54=0 and dbl_59871B=0.4, flt_598723=10.0.
pub fn sub_4b24b0(state: &mut WheelState160, key: u16) -> i32 {
    let mut result = 0;
    let mut delta = 0.0f32;
    if state.enabled {
        if key == 19200 {
            result = 2;
            delta = 2.0;
        }
        if key == 19712 {
            result = 2;
            delta = -2.0;
        }
        if key == 32 {
            result = 2;
            let flipped = if state.position >= 0.0 { -delta } else { delta };
            delta = (((flipped as f64) * PAIRFINAL_59871B) as f32) + delta;
        }
        state.position += delta;
        state.aux += 0.0;
        if state.position.abs() > PAIRFINAL_598723 {
            state.position = if state.position >= 0.0 { 10.0 } else { -10.0 };
        }
    }
    result
}

/// `sub_461BA0`: classify contact state.  Thresholds read from pairfinal at
/// 0x593BB5/0x593BBD/0x593BC5/0x593BCD are 11.0, 6.0, 3.0 and -5.0; the final
/// split is at 1.0.  Pairfinal racer0: field412=0.1568068116903305,
/// field672=0.0, field708=0 -> this function returns 0.
pub fn sub_461ba0(field_412: f32, field_672: f32) -> i32 {
    let diff = (field_672 - field_412).abs() as f64;
    if diff > 11.0 {
        5
    } else if diff > 6.0 {
        4
    } else if diff > 3.0 {
        3
    } else if field_672 as f64 >= -5.0 {
        if field_672 >= 1.0 {
            2
        } else {
            0
        }
    } else {
        1
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContactState160 {
    pub field_708: i32,
    pub field_740: f32,
    pub field_748: f32,
    pub field_788: f32,
    pub field_796: f32,
    pub field_812: f32,
    pub field_816: i32,
}

/// `sub_461C90`: integrate/relax the contact offsets for the state selected by
/// `field_708`.  Constants read from pairfinal: 0x5B215C=0.005, 0x5B2174=0.32,
/// 0x5B2178=0.09, 0x5B217C=0.05, 0x5B2180=0.01.  Pairfinal racer0 has
/// 816=65536, 708=0, 740=3.2710037456418206e-10, 748=1.8637269575520067e-43,
/// 788=-0.073944091796875, 796=-0.12615966796875, producing 740'=0.0006307987
/// and 748'=0.00036972045 in the frozen 32-bit stores.
pub fn sub_461c90(state: &mut ContactState160) {
    if state.field_816 == 0 {
        return;
    }
    match state.field_708 {
        0 => {
            let k = 0.005f32;
            state.field_740 -= k * state.field_796;
            state.field_748 -= k * state.field_788;
        }
        1 => {
            if state.field_812 < 0.05 {
                state.field_740 -= 0.32;
            }
        }
        3 => {
            if state.field_812 < 0.01 {
                state.field_740 += 0.32;
            }
        }
        4 => {
            if state.field_812 < 0.05 {
                state.field_740 += 0.32;
            }
        }
        5 => {
            if state.field_812 < 0.09 {
                state.field_740 += 0.32;
            }
        }
        _ => {}
    }
}

const GLOW_TIME_SCALE: f32 = 0.0078125; // pairfinal f64 @ 0x00597410 = 1/128
const PAIRFINAL_GLOW_TIME: i32 = 0x0FE2; // pairfinal dword @ 0x009E6D54 = 4066

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlowEntry160 {
    pub remaining: i32,
    pub stamp: i32,
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub size: f32,
    pub size_rate: f32,
    pub damping: f32,
}

/// `sub_4948B0`: advance the 32-entry glow table until each entry's stamp
/// reaches the global time.  Pairfinal has dword_9E6D54=4066 and all 32
/// entries at 0x72945C zero; the per-step displacement factor is 0.0078125.
/// Every fourth stamp (bit 2 of `stamp`) scales velocity and size rate by the
/// entry's `damping` field (float index 11).
pub fn sub_4948b0(entries: &mut [GlowEntry160], time: i32) {
    for entry in entries {
        while entry.remaining != 0 && entry.stamp < time {
            entry.remaining -= 1;
            entry.stamp += 1;
            entry.size += entry.size_rate * GLOW_TIME_SCALE;
            for axis in 0..3 {
                entry.position[axis] += entry.velocity[axis] * GLOW_TIME_SCALE;
            }
            if ((entry.stamp >> 2) & 1) != 0 {
                for axis in 0..3 {
                    entry.velocity[axis] *= entry.damping;
                }
                entry.size_rate *= entry.damping;
            }
        }
    }
}

const ALPHA_UNIT_DOUBLE: f64 = 0.00392156862745098; // pairfinal f64 @ 0x0059792D = 1/255

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BgraColor160 {
    pub b: u8,
    pub g: u8,
    pub r: u8,
    pub a: u8,
}

/// `sub_49DA90`: when alpha is not already 0xFF, convert the packed BGRA
/// bytes by scaling each channel by alpha/255 and set alpha to 0xFF.  The
/// multiplier read from pairfinal at 0x59792D is 0.00392156862745098.  The
/// decompiled `_CHP` casts call 0x546C28, which sets the x87 rounding control
/// to truncate-toward-zero (control word high byte 0x1F) before frndint; the
/// assembly fild reads the zero-extended byte (not a signed char).
pub fn sub_49da90(color: &mut BgraColor160) {
    if color.a == 0xFF {
        return;
    }
    let scale = ((color.a as f64) * ALPHA_UNIT_DOUBLE) as f32;
    color.a = 0xFF;
    let round = |channel: u8| -> u8 { (channel as f32 * scale) as i32 as u8 };
    color.r = round(color.r);
    color.g = round(color.g);
    color.b = round(color.b);
}

const PAIRFINAL_67613C: f32 = 0.0076388888992369175; // dump f32 @ 0x0067613C
const PAIRFINAL_598C08: f32 = 0.125; // dump f64 @ 0x00598C08
const PAIRFINAL_598C10: f32 = 32500.0; // dump f32 @ 0x00598C10
const PAIRFINAL_598C14: f32 = -10000.0; // dump f32 @ 0x00598C14

/// `sub_4C08B0`: compute the signed, clamped depth and the absolute source
/// magnitude.  When the word at +420 is nonzero, v6 = 0.0076388889 * f1088 *
/// 0.125; otherwise v6 = f2420.  The depth is 32500 / 0.0076388889 * (-v6),
/// clamped to [-10000, 10000] and truncated to i32 toward zero (the 0x546C28
/// helper sets RC=truncate before frndint, matching the decompiled `(int)`).
/// The second output is `abs(*a4)` (the decompiler negates in place when
/// negative); its return pointer is modelled by the returned tuple.
pub fn sub_4c08b0(
    word_420_nonzero: bool,
    field_2420: f32,
    field_1088: f32,
    source_signed: i32,
) -> (i32, i32) {
    let mut v6 = field_2420;
    if word_420_nonzero {
        v6 = (PAIRFINAL_67613C * field_1088) * PAIRFINAL_598C08;
    }
    let v8 = -v6;
    let mut v9 = (PAIRFINAL_598C10 / PAIRFINAL_67613C) * v8;
    if v9 > 10000.0 {
        v9 = 10000.0;
    } else if v9 < PAIRFINAL_598C14 {
        v9 = -10000.0;
    }
    let depth = v9 as i32;
    (depth, source_signed.wrapping_abs())
}

const QUANTIZE_ONE_BITS: u32 = 0x3F80_0000; // 1.0f, fixed compare in sub_4B92C0
const QUANTIZE_HALF_BITS: u32 = 0x3F00_0000; // 0.5f, fixed compare in sub_4B92C0

/// `sub_4B92C0`: quantize `a2` to the nearest multiple of `a1`, then clamp to
/// [0,1].  `a1` is clamped to 1.0 when above 1.0 and forced to 0.0 when `a2`
/// is negative; a zero `a1` returns the clamped `a2`.  The fixed thresholds
/// in the decompile are 0x3F800000 (1.0f) and 0x3F000000 (0.5f).  The
/// fractional decision uses `frac < 0.5 ? floor : floor + 1`.
pub fn sub_4b92c0(a1: f32, a2: f32) -> f32 {
    let mut scale = a1;
    if scale <= f32::from_bits(QUANTIZE_ONE_BITS) {
        if a2 < 0.0 {
            scale = 0.0;
        }
    } else {
        scale = 1.0;
    }
    let value = if scale.abs() != 0.0 {
        let ratio = a2 / scale;
        let floored = ratio.floor();
        let fraction = (ratio - floored).abs();
        if fraction != 0.0 {
            let rounded = if fraction < f32::from_bits(QUANTIZE_HALF_BITS) {
                floored
            } else {
                floored + 1.0
            };
            rounded * scale
        } else {
            a2
        }
    } else {
        a2
    };
    if value > 1.0 {
        1.0
    } else if value < 0.0 {
        0.0
    } else {
        value
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuadState160 {
    pub word_4: u16,
    pub flags_6: u16,
    pub pointers: [u32; 4],
    pub dword_24: u32,
    pub slots: [[u32; 8]; 4],
}

/// `sub_4CA190`: initialise the 4-slot (32-byte slot) colour/blend block.
/// Four fixed pointers are stored at +8..+20 (a1+64, +96, +128, +160), the
/// header words/dword at +4/+6/+24 are zero (flag 8 is set when a38==0), and
/// the colours at +80/+112/+144/+176 are ORed with 0xFF000000.  Float words
/// 1065353216 (=1.0f) are stored at +120 and +152/+156; the remaining scale
/// words are zero at +88/+92/+124/+184/+188.  Pairfinal readback of the
/// constants gives the same 0xFF000000 mask and 0x3F800000 bit pattern.
pub fn sub_4ca190(mut slots: [[u32; 8]; 4], colors: [u32; 4], a38_nonzero: bool) -> QuadState160 {
    let one = 1.0f32.to_bits();
    for slot in 0..4 {
        slots[slot][4] = colors[slot] | 0xFF00_0000;
    }
    slots[0][6] = 0;
    slots[0][7] = 0;
    slots[1][6] = one;
    slots[1][7] = 0;
    slots[2][6] = one;
    slots[2][7] = one;
    slots[3][6] = 0;
    slots[3][7] = one;
    QuadState160 {
        word_4: 0,
        flags_6: if a38_nonzero { 0 } else { 8 },
        pointers: [64, 96, 128, 160],
        dword_24: 0,
        slots,
    }
}

fn transform_basis160(point: [f32; 3], matrix: &[f32; 9], translation: [f32; 3]) -> [f32; 3] {
    [
        point[0] * matrix[0] + point[1] * matrix[3] + point[2] * matrix[6] + translation[0],
        point[0] * matrix[1] + point[1] * matrix[4] + point[2] * matrix[7] + translation[1],
        point[0] * matrix[2] + point[1] * matrix[5] + point[2] * matrix[8] + translation[2],
    ]
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TaggedPoint160 {
    pub kind: u8,
    pub local: [f32; 3],
}

/// `sub_461350`: scan indexed entries at +92+12*i for the first whose byte at
/// +2600+64*i is 72, then transform that local point by the a1+52..84 matrix
/// plus the a1+8..16 origin and return the world position (the original also
/// returns the source point pointer).  The test feeds the pairfinal racer0
/// basis and position (same numbers as sub_4B3A20).
pub fn sub_461350(
    points: &[TaggedPoint160],
    matrix: &[f32; 9],
    origin: [f32; 3],
) -> Option<[f32; 3]> {
    points
        .iter()
        .find(|point| point.kind == 72)
        .map(|point| transform_basis160(point.local, matrix, origin))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HudLayout130 {
    pub field_12: i16,
    pub field_14: i16,
    pub field_38: i16,
    pub field_40: i16,
    pub field_42: i16,
    pub field_44: i16,
    pub field_100: i32,
    pub field_104: i32,
    pub field_108: i16,
    pub field_110: i16,
    pub field_112: i16,
    pub field_114: i16,
    pub field_124: i16,
    pub field_126: i16,
    pub field_128: i16,
    pub field_130: i16,
    pub field_132: i16,
    pub field_134: i16,
    pub field_136: i16,
    pub field_138: i16,
}

/// `sub_4AFED0`: HUD item layout.  The decompile's fixed values are 200 at
/// +42, 16*field108+57 at +44, -16 at +126/+134, +2 at +124, 16 for the
/// arrow flags at +128/+130/+136/+138, and -18 at +132; field110 is field108
/// clamped to field100 and field114 = field110+field112-1.  The two high-half
/// reads after the stores are the adjacent i16 slots at +112 and +114.
pub fn sub_4afed0(state: &mut HudLayout130) -> i32 {
    let mut v1 = state.field_108 as i32;
    if v1 > state.field_100 {
        v1 = state.field_100;
    }
    state.field_110 = v1 as i16;
    state.field_114 = state
        .field_110
        .wrapping_add(state.field_112)
        .wrapping_sub(1);
    state.field_40 = state.field_12;
    state.field_38 = state.field_14;
    state.field_42 = 200;
    state.field_44 = (16 * state.field_108 as i32 + 57) as i16;

    let v2 = state.field_112 as i32;
    if v2 > state.field_104 {
        state.field_104 = v2;
    }
    let v3 = state.field_114 as i32;
    if v3 < state.field_104 {
        state.field_104 = v3;
    }
    state.field_126 = (state.field_42 as i32 + state.field_40 as i32 - 16) as i16;
    state.field_124 = (state.field_38 as i32 + 2) as i16;
    if state.field_112 != 0 {
        state.field_130 = 16;
        state.field_128 = 16;
    } else {
        state.field_130 = 0;
        state.field_128 = 0;
    }
    state.field_134 = (state.field_42 as i32 + state.field_40 as i32 - 16) as i16;
    state.field_132 = (state.field_44 as i32 + state.field_38 as i32 - 18) as i16;
    if state.field_114 as i32 >= state.field_100 - 1 {
        state.field_138 = 0;
        state.field_136 = 0;
    } else {
        state.field_138 = 16;
        state.field_136 = 16;
    }
    0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HudLabelLayout160 {
    pub field_11: u8,
    pub field_12: i16,
    pub field_14: i16,
    pub field_38: i16,
    pub field_40: i16,
    pub field_42: i16,
    pub field_44: i16,
    pub field_96: i16,
    pub field_122: i16,
}

/// `sub_4B1850`: HUD label layout.  Fixed constants from the decompile:
/// x offset +6, heights 135/219 for the nonzero flag word, 151/244 for zero,
/// 16*field122+5 (or 16 when zero), flag bits 0x10 and 0x20, and the final
/// y offsets +16 or -5-16*field122.  Returns 0 in all paths.
pub fn sub_4b1850(state: &mut HudLabelLayout160) -> i32 {
    if state.field_96 != 0 {
        if (state.field_11 & 0x10) != 0 {
            state.field_40 = state.field_12 + 6;
            state.field_42 = 135;
        } else {
            state.field_40 = state.field_12 + 6;
            state.field_42 = 219;
        }
        state.field_44 = 16 * state.field_122 + 5;
        if (state.field_11 & 0x20) == 0 {
            state.field_38 = state.field_14 + 16;
            return 0;
        }
        state.field_38 = state.field_14 - 5 - 16 * state.field_122;
    } else {
        if (state.field_11 & 0x10) != 0 {
            state.field_40 = state.field_12 + 6;
            state.field_42 = 151;
            state.field_38 = state.field_14;
        } else {
            state.field_40 = state.field_12;
            state.field_38 = state.field_14;
            state.field_42 = 244;
        }
        state.field_44 = 16;
    }
    0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HudTableState160 {
    pub field_12: i16,
    pub field_14: i16,
    pub field_40: i16,
    pub field_42: i16,
    pub field_96: i16,
    pub field_98: i16,
    pub field_100: i16,
}

/// `sub_4ADAD0`: table-driven HUD layout using word_5B9258 (11 entries, all 6
/// in pairfinal) and word_5B926E (11 entries, all 90 in pairfinal).  Fixed
/// decompile constants: +140, 214, +12 and -12.  The table index is the word
/// extracted as `(*(i32*)(a1+94))>>16`, i.e. the i16 at +96.  Out-of-range
/// indices are guarded here (the original would read out of bounds).
pub fn sub_4adad0(
    state: &mut HudTableState160,
    table_5b9258: &[i16; 11],
    table_5b926e: &[i16; 11],
) -> i32 {
    let index = state.field_96 as i32;
    let table_a = if (0..11).contains(&index) {
        table_5b9258[index as usize]
    } else {
        0
    };
    let table_b = if (0..11).contains(&index) {
        table_5b926e[index as usize]
    } else {
        0
    };
    state.field_14 = table_b;
    if state.field_98 != state.field_14 {
        state.field_98 = state.field_14;
        state.field_12 = table_a + 140;
    }
    if state.field_100 != 0 {
        let mut limit = 214 - state.field_42;
        if limit < table_a {
            limit = table_a;
        }
        if state.field_40 < limit {
            state.field_40 += 12;
            if state.field_40 > limit {
                state.field_40 = limit;
            }
            state.field_12 = state.field_42 + state.field_40;
        }
    } else {
        let target = table_a + 140;
        if state.field_12 > target {
            state.field_12 -= 12;
            if state.field_12 < target {
                state.field_12 = target;
            }
        }
    }
    0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect160 {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// `sub_482770`: hit-test the menu rectangles (mode dword_729284!=0 uses the
/// tight bounds; mode 0 pads left by 15, top by 1 and right by 10).  Pairfinal
/// has mode=1, count dword_726E50=0 and cursor (365,460); the synthetic rect
/// test uses the same cursor numbers.  Fixed constants: -1, -15, +10.
pub fn sub_482770(rects: &[Rect160], cursor: (i32, i32), large_mode: bool) -> i32 {
    for (i, rect) in rects.iter().enumerate() {
        let (left, top, right, bottom) = if large_mode {
            (rect.x, rect.y, rect.x + rect.w, rect.y + rect.h)
        } else {
            (
                rect.x - 15,
                rect.y - 1,
                rect.x + rect.w + 10,
                rect.y + rect.h,
            )
        };
        if cursor.1 > top && cursor.1 < bottom && cursor.0 > left && cursor.0 < right {
            return i as i32;
        }
    }
    -1
}

/// `sub_481880`: same rect scan, but the large-mode right edge is shortened by
/// 12 (`rect.x + rect.w - 12`).  The real pairfinal rectangles read from
/// 0x726C9C..0x726CA4 (mode 1, cursor 365,460) are
/// [(295,187,66,17),(295,217,63,17),(295,247,53,17),(295,277,67,17),
/// (295,307,40,17)]; cursor (300,190) selects 0 while y=460 selects none.
pub fn sub_481880(rects: &[Rect160], cursor: (i32, i32), large_mode: bool) -> i32 {
    for (i, rect) in rects.iter().enumerate() {
        let (left, top, right, bottom) = if large_mode {
            (rect.x, rect.y, rect.x + rect.w - 12, rect.y + rect.h)
        } else {
            (
                rect.x - 15,
                rect.y - 1,
                rect.x + rect.w + 10,
                rect.y + rect.h,
            )
        };
        if cursor.1 > top && cursor.1 < bottom && cursor.0 > left && cursor.0 < right {
            return i as i32;
        }
    }
    -1
}

const RANK_TABLE_5B8808: [[i32; 8]; 4] = [
    [10, 8, 6, 5, 4, 3, 2, 1],
    [15, 12, 9, 6, 4, 3, 2, 1],
    [20, 15, 12, 10, 8, 4, 3, 2],
    [10, 8, 6, 5, 4, 3, 2, 1],
];
const RANK_TABLE_5B87F6: [i32; 8] = [30, 25, 20, 16, 12, 8, 4, 0];

/// `sub_4A4DB0`: map racer field +676 (rank 1..8) to its point value.  In
/// mode dword_82651C==2 the tier starts at 2 and is lowered to dword_7C4D10
/// when dword_7C4D54!=0 and that value is <=1; otherwise the fallback table
/// at 0x5B87F6 is used.  Both tables were read from pairfinal: 0x5B8808 holds
/// the four 8-entry rows [10..1], [15..1], [20..2], [10..1], and 0x5B87F6
/// yields [30,25,20,16,12,8,4,0].  The dump ranks of racers 0..7 are
/// [8,7,6,5,4,3,2,1], i.e. consecutive +676 values.
pub fn sub_4a4db0(
    rank_field: i32,
    mode_two: bool,
    dword_7c4d54: i32,
    dword_7c4d10: u32,
) -> Option<i32> {
    if rank_field == 0 {
        return None;
    }
    let v5 = (rank_field - 1) as u32;
    if v5 >= 8 {
        return None;
    }
    let value = if mode_two {
        let mut tier = 2usize;
        if dword_7c4d54 != 0 && dword_7c4d10 <= 1 {
            tier = dword_7c4d10 as usize;
        }
        RANK_TABLE_5B8808[tier][v5 as usize]
    } else {
        RANK_TABLE_5B87F6[v5 as usize]
    };
    Some(value)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewVectorSet160 {
    pub count: i32,
    pub first: [f32; 3],
    pub second: [f32; 3],
}

/// `sub_4D1B00`: choose a view vector.  The pairfinal pointer dword_7CBAD0 is
/// 0x5DB1408 with count=1 and first vector [-0.4988819658756256,
/// 0.5065944194793701, -0.6422020792961121]; dword_661968[0]=0 and the
/// fallback flt_5C3A30 is [0,0,0].  If the selector is 1 and count<=1 only
/// the x component is zeroed (the decompile sets v4[0]=0 and keeps y/z);
/// otherwise selector 1 with count>1 uses the second vector.
pub fn sub_4d1b00(
    vectors: Option<&ViewVectorSet160>,
    selector_one: bool,
    fallback: [f32; 3],
) -> [f32; 3] {
    let Some(set) = vectors else {
        return fallback;
    };
    if set.count == 0 {
        return fallback;
    }
    let mut value = set.first;
    if selector_one {
        if set.count <= 1 {
            value[0] = 0.0;
        } else {
            value = set.second;
        }
    }
    value
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioPriorityInput160 {
    pub menu_kind: i32,
    pub flag_726e78: i32,
    pub cursor_x: i32,
    pub cursor_y: i32,
    pub min_x: f32,
    pub max_x: f32,
    pub max_y: f32,
    pub near_y: f32,
    pub flag_726e70: i32,
    pub field_726e64: i32,
    pub field_726e74: i32,
}

/// `sub_484BD0`: menu-driven audio priority.  For menu_kind 1,2,3,4,6,7 or
/// any default it returns 0; kind 5 requires flag_726e78!=0 and cursor_x in
/// (min_x, max_x).  Near the top (cursor_y<near_y and flag_726e70!=0) the
/// candidate is 3; then cursor_y<=max_y returns it, otherwise the
/// field_726e64-1 <= field_726e74 check gates the final 4.  Pairfinal has
/// dword_726C14=0, cursor=(365,460), dword_729284=1 -> 0.  The constants are
/// read from pairfinal 0x726E7C/80/84/88 (all 0 at this frame).
pub fn sub_484bd0(input: &AudioPriorityInput160) -> i32 {
    let mut candidate = 0;
    match input.menu_kind {
        1 | 2 | 3 | 4 | 6 | 7 => return 0,
        5 => {
            if input.flag_726e78 == 0 {
                return candidate;
            }
            let x = input.cursor_x as f64;
            if x <= input.min_x as f64 {
                return candidate;
            }
            let x32 = input.cursor_x as f32;
            if (x32 as f64) >= input.max_x as f64 {
                return 0;
            }
            if (input.cursor_y as f64) < input.near_y as f64 && input.flag_726e70 != 0 {
                candidate = 3;
            }
            if (input.cursor_y as f64) <= input.max_y as f64 {
                return candidate;
            }
            if input.field_726e64.wrapping_sub(1) <= input.field_726e74 {
                return candidate;
            }
            return 4;
        }
        _ => return 0,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VertexSource160 {
    pub label: u16,
    pub index_4: u32,
    pub index_8: u32,
    pub index_12: u32,
    pub floats: [f32; 6],
    pub flags: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VertexDest160 {
    pub links: [u32; 3],
    pub floats: [f32; 6],
    pub label: u16,
    pub flags: u8,
}

/// `sub_4EECD0`: copy a 56-byte vertex record into a 132-byte destination
/// slot.  The three destination links at +8/+12/+16 are 32*src dwords at
/// +4/+8/+12 plus the base vertex pointer; float fields are reordered as
/// [src+32, src+44, src+36, src+48, src+40, src+52]; the word at +6 and flags
/// bit mapping 4->1, 8->2, 1->4, 2->8 are copied.  Returns whether the source
/// flags bit 2 makes the original return the destination slot (instead of
/// the source slot).
pub fn sub_4eecd0(
    base_vertex: u32,
    source: &VertexSource160,
    existing_dest_flags: u8,
) -> (VertexDest160, bool) {
    let mut flags = existing_dest_flags;
    if (source.flags & 4) != 0 {
        flags |= 1;
    }
    if (source.flags & 8) != 0 {
        flags |= 2;
    }
    if (source.flags & 1) != 0 {
        flags |= 4;
    }
    if (source.flags & 2) != 0 {
        flags |= 8;
    }
    let dest = VertexDest160 {
        links: [
            base_vertex.wrapping_add(32u32.wrapping_mul(source.index_4)),
            base_vertex.wrapping_add(32u32.wrapping_mul(source.index_8)),
            base_vertex.wrapping_add(32u32.wrapping_mul(source.index_12)),
        ],
        floats: [
            source.floats[0],
            source.floats[3],
            source.floats[1],
            source.floats[4],
            source.floats[2],
            source.floats[5],
        ],
        label: source.label,
        flags,
    };
    (dest, (source.flags & 2) != 0)
}

/// `sub_4ECDA0`: scale three parallel vertex arrays (the decompile applies
/// the same three axis factors to the arrays based at a1[5], a1[13] and
/// a1[11]) for the first count entries of group `index`.  Out-of-range
/// `index` leaves the arrays untouched and returns `index`; the 12-byte
/// stride, group count at +328 and array selector at +264 are fixed numeric
/// structure in the decompile.
pub fn sub_4ecda0(
    index: i32,
    group_count: i32,
    counts: &[i32],
    array_a: &mut [[f32; 3]],
    array_b: &mut [[f32; 3]],
    array_c: &mut [[f32; 3]],
    scales: [f32; 3],
) -> i32 {
    if index < 0 || index >= group_count {
        return index;
    }
    let Some(&count) = counts.get(index as usize) else {
        return index;
    };
    let count = count.max(0) as usize;
    for i in 0..count {
        if let Some(point) = array_a.get_mut(i) {
            for axis in 0..3 {
                point[axis] *= scales[axis];
            }
        }
        if let Some(point) = array_b.get_mut(i) {
            for axis in 0..3 {
                point[axis] *= scales[axis];
            }
        }
        if let Some(point) = array_c.get_mut(i) {
            for axis in 0..3 {
                point[axis] *= scales[axis];
            }
        }
    }
    index
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateTriplet160 {
    pub first: i32,
    pub second: i32,
    pub third: i32,
}

/// `sub_49F590`: compare two parsed integer triplets in the order third,
/// first, second, returning -1/0/1.  The decompile's sscanf fallback is left
/// to the caller; the comparison precedence is fixed (v6/v9, then v4/v7,
/// then v5/v8).  Pairfinal dword_7C3C10 is 0, so the sscanf branch is the
/// active one at the recorded frame.
pub fn sub_49f590(a: DateTriplet160, b: DateTriplet160) -> i32 {
    if a.third < b.third {
        return -1;
    }
    if a.third > b.third {
        return 1;
    }
    if a.first < b.first {
        return -1;
    }
    if a.first > b.first {
        return 1;
    }
    if a.second >= b.second {
        if a.second > b.second {
            1
        } else {
            0
        }
    } else {
        -1
    }
}

const AUDIO_VOLUME_STEP: f64 = 0.05; // pairfinal f64 @ 0x005944BB
const AUDIO_VOLUME_MAX_TIER: usize = 5;

/// `sub_4724C0`: return the proportional volume byte from an entry lookup.
/// `entry` is the non-null result of sub_4734F0(a1); `a2` is the base byte
/// offset and `a3` the tier.  Tiers >= 5 return 0.0; the byte at
/// 4*a3+a2+903 is multiplied by pairfinal's 0.05 at 0x5944BB.  Short slices
/// use 0.0 (the decompile assumes the handle bounds are valid).
pub fn sub_4724c0(entry: Option<&[u8]>, a2: usize, a3: usize) -> f32 {
    let Some(entry) = entry else {
        return 0.0;
    };
    if a3 >= AUDIO_VOLUME_MAX_TIER {
        return 0.0;
    }
    let Some(index) = a2.checked_add(4 * a3 + 903) else {
        return 0.0;
    };
    let value = entry.get(index).copied().unwrap_or(0);
    ((value as f64) * AUDIO_VOLUME_STEP) as f32
}

/// `sub_475BD0`: read the u16 at entry+900, defaulting to 128 when the entry
/// is absent.  The decompiler's zero-return fallback is 128 and the field
/// offset is 900 bytes; the test feeds bytes 0x34/0x12 at that offset.
pub fn sub_475bd0(entry: Option<&[u8]>) -> u16 {
    entry
        .and_then(|bytes| bytes.get(900..902))
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .unwrap_or(128)
}

/// `sub_49F770`: compare two floats as the decompile does: a >= b returns 1
/// when a>b and 0 when equal; otherwise -1.  (The text sscanf to float with
/// failed-parse fallback 0.0 is the caller-facing part; this is the pure
/// comparison core, including the fixed -1 return.)
pub fn sub_49f770(a: f32, b: f32) -> i32 {
    if a >= b {
        if a != b {
            1
        } else {
            0
        }
    } else {
        -1
    }
}

fn shifted_word_160(handle: Option<&[u8]>, index: u32, offset: usize, default: i32) -> i32 {
    if index > 1 {
        return default;
    }
    let Some(handle) = handle else {
        return default;
    };
    let start = offset + 2 * index as usize;
    let Some(bytes) = handle.get(start..start + 4) else {
        return default;
    };
    i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) >> 16
}

/// `sub_4730E0`: return the high 16 bits of the unaligned 32-bit word at
/// `handle+802+2*a2`, or 0 when a2>1.  The index bound 1 and base offset 802
/// are fixed in the decompile.
pub fn sub_4730e0(handle: Option<&[u8]>, a2: u32) -> i32 {
    shifted_word_160(handle, a2, 802, 0)
}

/// `sub_473180`: same pair-field helper as sub_4730E0, with offset 806 and
/// the out-of-range default -1 (10 callers in the inventory).
pub fn sub_473180(handle: Option<&[u8]>, a2: u32) -> i32 {
    shifted_word_160(handle, a2, 806, -1)
}

const TABLE_5B07E0_160: [i32; 8] = [-1, -1, 4, 35, 31, 16, 18, 2];

/// `sub_451A70`: only when the shared mode result (sub_453090) is 2, convert
/// the float at +32 to int, subtract 1, require 0..7, and read the 8-entry
/// table at 0x5B07E0.  Pairfinal dump values are
/// [-1,-1,4,35,31,16,18,2]; out-of-range or other modes return -1.  The
/// decompiled `_CHP` is the truncate-toward-zero helper 0x546C28.
pub fn sub_451a70(mode: i32, field_32: f32) -> i32 {
    if mode != 2 {
        return -1;
    }
    let v5 = field_32 as i32 - 1;
    if v5 < 0 {
        return -1;
    }
    if v5 <= 7 {
        TABLE_5B07E0_160[v5 as usize]
    } else {
        -1
    }
}

/// `sub_47A600`: pack the three bytes produced by sub_4EE210 into
/// `0xFF000000 | (v4<<16) | (v5<<8) | v6`; `v4/v5/v6` are the low-byte
/// projections of the three helper outputs.  The fixed alpha byte is
/// 0xFF and the shifts are 8 and 16 in the decompile.
pub fn sub_47a600(v4: u8, v5: u8, v6: u8) -> u32 {
    v6 as u32 | ((v5 as u32) << 8) | ((v4 as u32) << 16) | 0xFF00_0000
}

/// `sub_46C970`: write `dword_7C4CF4 ^ (*a1 == 1)` to dword_686370 and return
/// the result of sub_46C900(a2).  The test uses the pairfinal values
/// dword_7C4CF4=0 and dword_686370=0; the callee result is passed through.
pub fn sub_46c970(value_at_a1: u32, dword_7c4cf4: u32, call_result: i32) -> (u32, i32) {
    let new_state = dword_7c4cf4 ^ u32::from(value_at_a1 == 1);
    (new_state, call_result)
}

const PAIRFINAL_7C3D60_F32: f32 = 0.982876718044281; // dump f32 @ 0x007C3D60 (bits 0x3F7B9DCF)
const PAIRFINAL_596512_F64: f64 = -0.75; // dump f64 @ 0x00596512
const PAIRFINAL_8287C0: u32 = 0x8; // dump dword @ 0x008287C0

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GammaValue160 {
    pub flag_8: u8,
    pub value_112: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GammaAction160 {
    /// The flag branch set bit 0 of entry byte +8 and returned the entry.
    Marked,
    /// The value branch wrote the float and would call sub_4BC770(value, 0).
    Computed(f32),
}

/// `sub_487B60`: if `(dword_8287C0 & 1)` is set, mark entry byte +8 with 1.
/// Otherwise store `(float)dword_7C3D60 + dbl_596512` (both converted through
/// f64 before the f32 store) into float index 28 (+112) and return the value
/// to be passed to sub_4BC770.  Pairfinal dword_8287C0=0x8 (bit 0 clear),
/// dword_7C3D60=0.982876718044281 and dbl_596512=-0.75 -> 0.232876718.
pub fn sub_487b60(entry: &mut GammaValue160, gamma_flag_set: bool) -> GammaAction160 {
    if gamma_flag_set {
        entry.flag_8 |= 1;
        return GammaAction160::Marked;
    }
    let value = ((PAIRFINAL_7C3D60_F32 as f64) + PAIRFINAL_596512_F64) as f32;
    entry.value_112 = value;
    GammaAction160::Computed(value)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SamplePick160 {
    pub first: i32,
    pub second: i32,
}

const PAIRFINAL_5946AE_F64: f64 = 0.5; // dump f64 @ 0x005946AE

/// `sub_477180`: initialise outputs (-1, 0), pick an index from
/// `(count-1)*a1 + 0.5` truncated toward zero and clamped to [0,count-1].
/// When dword_68C2F8!=0 the cursor dword_68C2FC++ is used instead.  The two
/// outputs are signed bytes at table offsets 4*(index+1) and 4*(index+1)+1
/// (the decompile's `*(int*)(&dword_68BFD4[index]+1) >> 24` reads).
/// Pairfinal has dbl_5946AE=0.5 and a zero dword_68BFD4 table.
pub fn sub_477180(
    a1: f32,
    count: i32,
    override_active: bool,
    override_cursor: &mut i32,
    table: &[u8],
) -> SamplePick160 {
    let mut result = SamplePick160 {
        first: -1,
        second: 0,
    };
    let mut index;
    if override_active {
        index = *override_cursor;
        *override_cursor = override_cursor.wrapping_add(1);
    } else {
        let raw = (count - 1) as f64 * a1 as f64 + PAIRFINAL_5946AE_F64;
        index = raw as i32;
        if count - 1 < index {
            index = count - 1;
        }
        if index < 0 {
            index = 0;
        }
    }
    if index >= 0 {
        let base = 4 * (index as usize + 1);
        if let Some(&byte) = table.get(base) {
            result.first = (byte as i8) as i32;
        }
        if let Some(&byte) = table.get(base + 1) {
            result.second = (byte as i8) as i32;
        }
    }
    result
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorUpdate160 {
    Updated {
        cursor: (i32, i32),
        callback_result: i32,
    },
    Unchanged(i32),
}

/// `sub_4817A0`: for an in-range index in the rectangle table, place the
/// cursor at the rectangle's right/bottom corner minus (32,14) in large mode
/// (dword_729284!=0, pairfinal=1) or minus (2,2) otherwise, then return the
/// result of sub_4EC710(a2, cursor_x).  The pairfinal rectangle table at
/// 0x726C9C.. has count 5; rectangle 0 is (295,187,66,17), giving (329,190)
/// in large mode and (359,202) in small mode.
pub fn sub_4817a0(
    rects: &[Rect160],
    index: i32,
    large_mode: bool,
    callback_result: i32,
) -> CursorUpdate160 {
    if index < 0 || index as usize >= rects.len() {
        return CursorUpdate160::Unchanged(index);
    }
    let rect = rects[index as usize];
    let (right_margin, bottom_margin) = if large_mode { (32, 14) } else { (2, 2) };
    CursorUpdate160::Updated {
        cursor: (
            rect.x + rect.w - right_margin,
            rect.y + rect.h - bottom_margin,
        ),
        callback_result,
    }
}

/// `sub_4826F0`: same rectangle-corner cursor update for the 0x726E1C table
/// (pairfinal count dword_726E50=0), always using right-2/bottom-2.  It
/// returns sub_4EC710(a2, cursor_x) when the index is valid; callers pass the
/// result and the tests use a synthetic (100,200,40,20) rect -> (138,218).
pub fn sub_4826f0(rects: &[Rect160], index: i32, callback_result: i32) -> CursorUpdate160 {
    if index < 0 || index as usize >= rects.len() {
        return CursorUpdate160::Unchanged(index);
    }
    let rect = rects[index as usize];
    CursorUpdate160::Updated {
        cursor: (rect.x + rect.w - 2, rect.y + rect.h - 2),
        callback_result,
    }
}

/// `sub_481F60`: after resetting two globals (not modelled), return 4 when
/// `limit > 0` and `abs(now - start) >= limit`, otherwise 0.  Pairfinal has
/// now=4066 (`dword_9E6D54`), start=0, limit=0 -> 0.
pub fn sub_481f60(now: i32, start: i32, limit: i32) -> i32 {
    if limit > 0 && (now as i64 - start as i64).abs() >= limit as i64 {
        4
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, tolerance: f32) {
        assert!((a - b).abs() <= tolerance, "{a} vs {b}");
    }

    // pairfinal racer0 at 0x661D98: position (+8..16) and the row-major
    // right/up/forward basis stored at +52..84.
    const RA0_POS: [f32; 3] = [-80.78909301757812, 8.28807544708252, 64.95069122314453];
    const RA0_BASIS: [f32; 9] = [
        -0.5862345099449158,
        3.725290298461914e-07,
        -0.8100292682647705,
        0.1021728515625,
        0.991973876953125,
        -0.073944091796875,
        0.8035888671875,
        -0.12615966796875,
        -0.581573486328125,
    ];

    #[test]
    fn wheel_key_accumulator_uses_pairfinal_0_4_and_10_limits() {
        let mut state = WheelState160 {
            enabled: false,
            position: 0.0,
            aux: 0.0,
        };
        assert_eq!(sub_4b24b0(&mut state, 19200), 0);
        assert_eq!(state.position, 0.0);
        state.enabled = true;
        assert_eq!(sub_4b24b0(&mut state, 19200), 2);
        assert_eq!(state.position, 2.0);
        assert_eq!(sub_4b24b0(&mut state, 19712), 2);
        assert_eq!(state.position, 0.0);
        state.position = 9.5;
        assert_eq!(sub_4b24b0(&mut state, 19200), 2);
        assert_eq!(state.position, 10.0);
        state.position = 0.0;
        assert_eq!(sub_4b24b0(&mut state, 32), 2);
        assert_eq!(state.position, 0.0);
        assert_eq!(PAIRFINAL_598723, 10.0);
        assert_eq!(PAIRFINAL_59871B, 0.4);
    }

    #[test]
    fn contact_state_classifier_matches_pairfinal_racer0_and_thresholds() {
        assert_eq!(sub_461ba0(0.1568068116903305, 0.0), 0);
        assert_eq!(sub_461ba0(0.0, 12.0), 5);
        assert_eq!(sub_461ba0(0.0, 7.0), 4);
        assert_eq!(sub_461ba0(0.0, 4.0), 3);
        assert_eq!(sub_461ba0(-6.0, -5.5), 1);
        assert_eq!(sub_461ba0(0.0, 1.0), 2);
        assert_eq!(sub_461ba0(0.0, 0.5), 0);
    }

    #[test]
    fn contact_response_matches_pairfinal_racer0_and_each_state_constant() {
        let mut state = ContactState160 {
            field_708: 0,
            field_740: 3.2710037456418206e-10,
            field_748: 1.8637269575520067e-43,
            field_788: -0.073944091796875,
            field_796: -0.12615966796875,
            field_812: 0.0,
            field_816: 65536,
        };
        sub_461c90(&mut state);
        assert!((state.field_740 - 0.0006307986914180219).abs() < 1e-9);
        assert!((state.field_748 - 0.0003697204519994557).abs() < 1e-9);

        let base = ContactState160 {
            field_708: 1,
            field_740: 1.0,
            field_748: 2.0,
            field_788: 0.0,
            field_796: 0.0,
            field_812: 0.0,
            field_816: 1,
        };
        let mut s1 = base;
        sub_461c90(&mut s1);
        close(s1.field_740, 0.68, 1e-6);
        let mut s4 = ContactState160 {
            field_708: 4,
            ..base
        };
        sub_461c90(&mut s4);
        close(s4.field_740, 1.32, 1e-6);
        let mut s5 = ContactState160 {
            field_708: 5,
            field_812: 0.05,
            ..base
        };
        sub_461c90(&mut s5);
        close(s5.field_740, 1.32, 1e-6);
        let mut s3 = ContactState160 {
            field_708: 3,
            field_812: 0.005,
            ..base
        };
        sub_461c90(&mut s3);
        close(s3.field_740, 1.32, 1e-6);
        let mut gate = ContactState160 {
            field_816: 0,
            ..base
        };
        sub_461c90(&mut gate);
        assert_eq!(gate.field_740, 1.0);
    }

    #[test]
    fn glow_table_uses_pairfinal_4066_time_and_one_128th_step() {
        assert_eq!(PAIRFINAL_GLOW_TIME, 4066);
        assert_eq!(GLOW_TIME_SCALE, 0.0078125);
        let mut empty = [GlowEntry160 {
            remaining: 0,
            stamp: 0,
            position: [0.0; 3],
            velocity: [0.0; 3],
            size: 0.0,
            size_rate: 0.0,
            damping: 0.0,
        }; 32];
        sub_4948b0(&mut empty, PAIRFINAL_GLOW_TIME);
        assert!(empty.iter().all(|entry| entry.stamp == 0));

        let mut entries = [GlowEntry160 {
            remaining: 2,
            stamp: 4067,
            position: [1.0, 2.0, 3.0],
            velocity: [8.0, 16.0, 32.0],
            size: 4.0,
            size_rate: 64.0,
            damping: 0.5,
        }];
        sub_4948b0(&mut entries, PAIRFINAL_GLOW_TIME + 4);
        let e = entries[0];
        assert_eq!(e.remaining, 0);
        assert_eq!(e.stamp, 4069);
        // Step 1 (stamp 4068): pos += v/128, size += 64/128, then bit2 set
        // damps velocity/size_rate. Step 2 (4069): damped increments.
        assert_eq!(e.position, [1.0625 + 0.03125, 2.125 + 0.0625, 3.25 + 0.125]);
        assert_eq!(e.size, 4.5 + 0.25);
        assert_eq!(e.velocity, [2.0, 4.0, 8.0]);
        assert_eq!(e.size_rate, 16.0);
    }
    #[test]
    fn alpha_unpack_uses_pairfinal_one_over_255_and_truncation() {
        assert_eq!(ALPHA_UNIT_DOUBLE, 0.00392156862745098);
        let mut identity = BgraColor160 {
            b: 7,
            g: 50,
            r: 200,
            a: 255,
        };
        sub_49da90(&mut identity);
        assert_eq!(
            identity,
            BgraColor160 {
                b: 7,
                g: 50,
                r: 200,
                a: 255
            }
        );
        let mut scaled = BgraColor160 {
            b: 10,
            g: 50,
            r: 100,
            a: 102,
        };
        sub_49da90(&mut scaled);
        assert_eq!(
            scaled,
            BgraColor160 {
                b: 4,
                g: 20,
                r: 40,
                a: 255
            }
        );
        // alpha=128 gives 0.5019608; channel 1 truncates to 0 (ties-even would give 1).
        let mut trunc = BgraColor160 {
            b: 1,
            g: 0,
            r: 0,
            a: 128,
        };
        sub_49da90(&mut trunc);
        assert_eq!(
            trunc,
            BgraColor160 {
                b: 0,
                g: 0,
                r: 0,
                a: 255
            }
        );
        let mut transparent = BgraColor160 {
            b: 255,
            g: 255,
            r: 255,
            a: 0,
        };
        sub_49da90(&mut transparent);
        assert_eq!(
            transparent,
            BgraColor160 {
                b: 0,
                g: 0,
                r: 0,
                a: 255
            }
        );
    }

    #[test]
    fn depth_formula_uses_pairfinal_constants_and_clamps_at_10000() {
        let (depth, magnitude) = sub_4c08b0(true, 0.1, 1.0, -42);
        assert_eq!(depth, -4062);
        assert_eq!(magnitude, 42);
        // -4063.5 truncates to -4063 (ties-even would give -4064).
        assert_eq!(sub_4c08b0(false, 0.0009550961549393833, 0.0, 0), (-4063, 0));
        assert_eq!(sub_4c08b0(false, 1.0, 123.0, 5), (-10000, 5));
        assert_eq!(sub_4c08b0(false, 0.0, 0.0, -7), (0, 7));
        assert_eq!(PAIRFINAL_67613C, 0.0076388888992369175);
        assert_eq!(PAIRFINAL_598C10, 32500.0);
        assert_eq!(PAIRFINAL_598C14, -10000.0);
    }

    #[test]
    fn quantize_uses_half_constant_and_clamps_to_unit_range() {
        assert_eq!(f32::from_bits(QUANTIZE_ONE_BITS), 1.0);
        assert_eq!(f32::from_bits(QUANTIZE_HALF_BITS), 0.5);
        assert_eq!(sub_4b92c0(0.25, 0.6), 0.5);
        assert_eq!(sub_4b92c0(0.25, 0.625), 0.75);
        assert_eq!(sub_4b92c0(1.0, 0.5), 1.0);
        assert_eq!(sub_4b92c0(1.0, 0.4), 0.0);
        assert_eq!(sub_4b92c0(0.0, 0.7), 0.7);
        assert_eq!(sub_4b92c0(2.0, 2.0), 1.0);
        assert_eq!(sub_4b92c0(1.0, 1.5), 1.0);
        assert_eq!(sub_4b92c0(1.0, -1.0), 0.0);
    }
    #[test]
    fn quad_state_sets_alpha_mask_unit_scales_and_pointer_offsets() {
        let slots = [[0x1111_1111u32; 8]; 4];
        let result = sub_4ca190(slots, [0x0012_3456, 0x00AB_CDEF, 0, 0x00FF_FFFF], false);
        assert_eq!(result.word_4, 0);
        assert_eq!(result.flags_6, 8);
        assert_eq!(result.pointers, [64, 96, 128, 160]);
        assert_eq!(result.dword_24, 0);
        assert_eq!(result.slots[0][4], 0xFF12_3456);
        assert_eq!(result.slots[1][4], 0xFFAB_CDEF);
        assert_eq!(result.slots[2][4], 0xFF00_0000);
        assert_eq!(result.slots[3][4], 0xFFFF_FFFF);
        assert_eq!([result.slots[0][6], result.slots[0][7]], [0, 0]);
        assert_eq!([result.slots[1][6], result.slots[1][7]], [0x3F80_0000, 0]);
        assert_eq!(
            [result.slots[2][6], result.slots[2][7]],
            [0x3F80_0000, 0x3F80_0000]
        );
        assert_eq!([result.slots[3][6], result.slots[3][7]], [0, 0x3F80_0000]);
        assert_eq!(result.slots[0][5], 0x1111_1111);
        let other = sub_4ca190(slots, [0; 4], true);
        assert_eq!(other.flags_6, 0);
    }
    #[test]
    fn tagged_point_scan_selects_kind_72_and_uses_racer_basis() {
        let points = [
            TaggedPoint160 {
                kind: 0,
                local: [9.0, 9.0, 9.0],
            },
            TaggedPoint160 {
                kind: 72,
                local: [2.0, 0.0, 0.0],
            },
            TaggedPoint160 {
                kind: 72,
                local: [8.0, 8.0, 8.0],
            },
        ];
        let world = sub_461350(&points, &RA0_BASIS, RA0_POS).expect("kind 72");
        close(world[0], -81.96156311035156, 1e-4);
        close(world[1], 8.288076400756836, 1e-4);
        close(world[2], 63.330631256103516, 1e-4);
        let none = [TaggedPoint160 {
            kind: 71,
            local: [0.0; 3],
        }];
        assert_eq!(sub_461350(&none, &RA0_BASIS, RA0_POS), None);
    }

    #[test]
    fn hud_layout_130_uses_200_16x57_and_16px_arrow_flags() {
        let mut state = HudLayout130 {
            field_12: 100,
            field_14: 50,
            field_38: 0,
            field_40: 0,
            field_42: 0,
            field_44: 0,
            field_100: 10,
            field_104: 0,
            field_108: 3,
            field_110: 0,
            field_112: 4,
            field_114: 0,
            field_124: 0,
            field_126: 0,
            field_128: 0,
            field_130: 0,
            field_132: 0,
            field_134: 0,
            field_136: 0,
            field_138: 0,
        };
        assert_eq!(sub_4afed0(&mut state), 0);
        assert_eq!(state.field_110, 3);
        assert_eq!(state.field_114, 6);
        assert_eq!(state.field_40, 100);
        assert_eq!(state.field_38, 50);
        assert_eq!(state.field_42, 200);
        assert_eq!(state.field_44, 105);
        assert_eq!(state.field_104, 4);
        assert_eq!(state.field_126, 284);
        assert_eq!(state.field_124, 52);
        assert_eq!((state.field_128, state.field_130), (16, 16));
        assert_eq!(state.field_134, 284);
        assert_eq!(state.field_132, 137);
        assert_eq!((state.field_136, state.field_138), (16, 16));

        let mut clamped = HudLayout130 {
            field_108: 99,
            field_104: 0,
            field_110: 0,
            field_114: 0,
            field_124: 0,
            field_126: 0,
            field_128: 0,
            field_130: 0,
            field_132: 0,
            field_134: 0,
            field_136: 0,
            field_138: 0,
            ..state
        };
        sub_4afed0(&mut clamped);
        assert_eq!(clamped.field_110, 10);
        assert_eq!(clamped.field_114, 13);
        assert_eq!(clamped.field_104, 4);
        assert_eq!((clamped.field_136, clamped.field_138), (0, 0));
    }

    #[test]
    fn hud_label_layout_uses_135_219_151_244_and_flag_bits() {
        let base = HudLabelLayout160 {
            field_11: 0x10,
            field_12: 20,
            field_14: 30,
            field_38: 0,
            field_40: 0,
            field_42: 0,
            field_44: 0,
            field_96: 1,
            field_122: 2,
        };
        let mut a = base;
        assert_eq!(sub_4b1850(&mut a), 0);
        assert_eq!(a.field_40, 26);
        assert_eq!(a.field_42, 135);
        assert_eq!(a.field_44, 37);
        assert_eq!(a.field_38, 46);

        let mut b = HudLabelLayout160 {
            field_11: 0x30,
            ..base
        };
        sub_4b1850(&mut b);
        assert_eq!(b.field_42, 135);
        assert_eq!(b.field_38, -7);

        let mut c = HudLabelLayout160 {
            field_11: 0x20,
            ..base
        };
        sub_4b1850(&mut c);
        assert_eq!(c.field_42, 219);
        assert_eq!(c.field_44, 37);

        let mut d = HudLabelLayout160 {
            field_11: 0x10,
            field_96: 0,
            ..base
        };
        sub_4b1850(&mut d);
        assert_eq!(
            (d.field_40, d.field_42, d.field_38, d.field_44),
            (26, 151, 30, 16)
        );

        let mut e = HudLabelLayout160 {
            field_11: 0,
            field_96: 0,
            ..base
        };
        sub_4b1850(&mut e);
        assert_eq!(
            (e.field_40, e.field_42, e.field_38, e.field_44),
            (20, 244, 30, 16)
        );
    }

    #[test]
    fn hud_table_layout_uses_pairfinal_6_and_90_tables_and_140_214_12_constants() {
        let table_a = [6i16; 11]; // 0x5B9258, pairfinal values 6
        let table_b = [90i16; 11]; // 0x5B926E, pairfinal values 90
        let mut state = HudTableState160 {
            field_12: 0,
            field_14: 0,
            field_40: 10,
            field_42: 200,
            field_96: 0,
            field_98: 0,
            field_100: 1,
        };
        assert_eq!(sub_4adad0(&mut state, &table_a, &table_b), 0);
        assert_eq!(state.field_14, 90);
        assert_eq!(state.field_98, 90);
        // Before the mode-1 branch field12 was 146 (6+140); then
        // 214-200=14 < 6? no; limit stays 14; field40 10<14 -> +12=22 clamped to 14.
        assert_eq!(state.field_40, 14);
        assert_eq!(state.field_12, 214);

        let mut collapsing = HudTableState160 {
            field_12: 200,
            field_14: 0,
            field_40: 0,
            field_42: 0,
            field_96: 0,
            field_98: 90,
            field_100: 0,
        };
        sub_4adad0(&mut collapsing, &table_a, &table_b);
        assert_eq!(collapsing.field_12, 188);
        assert_eq!(collapsing.field_98, 90);
    }
    #[test]
    fn menu_hit_test_uses_pairfinal_cursor_and_padding_constants() {
        assert_eq!(sub_482770(&[], (365, 460), true), -1);
        let rects = [Rect160 {
            x: 300,
            y: 450,
            w: 100,
            h: 20,
        }];
        assert_eq!(sub_482770(&rects, (365, 460), true), 0);
        assert_eq!(sub_482770(&rects, (365, 469), true), 0);
        assert_eq!(sub_482770(&rects, (365, 470), true), -1);
        // Mode 0 padding: left-15, top-1, right+10.
        assert_eq!(sub_482770(&rects, (286, 450), false), 0);
        assert_eq!(sub_482770(&rects, (285, 450), false), -1);
        assert_eq!(sub_482770(&rects, (409, 450), false), 0);
        assert_eq!(sub_482770(&rects, (410, 450), false), -1);
        // The top edge is strict: y=449 is not > rect.y-1.
        assert_eq!(sub_482770(&rects, (286, 449), false), -1);

        let real = [
            Rect160 {
                x: 295,
                y: 187,
                w: 66,
                h: 17,
            },
            Rect160 {
                x: 295,
                y: 217,
                w: 63,
                h: 17,
            },
            Rect160 {
                x: 295,
                y: 247,
                w: 53,
                h: 17,
            },
            Rect160 {
                x: 295,
                y: 277,
                w: 67,
                h: 17,
            },
            Rect160 {
                x: 295,
                y: 307,
                w: 40,
                h: 17,
            },
        ];
        assert_eq!(sub_481880(&real, (365, 460), true), -1);
        assert_eq!(sub_481880(&real, (300, 190), true), 0);
        assert_eq!(sub_481880(&real, (300, 190), false), 0);
        // In large mode the right edge shrinks by 12: 295+66-12=349.
        assert_eq!(sub_481880(&real, (349, 190), true), -1);
        assert_eq!(sub_481880(&real, (348, 190), true), 0);
    }
    #[test]
    fn rank_mapping_uses_pairfinal_rank_list_and_both_tables() {
        let ranks = [8, 7, 6, 5, 4, 3, 2, 1];
        let values: Vec<i32> = ranks
            .iter()
            .map(|&rank| sub_4a4db0(rank, false, 0, 0).expect("rank 1..8"))
            .collect();
        assert_eq!(values, [0, 4, 8, 12, 16, 20, 25, 30]);
        assert_eq!(sub_4a4db0(0, false, 0, 0), None);
        assert_eq!(sub_4a4db0(9, false, 0, 0), None);
        // mode dword_82651C==2, tier 2 -> row [20,15,12,10,8,4,3,2].
        assert_eq!(sub_4a4db0(1, true, 0, 0), Some(20));
        assert_eq!(sub_4a4db0(4, true, 0, 0), Some(10));
        assert_eq!(sub_4a4db0(8, true, 0, 0), Some(2));
        // tier lowered to 1 only when dword_7C4D54!=0 and dword_7C4D10<=1.
        assert_eq!(sub_4a4db0(1, true, 1, 1), Some(15));
        assert_eq!(sub_4a4db0(1, true, 0, 1), Some(20));
        assert_eq!(sub_4a4db0(1, true, 1, 2), Some(20));
        assert_eq!(sub_4a4db0(8, true, 1, 0), Some(1));
        assert_eq!(RANK_TABLE_5B87F6, [30, 25, 20, 16, 12, 8, 4, 0]);
        assert_eq!(RANK_TABLE_5B8808[0], [10, 8, 6, 5, 4, 3, 2, 1]);
        assert_eq!(RANK_TABLE_5B8808[3], [10, 8, 6, 5, 4, 3, 2, 1]);
    }
    #[test]
    fn view_vector_selector_matches_pairfinal_vector_and_selector_quirk() {
        let set = ViewVectorSet160 {
            count: 1,
            first: [-0.4988819658756256, 0.5065944194793701, -0.6422020792961121],
            second: [0.0; 3],
        };
        let fallback = [4.0, 5.0, 6.0];
        assert_eq!(sub_4d1b00(Some(&set), false, fallback), set.first);
        // selector=1 with count<=1 zeroes only x, keeping y/z of the first vector.
        assert_eq!(
            sub_4d1b00(Some(&set), true, fallback),
            [0.0, 0.5065944194793701, -0.6422020792961121]
        );
        let two = ViewVectorSet160 {
            count: 2,
            second: [7.0, 8.0, 9.0],
            ..set
        };
        assert_eq!(sub_4d1b00(Some(&two), true, fallback), [7.0, 8.0, 9.0]);
        let zero = ViewVectorSet160 { count: 0, ..set };
        assert_eq!(sub_4d1b00(Some(&zero), false, fallback), fallback);
        assert_eq!(sub_4d1b00(None, true, fallback), fallback);
    }

    #[test]
    fn audio_priority_uses_kind5_thresholds_and_pairfinal_zero_state() {
        let zero = AudioPriorityInput160 {
            menu_kind: 0,
            flag_726e78: 0,
            cursor_x: 365,
            cursor_y: 460,
            min_x: 0.0,
            max_x: 0.0,
            max_y: 0.0,
            near_y: 0.0,
            flag_726e70: 0,
            field_726e64: 0,
            field_726e74: 0,
        };
        assert_eq!(sub_484bd0(&zero), 0);
        for kind in [1, 2, 3, 4, 6, 7, 99] {
            assert_eq!(
                sub_484bd0(&AudioPriorityInput160 {
                    menu_kind: kind,
                    ..zero
                }),
                0
            );
        }
        let base = AudioPriorityInput160 {
            menu_kind: 5,
            flag_726e78: 1,
            cursor_x: 50,
            cursor_y: 50,
            min_x: 10.0,
            max_x: 100.0,
            max_y: 200.0,
            near_y: 60.0,
            flag_726e70: 1,
            field_726e64: 10,
            field_726e74: 5,
        };
        assert_eq!(sub_484bd0(&base), 3);
        assert_eq!(
            sub_484bd0(&AudioPriorityInput160 {
                cursor_y: 70,
                ..base
            }),
            0
        );
        assert_eq!(
            sub_484bd0(&AudioPriorityInput160 {
                flag_726e70: 0,
                ..base
            }),
            0
        );
        assert_eq!(
            sub_484bd0(&AudioPriorityInput160 {
                cursor_x: 10,
                ..base
            }),
            0
        );
        assert_eq!(
            sub_484bd0(&AudioPriorityInput160 {
                cursor_y: 250,
                ..base
            }),
            4
        );
        assert_eq!(
            sub_484bd0(&AudioPriorityInput160 {
                cursor_y: 250,
                near_y: 260.0,
                field_726e64: 6,
                ..base
            }),
            3
        );
        assert_eq!(
            sub_484bd0(&AudioPriorityInput160 {
                flag_726e78: 0,
                ..base
            }),
            0
        );
    }

    #[test]
    fn vertex_record_copy_reorders_floats_links_and_flag_bits() {
        let source = VertexSource160 {
            label: 0xABCD,
            index_4: 1,
            index_8: 2,
            index_12: 3,
            floats: [10.0, 11.0, 12.0, 13.0, 14.0, 15.0],
            flags: 0x0F,
        };
        let (dest, returns_dest) = sub_4eecd0(0x1000, &source, 0xA0);
        assert_eq!(dest.links, [0x1020, 0x1040, 0x1060]);
        assert_eq!(dest.floats, [10.0, 13.0, 11.0, 14.0, 12.0, 15.0]);
        assert_eq!(dest.label, 0xABCD);
        assert_eq!(dest.flags, 0xAF);
        assert!(returns_dest);
        let no_flags = VertexSource160 { flags: 0, ..source };
        let (dest2, returns_dest2) = sub_4eecd0(0x1000, &no_flags, 0x40);
        assert_eq!(dest2.flags, 0x40);
        assert!(!returns_dest2);
    }

    #[test]
    fn vertex_group_scaling_applies_three_axes_and_index_guard() {
        let mut a = vec![[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
        let mut b = a.clone();
        let mut c = a.clone();
        let counts = [1, 3];
        assert_eq!(
            sub_4ecda0(1, 2, &counts, &mut a, &mut b, &mut c, [2.0, 0.5, 3.0]),
            1
        );
        assert_eq!(a[0], [2.0, 1.0, 9.0]);
        assert_eq!(b[0], [2.0, 1.0, 9.0]);
        assert_eq!(c[0], [2.0, 1.0, 9.0]);
        assert_eq!(a[2], [14.0, 4.0, 27.0]);
        assert_eq!(b[2], [14.0, 4.0, 27.0]);
        assert_eq!(c[2], [14.0, 4.0, 27.0]);
        let before = a.clone();
        assert_eq!(
            sub_4ecda0(2, 2, &counts, &mut a, &mut b, &mut c, [2.0, 2.0, 2.0]),
            2
        );
        assert_eq!(a, before);
        assert_eq!(
            sub_4ecda0(-1, 2, &counts, &mut a, &mut b, &mut c, [2.0; 3]),
            -1
        );
        assert_eq!(a, before);
    }
    #[test]
    fn date_triplet_compare_uses_third_first_second_precedence() {
        let a = DateTriplet160 {
            first: 4,
            second: 5,
            third: 3,
        };
        assert_eq!(
            sub_49f590(
                a,
                DateTriplet160 {
                    first: 4,
                    second: 5,
                    third: 4
                }
            ),
            -1
        );
        assert_eq!(
            sub_49f590(
                a,
                DateTriplet160 {
                    first: 3,
                    second: 5,
                    third: 3
                }
            ),
            1
        );
        assert_eq!(
            sub_49f590(
                a,
                DateTriplet160 {
                    first: 4,
                    second: 6,
                    third: 3
                }
            ),
            -1
        );
        assert_eq!(
            sub_49f590(
                a,
                DateTriplet160 {
                    first: 4,
                    second: 4,
                    third: 3
                }
            ),
            1
        );
        assert_eq!(sub_49f590(a, a), 0);
    }

    #[test]
    fn audio_volume_lookup_uses_pairfinal_0_05_and_tier_guard() {
        let mut entry = vec![0u8; 930];
        entry[903 + 1] = 20;
        entry[903 + 4 + 1] = 7;
        entry[903 + 8 + 1] = 3;
        assert_eq!(sub_4724c0(Some(&entry), 1, 0), 1.0);
        assert_eq!(sub_4724c0(Some(&entry), 1, 1), 0.35);
        assert_eq!(sub_4724c0(Some(&entry), 1, 2), 0.15);
        assert_eq!(sub_4724c0(Some(&entry), 1, 5), 0.0);
        assert_eq!(sub_4724c0(None, 1, 0), 0.0);
        assert_eq!(AUDIO_VOLUME_STEP, 0.05);
    }
    #[test]
    fn audio_context_word_and_float_comparison_use_fixed_constants() {
        let mut entry = vec![0u8; 910];
        entry[900] = 0x34;
        entry[901] = 0x12;
        assert_eq!(sub_475bd0(Some(&entry)), 0x1234);
        assert_eq!(sub_475bd0(None), 128);
        assert_eq!(sub_49f770(1.0, 2.0), -1);
        assert_eq!(sub_49f770(2.0, 1.0), 1);
        assert_eq!(sub_49f770(1.0, 1.0), 0);
    }

    #[test]
    fn shifted_word_lookup_uses_802_and_806_offsets_and_bounds() {
        let mut handle = vec![0u8; 830];
        // 0x4730E0: dword at 802+2*a2 >> 16.
        handle[804] = 0x34;
        handle[805] = 0x12;
        handle[806] = 0x78;
        handle[807] = 0x56;
        // 0x473180 uses 806 as base, so its a2=0 reads word at 808.
        handle[808] = 0xBC;
        handle[809] = 0x1A;
        handle[810] = 0xDE;
        handle[811] = 0x1F;
        assert_eq!(sub_4730e0(Some(&handle), 0), 0x1234);
        assert_eq!(sub_4730e0(Some(&handle), 1), 0x5678);
        assert_eq!(sub_4730e0(Some(&handle), 2), 0);
        assert_eq!(sub_473180(Some(&handle), 0), 0x1ABC);
        assert_eq!(sub_473180(Some(&handle), 1), 0x1FDE);
        assert_eq!(sub_473180(Some(&handle), 2), -1);
        assert_eq!(sub_473180(None, 0), -1);
        assert_eq!(sub_4730e0(None, 0), 0);
    }

    #[test]
    fn sub_473180_matches_round596_dump_record_dwords() {
        use crate::retail_dump_align596_q::R596Q_473180_RECORD_DWORDS;

        for (i, &(d806, d810)) in R596Q_473180_RECORD_DWORDS.iter().enumerate() {
            let mut rec = vec![0u8; 814];
            rec[806..810].copy_from_slice(&d806.to_le_bytes());
            rec[810..814].copy_from_slice(&d810.to_le_bytes());
            // a2=0 reads dword@806>>16; a2=1 reads the unaligned dword
            // @808>>16 == word@810.  Both are zero for all 23 dumped records.
            assert_eq!(sub_473180(Some(&rec), 0), 0, "record {i} a2=0");
            assert_eq!(sub_473180(Some(&rec), 1), 0, "record {i} a2=1");
            assert_eq!(sub_473180(Some(&rec), 2), -1);
            assert_eq!(sub_473180(Some(&rec), 0x8000_0000), -1);
        }
        // Discriminating record 0: dword@810=0x00080000, so the naive
        // "dword@810 >> 16" model would return 8; the real unaligned read at
        // 808 has its high half at bytes 810..811 = 0.
        assert_eq!(R596Q_473180_RECORD_DWORDS[0], (0, 0x0008_0000));
        let (d806, d810) = R596Q_473180_RECORD_DWORDS[0];
        let mut rec = vec![0u8; 814];
        rec[806..810].copy_from_slice(&d806.to_le_bytes());
        rec[810..814].copy_from_slice(&d810.to_le_bytes());
        assert_eq!(d810 >> 16, 8);
        assert_eq!(sub_473180(Some(&rec), 1), 0);
    }

    #[test]
    fn mode_two_table_lookup_uses_pairfinal_5b07e0_values() {
        assert_eq!(sub_451a70(1, 3.0), -1);
        assert_eq!(sub_451a70(2, 0.0), -1);
        assert_eq!(sub_451a70(2, 1.0), -1);
        assert_eq!(sub_451a70(2, 2.0), -1);
        assert_eq!(sub_451a70(2, 3.0), 4);
        assert_eq!(sub_451a70(2, 4.0), 35);
        assert_eq!(sub_451a70(2, 5.0), 31);
        assert_eq!(sub_451a70(2, 6.0), 16);
        assert_eq!(sub_451a70(2, 7.0), 18);
        assert_eq!(sub_451a70(2, 8.0), 2);
        assert_eq!(sub_451a70(2, 9.0), -1);
        assert_eq!(TABLE_5B07E0_160, [-1, -1, 4, 35, 31, 16, 18, 2]);
    }

    #[test]
    fn alpha_pack_sets_ff_high_byte_and_shifts_channels() {
        assert_eq!(sub_47a600(0x12, 0x34, 0x56), 0xFF12_3456);
        assert_eq!(sub_47a600(0x00, 0x00, 0x00), 0xFF00_0000);
        assert_eq!(sub_47a600(0xFF, 0xFF, 0xFF), 0xFFFF_FFFF);
        assert_eq!(sub_47a600(0x01, 0x02, 0x03), 0xFF01_0203);
    }

    #[test]
    fn control_flag_xor_uses_pairfinal_7c4cf4() {
        assert_eq!(sub_46c970(1, 0, 0x77), (1, 0x77));
        assert_eq!(sub_46c970(0, 0, 9), (0, 9));
        assert_eq!(sub_46c970(2, 0, 9), (0, 9));
        assert_eq!(sub_46c970(1, 1, 9), (0, 9));
        assert_eq!(sub_46c970(0, 1, 9), (1, 9));
        assert_eq!(sub_46c970(1, 0, -5), (1, -5));
    }

    #[test]
    fn gamma_entry_uses_pairfinal_float_sum_without_old_flag_clear() {
        assert_eq!(PAIRFINAL_8287C0 & 1, 0);
        let mut entry = GammaValue160 {
            flag_8: 0x10,
            value_112: 5.0,
        };
        let action = sub_487b60(&mut entry, false);
        assert_eq!(action, GammaAction160::Computed(0.232876718044281));
        assert!((entry.value_112 - 0.232876718044281).abs() < 1e-7);
        assert_eq!(entry.flag_8, 0x10);

        let mut marked = GammaValue160 {
            flag_8: 0x10,
            value_112: 5.0,
        };
        assert_eq!(sub_487b60(&mut marked, true), GammaAction160::Marked);
        assert_eq!(marked.flag_8, 0x11);
        assert_eq!(marked.value_112, 5.0);
    }

    #[test]
    fn sample_index_uses_pairfinal_half_and_clamps_with_override() {
        assert_eq!(PAIRFINAL_5946AE_F64, 0.5);
        let mut table = vec![0u8; 48];
        table[24] = 0x7F;
        table[25] = 0x80;
        table[40] = 0x11;
        table[41] = 0x22;
        table[12] = 0x33;
        table[13] = 0x44;
        let mut cursor = 0;
        let pick = sub_477180(0.5, 10, false, &mut cursor, &table);
        assert_eq!(
            pick,
            SamplePick160 {
                first: 127,
                second: -128
            }
        );
        let pick_end = sub_477180(2.0, 10, false, &mut cursor, &table);
        assert_eq!(
            pick_end,
            SamplePick160 {
                first: 0x11,
                second: 0x22
            }
        );
        let pick_low = sub_477180(-1.0, 10, false, &mut cursor, &table);
        assert_eq!(
            pick_low,
            SamplePick160 {
                first: 0,
                second: 0
            }
        );
        let mut override_cursor = 2;
        let pick_override = sub_477180(0.5, 10, true, &mut override_cursor, &table);
        assert_eq!(
            pick_override,
            SamplePick160 {
                first: 0x33,
                second: 0x44
            }
        );
        assert_eq!(override_cursor, 3);
        let mut empty_cursor = 0;
        assert_eq!(
            sub_477180(0.5, 1, true, &mut empty_cursor, &[]),
            SamplePick160 {
                first: -1,
                second: 0
            }
        );
        assert_eq!(empty_cursor, 1);
    }

    #[test]
    fn cursor_update_uses_pairfinal_rect_and_32_14_or_2_2_margins() {
        let rects = [
            Rect160 {
                x: 295,
                y: 187,
                w: 66,
                h: 17,
            },
            Rect160 {
                x: 295,
                y: 217,
                w: 63,
                h: 17,
            },
        ];
        assert_eq!(
            sub_4817a0(&rects, 0, true, 7),
            CursorUpdate160::Updated {
                cursor: (329, 190),
                callback_result: 7
            }
        );
        assert_eq!(
            sub_4817a0(&rects, 0, false, 8),
            CursorUpdate160::Updated {
                cursor: (359, 202),
                callback_result: 8
            }
        );
        assert_eq!(
            sub_4817a0(&rects, 1, true, 9),
            CursorUpdate160::Updated {
                cursor: (326, 220),
                callback_result: 9
            }
        );
        assert_eq!(
            sub_4817a0(&rects, 2, true, 9),
            CursorUpdate160::Unchanged(2)
        );
        assert_eq!(
            sub_4817a0(&rects, -1, true, 9),
            CursorUpdate160::Unchanged(-1)
        );
    }

    #[test]
    fn cursor_update_small_rect_uses_minus_2_and_index_guard() {
        let rects = [Rect160 {
            x: 100,
            y: 200,
            w: 40,
            h: 20,
        }];
        assert_eq!(
            sub_4826f0(&rects, 0, 5),
            CursorUpdate160::Updated {
                cursor: (138, 218),
                callback_result: 5
            }
        );
        assert_eq!(sub_4826f0(&rects, 1, 5), CursorUpdate160::Unchanged(1));
        assert_eq!(sub_4826f0(&[], 0, 0), CursorUpdate160::Unchanged(0));
    }

    #[test]
    fn timer_result_uses_abs_difference_and_four_threshold() {
        assert_eq!(sub_481f60(4066, 0, 0), 0);
        assert_eq!(sub_481f60(4066, 4066, 10), 0);
        assert_eq!(sub_481f60(4066, 4060, 10), 0);
        assert_eq!(sub_481f60(4066, 4056, 10), 4);
        assert_eq!(sub_481f60(4066, 4076, 10), 4);
        assert_eq!(sub_481f60(4066, 4075, 10), 0);
        assert_eq!(sub_481f60(10, 20, -1), 0);
    }
}
