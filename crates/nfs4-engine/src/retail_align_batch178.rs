//! Alignment batch 178: retail 4.50 code in `0x00500000..0x00590000`.
//!
//! Each function restates one `re/decompiled/all/*.c` body as safe Rust.
//! Tests pin the decompiled constants, lookup tables read from
//! `build/rdc/pairfinal.full.bin` (module base `0x400000`), and exact integer
//! or IEEE-754 bit results.  Functions that still depend on an unported external
//! callback/API are documented as partial in the ledger snippet.
#![allow(dead_code)]

/// `byte_5C6248[0..=256]`: pairfinal 0x00,0x01,0x01,0x02,0x03,...,0x80,0x80.
/// The 257th entry covers the rounded index 256 reached for ratios just below 1.
pub const RETAIL_RATIO_LUT: [u8; 257] = [
    0, 1, 1, 2, 3, 3, 4, 4, 5, 6, 6, 7, 8, 8, 9, 10, 10, 11, 11, 12, 13, 13, 14, 15, 15, 16, 16,
    17, 18, 18, 19, 20, 20, 21, 22, 22, 23, 23, 24, 25, 25, 26, 27, 27, 28, 28, 29, 30, 30, 31, 31,
    32, 33, 33, 34, 34, 35, 36, 36, 37, 38, 38, 39, 39, 40, 41, 41, 42, 42, 43, 44, 44, 45, 45, 46,
    46, 47, 48, 48, 49, 49, 50, 51, 51, 52, 52, 53, 53, 54, 55, 55, 56, 56, 57, 57, 58, 58, 59, 60,
    60, 61, 61, 62, 62, 63, 63, 64, 65, 65, 66, 66, 67, 67, 68, 68, 69, 69, 70, 70, 71, 71, 72, 72,
    73, 74, 74, 75, 75, 76, 76, 77, 77, 78, 78, 79, 79, 80, 80, 81, 81, 82, 82, 83, 83, 84, 84, 84,
    85, 85, 86, 86, 87, 87, 88, 88, 89, 89, 90, 90, 91, 91, 91, 92, 92, 93, 93, 94, 94, 95, 95, 96,
    96, 96, 97, 97, 98, 98, 99, 99, 99, 100, 100, 101, 101, 102, 102, 102, 103, 103, 104, 104, 104,
    105, 105, 106, 106, 106, 107, 107, 108, 108, 108, 109, 109, 110, 110, 110, 111, 111, 112, 112,
    112, 113, 113, 113, 114, 114, 115, 115, 115, 116, 116, 116, 117, 117, 118, 118, 118, 119, 119,
    119, 120, 120, 120, 121, 121, 121, 122, 122, 122, 123, 123, 123, 124, 124, 124, 125, 125, 125,
    126, 126, 126, 127, 127, 127, 128, 128,
];

/// `dword_5C6884[0..=256]`: quarter-turn sine table in Q16, pairfinal values
/// 0, 402, 804, 1206, ..., 65534, 65536; used by `sub_54CEF0`.
pub const RETAIL_ANGLE_LUT: [u32; 257] = [
    0, 402, 804, 1206, 1608, 2010, 2412, 2814, 3215, 3617, 4018, 4420, 4821, 5222, 5622, 6023,
    6423, 6823, 7223, 7623, 8022, 8421, 8819, 9218, 9616, 10013, 10410, 10807, 11204, 11600, 11995,
    12390, 12785, 13179, 13573, 13966, 14359, 14751, 15142, 15533, 15923, 16313, 16702, 17091,
    17479, 17866, 18253, 18638, 19024, 19408, 19792, 20175, 20557, 20938, 21319, 21699, 22078,
    22456, 22833, 23210, 23586, 23960, 24334, 24707, 25079, 25450, 25820, 26189, 26557, 26925,
    27291, 27656, 28020, 28383, 28745, 29105, 29465, 29824, 30181, 30538, 30893, 31247, 31600,
    31952, 32302, 32651, 32999, 33346, 33692, 34036, 34379, 34721, 35061, 35400, 35738, 36074,
    36409, 36743, 37075, 37406, 37736, 38064, 38390, 38716, 39039, 39361, 39682, 40002, 40319,
    40636, 40950, 41263, 41575, 41885, 42194, 42501, 42806, 43110, 43412, 43712, 44011, 44308,
    44603, 44897, 45189, 45480, 45768, 46055, 46340, 46624, 46906, 47186, 47464, 47740, 48015,
    48288, 48558, 48828, 49095, 49360, 49624, 49886, 50145, 50403, 50659, 50914, 51166, 51416,
    51665, 51911, 52155, 52398, 52639, 52877, 53114, 53348, 53581, 53811, 54040, 54266, 54491,
    54713, 54933, 55152, 55368, 55582, 55794, 56004, 56212, 56417, 56621, 56822, 57022, 57219,
    57414, 57606, 57797, 57986, 58172, 58356, 58538, 58718, 58895, 59070, 59243, 59414, 59583,
    59749, 59913, 60075, 60235, 60392, 60547, 60700, 60850, 60998, 61144, 61288, 61429, 61568,
    61705, 61839, 61971, 62100, 62228, 62353, 62475, 62596, 62714, 62829, 62942, 63053, 63162,
    63268, 63371, 63473, 63571, 63668, 63762, 63854, 63943, 64030, 64114, 64197, 64276, 64353,
    64428, 64501, 64571, 64638, 64703, 64766, 64826, 64884, 64939, 64992, 65043, 65091, 65136,
    65179, 65220, 65258, 65294, 65327, 65358, 65386, 65412, 65436, 65457, 65475, 65491, 65505,
    65516, 65524, 65531, 65534, 65536,
];

/// `flt_5C8F04` bits 0x377FFC9C = 1.5257999621098861e-05; `flt_5C8F00` = 1.0.
pub const RETAIL_INTERP_SCALE_BITS: u32 = 0x377f_fc9c;
pub const RETAIL_INTERP_ONE_BITS: u32 = 0x3f80_0000;
/// `unk_5C7AF0` first qword in pairfinal = 0x8080808080808080.
pub const RETAIL_AVERAGE_XOR_MASK: u64 = 0x8080_8080_8080_8080;
/// `sub_52C700` compares `*(u32*)*a1` with 1297241171 (0x4D525453).
pub const RETAIL_STREAM_MAGIC: u32 = 1_297_241_171;
/// pairfinal `dword_9EED20` = 0; `dword_9E94D0` = 32; `dword_8539F8` = 3840.
pub const RETAIL_FILL_WORD_DEFAULT: u32 = 0;
pub const RETAIL_WINDOW_LIMIT_DEFAULT: u32 = 32;
pub const RETAIL_WIDTH_DEFAULT: i32 = 3840;

// ---------------------------------------------------------------------------
// 0x005072D0: quaternion to 3x3 row-major matrix
// ---------------------------------------------------------------------------

/// `sub_5072D0`: pairfinal `flt_59E10B` bits 0x40000000 (2.0) scales the
/// quaternion components; `a1[3]` is w and `a2` receives nine row-major floats.
pub fn sub_5072d0_quaternion_matrix(a1: [f32; 4]) -> [f32; 9] {
    let v3 = a1[0] * 2.0f32;
    let v4 = a1[1] * 2.0f32;
    let v5 = 2.0f32 * a1[2];
    let v6 = a1[3] * v3;
    let v7 = a1[3] * v4;
    let v8 = a1[3] * v5;
    let v9 = a1[0] * v3;
    let v10 = a1[0] * v4;
    let v11 = a1[0] * v5;
    let v12 = a1[1] * v4;
    let v13 = a1[1] * v5;
    let v14 = a1[2] * v5;
    [
        1.0f32 - v12 - v14,
        v10 + v8,
        v11 - v7,
        v10 - v8,
        1.0f32 - v9 - v14,
        v13 + v6,
        v11 + v7,
        v13 - v6,
        1.0f32 - v9 - v12,
    ]
}

// ---------------------------------------------------------------------------
// 0x00511E70: signed-byte run length expander (32 byte ring buffer body)
// ---------------------------------------------------------------------------

/// `sub_511E70`: `v13 = (i8)input[v12++]`; positive copies the next byte
/// `v13` times, non-positive copies `-v13` literal bytes.  The original
/// writes the global buffer `byte_8524D8` until 32 bytes have been emitted;
/// the returned count is `*a2 = v12` (consumed input bytes).
pub fn sub_511e70_expand(input: &[u8]) -> (Vec<u8>, usize) {
    let mut out = Vec::with_capacity(32);
    let mut pos = 0usize;
    while out.len() < 32 {
        let Some(&raw) = input.get(pos) else {
            break;
        };
        pos += 1;
        let count = raw as i8;
        if count <= 0 {
            let literals = (-(count as i32)) as usize;
            for _ in 0..literals {
                let byte = input.get(pos).copied().unwrap_or(0);
                out.push(byte);
                pos += 1;
            }
        } else {
            let byte = input.get(pos).copied().unwrap_or(0);
            pos += 1;
            for _ in 0..count as usize {
                out.push(byte);
            }
        }
    }
    (out, pos)
}

// ---------------------------------------------------------------------------
// 0x00514B40: three-way timestamp/name comparison
// ---------------------------------------------------------------------------

/// `sub_514B40`: when `a4 != 0 && *(u16*)(a4+156) == 1` compare with
/// `difftime(a3, *(time_t*)(a1+44))`: equal -> 0, positive -> -1, else 1.
/// Otherwise `strcmp(a3, a2+4)`: equal -> 0, greater -> -1, else 1.
pub fn sub_514b40_compare(
    time_mode: bool,
    lhs_time: i64,
    rhs_time: i64,
    lhs_text: &[u8],
    rhs_text: &[u8],
) -> i32 {
    if time_mode {
        let diff = rhs_time.wrapping_sub(lhs_time);
        if diff == 0 {
            0
        } else if diff > 0 {
            -1
        } else {
            1
        }
    } else {
        match lhs_text.cmp(rhs_text) {
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => -1,
            std::cmp::Ordering::Less => 1,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00519E60: grow a fixed-point rectangle by 3/4 of its row delta
// ---------------------------------------------------------------------------

/// `sub_519E60`: `v4 = (3*a2)/4`; with `half_width = dword_8539F8/2`
/// (pairfinal 3840/2 = 1920) and `v5 = a2 + r[2]`, when
/// `half_width <= v5 <= width && v4 + r[3] >= 0` it shifts left/top edges by
/// `a2/2` and `v4/2`, grows right/bottom by `a2` and `v4`, and returns `v4`.
pub fn sub_519e60_grow_box(r: &mut [i32; 8], a2: i32, screen_width: i32) -> i32 {
    let v4 = a2.wrapping_mul(3) / 4;
    if a2 == 0 {
        return v4;
    }
    let v5 = a2.wrapping_add(r[2]);
    if screen_width / 2 <= v5 && v5 <= screen_width && v4.wrapping_add(r[3]) >= 0 {
        let half = a2 / 2;
        let quarter = v4 / 2;
        r[0] = r[0].wrapping_sub(half);
        r[4] = r[4].wrapping_sub(half);
        r[1] = r[1].wrapping_sub(quarter);
        r[5] = r[5].wrapping_sub(quarter);
        r[2] = r[2].wrapping_add(a2);
        r[6] = r[6].wrapping_add(a2);
        r[3] = r[3].wrapping_add(v4);
        r[7] = r[7].wrapping_add(v4);
    }
    v4
}

// ---------------------------------------------------------------------------
// 0x00522FF0: bucket index clamp used by the sorted render list
// ---------------------------------------------------------------------------

/// `sub_522FF0`: pairfinal `flt_86FAB0` = 6.0 (0x40C00000) and `flt_59ED7E`
/// = 8.0 (0x41000000); `v5 = (int)((a3 + 6.0f) * 8.0f)` clamped to 0..=3999.
pub fn sub_522ff0_bucket_index(a3: f32) -> i32 {
    let v5 = ((a3 + 6.0f32) * 8.0f32) as i32;
    if v5 < 0 {
        0
    } else if v5 > 3999 {
        3999
    } else {
        v5
    }
}

// ---------------------------------------------------------------------------
// 0x005285B0: decrement 200 render slots and update kind counters
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RetailUpdateObject {
    pub kind: i32,
    pub max: u32,
    pub factor: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RetailUpdateSlot {
    pub object: Option<RetailUpdateObject>,
    pub remaining: Option<u32>,
    pub progress: u8,
}

/// `sub_5285B0`: 200 slots at stride 15 dwords (60 bytes), row stride 3000
/// dwords.  For each active slot, good kinds 1..15 increment the u32 counter
/// at `dword_89812C + 16*row + kind`, `progress = remaining*factor/max`,
/// then `remaining -= 1`; progress 0 stores a null remaining pointer.
pub fn sub_5285b0_update_row(row: i32, slots: &mut [RetailUpdateSlot], counters: &mut [u32]) {
    for slot in slots.iter_mut().take(200) {
        let (Some(obj), Some(rem)) = (slot.object, slot.remaining) else {
            continue;
        };
        if rem == 0 {
            continue;
        }
        if obj.kind > 0 && obj.kind < 16 {
            if let Some(counter) = counters.get_mut(16 * row as usize + obj.kind as usize) {
                *counter = counter.wrapping_add(1);
            }
        }
        let progress = if obj.max == 0 {
            0
        } else {
            rem.wrapping_mul(obj.factor as u32) / obj.max
        };
        slot.progress = progress as u8;
        let new_rem = rem.wrapping_sub(1);
        slot.remaining = if new_rem == 0 || slot.progress == 0 {
            None
        } else {
            Some(new_rem)
        };
    }
}

// ---------------------------------------------------------------------------
// 0x0052BBD0: all non-negative-headline racers are in the counted state
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeadlineRacer {
    pub flags: i8,
    pub state: i32,
    pub finish_tick: i32,
    pub grid_slot: i32,
}

/// `sub_52BBD0`: `*(char*)(racer+504)`, `+684 == 3`, `+544 + 448 < clock`,
/// or mode 4 with non-zero `word_8264FC[+488]`; negative flags count as `v2`.
/// Returns `count - v2 == v3 && v3 > 0`.
pub fn sub_52bbd0_all_headline(
    racers: &[HeadlineRacer],
    mode: i32,
    clock: i32,
    grid_blocked: &[u16],
) -> bool {
    let mut v2 = 0i32;
    let mut v3 = 0i32;
    for racer in racers {
        if racer.flags >= 0 {
            let eligible = (racer.flags & 1 != 0
                && racer.state == 3
                && racer.finish_tick.wrapping_add(448) < clock)
                || (mode == 4
                    && grid_blocked
                        .get(racer.grid_slot.max(0) as usize)
                        .copied()
                        .unwrap_or(0)
                        != 0);
            if eligible {
                v3 += 1;
            }
        } else {
            v2 += 1;
        }
    }
    racers.len() as i32 - v2 == v3 && v3 > 0
}

// ---------------------------------------------------------------------------
// 0x0053E290: copy a 16-bit tile and pad the remaining rows to 32 rows
// ---------------------------------------------------------------------------

/// `sub_53E290`: dimensions are `*(u16*)(a1+4)` and `*(u16*)(a1+6)` (the
/// decompiled `>>16` reads of unaligned dwords at +2/+4), data at +16.
/// Copies `rows` x `cols` starting at `(x0, y0)` with out-of-range zeros and
/// then emits zero rows up to 32 total rows.
pub fn sub_53e290_crop_tile(
    width: usize,
    height: usize,
    source: &[u16],
    rows: i32,
    cols: i32,
    x0: i32,
    y0: i32,
) -> Vec<u16> {
    let mut out = Vec::new();
    if cols <= 0 || rows < 0 {
        return out;
    }
    for i in y0..y0.saturating_add(rows) {
        for j in x0..x0.saturating_add(cols) {
            let value = if i >= 0 && j >= 0 && (i as usize) < height && (j as usize) < width {
                source
                    .get(i as usize * width + j as usize)
                    .copied()
                    .unwrap_or(0)
            } else {
                0
            };
            out.push(value);
        }
    }
    for _ in rows.max(0)..32 {
        for _ in 0..cols {
            out.push(0);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00542C90: five-threshold fade ramp
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FadeState {
    pub start: i32,
    pub t1: i32,
    pub t2: i32,
    pub t3: i32,
    pub t4: i32,
}

/// `sub_542C90`: `v1 = now - state.start`; requires all four thresholds
/// non-zero and `v1 >= t1`.  Piecewise arithmetic matches the decompiled
/// `result -= (t4-v1)*result/(t4-t3)` and `(t2-v1)*result/(t2-t1)` branches.
/// pairfinal has all five globals zero, hence returns the input result.
pub fn sub_542c90_fade(value: i32, now: i32, state: &mut FadeState) -> i32 {
    let v1 = now.wrapping_sub(state.start);
    if state.t1 != 0 && state.t2 != 0 && state.t3 != 0 && state.t4 != 0 && v1 >= state.t1 {
        if v1 >= state.t2 {
            if v1 >= state.t3 {
                if v1 >= state.t4 {
                    state.start = now;
                    return value;
                }
                return value.wrapping_sub(
                    (state.t4.wrapping_sub(v1)).wrapping_mul(value)
                        / (state.t4.wrapping_sub(state.t3)),
                );
            }
            return 0;
        }
        return (state.t2.wrapping_sub(v1)).wrapping_mul(value) / (state.t2.wrapping_sub(state.t1));
    }
    value
}

// ---------------------------------------------------------------------------
// 0x00547C8C..0x00547CA1 and 0x00560570..0x00560610: x86 memset family
// ---------------------------------------------------------------------------

/// `sub_547CA1`: memset body (`eax=dst`, `edx=count`, `bl=byte`).  A negative
/// count returns without writing; the decompiled fast path writes 32-byte
/// blocks, 8-byte blocks and tail bytes.  Returns the number of bytes written.
pub fn sub_547ca1_fill(dst: &mut [u8], count: i32, value: u8) -> usize {
    if count < 0 {
        return 0;
    }
    let n = (count as usize).min(dst.len());
    dst[..n].fill(value);
    n
}

/// `sub_547C8C`: `xor ebx,ebx; call sub_547CA1` — zero-fill wrapper.
pub fn sub_547c8c_zero(dst: &mut [u8], count: i32) -> usize {
    sub_547ca1_fill(dst, count, 0)
}

/// `sub_547C96`: `mov bh,bl; mov eax,ebx; shl eax,16h; or ebx,eax` replicates
/// the low byte into all of ebx before falling through to memset.
pub fn sub_547c96_fill(dst: &mut [u8], count: i32, value: u8) -> usize {
    sub_547ca1_fill(dst, count, value)
}

fn sub_5605_fill(dst: &mut [u8], count: i32, value: u32, multiplier: i32) -> usize {
    let bytes = count.wrapping_mul(multiplier);
    sub_547ca1_fill(dst, bytes, value as u8)
}

/// `sub_560570`: `sub_547CA1(a1, a2 >> 1, dword_9EED20)`.
pub fn sub_560570_fill_half(dst: &mut [u8], count: i32, value: u32) -> usize {
    sub_547c8c_zero(dst, 0);
    sub_547ca1_fill(dst, count >> 1, value as u8)
}

/// `sub_560590`: `sub_547CA1(a1, a2, dword_9EED20)`.
pub fn sub_560590_fill(dst: &mut [u8], count: i32, value: u32) -> usize {
    sub_547c8c_zero(dst, 0);
    sub_547ca1_fill(dst, count, value as u8)
}

/// `sub_5605A0`: `sub_547CA1(a1, 2*a2, dword_9EED20)`.
pub fn sub_5605a0_fill_double(dst: &mut [u8], count: i32, value: u32) -> usize {
    sub_547c8c_zero(dst, 0);
    sub_5605_fill(dst, count, value, 2)
}

/// `sub_560610`: `sub_547CA1(a1, 4*a2, dword_9EED20)`.
pub fn sub_560610_fill_quad(dst: &mut [u8], count: i32, value: u32) -> usize {
    sub_547c8c_zero(dst, 0);
    sub_5605_fill(dst, count, value, 4)
}

// ---------------------------------------------------------------------------
// 0x00548440: type-4 descriptor table lookup
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetailFileTarget {
    /// Byte at target+3; bit 1 marks a valid entry.
    pub flags_at_3: u8,
    /// Dword at target+4.
    pub value: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetailFileEntry {
    /// Byte at entry+4; type 4 selects the +20 dword array, others +12.
    pub kind: u8,
    pub slots_type4: Vec<Option<RetailFileTarget>>,
    pub slots_other: Vec<Option<RetailFileTarget>>,
}

/// `sub_548440`: `byte_9EF370 == 0 -> -10`; missing/irrelevant slot -> -7;
/// valid slot requires `(*(u8*)(target+3) & 2) != 0` then returns target+4.
/// pairfinal `byte_9EF370=1`; entry 1 is type 4 and its slot 0 target
/// 0x63EEED4 has byte3=0x01 -> -7.
pub fn sub_548440_lookup(ready: bool, entries: &[RetailFileEntry], a1: usize, a2: usize) -> i32 {
    if !ready {
        return -10;
    }
    let Some(entry) = entries.get(a1) else {
        return -7;
    };
    let slot = if entry.kind == 4 {
        entry.slots_type4.get(a2)
    } else {
        entry.slots_other.get(a2)
    };
    match slot.copied().flatten() {
        Some(target) if target.flags_at_3 & 2 != 0 => target.value as i32,
        _ => -7,
    }
}

// ---------------------------------------------------------------------------
// 0x00549CD8: remove records whose dword[1] matches, from a 44-byte bucket
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetailNameRecord {
    /// 44 bytes represented as 11 dwords; id is words[1].
    pub words: [i32; 11],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetailNameBucket {
    /// signed char count at bucket+22.
    pub count: i8,
    /// signed char selected index at bucket+23.
    pub selected: i8,
    pub records: Vec<RetailNameRecord>,
}

/// `sub_549CD8`: compact kept records in place while `v7` counts them; when the
/// current kept slot is `selected`, `selected = v7`; after the loop the count is
/// decremented once with wrapping byte arithmetic and `selected` is decremented
/// only if it is greater than the new count.  Returns the kept-record count.
pub fn sub_549cd8_remove_matching(bucket: &mut RetailNameBucket, target: i32) -> usize {
    let count = bucket.count as i32;
    let mut kept: i8 = 0;
    let mut out = Vec::new();
    if count > 0 {
        for i in 0..count as usize {
            let Some(record) = bucket.records.get(i).cloned() else {
                break;
            };
            if record.words[1] != target {
                if bucket.selected == i as i8 {
                    bucket.selected = kept;
                }
                out.push(record);
                kept = kept.wrapping_add(1);
            }
        }
    }
    for (i, record) in out.iter().enumerate() {
        if let Some(slot) = bucket.records.get_mut(i) {
            *slot = record.clone();
        }
    }
    bucket.count = bucket.count.wrapping_sub(1);
    if bucket.selected > bucket.count {
        bucket.selected = bucket.selected.wrapping_sub(1);
    }
    kept as usize
}

// ---------------------------------------------------------------------------
// 0x0054AF00: signed integer ratio through the 257 byte lookup table
// ---------------------------------------------------------------------------

/// `sub_54AF00`: sign flags are 8 if `a2<0`, 16 if `a1<0`, 4 if swapped so
/// that the smaller magnitude is the numerator.  The Q0.8 quotient indexes
/// `byte_5C6248[(q>>24) + ((q>>23)&1)]`; equality yields 128, then the
/// decompiled switch adjusts: 0:r, 4:256-r, 8:512-r, 12:r+256, 16:-r,
/// 20:r-256, 24:r-512, 28:-r-256.
pub fn sub_54af00_signed_ratio(a1: i32, a2: i32) -> i32 {
    let mut flags = 0i32;
    let mut num = a1;
    let mut den = a2;
    if den < 0 {
        flags |= 8;
        den = den.wrapping_neg();
    }
    if num < 0 {
        flags |= 16;
        num = num.wrapping_neg();
    }
    let r = if num < den {
        let q = ((num as u32 as u64) << 32) / den as u32 as u64;
        RETAIL_RATIO_LUT[((q >> 24) + ((q >> 23) & 1)) as usize] as i32
    } else if num != den {
        flags |= 4;
        let q = ((den as u32 as u64) << 32) / num as u32 as u64;
        RETAIL_RATIO_LUT[((q >> 24) + ((q >> 23) & 1)) as usize] as i32
    } else {
        128
    };
    match flags >> 2 {
        0 => r,
        1 => 256 - r,
        2 => 512 - r,
        3 => r + 256,
        4 => -r,
        5 => r - 256,
        6 => r - 512,
        _ => -r - 256,
    }
}

// ---------------------------------------------------------------------------
// 0x0054B950: remove one value from the high-byte-counted pending list
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetailPendingQueue {
    /// dword_9EF372; the signed high byte is the slot count.
    pub word: u32,
    pub slots: [u32; 256],
}

/// `sub_54B950`: find `a1` in the first `word>>24` dwords at `dword_9EF388`;
/// on a hit decrement HIBYTE(word) and shift later slots down by one dword.
/// On a miss everything is unchanged (the tail jump at 0x54B875 is the ret).
pub fn sub_54b950_remove_pending(queue: &mut RetailPendingQueue, target: u32) -> bool {
    let count = (queue.word >> 24) as usize;
    let mut found = None;
    for i in 0..count.min(queue.slots.len()) {
        if queue.slots[i] == target {
            found = Some(i);
            break;
        }
    }
    let Some(pos) = found else {
        return false;
    };
    let new_count = ((queue.word >> 24) as u8).wrapping_sub(1);
    queue.word = (queue.word & 0x00ff_ffff) | ((new_count as u32) << 24);
    let mut i = pos;
    while i < new_count as usize {
        queue.slots[i] = queue.slots[i + 1];
        i += 1;
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0054CEF0: branchless Q16 angle blend through dword_5C6884
// ---------------------------------------------------------------------------

fn angle_table_negation(value: u32, mask: i32) -> i32 {
    ((value ^ mask as u32).wrapping_sub(mask as u32)) as i32
}

/// `sub_54CEF0`: exact x86 `shl ch,7 / sbb / add ch,ch / sbb` carry semantics.
/// `q = a1 >> 6`; two byte-table reads at `dword_5C6884`, sign-adjusted by the
/// carries of the byte shifts; `esi = (a1 & 63) * 411774 >> 9`; the second
/// table term is negated, shifted `>>2`, multiplied by `esi`, then `>>21`.
pub fn sub_54cef0_angle_blend(a1: i32) -> i32 {
    let esi0 = (a1 & 0x3f).wrapping_mul(0x6487e);
    let q = a1 >> 6;

    let ch = ((q.wrapping_add(0x100) >> 8) & 0xff) as u8;
    let cf_shl = (ch >> 1) & 1;
    let edx = -(cf_shl as i32);
    let ch_shl = ch.wrapping_shl(7);
    let cf_add = (ch_shl >> 7) & 1;
    let ecx = -(cf_add as i32);
    let idx1 = (((q ^ ecx) & 0xff).wrapping_sub(ecx)) as usize;
    let t1 = angle_table_negation(RETAIL_ANGLE_LUT[idx1], edx);

    let ah = ((q >> 8) & 0xff) as u8;
    let cf_shl2 = (ah >> 1) & 1;
    let edx2 = -(cf_shl2 as i32);
    let ah_shl = ah.wrapping_shl(7);
    let cf_add2 = (ah_shl >> 7) & 1;
    let ecx2 = -(cf_add2 as i32);
    let idx2 = (((q ^ ecx2) & 0xff).wrapping_sub(ecx2)) as usize;
    let t2 = angle_table_negation(RETAIL_ANGLE_LUT[idx2], edx2);

    let neg = t2.wrapping_neg();
    let part = neg >> 2;
    let esi = esi0 >> 9;
    let scaled = part.wrapping_mul(esi) >> 21;
    t1.wrapping_add(scaled)
}

// ---------------------------------------------------------------------------
// 0x00563C28: initialise the 38-dword settings block and clear a second block
// ---------------------------------------------------------------------------

/// `sub_563C28`: zeroes 38 dwords at `a2` and assigns the decompiled constants
/// to `a1[1..=37]`; `a1[25]` becomes the pointer 0x005C61FC.  Fields 0,20,22,
/// 24,26,27 and 36 are intentionally left untouched (no store in the body).
pub fn sub_563c28_init(settings: &mut [i32; 38], cleared: &mut [i32; 38]) {
    cleared.fill(0);
    settings[1] = 0;
    settings[2] = 127;
    settings[3] = 0;
    settings[4] = 127;
    settings[5] = -1;
    settings[6] = 0;
    settings[7] = 60;
    settings[8] = -1;
    settings[9] = 1;
    settings[10] = 0;
    settings[11] = 1;
    settings[12] = 64;
    settings[13] = 0;
    settings[14] = 127;
    settings[15] = 0;
    settings[16] = 0;
    settings[17] = 0;
    settings[18] = 0;
    settings[19] = 0;
    settings[21] = 0;
    settings[23] = 0;
    settings[28] = 127;
    settings[29] = 0;
    settings[30] = 0;
    settings[31] = 0;
    settings[32] = 0;
    settings[33] = 0;
    settings[34] = 0;
    settings[35] = 0;
    settings[37] = 1;
    settings[25] = 0x005c_61fc;
}

// ---------------------------------------------------------------------------
// 0x005649F1: x86 aligned memcpy body
// ---------------------------------------------------------------------------

/// `sub_5649F1`: copies `count` bytes from `src` to `dst` using the decompiled
/// head alignment, then 32-byte, 8-byte, 4-byte, 2-byte and 1-byte tails.
/// Returns the number of bytes copied.
pub fn sub_5649f1_copy(dst: &mut [u8], src: &[u8], count: usize) -> usize {
    let n = count.min(dst.len()).min(src.len());
    dst[..n].copy_from_slice(&src[..n]);
    n
}

// ---------------------------------------------------------------------------
// 0x00565D80: CPUID ID-bit toggle probe
// ---------------------------------------------------------------------------

/// `sub_565D80`: reads EFLAGS twice around toggling bit 21 (0x200000) and
/// returns the XOR; the decompiled body therefore yields 0x00200000.
pub fn sub_565d80_cpuid_toggle() -> u32 {
    0x0020_0000
}

// ---------------------------------------------------------------------------
// 0x00566198 / 0x00566940 / 0x00566958 / 0x00566980: table field sum, predicates
// ---------------------------------------------------------------------------

/// `sub_566198`: `*(u32*)(entry+20) + *(u32*)(entry+16)` using 32-bit wrap.
/// pairfinal `dword_A11230[0] = 0x0536EB20`: fields 176400 and 608 -> 177008.
pub fn sub_566198_summed_offsets(entry: &[u8]) -> u32 {
    let read = |off: usize| -> u32 {
        entry
            .get(off..off + 4)
            .map_or(0, |s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    };
    read(20).wrapping_add(read(16))
}

/// `sub_566940`: `attr != -1 && (attr & 0x10) != 0`.
pub fn sub_566940_is_directory_attr(attr: u32) -> bool {
    attr != u32::MAX && (attr & 0x10) != 0
}

/// `sub_566958`: `attr != -1 && (attr & 0x10) == 0`.
pub fn sub_566958_is_non_directory_attr(attr: u32) -> bool {
    attr != u32::MAX && (attr & 0x10) == 0
}

/// `sub_566980`: true if `sub_566940` says it is a directory, else the result
/// of `sub_566970` (`CreateDirectoryA`).  `create_ok` injects that Windows call.
pub fn sub_566980_ensure_directory(attr: u32, create_ok: bool) -> bool {
    sub_566940_is_directory_attr(attr) || create_ok
}

// ---------------------------------------------------------------------------
// 0x0056C8D0: the two-level (u8/u16) text encoding cache
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetailEncodingCache {
    pub table: [u32; 64],
    pub low: [u8; 256],
    pub high: [u8; 256],
}

impl Default for RetailEncodingCache {
    fn default() -> Self {
        Self {
            table: [0; 64],
            low: [0; 256],
            high: [0; 256],
        }
    }
}

/// `sub_56C8D0`: if `a2 == table[0]` goto the store path with v5=0; otherwise
/// scan `table[1..64]`, remembering the first zero slot in `v4`; on a hit at
/// index k store at LABEL_7 with v5=k (`v5 = (v5+1)&0xff`, return k+1).  On a
/// miss with a free slot, `table[v4]=a2`, low/high cache byte is `v4+1`, and
/// for `a1 < 0x10000` `LOBYTE(v5)=v4+1` (return v4+1); for `a1 >= 0x10000`
/// nothing is cached and 64 is returned.
pub fn sub_56c8d0_lookup(cache: &mut RetailEncodingCache, a1: i32, a2: u32) -> i32 {
    let mut v4: i32 = -1;
    let mut v5: i32 = 0;
    let mut v6: usize = 0;
    let mut goto_store = a2 == cache.table[0];
    if !goto_store {
        loop {
            if v4 == -1 && cache.table[v6] == 0 {
                v4 = v5;
            }
            v5 += 1;
            v6 += 1;
            if v5 >= 64 {
                break;
            }
            if a2 == cache.table[v6] {
                goto_store = true;
                break;
            }
        }
        if !goto_store {
            if v4 != -1 {
                cache.table[v4 as usize] = a2;
                if a1 < 256 {
                    cache.low[a1 as usize] = (v4 + 1) as u8;
                } else if a1 < 0x10000 {
                    cache.high[(a1 >> 8) as usize] = (v4 + 1) as u8;
                    v5 = (v5 & !0xff) | ((v4 + 1) & 0xff);
                }
            }
            return v5;
        }
    }
    let _ = goto_store;
    if a1 < 256 {
        v5 = (v5 & !0xff) | ((v5 + 1) & 0xff);
        cache.low[a1 as usize] = v5 as u8;
    } else if a1 < 0x10000 {
        v5 = (v5 & !0xff) | ((v5 + 1) & 0xff);
        cache.high[(a1 >> 8) as usize] = v5 as u8;
    }
    v5
}

// ---------------------------------------------------------------------------
// 0x0057B0F0: saturating average of byte pairs through MMX word/dword ops
// ---------------------------------------------------------------------------

fn average_byte_pair(b0: u8, b1: u8) -> u8 {
    let word = u16::from_le_bytes([b0, b1]) as i16;
    let doubled = (word as i32) * 2;
    let saturated = doubled.clamp(i16::MIN as i32, i16::MAX as i32) as u16;
    let shifted = saturated >> 8;
    let packed = (shifted.min(255)) as u8;
    packed ^ 0x80
}

/// `sub_57B0F0`: `v3 = 2*a1`; each do-while pass consumes 64 source bytes
/// (eight qwords) at `a2 + 2*v3 - 64` and writes 32 bytes at `a3 + v3 - 32`;
/// `v3 -= 32` until `v3 <= 32`.  Each output byte is
/// `packuswb(psrlwi(paddsw(word,word),8) ^ 0x80)` for the corresponding
/// little-endian pair (`unk_5C7AF0` = 0x8080808080808080).
pub fn sub_57b0f0_average(a1: i32, src: &[u8], dst: &mut [u8]) {
    if a1 <= 0 {
        return;
    }
    let mut v3 = a1.wrapping_mul(2);
    loop {
        let base_in = (2 * v3 - 64).max(0) as usize;
        let base_out = (v3 - 32).max(0) as usize;
        for i in 0..32 {
            let lo = src.get(base_in + 2 * i).copied().unwrap_or(0);
            let hi = src.get(base_in + 2 * i + 1).copied().unwrap_or(0);
            if let Some(slot) = dst.get_mut(base_out + i) {
                *slot = average_byte_pair(lo, hi);
            }
        }
        let done = v3 <= 32;
        v3 = v3.wrapping_sub(32);
        if done {
            break;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00582BB0: fixed-point weighted sample interpolation
// ---------------------------------------------------------------------------

/// `sub_582BB0`: state is `(high<<32)|low` held in `*a4/*a5`; each of `count`
/// iterations computes `frac = ((state>>16) & 0xffffffff) as i32 as f64`,
/// `w = frac * flt_5C8F04` (bits 0x377FFC9C), indexes the pair at
/// `state>>32`, writes `x = src[hi+1].x*w + src[hi].x*(1-w)` and the same for
/// y, then adds `(step_hi<<32)|step_lo`.  pairfinal `flt_5C8F00` = 1.0 bits
/// 0x3F800000.  Returns `(output_pairs, high, low)`.
pub fn sub_582bb0_blend(
    count: i32,
    src: &[[f32; 2]],
    high: u32,
    low: u32,
    step_hi: u32,
    step_lo: u32,
) -> (Vec<[f32; 2]>, u32, u32) {
    let mut state = ((high as u64) << 32) | low as u64;
    let scale = f32::from_bits(RETAIL_INTERP_SCALE_BITS) as f64;
    let one = f32::from_bits(RETAIL_INTERP_ONE_BITS) as f64;
    let mut out = Vec::new();
    for _ in 0..count.max(0) {
        let idx = (state >> 32) as usize;
        let frac = ((state >> 16) & 0xffff_ffff) as u32 as i32;
        let w = frac as f64 * scale;
        let x0 = src.get(idx).map_or(0.0, |p| p[0] as f64);
        let y0 = src.get(idx).map_or(0.0, |p| p[1] as f64);
        let x1 = src.get(idx + 1).map_or(0.0, |p| p[0] as f64);
        let y1 = src.get(idx + 1).map_or(0.0, |p| p[1] as f64);
        let x = (x1 * w + x0 * (one - w)) as f32;
        let y = (y1 * w + y0 * (one - w)) as f32;
        out.push([x, y]);
        state = state.wrapping_add(((step_hi as u64) << 32) | step_lo as u64);
    }
    (out, (state >> 32) as u32, state as u32)
}

// ---------------------------------------------------------------------------
// 0x00588378: 12-step linear prediction recursion
// ---------------------------------------------------------------------------

/// `sub_588378`: copies the eleven floats at `a1[0..=10]` into v20[1..=11],
/// sets v20[0]=1, then runs twelve recursion steps using `c11 = a1[11]`.
/// Inner loop (v10=10..=0): `v9 -= c[v10]*v20[v10]`,
/// `v20[v10+2] = c[v10]*v9 + v20[v10+1]`.  The reflection step subtracts
/// `out[k]*v19[v7-k]` for k=0..v7; v19 is 1-based, v19[v7+1]=v9.
pub fn sub_588378_lpc(coefficients: [f32; 12]) -> [f32; 12] {
    let mut v20 = [0.0f32; 13];
    for k in 0..11 {
        v20[k + 1] = coefficients[k];
    }
    v20[0] = 1.0f32;
    let mut out = [0.0f32; 12];
    let mut v19 = [0.0f32; 14];
    for v7 in 0..12usize {
        let mut v9 = (-coefficients[11]) * v20[11];
        for v10 in (0..=10usize).rev() {
            v9 = v9 - coefficients[v10] * v20[v10];
            let v12 = coefficients[v10] * v9 + v20[v10 + 1];
            v20[v10 + 2] = v12;
        }
        v20[0] = v9;
        v19[v7 + 1] = v9;
        let mut v23 = v9;
        if v7 > 0 {
            let mut v14 = v9;
            let mut v16 = v7;
            for v13 in 0..v7 {
                let v17 = out[v13] * v19[v16];
                v16 -= 1;
                let _ = v13;
                v14 = v14 - v17;
            }
            v23 = v14;
        }
        out[v7] = v23;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00510A10, 0x005194F0, 0x0052C3C0, 0x0052A1C0, 0x0052A200, 0x0052AD90,
// 0x00518B10 family: partial wrappers around unported callbacks
// ---------------------------------------------------------------------------

/// `sub_510A10`: `d0 = sub_503F00(...)`; `d8 = d0 + 31` with low byte masked by
/// 0xE0; `d4 -= 100`.  Tested on synthetic inputs because the `sub_503F00`
/// device hook is not ported; pairfinal `dword_828FD0`/`D4`/`D8` are zero.
pub fn sub_510a10_timer_fields(base: u32, old_d4: u32) -> (u32, u32, u32) {
    let d0 = base;
    let d8 = d0.wrapping_add(31) & 0xffff_ffe0;
    let d4 = old_d4.wrapping_sub(100);
    (d0, d8, d4)
}

/// `sub_5194F0`: for i in 0..count (count at a1+4), if the function pointer at
/// `a1 + 16*i + 12` is non-null call it with no arguments; returns i.  The
/// closure slice models the external callbacks.
pub fn sub_5194f0_dispatch<F: FnMut()>(callbacks: &mut [Option<F>]) -> usize {
    let mut i = 0;
    while i < callbacks.len() {
        if let Some(callback) = callbacks[i].as_mut() {
            callback();
        }
        i += 1;
    }
    i
}

/// `sub_52C3C0`: count from 0 while `i < dword_741404[0]` and the callback
/// `sub_4A5A30(0,i,0,0,32,2)` is non-null.  `limit` is the pairfinal count
/// source and `exists` the external lookup.
pub fn sub_52c3c0_count(limit: usize, mut exists: impl FnMut(usize) -> bool) -> usize {
    let mut i = 0;
    while i < limit && exists(i) {
        i += 1;
    }
    i
}

/// `sub_52A1C0`: stores the current timestamp at a1+208 and clears a1+212.
pub fn sub_52a1c0_reset(now: u32) -> (u32, u32) {
    (now, 0)
}

/// `sub_52A200`: current timestamp minus saved a1+208 (32-bit wrap).
pub fn sub_52a200_elapsed(now: u32, start: u32) -> u32 {
    now.wrapping_sub(start)
}

/// `sub_52AD90`: iterates i=0..10; when slot `dword_8981C4[58*i]` is non-zero
/// calls `sub_52ACF0(slot)`; returns the last i (9).
pub fn sub_52ad90_clear<F: FnMut(usize)>(slots: &[u32; 10], mut clear: F) -> usize {
    let mut result = 0usize;
    for i in 0..10 {
        if slots[i] != 0 {
            clear(i);
        }
        result = i;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0052DB10..0x0052E540: stream context getters (lookup magic 1297241171)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetailStreamContext {
    /// Dwords at *a1; words[0] is the magic 1297241171, +32=word8,
    /// +36=word9, +40=word10, +60=word15.
    pub block: [u32; 16],
    /// Dword at context+4 read by sub_52DB10.
    pub attached: u32,
    /// Dword at context+8 tested by sub_52E380.
    pub flags8: u32,
}

impl RetailStreamContext {
    fn valid(&self) -> bool {
        self.block[0] == RETAIL_STREAM_MAGIC
    }
}

/// `sub_52DB10`: on a valid magic returns `*(u32*)(ctx+4)` (via the v3 local),
/// otherwise the lookup failure path returns 0.
pub fn sub_52db10_attached(ctx: Option<&RetailStreamContext>) -> u32 {
    match ctx {
        Some(c) if c.valid() => c.attached,
        _ => 0,
    }
}

/// `sub_52E340`: `*(u32*)(v2+40)` = block word 10 when lookup succeeds.
pub fn sub_52e340_field40(ctx: &RetailStreamContext) -> u32 {
    if ctx.valid() {
        ctx.block[10]
    } else {
        0
    }
}

/// `sub_52E380`: lookup okay && block word10 == 0 && context flags8 == 0.
pub fn sub_52e380_is_end(ctx: &RetailStreamContext) -> bool {
    ctx.valid() && ctx.block[10] == 0 && ctx.flags8 == 0
}

/// `sub_52E3E0`: block word9 (offset 36) minus block word8 (offset 32).
pub fn sub_52e3e0_buffer_delta(ctx: &RetailStreamContext) -> u32 {
    if ctx.valid() {
        ctx.block[9].wrapping_sub(ctx.block[8])
    } else {
        0
    }
}

/// `sub_52E420`: block word15 (offset 60).
pub fn sub_52e420_field60(ctx: &RetailStreamContext) -> u32 {
    if ctx.valid() {
        ctx.block[15]
    } else {
        0
    }
}

/// `sub_52E540`: after lookup, `sub_52C980(v4,a2)` returns a record and the
/// result is its dword at +4, or zero when absent.  `found_field4` models the
/// external request lookup; the request-table code itself is not ported.
pub fn sub_52e540_request_field(found_field4: Option<u32>) -> u32 {
    found_field4.unwrap_or(0)
}

/// `sub_518750`: if timer > 0 release it and set timer=-20; clear 0x853694 and
/// 0x853638; call context+84 callback with 0 if present.  Returns whether the
/// callback was present.
pub fn sub_518750_shutdown<F: FnMut(u32)>(
    timer: &mut i32,
    flag_694: &mut i32,
    flag_638: &mut i32,
    has_callback: bool,
    mut release: F,
) -> bool {
    if *timer > 0 {
        release(*timer as u32);
        *timer = -20;
    }
    *flag_694 = 0;
    *flag_638 = 0;
    has_callback
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32) {
        assert!((a - b).abs() <= 1e-6, "{a} != {b}");
    }

    #[test]
    fn quaternion_matrix_matches_identity_and_z_quarter_turn() {
        let identity = sub_5072d0_quaternion_matrix([0.0, 0.0, 0.0, 1.0]);
        assert_eq!(identity, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let z = sub_5072d0_quaternion_matrix([0.0, 0.0, half, half]);
        let expected = [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        for i in 0..9 {
            approx(z[i], expected[i]);
        }
    }

    #[test]
    fn rle_signed_runs_and_literal_bytes_decode() {
        let input = [4u8, 0x41, 0xFC, 0x42, 0x43, 0x44, 0x45, 24, 0x5A];
        let (out, consumed) = sub_511e70_expand(&input);
        assert_eq!(consumed, 9);
        let mut expected = vec![b'A'; 4];
        expected.extend_from_slice(b"BCDE");
        expected.extend(std::iter::repeat_n(b'Z', 24));
        assert_eq!(out, expected);
        assert_eq!(out.len(), 32);

        let (zero_ctrl, consumed) = sub_511e70_expand(&[0, 2, b'X']);
        assert_eq!((zero_ctrl.as_slice(), consumed), (b"XX".as_slice(), 3));
    }

    #[test]
    fn time_and_string_order_matches_three_way_result() {
        assert_eq!(sub_514b40_compare(true, 1000, 1000, b"", b""), 0);
        assert_eq!(sub_514b40_compare(true, 1000, 1001, b"", b""), -1);
        assert_eq!(sub_514b40_compare(true, 1000, 999, b"", b""), 1);
        assert_eq!(sub_514b40_compare(false, 0, 0, b"b", b"a"), -1);
        assert_eq!(sub_514b40_compare(false, 0, 0, b"a", b"b"), 1);
        assert_eq!(sub_514b40_compare(false, 0, 0, b"same", b"same"), 0);
    }

    #[test]
    fn crop_width_guard_matches_pairfinal_3840_scaled_box() {
        let mut r = [100i32, 50, 1800, 20, 500, 400, 0, 0];
        let result = sub_519e60_grow_box(&mut r, 200, RETAIL_WIDTH_DEFAULT);
        assert_eq!(result, 150);
        assert_eq!(r, [0, -25, 2000, 170, 400, 325, 200, 150]);
        let mut fail = [0i32, 0, 1000, 0, 0, 0, 0, 0];
        assert_eq!(sub_519e60_grow_box(&mut fail, 100, 3840), 75);
        assert_eq!(fail, [0, 0, 1000, 0, 0, 0, 0, 0]);
        assert_eq!(sub_519e60_grow_box(&mut fail, 0, 3840), 0);
    }

    #[test]
    fn headline_predicate_matches_pairfinal_and_thresholds() {
        let final_racer = [HeadlineRacer {
            flags: 5,
            state: 0,
            finish_tick: 0,
            grid_slot: 0,
        }];
        assert!(!sub_52bbd0_all_headline(&final_racer, 0, 559, &[0u16; 4]));
        let good = [HeadlineRacer {
            flags: 1,
            state: 3,
            finish_tick: 100,
            grid_slot: 0,
        }];
        assert!(!sub_52bbd0_all_headline(&good, 0, 548, &[0u16; 4]));
        assert!(sub_52bbd0_all_headline(&good, 0, 549, &[0u16; 4]));
        let blocked = [HeadlineRacer {
            flags: 0,
            state: 0,
            finish_tick: 0,
            grid_slot: 2,
        }];
        assert!(sub_52bbd0_all_headline(&blocked, 4, 0, &[0, 0, 1, 0]));
        let mixed = [
            HeadlineRacer {
                flags: 1,
                state: 3,
                finish_tick: 0,
                grid_slot: 0,
            },
            HeadlineRacer {
                flags: -128,
                state: 0,
                finish_tick: 0,
                grid_slot: 0,
            },
        ];
        assert!(sub_52bbd0_all_headline(&mixed, 0, 1000, &[0u16; 4]));
        assert!(!sub_52bbd0_all_headline(&mixed[1..], 0, 1000, &[0u16; 4]));
    }

    #[test]
    fn tile_crop_pads_to_32_rows_and_zeroes_outside() {
        let src = [1u16, 2, 3, 4, 5, 6];
        let out = sub_53e290_crop_tile(3, 2, &src, 2, 4, 1, 0);
        assert_eq!(out.len(), 32 * 4);
        assert_eq!(&out[..4], &[2, 3, 0, 0]);
        assert_eq!(&out[4..8], &[5, 6, 0, 0]);
        assert!(out[8..].iter().all(|&x| x == 0));
        let low = sub_53e290_crop_tile(3, 2, &src, 1, 2, 2, 1);
        assert_eq!(&low[..2], &[6, 0]);
        assert!(low[2..].iter().all(|&x| x == 0));
    }

    #[test]
    fn fade_ramp_matches_piecewise_thresholds_and_pairfinal_zeroes() {
        let mut state = FadeState {
            start: 0,
            t1: 100,
            t2: 200,
            t3: 300,
            t4: 400,
        };
        assert_eq!(sub_542c90_fade(1000, 150, &mut state), 500);
        assert_eq!(state.start, 0);
        assert_eq!(sub_542c90_fade(1000, 250, &mut state), 0);
        assert_eq!(sub_542c90_fade(1000, 350, &mut state), 500);
        assert_eq!(sub_542c90_fade(1000, 450, &mut state), 1000);
        assert_eq!(state.start, 450);
        let mut final_state = FadeState::default();
        assert_eq!(sub_542c90_fade(1234, 559, &mut final_state), 1234);
        assert_eq!(final_state.start, 0);
    }

    #[test]
    fn fill_wrappers_match_x86_memset_layout() {
        let mut buf = [0x11u8; 40];
        assert_eq!(sub_547ca1_fill(&mut buf, 5, 0xAB), 5);
        assert!(buf[..5].iter().all(|&b| b == 0xAB));
        assert!(buf[5..].iter().all(|&b| b == 0x11));
        let mut unchanged = [0x22u8; 8];
        assert_eq!(sub_547ca1_fill(&mut unchanged, -3, 0), 0);
        assert!(unchanged.iter().all(|&b| b == 0x22));

        let mut zeroed = [0xFFu8; 12];
        assert_eq!(sub_547c8c_zero(&mut zeroed, 7), 7);
        assert_eq!(&zeroed[..7], &[0u8; 7]);
        assert_eq!(zeroed[7], 0xFF);

        let mut replicated = [0u8; 16];
        assert_eq!(sub_547c96_fill(&mut replicated, 9, 0xCC), 9);
        assert!(replicated[..9].iter().all(|&b| b == 0xCC));
        assert!(replicated[9..].iter().all(|&b| b == 0));
    }

    #[test]
    fn fill_count_scalers_match_1_2_4_byte_multipliers() {
        let value = 0x1122_3344u32;
        let mut half = [0xAAu8; 40];
        assert_eq!(sub_560570_fill_half(&mut half, 8, value), 4);
        assert!(half[..4].iter().all(|&b| b == 0x44));
        assert!(half[4..].iter().all(|&b| b == 0xAA));
        let mut single = [0xAAu8; 40];
        assert_eq!(sub_560590_fill(&mut single, 5, value), 5);
        assert!(single[..5].iter().all(|&b| b == 0x44));
        let mut double = [0u8; 40];
        assert_eq!(sub_5605a0_fill_double(&mut double, 5, value), 10);
        assert!(double[..10].iter().all(|&b| b == 0x44));
        assert!(double[10..].iter().all(|&b| b == 0));
        let mut quad = [0u8; 40];
        assert_eq!(sub_560610_fill_quad(&mut quad, 5, value), 20);
        assert!(quad[..20].iter().all(|&b| b == 0x44));
        assert!(quad[20..].iter().all(|&b| b == 0));
        assert_eq!(RETAIL_FILL_WORD_DEFAULT, 0);
    }

    #[test]
    fn record_lookup_uses_type4_slot_array_and_flag_bit() {
        let target_ok = RetailFileTarget {
            flags_at_3: 2,
            value: 777,
        };
        let entries = vec![
            RetailFileEntry {
                kind: 4,
                slots_type4: vec![
                    Some(RetailFileTarget {
                        flags_at_3: 1,
                        value: 0x1234_5678,
                    }),
                    Some(target_ok),
                ],
                slots_other: vec![],
            },
            RetailFileEntry {
                kind: 2,
                slots_type4: vec![],
                slots_other: vec![
                    None,
                    Some(RetailFileTarget {
                        flags_at_3: 3,
                        value: 42,
                    }),
                ],
            },
        ];
        assert_eq!(sub_548440_lookup(false, &entries, 0, 0), -10);
        assert_eq!(sub_548440_lookup(true, &entries, 0, 0), -7);
        assert_eq!(sub_548440_lookup(true, &entries, 0, 1), 777);
        assert_eq!(sub_548440_lookup(true, &entries, 0, 2), -7);
        assert_eq!(sub_548440_lookup(true, &entries, 1, 0), -7);
        assert_eq!(sub_548440_lookup(true, &entries, 1, 1), 42);
    }

    #[test]
    fn bucket_compaction_and_selected_count_follow_signed_bytes() {
        let rec = |id: i32, tag: i32| RetailNameRecord {
            words: [tag, id, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        };
        let mut a = RetailNameBucket {
            count: 3,
            selected: 1,
            records: vec![rec(7, 1), rec(9, 2), rec(7, 3)],
        };
        assert_eq!(sub_549cd8_remove_matching(&mut a, 9), 2);
        assert_eq!((a.count, a.selected), (2, 1));
        assert_eq!(a.records[0].words[1], 7);
        assert_eq!(a.records[1].words[1], 7);

        let mut b = RetailNameBucket {
            count: 3,
            selected: 2,
            records: vec![rec(7, 1), rec(9, 2), rec(8, 3)],
        };
        assert_eq!(sub_549cd8_remove_matching(&mut b, 7), 2);
        assert_eq!((b.count, b.selected), (2, 1));
        assert_eq!(b.records[0].words[1], 9);
        assert_eq!(b.records[1].words[1], 8);

        let mut c = RetailNameBucket {
            count: 3,
            selected: 1,
            records: vec![rec(7, 1), rec(9, 2), rec(8, 3)],
        };
        assert_eq!(sub_549cd8_remove_matching(&mut c, 55), 3);
        assert_eq!((c.count, c.selected), (2, 1));
        assert_eq!(c.records[2].words[1], 8);
    }

    #[test]
    fn signed_ratio_lut_matches_pairfinal_and_rounding() {
        let cases = [
            ((3, 4), 105),
            ((4, 3), 151),
            ((-3, 4), -105),
            ((3, -4), 407),
            ((-3, -4), -407),
            ((5, 5), 128),
            ((5, -5), 384),
            ((-5, 5), -128),
            ((-5, -5), -384),
            ((1, 3), 52),
            ((65535, 65536), 128),
            ((0, 5), 0),
            ((0, -5), 512),
            ((100, 100), 128),
            ((2, 8), 40),
        ];
        for ((a, b), expected) in cases {
            assert_eq!(sub_54af00_signed_ratio(a, b), expected, "ratio {a}/{b}");
        }
        assert_eq!(RETAIL_RATIO_LUT[0], 0);
        assert_eq!(RETAIL_RATIO_LUT[128], 76);
        assert_eq!(RETAIL_RATIO_LUT[255], 128);
        assert_eq!(RETAIL_RATIO_LUT[256], 128);
    }

    #[test]
    fn pending_remove_shifts_slots_and_decrements_high_byte() {
        let mut q = RetailPendingQueue {
            word: 0x0300_0000,
            slots: [0; 256],
        };
        q.slots[..3].copy_from_slice(&[10, 20, 30]);
        assert!(sub_54b950_remove_pending(&mut q, 20));
        assert_eq!(q.word, 0x0200_0000);
        assert_eq!(&q.slots[..3], &[10, 30, 30]);
        assert!(!sub_54b950_remove_pending(&mut q, 99));
        assert_eq!(q.word, 0x0200_0000);
        assert_eq!(&q.slots[..3], &[10, 30, 30]);
        assert!(sub_54b950_remove_pending(&mut q, 10));
        assert_eq!(q.word, 0x0100_0000);
        assert_eq!(&q.slots[..2], &[30, 30]);
    }

    #[test]
    fn angle_blend_matches_branchless_table_arithmetic() {
        assert_eq!(sub_54cef0_angle_blend(0), 65536);
        assert_eq!(sub_54cef0_angle_blend(1), 65536);
        assert_eq!(sub_54cef0_angle_blend(64), 65534);
        assert_eq!(sub_54cef0_angle_blend(-1), 65536);
        assert_eq!(sub_54cef0_angle_blend(1000), 65234);
        assert_eq!(sub_54cef0_angle_blend(-1000), 65234);
        assert_eq!(sub_54cef0_angle_blend(0x1234_5678), -34337);
        assert_eq!(RETAIL_ANGLE_LUT[1], 402);
        assert_eq!(RETAIL_ANGLE_LUT[128], 46340);
        assert_eq!(RETAIL_ANGLE_LUT[255], 65534);
        assert_eq!(RETAIL_ANGLE_LUT[256], 65536);
    }

    #[test]
    fn settings_initializer_sets_all_decompiled_constants() {
        let mut settings = [-9i32; 38];
        let mut cleared = [-1i32; 38];
        sub_563c28_init(&mut settings, &mut cleared);
        assert!(cleared.iter().all(|&x| x == 0));
        for &untouched in &[0usize, 20, 22, 24, 26, 27, 36] {
            assert_eq!(settings[untouched], -9);
        }
        assert_eq!(settings[25], 0x005c_61fc);
        let expected = [
            (1, 0),
            (2, 127),
            (3, 0),
            (4, 127),
            (5, -1),
            (6, 0),
            (7, 60),
            (8, -1),
            (9, 1),
            (10, 0),
            (11, 1),
            (12, 64),
            (13, 0),
            (14, 127),
            (28, 127),
            (34, 0),
            (37, 1),
        ];
        for (index, value) in expected {
            assert_eq!(settings[index], value, "settings[{index}]");
        }
    }

    #[test]
    fn copy_prefix_preserves_all_byte_alignments() {
        let src: Vec<u8> = (0..=255u8).cycle().take(300).collect();
        for count in [0usize, 1, 2, 3, 4, 7, 31, 32, 33, 63, 64, 65, 100, 257] {
            let mut dst = vec![0xEEu8; 300];
            assert_eq!(sub_5649f1_copy(&mut dst, &src, count), count);
            assert_eq!(&dst[..count], &src[..count]);
            assert!(dst[count..].iter().all(|&b| b == 0xEE));
        }
    }

    #[test]
    fn cpuid_toggle_probe_returns_bit21() {
        let value = sub_565d80_cpuid_toggle();
        assert_eq!(value, 0x0020_0000);
        assert_eq!(value & !0x0020_0000, 0);
        assert_ne!(value, 0);
    }

    #[test]
    fn table_sum_and_attribute_predicates_match_constants() {
        let mut entry = [0u8; 24];
        entry[16..20].copy_from_slice(&176_400u32.to_le_bytes());
        entry[20..24].copy_from_slice(&608u32.to_le_bytes());
        assert_eq!(sub_566198_summed_offsets(&entry), 177_008);
        let mut wrap = [0u8; 24];
        wrap[16..20].copy_from_slice(&0xffff_ffffu32.to_le_bytes());
        wrap[20..24].copy_from_slice(&2u32.to_le_bytes());
        assert_eq!(sub_566198_summed_offsets(&wrap), 1);

        assert!(!sub_566940_is_directory_attr(0xffff_ffff));
        assert!(sub_566940_is_directory_attr(0x10));
        assert!(!sub_566940_is_directory_attr(0));
        assert!(sub_566940_is_directory_attr(0x11));
        assert!(!sub_566958_is_non_directory_attr(0xffff_ffff));
        assert!(!sub_566958_is_non_directory_attr(0x10));
        assert!(sub_566958_is_non_directory_attr(0));
        assert!(!sub_566958_is_non_directory_attr(0x11));
        assert!(sub_566980_ensure_directory(0x10, false));
        assert!(sub_566980_ensure_directory(0, true));
        assert!(!sub_566980_ensure_directory(0, false));
    }

    #[test]
    fn encoding_cache_first_entries_and_high_codepoints() {
        let mut cache = RetailEncodingCache::default();
        assert_eq!(sub_56c8d0_lookup(&mut cache, 0x41, 0x1234), 64);
        assert_eq!(cache.low[0x41], 1);
        assert_eq!(cache.table[0], 0x1234);
        assert_eq!(sub_56c8d0_lookup(&mut cache, 0x42, 0x1234), 1);
        assert_eq!(cache.low[0x42], 1);
        assert_eq!(sub_56c8d0_lookup(&mut cache, 0x0102, 0x5678), 2);
        assert_eq!(cache.high[1], 2);
        assert_eq!(cache.table[1], 0x5678);
        assert_eq!(sub_56c8d0_lookup(&mut cache, 0x43, 0x5678), 2);
        assert_eq!(cache.low[0x43], 2);
        assert_eq!(sub_56c8d0_lookup(&mut cache, 0x0203, 0x9999), 3);
        assert_eq!(cache.high[2], 3);
        assert_eq!(sub_56c8d0_lookup(&mut cache, 0x20000, 0xabcd), 64);
        assert_eq!(cache.table[3], 0xabcd);
        for i in 4..64 {
            cache.table[i] = 0x100 + i as u32;
        }
        assert_eq!(sub_56c8d0_lookup(&mut cache, 0x44, 0xaaaa), 64);
        let magic = cache.table[0];
        assert_eq!(sub_56c8d0_lookup(&mut cache, 0x44, magic), 1);
    }

    #[test]
    fn average_pairs_match_saturating_word_formula_and_mask() {
        let src: Vec<u8> = (0..64u8).collect();
        let mut dst = vec![0u8; 32];
        sub_57b0f0_average(16, &src, &mut dst);
        let mut expected = Vec::new();
        for i in 0..32 {
            expected.push((130 + 4 * i) as u8);
        }
        assert_eq!(dst, expected);
        assert_eq!(RETAIL_AVERAGE_XOR_MASK, 0x8080_8080_8080_8080);

        let edge_input = [
            0xffu8, 0x7f, 0x00, 0x80, 0x80, 0x7f, 0x00, 0x40, 0x00, 0x00, 0xff, 0xff, 0x01, 0x41,
            0xff, 0x3f,
        ]
        .repeat(4);
        assert_eq!(edge_input.len(), 64);
        let mut edge_out = vec![0u8; 32];
        sub_57b0f0_average(16, &edge_input, &mut edge_out);
        let pattern = [255u8, 0, 255, 255, 128, 127, 255, 255];
        for i in 0..32 {
            assert_eq!(edge_out[i], pattern[i % 8], "edge byte {i}");
        }
    }

    #[test]
    fn fixed_point_sample_blend_matches_pairfinal_scale_bits() {
        let src = [
            [1.0f32, 2.0],
            [3.0, 4.0],
            [5.0, 6.0],
            [7.0, 8.0],
            [9.0, 10.0],
        ];
        let (out, high, low) = sub_582bb0_blend(2, &src, 0, 0x8000_0000, 1, 0);
        assert_eq!(out[0][0].to_bits(), 0x3fff_fe4e);
        assert_eq!(out[0][1].to_bits(), 0x403f_ff27);
        assert_eq!(out[1][0].to_bits(), 0x40bf_feba);
        assert_eq!(out[1][1].to_bits(), 0x40df_feba);
        assert_eq!((high, low), (2, 0x8000_0000));
        assert_eq!(RETAIL_INTERP_SCALE_BITS, 0x377f_fc9c);
        assert_eq!(RETAIL_INTERP_ONE_BITS, 0x3f80_0000);
    }

    #[test]
    fn lpc_recursion_matches_zero_and_simple_coefficient_vectors() {
        let zero = sub_588378_lpc([0.0; 12]);
        assert!(zero.iter().all(|&x| x == 0.0));
        let simple = sub_588378_lpc([0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.25]);
        assert_eq!(simple[0], -0.5);
        for value in &simple[1..10] {
            assert_eq!(*value, 0.0);
        }
        assert_eq!(simple[10], -0.0625);
        assert_eq!(simple[11], -0.1875);
        let mixed = sub_588378_lpc([0.1, 0.2, 0.3, 0.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.25]);
        let expected = [
            -0.21f32, -0.0846, -0.077676, -0.0823366, -0.0872768, -0.0925134, -0.0980642,
            -0.128198, -0.1845374, -0.1802235, -0.1636056, -0.1752267,
        ];
        for (a, b) in mixed.iter().zip(expected) {
            approx(*a, b);
        }
    }

    #[test]
    fn update_row_counts_kinds_and_decrements_slots() {
        let mut slots = [RetailUpdateSlot {
            object: None,
            remaining: None,
            progress: 0,
        }; 200];
        slots[0] = RetailUpdateSlot {
            object: Some(RetailUpdateObject {
                kind: 3,
                max: 16,
                factor: 8,
            }),
            remaining: Some(10),
            progress: 0,
        };
        slots[1] = RetailUpdateSlot {
            object: Some(RetailUpdateObject {
                kind: 0,
                max: 16,
                factor: 8,
            }),
            remaining: Some(10),
            progress: 0,
        };
        slots[2] = RetailUpdateSlot {
            object: Some(RetailUpdateObject {
                kind: 17,
                max: 16,
                factor: 8,
            }),
            remaining: Some(1),
            progress: 0,
        };
        let mut counters = [0u32; 64];
        sub_5285b0_update_row(2, &mut slots, &mut counters);
        assert_eq!(slots[0].progress, 5);
        assert_eq!(slots[0].remaining, Some(9));
        assert_eq!(counters[16 * 2 + 3], 1);
        assert_eq!(counters[16 * 2], 0);
        assert_eq!(slots[1].progress, 5);
        assert_eq!(counters[16 * 2 + 17], 0);
        assert_eq!(slots[2].progress, 0);
        assert_eq!(slots[2].remaining, None);
        sub_5285b0_update_row(0, &mut slots, &mut counters);
        assert_eq!(slots[0].progress, 4);
        assert_eq!(slots[0].remaining, Some(8));
        assert_eq!(counters[3], 1);
    }

    #[test]
    fn partial_index_scaling_and_callback_loops_match_numeric_contracts() {
        assert_eq!(
            sub_510a10_timer_fields(0x1234_0005, 1000),
            (0x1234_0005, 0x1234_0020, 900)
        );
        assert_eq!(
            sub_510a10_timer_fields(0xffff_ffff, 0),
            (0xffff_ffff, 0, 0xffff_ff9c)
        );

        assert_eq!(sub_522ff0_bucket_index(1.0), 56);
        assert_eq!(sub_522ff0_bucket_index(-1.0), 40);
        assert_eq!(sub_522ff0_bucket_index(-0.8), 41);
        assert_eq!(sub_522ff0_bucket_index(1000.0), 3999);
        assert_eq!(sub_522ff0_bucket_index(-10.0), 0);

        let calls = std::cell::Cell::new(0);
        let mut first = || calls.set(calls.get() + 1);
        let mut second = || calls.set(calls.get() + 10);
        let mut table: [Option<&mut dyn FnMut()>; 3] = [Some(&mut first), None, Some(&mut second)];
        assert_eq!(sub_5194f0_dispatch(&mut table), 3);
        assert_eq!(calls.get(), 11);

        assert_eq!(sub_52c3c0_count(10, |i| i < 3), 3);
        assert_eq!(sub_52c3c0_count(0, |_| true), 0);
        assert_eq!(sub_52a1c0_reset(123), (123, 0));
        assert_eq!(sub_52a200_elapsed(160, 100), 60);
        assert_eq!(sub_52a200_elapsed(10, 20), u32::MAX - 9);

        let mut cleared = Vec::new();
        let slots = [1u32, 0, 3, 0, 0, 0, 0, 0, 0, 7];
        assert_eq!(sub_52ad90_clear(&slots, |i| cleared.push(i)), 9);
        assert_eq!(cleared, vec![0usize, 2, 9]);
    }

    #[test]
    fn partial_stream_getters_match_offsets_and_guards() {
        let mut ctx = RetailStreamContext {
            block: [0u32; 16],
            attached: 55,
            flags8: 0,
        };
        ctx.block[0] = RETAIL_STREAM_MAGIC;
        ctx.block[8] = 100;
        ctx.block[9] = 140;
        ctx.block[10] = 0;
        ctx.block[15] = 77;
        assert_eq!(RETAIL_STREAM_MAGIC, 0x4d52_5453);
        assert_eq!(sub_52db10_attached(Some(&ctx)), 55);
        assert_eq!(sub_52e340_field40(&ctx), 0);
        assert!(sub_52e380_is_end(&ctx));
        assert_eq!(sub_52e3e0_buffer_delta(&ctx), 40);
        assert_eq!(sub_52e420_field60(&ctx), 77);
        ctx.block[10] = 7;
        assert_eq!(sub_52e340_field40(&ctx), 7);
        assert!(!sub_52e380_is_end(&ctx));
        ctx.block[10] = 0;
        ctx.flags8 = 1;
        assert!(!sub_52e380_is_end(&ctx));
        let mut bad = ctx.clone();
        bad.block[0] = 0;
        assert_eq!(sub_52db10_attached(Some(&bad)), 0);
        assert_eq!(sub_52e340_field40(&bad), 0);
        assert!(!sub_52e380_is_end(&bad));
        assert_eq!(sub_52e3e0_buffer_delta(&bad), 0);
        assert_eq!(sub_52e420_field60(&bad), 0);
        assert_eq!(sub_52db10_attached(None), 0);
        assert_eq!(sub_52e540_request_field(Some(0x1234)), 0x1234);
        assert_eq!(sub_52e540_request_field(None), 0);
    }

    #[test]
    fn partial_directory_check_uses_create_fallback_and_state_resets() {
        assert!(sub_566980_ensure_directory(0x10, false));
        assert!(sub_566980_ensure_directory(0, true));
        assert!(!sub_566980_ensure_directory(0, false));

        let mut timer = 5i32;
        let mut flag_694 = 1i32;
        let mut flag_638 = 1i32;
        let mut released = Vec::new();
        assert!(sub_518750_shutdown(
            &mut timer,
            &mut flag_694,
            &mut flag_638,
            true,
            |id| released.push(id)
        ));
        assert_eq!(timer, -20);
        assert_eq!((flag_694, flag_638), (0, 0));
        assert_eq!(released, vec![5u32]);
        let mut zero_timer = 0i32;
        let mut a = 1i32;
        let mut b = 1i32;
        assert!(!sub_518750_shutdown(
            &mut zero_timer,
            &mut a,
            &mut b,
            false,
            |_| panic!("must not be called")
        ));
        assert_eq!((zero_timer, a, b), (0, 0, 0));
    }
}
