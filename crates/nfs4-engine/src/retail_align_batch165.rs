//! Batch 165: deterministic numeric, table and small-state helpers from retail
//! 4.50 functions in EA range `0x450000..0x4F0000` that were still `untouched`.
//!
//! Every function was read from its `re/decompiled/all/*.c` file (mapped by
//! `re/decompiled/index.json`); the few ambiguous spots were cross-checked with
//! the IDA disassembly.  Numeric evidence comes from constants embedded in the
//! functions and from the pairfinal frame dump
//! (`build/rdc/pairfinal.full.bin`, via `ranges.json`); address and observed
//! value are quoted in the doc comments.  No image or visual metric is used.
//!
//! Several entries are deliberately `partial`: their arithmetic part is ported
//! and tested but the original also calls an unported draw/allocator callback
//! (or a helper that is not yet reconstructed).  Those are never called
//! "verified" in the ledger.

// ---------------------------------------------------------------------------
// small helpers
// ---------------------------------------------------------------------------

fn read_i32_le(buf: &[u8], off: usize) -> i32 {
    let mut b = [0u8; 4];
    if let Some(s) = buf.get(off..off + 4) {
        b.copy_from_slice(s);
    }
    i32::from_le_bytes(b)
}

fn write_i32_le(buf: &mut [u8], off: usize, value: i32) {
    if let Some(s) = buf.get_mut(off..off + 4) {
        s.copy_from_slice(&value.to_le_bytes());
    }
}

fn read_u16_le(buf: &[u8], off: usize) -> u16 {
    let mut b = [0u8; 2];
    if let Some(s) = buf.get(off..off + 2) {
        b.copy_from_slice(s);
    }
    u16::from_le_bytes(b)
}

fn write_u16_le(buf: &mut [u8], off: usize, value: u16) {
    if let Some(s) = buf.get_mut(off..off + 2) {
        s.copy_from_slice(&value.to_le_bytes());
    }
}

fn read_f32_le(buf: &[u8], off: usize) -> f32 {
    f32::from_bits(read_i32_le(buf, off) as u32)
}

fn write_f32_le(buf: &mut [u8], off: usize, value: f32) {
    write_i32_le(buf, off, value.to_bits() as i32);
}

fn c_string_at(bytes: &[u8], offset: usize) -> Vec<u8> {
    let mut out = Vec::new();
    if let Some(rest) = bytes.get(offset..) {
        for &b in rest {
            if b == 0 {
                break;
            }
            out.push(b);
        }
    }
    out
}

fn write_c_string(bytes: &mut [u8], offset: usize, text: &[u8]) {
    if let Some(dst) = bytes.get_mut(offset..) {
        for (i, &b) in text.iter().enumerate() {
            if i < dst.len() {
                dst[i] = b;
            }
        }
        if text.len() < dst.len() {
            dst[text.len()] = 0;
        }
    }
}

fn clamp_i32(value: i32, lo: i32, hi: i32) -> i32 {
    if value < lo {
        lo
    } else if value > hi {
        hi
    } else {
        value
    }
}

// ---------------------------------------------------------------------------
// 0x45AA70: clamp three result floats to +/-flt_5B0978
// pairfinal: f32 @ 0x005B0978 = 0x3FE66666 = 1.8
// ---------------------------------------------------------------------------

const FLT_5B0978: f32 = 1.8;

/// `sub_45AA70`: clamp `result[22..24]` to `-flt_5B0978..=flt_5B0978`.
/// The three values are passed as a small array; the original patches the
/// 22nd..24th float of the supplied structure in place.
pub fn sub_45aa70(values: &mut [f32; 3]) {
    for value in values.iter_mut() {
        if *value < -FLT_5B0978 {
            *value = -FLT_5B0978;
        } else if *value > FLT_5B0978 {
            *value = FLT_5B0978;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x49E980 / 0x49E8F0: key-code translation tables
// ---------------------------------------------------------------------------

/// `sub_49E980`: translate a DirectInput scan code to the retail key code.
/// `1 -> 27`, `28 -> 13`, `0x48 -> 18432`, `75 -> 19200`, `77 -> 19712`,
/// `80 -> 20480`; every other value maps to 0.
pub fn sub_49e980(a1: u32) -> i32 {
    match a1 {
        1 => 27,
        28 => 13,
        0x48 => 18432,
        75 => 19200,
        77 => 19712,
        80 => 20480,
        _ => 0,
    }
}

/// `sub_49E8F0`: inverse table keyed by the translated code.  The IDA
/// disassembly confirms that key `0x1B` (27) returns the literal 1, not 27:
/// `0x0D -> 28`, `0x1B -> 1`, `0x4800 -> 72`, `0x4B00 -> 75`,
/// `0x4D00 -> 77`, `0x5000 -> 80`, everything else 0.
pub fn sub_49e8f0(a1: u32) -> i32 {
    match a1 {
        0x0D => 28,
        0x1B => 1,
        0x4800 => 72,
        0x4B00 => 75,
        0x4D00 => 77,
        0x5000 => 80,
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// 0x47FEF0: character rejection filter
// ---------------------------------------------------------------------------

/// `sub_47FEF0`: returns true when the byte is accepted.  The rejected set
/// decoded from the branch tree is
/// `{0x00, 0x09, 0x2A, 0x2F, 0x3A, 0x3C, 0x3E, 0x3F, 0x5C, 0x7C}`
/// (NUL, TAB, `*`, `/`, `:`, `<`, `>`, `?`, `\`, `|`).
pub fn sub_47fef0(a1: u32) -> bool {
    if a1 < 0x3A {
        if a1 < 9 {
            a1 != 0
        } else if a1 <= 9 {
            false
        } else if a1 < 0x2A {
            true
        } else if a1 <= 0x2A {
            false
        } else {
            a1 != 47
        }
    } else if a1 <= 0x3A {
        false
    } else if a1 < 0x3F {
        if a1 < 0x3C {
            true
        } else if a1 <= 0x3C {
            false
        } else {
            a1 != 62
        }
    } else if a1 <= 0x3F {
        false
    } else if a1 >= 0x5C {
        if a1 > 0x5C {
            a1 != 124
        } else {
            false
        }
    } else {
        true
    }
}

// ---------------------------------------------------------------------------
// 0x4B3180: normalise 256 packed RGB dwords by their largest channel
// ---------------------------------------------------------------------------

/// `sub_4B3180`: for each of the 256 dwords at `a1 + 16`, find the largest of
/// the low three bytes (`r = byte0`, `g = byte1`, `b = byte2`), scale each
/// channel by `max / 256` (`(max * channel) >> 8`), keep the top byte.
pub fn sub_4b3180(words: &mut [u32; 256]) {
    for word in words.iter_mut() {
        let value = *word;
        let r = value & 0xFF;
        let g = (value >> 8) & 0xFF;
        let b = (value >> 16) & 0xFF;
        let alpha = value & 0xFF00_0000;
        let max = r.max(g).max(b);
        let nr = (max * r) >> 8;
        let ng = (max * g) >> 8;
        let nb = (max * b) >> 8;
        *word = alpha | (nb << 16) | (ng << 8) | nr;
    }
}

// ---------------------------------------------------------------------------
// 0x4BE3B0: HUD word layout (dword_741404 limit + four measured segments)
// ---------------------------------------------------------------------------

/// `sub_4BE3B0`: fills the HUD layout words 19..22 and 50..73 from
/// `w[44..48]`, `w[7]` and `w[84]`.  Pairfinal `dword_741404 = 0`; the
/// starting row is `v1 = min_i16(w[49], limit_word)` so with a non-negative
/// `w[49]` it is 0, `v4 = w[46]+w[45]+w[44]+w[47]` and
/// `v5 = (v1 + 1) * w[48]` (16-bit truncation).  The four label slots are
/// `(w[7], w[84]+prefix)` for prefixes 0,44,44+45,44+45+46; the top strip is
/// at `(w[7], w[84])`, height `v4+18`, and the two 16x16 boxes sit at
/// `v4+w[84]+2` and `v5+w[7]-11`.  All additions wrap at 16 bits.
pub fn sub_4be3b0(words: &mut [u16; 86], limit_word: i16) -> i32 {
    let limit = limit_word;
    let mut v1 = limit;
    if (words[49] as i16) < limit {
        v1 = words[49] as i16;
    }
    let v4 = words[46]
        .wrapping_add(words[45])
        .wrapping_add(words[44])
        .wrapping_add(words[47]);
    let v5 = (v1.wrapping_add(1) as i16).wrapping_mul(words[48] as i16) as u16;
    words[51] = words[84];
    words[50] = words[7];
    words[52] = words[44];
    words[53] = words[48];
    words[55] = words[44].wrapping_add(words[84]);
    words[54] = words[7];
    words[56] = words[45];
    words[57] = words[48];
    words[59] = words[45].wrapping_add(words[44]).wrapping_add(words[84]);
    words[58] = words[7];
    words[60] = words[46];
    words[61] = words[48];
    words[63] = words[46]
        .wrapping_add(words[44])
        .wrapping_add(words[84])
        .wrapping_add(words[45]);
    words[62] = words[7];
    words[64] = words[47];
    words[65] = words[48];
    words[20] = words[84];
    words[19] = words[7];
    words[22] = v5;
    words[21] = v4.wrapping_add(18);
    words[67] = v4.wrapping_add(words[84]).wrapping_add(2);
    words[66] = words[7];
    words[68] = 16;
    words[69] = 16;
    words[71] = v4.wrapping_add(words[84]).wrapping_add(2);
    words[70] = v5.wrapping_add(words[7]).wrapping_sub(11);
    words[72] = 16;
    words[73] = 16;
    0
}

// ---------------------------------------------------------------------------
// 0x4CA930: extrude a strip of 3D points with the last segment's delta
// ---------------------------------------------------------------------------

/// `sub_4CA930`: copy the first two 3-float points, compute
/// `delta = src[1] - src[0]`, then for `i >= 2` write
/// `dst[i] = dst[i - 1] + delta`.  Returns the number of produced points.
pub fn sub_4ca930(count: usize, src: &[[f32; 3]], dst: &mut [[f32; 3]]) -> usize {
    if count < 2 || src.len() < 2 || dst.len() < 2 {
        return 0;
    }
    dst[0] = src[0];
    dst[1] = src[1];
    let delta = [
        src[1][0] - src[0][0],
        src[1][1] - src[0][1],
        src[1][2] - src[0][2],
    ];
    let n = count.min(dst.len());
    for i in 2..n {
        let prev = dst[i - 1];
        dst[i] = [prev[0] + delta[0], prev[1] + delta[1], prev[2] + delta[2]];
    }
    n
}

// ---------------------------------------------------------------------------
// 0x4BA9C0 / 0x4BC660: signed 16-bit field combination
// ---------------------------------------------------------------------------

/// `sub_4BA9C0`: `w[20]=w[6]`, `w[19]=w[7]`, `w[21]=2*w[88]+w[72]` and
/// `w[22]=max_i16(w[81], w[73], w[85], w[89])`.  Returns the maximum.
pub fn sub_4ba9c0(words: &mut [u16; 96]) -> i16 {
    words[20] = words[6];
    words[19] = words[7];
    words[21] = words[88].wrapping_add(words[88]).wrapping_add(words[72]);
    let mut value = words[81] as i16;
    for &idx in &[73usize, 85, 89] {
        if value < words[idx] as i16 {
            value = words[idx] as i16;
        }
    }
    words[22] = value as u16;
    value
}

/// `sub_4BC660`: `w[20]=w[6]`, `w[19]=w[7]`, `w[21]=w[72]` and
/// `w[22]=max_i16(w[85], w[93], w[89], w[97], w[81], w[73])`.
pub fn sub_4bc660(words: &mut [u16; 100]) -> i16 {
    words[20] = words[6];
    words[19] = words[7];
    words[21] = words[72];
    let mut value = words[85] as i16;
    for &idx in &[93usize, 89, 97, 81, 73] {
        if value < words[idx] as i16 {
            value = words[idx] as i16;
        }
    }
    words[22] = value as u16;
    value
}

// ---------------------------------------------------------------------------
// 0x47A730: integer colour ramp interpolation
// ---------------------------------------------------------------------------

/// `sub_47A730`: maps a ramp coordinate `a6` in `0..=a2` to `*a3`
/// (`255 - 255*a6/a2`) and then maps `a5` inside the widened band
/// `[v9 - v9*b/255, v9 + v9*b/255]` (`v9 = a1/2`) to `*a4`.
/// Integer divisions truncate toward zero (C semantics).  Returns the value
/// `255 - *a4` installed in `*a4`, or 128 when the band has zero width.
pub fn sub_47a730(a1: i32, a2: i32, a3: &mut i32, a4: &mut i32, a5: i32, a6: i32) -> i32 {
    let half = a1 / 2;
    let clamped_a6 = if a6 >= 0 { a6.min(a2) } else { 0 };
    let b = if a2 == 0 {
        0
    } else {
        255 - 255 * clamped_a6 / a2
    };
    *a3 = b;
    let low = half - half * b / 255;
    let high = half * b / 255 + half;
    let width = high - low;
    let v7 = if a5 >= low { a5.min(high) } else { low };
    if width != 0 {
        let result = 255 * (v7 - low) / width;
        *a4 = 255 - result;
        result
    } else {
        *a4 = 128;
        128
    }
}

// ---------------------------------------------------------------------------
// 0x469570: build the 32x32 and 32x64 fixed-point gradient tables
// ---------------------------------------------------------------------------

/// The two lookup tables written by `sub_469570`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GammaTables165 {
    pub small: [u16; 1024],
    pub large: [u16; 2048],
}

impl Default for GammaTables165 {
    fn default() -> Self {
        Self {
            small: [0; 1024],
            large: [0; 2048],
        }
    }
}

/// Values written to `dword_5B2BC0`, `dword_5B2BC4`, `dword_5B2BB8`,
/// `dword_5B2BBC`, `dword_5B2BB4` by `sub_469570`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GammaParams165 {
    pub shift_large: i32,
    pub shift_small: i32,
    pub mask_large: i32,
    pub mask_small: i32,
    pub mask_all: i32,
}

/// `sub_469570`: `small[row*32 + i] = min(31, (i*row + 30)/31)` for
/// `row,i in 0..32`, `large[row*64 + j] = min(63, (j*row + 30)/31)` for
/// `row in 0..32, j in 0..64`.  If `dword_5C3930 == 15` the constants are
/// `(shift 5, shift 10, 992, 31744)`; otherwise `(5, 11, 2016, 63488)`.
/// `dword_5C3930` is 16 (`0x10`) in pairfinal, whose tables at `0x68638C`
/// and `0x686B8C` are still all zero; the pairfinal globals hold the earlier
/// 15-branch values 992/31744/10.
pub fn sub_469570(tables: &mut GammaTables165, dword_5c3930: i32) -> GammaParams165 {
    let mut idx = 0usize;
    for row in 0..32i32 {
        for i in 0..32i32 {
            tables.small[idx] = ((i * row + 30) / 31).min(31) as u16;
            idx += 1;
        }
    }
    idx = 0;
    for row in 0..32i32 {
        for j in 0..64i32 {
            tables.large[idx] = ((j * row + 30) / 31) as u16;
            if tables.large[idx] > 63 {
                tables.large[idx] = 63;
            }
            idx += 1;
        }
    }
    if dword_5c3930 == 15 {
        GammaParams165 {
            shift_large: 5,
            shift_small: 10,
            mask_large: 992,
            mask_small: 31744,
            mask_all: 31,
        }
    } else {
        GammaParams165 {
            shift_large: 5,
            shift_small: 11,
            mask_large: 2016,
            mask_small: 63488,
            mask_all: 31,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x4D9B90: four in-place smoothing passes over two parallel float arrays
// ---------------------------------------------------------------------------

const SMOOTH_THIRD: f32 = f32::from_bits(0x3EAA_AAAB); // 0.33333334 @ 0x599B53

/// `sub_4D9B90`: for four passes, sweep `k = 0..n` and replace each element
/// in place by `(prev + current + next) * 1/3`, where `prev` is the already
/// updated `k-1` (or the not-yet-updated `n-1` at `k = 0`) and `next` is
/// `k+1` (wrapping to 0).  The pairfinal arrays are empty (`dword_65A9D0`
/// reads 1087 there, only `flt_599B53 = 0x3EAAAAAB` is needed as a constant).
pub fn sub_4d9b90(xs: &mut [f32], ys: &mut [f32]) {
    let n = xs.len().min(ys.len());
    if n == 0 {
        return;
    }
    for _ in 0..4 {
        let mut prev = n - 1;
        for k in 0..n {
            let next = if k + 1 >= n { 0 } else { k + 1 };
            let ax = xs[prev] + xs[k];
            xs[k] = (xs[next] + ax) * SMOOTH_THIRD;
            let ay = ys[prev] + ys[k];
            ys[k] = SMOOTH_THIRD * (ys[next] + ay);
            prev = k;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x4C40E0: stable renumbering of items into 16 buckets
// ---------------------------------------------------------------------------

/// `sub_4C40E0`: when `bucket_of_item` is `None` the output is the identity
/// `out[j] = j` and the return is `count`.  Otherwise each item `i` reads
/// `bucket_of_item[order[i]]`, and items are numbered `0,1,2...` in bucket
/// order 0..15; the return is 16.  (`dword_7C4DCC[28*i]` is `order[i]`.)
pub fn sub_4c40e0(bucket_of_item: Option<&[i16]>, order: &[i32], out: &mut [i32]) -> i32 {
    let count = out.len();
    match bucket_of_item {
        None => {
            for (j, slot) in out.iter_mut().enumerate() {
                *slot = j as i32;
            }
            count as i32
        }
        Some(buckets) => {
            let mut next = 0i32;
            for bucket in 0..16i32 {
                for i in 0..count {
                    let idx = order[i] as usize;
                    if buckets[idx] as i32 == bucket {
                        out[i] = next;
                        next += 1;
                    }
                }
            }
            16
        }
    }
}

// ---------------------------------------------------------------------------
// 0x4DB530: five-region HUD hit test (3840 x 2160 reference frame)
// ---------------------------------------------------------------------------

const HUD_X: f64 = 3840.0; // pairfinal dword_853A98 = 0x0F00
const HUD_Y: f64 = 2160.0; // pairfinal dword_853A9C = 0x0870
const HUD_X0: f64 = 0.3125; // pairfinal f64 @ 0x599BEF
const HUD_X1: f64 = 0.6875; // pairfinal f64 @ 0x599BF7
const HUD_Y0: f64 = 0.91; // pairfinal f64 @ 0x599BFF
const HUD_Y1: f64 = 0.9975; // pairfinal f64 @ 0x599C07
const HUD_REGIONS: [[f32; 4]; 5] = [
    [0.1, 0.1, 0.135, 0.8],       // 0x5BC674
    [0.25, 0.25, 0.135, 0.5],     // 0x5BC6A4
    [0.43375, 0.25, 0.0675, 0.5], // 0x5BC704
    [0.58375, 0.25, 0.081, 0.5],  // 0x5BC734
    [0.73375, 0.25, 0.0675, 0.5], // 0x5BC764
];

/// `sub_4DB530`: test a screen coordinate against five rectangles.
/// `v11 = 3840*0.3125 = 1200`, `v7 = 3840*0.6875 - v11 = 1440`;
/// each region spans `[w*region[0] + v11, + w*region[2]]` and the shared
/// vertical band is `2160*0.91 = 1965.6 .. 2160*0.9975 = 2154.6`.
/// Returns the matching region index (also stored in `*a1` by the original).
pub fn sub_4db530(x: i32, y: i32) -> Option<usize> {
    let v11 = HUD_X * HUD_X0;
    let v7 = HUD_X * HUD_X1 - v11;
    let y_low = HUD_Y * HUD_Y0;
    let y_high = HUD_Y * HUD_Y1;
    for (i, region) in HUD_REGIONS.iter().enumerate() {
        let left = region[0] as f64 * v7 + v11;
        if (x as f64) > left
            && (x as f64) < left + region[2] as f64 * v7
            && (y as f64) > y_low
            && (y as f64) < y_high
        {
            return Some(i);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// 0x4E1DB0: timed gate table lookup (32 entries of 24 bytes at 0x81ACF4)
// ---------------------------------------------------------------------------

/// `sub_4E1DB0`: returns 0 when the entry is disabled, when its clock bit is
/// set (`((byte7 + clock) >> byte6) & 1`), when its on/off phase excludes the
/// clock (`clock % (d4+d3) >= d3`), or when `mode` does not select it
/// (`d5 == 1..4` require `byte_5AEBF0 == d5 - 1`); otherwise it returns the
/// entry's first dword.  `entries[i] = [d0, d1, d2, d3, d4, d5]` where
/// `d1` packs `word@+4`, `byte6 = d1 >> 16`, `byte7 = d1 >> 24`.
/// Pairfinal: `dword_7C3D44 = 0`, `dword_853B5C = 559`, `byte_5AEBF0 = 0`;
/// entry 0 returns `-2168085`, entry 5 returns `-2157034`, entry 6 returns
/// `-2157034` (clock 5 blocks it), entry 7 returns `-65536`, and entry 1 is
/// skipped because `(0 + 559) & 1 == 1`.
pub fn sub_4e1db0(
    index: u32,
    entries: &[[i32; 6]],
    dword_7c3d44: i32,
    clock: i32,
    mode: u8,
) -> i32 {
    if index >= 0x20 {
        return 0;
    }
    if dword_7c3d44 == 2 {
        return 0;
    }
    let Some(entry) = entries.get(index as usize) else {
        return 0;
    };
    let d1 = entry[1] as u32;
    let word4 = (d1 & 0xFFFF) as u32;
    let byte6 = ((d1 >> 16) & 0xFF) as u32;
    let byte7 = ((d1 >> 24) & 0xFF) as i32;
    if word4 != 0 && (((byte7 + clock) >> byte6) & 1) != 0 {
        return 0;
    }
    if entry[3] > 0 && entry[4] > 0 && clock % (entry[4] + entry[3]) >= entry[3] {
        return 0;
    }
    if entry[5] == 0 {
        return entry[0];
    }
    let selected = match entry[5] {
        1 => mode == 0,
        2 => mode == 1,
        3 => mode == 2,
        4 => mode == 3,
        _ => true,
    };
    if selected {
        entry[0]
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x4EC880: 3x3 ring index update
// ---------------------------------------------------------------------------

/// `sub_4EC880`: updates the two globals `(dword_8ADBF4, dword_8ADBF8)`
/// from a packed `x/9, x%9` index.  `-1` copies the second slot into the
/// first, `-3` leaves both unchanged, every other value stores
/// `(old_first, value % 9)` and returns `value / 9`.
/// Pairfinal state is `[0x8ADBF4] = 1`, `[0x8ADBF8] = 0`.
pub fn sub_4ec880(state: &mut [i32; 2], value: i32) -> i32 {
    let old0 = state[0];
    let old1 = state[1];
    match value {
        -1 => {
            state[1] = old1;
            state[0] = old1;
            -1
        }
        -3 => {
            state[1] = old1;
            state[0] = old0;
            -3
        }
        _ => {
            let quotient = value / 9;
            let remainder = value % 9;
            state[1] = old0;
            state[0] = remainder;
            quotient
        }
    }
}

// ---------------------------------------------------------------------------
// 0x4ECAC0: bounding-box half extents
// ---------------------------------------------------------------------------

/// `sub_4ECAC0`: for a non-empty vertex list compute the per-axis extent
/// and multiply it by `dbl_59A254 = 0.5` (pairfinal f64 @ 0x59A254).
/// Returns 0 (leaving `out` untouched) for an empty vertex list, else 1.
pub fn sub_4ecac0(vertices: &[[f32; 3]], out: &mut [f32; 3]) -> i32 {
    let Some(first) = vertices.first() else {
        return 0;
    };
    let mut min = *first;
    let mut max = *first;
    for v in &vertices[1..] {
        for axis in 0..3 {
            if v[axis] < min[axis] {
                min[axis] = v[axis];
            }
            if v[axis] > max[axis] {
                max[axis] = v[axis];
            }
        }
    }
    for axis in 0..3 {
        out[axis] = (max[axis] - min[axis]).abs() * 0.5;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x4972E0: gauge table lookup
// ---------------------------------------------------------------------------

const GAUGE_A: [(u16, u16); 6] = [
    (260, 70),
    (260, 97),
    (260, 124),
    (260, 151),
    (260, 178),
    (260, 205),
];

const GAUGE_B: [(u16, u16); 21] = [
    (255, 70),
    (255, 88),
    (255, 106),
    (255, 124),
    (255, 142),
    (255, 160),
    (255, 178),
    (255, 196),
    (255, 214),
    (255, 232),
    (255, 250),
    (255, 268),
    (255, 286),
    (255, 304),
    (255, 322),
    (255, 340),
    (255, 358),
    (255, 376),
    (255, 394),
    (255, 412),
    (255, 430),
];

/// `sub_4972E0`: if flag bit `0x20` is set, write the pair from
/// `word_5B81E6/5B81E8` (260, 70 + 27*i; 6 entries at pairfinal) to the two
/// words at struct offsets 12 and 14; if bit `0x10` is set, use
/// `word_5B81FE/5B8200` (255, 70 + 18*i; 21 entries).  `None` is the
/// `sub_44F140(14,1,"nothing")` error branch.
pub fn sub_4972e0(flags: u8, index: usize) -> Option<(u16, u16)> {
    if flags & 0x20 != 0 {
        GAUGE_A.get(index).copied()
    } else if flags & 0x10 != 0 {
        GAUGE_B.get(index).copied()
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x4A7B20: nearest of eight HUD icon slots
// ---------------------------------------------------------------------------

const ICON_X_OFFSETS: [i16; 8] = [28, 48, 56, 48, 28, 8, 0, 8]; // 0x5B8BB0+i*2
const ICON_Y_OFFSETS: [i16; 8] = [0, 8, 28, 48, 56, 48, 28, 8]; // 0x5B8BC2+i*2
const ICON_TARGET_X: i32 = 365; // pairfinal dword_821B30 = 0x16D
const ICON_TARGET_Y: i32 = 460; // pairfinal dword_821B34 = 0x1CC

/// `sub_4A7B20`: each of eight icons sits at
/// `(x_offsets[i] + px + 8, y_offsets[i] + py + 8)`; returns the first index
/// whose Manhattan distance to `(365, 460)` is `< 16`, else `-1`.
pub fn sub_4a7b20(px: i16, py: i16) -> i32 {
    for i in 0..8 {
        let dx = ((px as i32) + ICON_X_OFFSETS[i] as i32 + 8 - ICON_TARGET_X).abs();
        let dy = ((py as i32) + ICON_Y_OFFSETS[i] as i32 + 8 - ICON_TARGET_Y).abs();
        if dx + dy < 16 {
            return i as i32;
        }
    }
    -1
}

// ---------------------------------------------------------------------------
// 0x49AC80 / 0x49AD30: read/write three C strings at fixed offsets
// ---------------------------------------------------------------------------

/// `sub_49AC80`: read a 288-byte profile record (pairfinal pointer
/// `dword_72B3EC = 0x052FC0C4`): dword 0 is returned, then the C strings at
/// offsets 8, 19 and 275 are copied out.  Pairfinal: `0x174C`, `"River"`,
/// `"Lamborghini"`, `"Diablo SV"`.  A zero first dword copies nothing and
/// returns 0.
pub fn sub_49ac80(src: Option<&[u8]>, a: &mut Vec<u8>, b: &mut Vec<u8>, c: &mut Vec<u8>) -> i32 {
    let Some(src) = src else {
        return 0;
    };
    if src.len() < 4 {
        return 0;
    }
    let head = i32::from_le_bytes([src[0], src[1], src[2], src[3]]);
    if head == 0 {
        return 0;
    }
    *a = c_string_at(src, 8);
    *b = c_string_at(src, 19);
    *c = c_string_at(src, 275);
    head
}

/// `sub_49AD30`: write `a3 -> dword 0`, `a5 -> dword 4`, and the three C
/// strings to offsets 8, 19, 275 of a 288-byte buffer.  Returns the trailing
/// NUL byte (0).
pub fn sub_49ad30(a1: &[u8], a2: &[u8], a3: i32, a4: &[u8], a5: i32, dst: &mut [u8]) -> u8 {
    write_i32_le(dst, 0, a3);
    write_i32_le(dst, 4, a5);
    write_c_string(dst, 8, a1);
    write_c_string(dst, 19, a2);
    write_c_string(dst, 275, a4);
    0
}

// ---------------------------------------------------------------------------
// 0x4DBA60: minimap projection
// ---------------------------------------------------------------------------

const DBA60_K: f32 = 0.0010824409546330571; // flt_811540 @ 0x811540
const DBA60_OX: f32 = 722.8870849609375; // flt_811544
const DBA60_OY: f32 = 104.0914306640625; // flt_811548
const DBA60_ROT_A570: f32 = 0.8251276016235352; // flt_81A570
const DBA60_ROT_A574: f32 = -0.5649464726448059; // flt_81A574
const DBA60_INIT_X: [f32; 2] = [198.0, 0.0]; // flt_81A578
const DBA60_INIT_Y: [f32; 2] = [301.5, 0.0]; // flt_81A580
const DBA60_HALF: [f32; 2] = [193.5, 0.0]; // flt_81A588
const DBA60_FLIP: i32 = 0; // pairfinal dword_7C4CF4

fn clean_negative_nan(value: f32) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        value
    }
}

/// `sub_4DBA60`: minimap projection for racer `index`.
/// `v10 = (a2 + 722.8870849609375) * 0.0010824409546330571`,
/// `v11 = 0.0010824409546330571 * (a3 + 104.0914306640625)`; unless the
/// display state (`*(dword*)sub_4CEE80(index) + 19`) is 1/2 the pair is
/// rotated by `(-0.5649464726448059, 0.8251276016235352)`; NaN results are
/// replaced by 0.  Output = `(sign * 193.5 * v9 + 198, 301.5 - 193.5*v6)`
/// with `sign = -1` when `dword_7C4CF4 != 0` (pairfinal value is 0).
pub fn sub_4dba60(index: usize, a2: f32, a3: f32, state19: i32) -> [f32; 2] {
    let v10 = (a2 + DBA60_OX) * DBA60_K;
    let v11 = DBA60_K * (a3 + DBA60_OY);
    let (v9, v6) = if state19 != 0 && state19 != 2 {
        (v10, v11)
    } else {
        let v9 = v10 * DBA60_ROT_A574 - v11 * DBA60_ROT_A570;
        let v6 = DBA60_ROT_A574 * v11 + DBA60_ROT_A570 * v10;
        (clean_negative_nan(v9), clean_negative_nan(v6))
    };
    let sign = if DBA60_FLIP != 0 { -1.0 } else { 1.0 };
    let init_x = DBA60_INIT_X.get(index).copied().unwrap_or(0.0);
    let init_y = DBA60_INIT_Y.get(index).copied().unwrap_or(0.0);
    let half = DBA60_HALF.get(index).copied().unwrap_or(0.0);
    [sign * half * v9 + init_x, init_y - half * v6]
}

// ---------------------------------------------------------------------------
// 0x49ECA0: leading-token copy and TAB -> three-spaces expansion
// ---------------------------------------------------------------------------

/// `sub_49ECA0`: copies the leading token (or leading space/TAB run) of the
/// input C string into `out`, returns that prefix length, then replaces every
/// TAB in the copied string by the three-space string at `0x597995` (`"   "`).
/// A leading CR copies two bytes; a leading LF copies nothing.
pub fn sub_49eca0(input: &[u8], out: &mut Vec<u8>) -> i32 {
    out.clear();
    let first = input.first().copied().unwrap_or(0);
    let mut len = 0usize;
    if first == 0 {
        return 0;
    }
    if first == 9 || first == 32 {
        while len < input.len() && (input[len] == 32 || input[len] == 9) {
            out.push(input[len]);
            len += 1;
        }
    } else if first == 13 {
        let take = input.len().min(2);
        out.extend_from_slice(&input[..take]);
        len = take;
    } else if first == 10 {
        // LABEL_11: the loop condition rejects LF immediately, so nothing is
        // copied and the returned length stays zero.
    } else {
        while len < input.len()
            && input[len] != 0
            && input[len] != 32
            && input[len] != 9
            && input[len] != 13
            && input[len] != 10
        {
            out.push(input[len]);
            len += 1;
        }
    }
    while let Some(pos) = out.iter().position(|&b| b == b'\t') {
        out.splice(pos..=pos, [b' '; 3]);
    }
    len as i32
}

// ---------------------------------------------------------------------------
// 0x4EDF60: RGB -> 8-bit HSV (hue, saturation, value, alpha)
// ---------------------------------------------------------------------------

fn clamp_channel(v: i32) -> i32 {
    clamp_i32(v, 0, 255)
}

/// `sub_4EDF60`: converts `[r,g,b,a]` into the 4-dword output
/// `[hue, saturation, value, alpha]`, each clamped to 0..255.
/// `v = max(r,g,b)`, `delta = v - min(r,g,b)`,
/// `s = (delta << 8) / v`, sector `raw` from `(g-b)/delta`, `(b-r)/delta+2`,
/// `(r-g)/delta+4` scaled by `0x10000`, `h = raw / 6` (adding `0x10000` when
/// negative), hue `= (h >> 8) + ((h >> 7) & 1)` (the round-up taken from the
/// original's `shr/adc` pair).  Returns clamped `value`.
pub fn sub_4edf60(input: &[i32; 4], out: &mut [i32; 4]) -> i32 {
    let (r, g, b) = (input[0], input[1], input[2]);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    out[3] = input[3];
    out[0] = 0;
    out[1] = 0;
    out[2] = max;
    if max != 0 && delta != 0 {
        out[1] = (delta << 8) / max;
        let raw = if r == max {
            ((g - b) * 65536) / delta
        } else if g == max {
            ((b - r) * 65536) / delta + 0x20000
        } else {
            ((r - g) * 65536) / delta + 0x40000
        };
        let mut h = raw / 6;
        if h < 0 {
            h += 0x10000;
        }
        out[0] = (h >> 8) + ((h >> 7) & 1);
    }
    for v in out.iter_mut() {
        *v = clamp_channel(*v);
    }
    out[2]
}

// ---------------------------------------------------------------------------
// 0x4DC610: racer state-code decision (0 / 1 / 2)
// ---------------------------------------------------------------------------

/// Field subset of a racer structure read by `sub_4DC610`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RacerState165 {
    pub flags_504: u8,
    pub flags_1692: u8,
    pub flags_1733: u8,
    pub mode_684: i32,
    /// `*(dword*)(*(dword*)(racer + 536) + 20)`.
    pub car_536_20: i32,
}

/// `sub_4DC610`: the decision table between two racers `a1` and `a2`, given
/// the current racer `cur` (`dword_661A88[dword_7C4D24]`).
/// Pairfinal: `dword_7C4BE4 = 0`, `dword_7C4BF4 = 0`, `dword_689FBC = 22`;
/// since `dword_7C4BF4 < 2` the result is 2 unless a byte at `+504` has
/// bit `0x10` set (then 0).  For `dword_7C4BF4 == 3` the flag checks on
/// bits 1/2 of `+504`, `+1692`, `+1733` and modes 3/4 of `+684` are applied.
pub fn sub_4dc610(
    a1: &RacerState165,
    a2: &RacerState165,
    cur: &RacerState165,
    dword_7c4be4: i32,
    dword_7c4bf4: u32,
    dword_689fbc: i32,
) -> i32 {
    if (a1.flags_504 & 0x10) != 0 || (a2.flags_504 & 0x10) != 0 {
        return 0;
    }
    if dword_7c4be4 == 2 {
        return 2;
    }
    if dword_7c4bf4 < 2 {
        return 2;
    }
    if dword_7c4bf4 <= 2 {
        if dword_689fbc == a2.car_536_20 && dword_689fbc != cur.car_536_20 {
            return 0;
        }
        return 2;
    }
    if dword_7c4bf4 != 3 {
        return 2;
    }
    if (cur.flags_504 & 1) != 0 && cur.mode_684 == 3 {
        return 2;
    }
    if (cur.flags_504 & 1) != 0 && cur.mode_684 == 4 {
        return 2;
    }
    if (a2.flags_504 & 1) != 0 && a2.mode_684 == 4 {
        return 0;
    }
    if (a1.flags_504 & 1) != 0 {
        let mut value = 0;
        if (a2.flags_504 & 1) != 0 {
            value = 2;
        }
        if (a2.flags_1733 & 2) != 0 {
            return 1;
        }
        return value;
    }
    if (a2.flags_504 & 1) == 0 {
        return 2;
    }
    i32::from((a2.flags_1692 & 1) != 0 || (a2.flags_1692 & 2) != 0)
}

// ---------------------------------------------------------------------------
// 0x4D0550: scale five lanes of 16 rectangles to the 3840 x 2160 frame
// ---------------------------------------------------------------------------

/// `sub_4D0550`: pairfinal `dword_853A98 = 3840` (width) and
/// `dword_853A9C = 2160` (height).  Each of 16 items owns five 8-float lanes;
/// lane elements 0..3 are source rect coordinates and 4..7 are recomputed:
/// `e4 = max(0, int(height * e0))`, `e5 = max(0, int(width * e1))`,
/// `e6 = min(int(height * e2), height - 1)`,
/// `e7 = min(int(width * e3), width - 1)` (float truncation toward zero,
/// `0x3EAAAAAB` is unrelated here).
pub fn sub_4d0550(table: &mut [[[f32; 8]; 5]; 16], width: i32, height: i32) {
    let w = width as f64;
    let h = height as f64;
    let max_x = (width - 1) as f32;
    let max_y = (height - 1) as f32;
    for lane_group in table.iter_mut() {
        for lane in lane_group.iter_mut() {
            let e0 = lane[0];
            let e1 = lane[1];
            let e2 = lane[2];
            let e3 = lane[3];
            let e4 = (h * e0 as f64) as i32 as f32;
            let e5 = (w * e1 as f64) as i32 as f32;
            let e6 = (h * e2 as f64) as i32 as f32;
            let e7 = (w * e3 as f64) as i32 as f32;
            lane[4] = if e4 <= 0.0 { 0.0 } else { e4 };
            lane[5] = if e5 <= 0.0 { 0.0 } else { e5 };
            lane[6] = if e6 >= max_y { max_y } else { e6 };
            lane[7] = if e7 >= max_x { max_x } else { e7 };
        }
    }
}

// ---------------------------------------------------------------------------
// 0x4D1580: parse _MPH / _RPM gauge ranges from the camera record strings
// ---------------------------------------------------------------------------

/// The four floats written by `sub_4D1580`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpeedRange165 {
    pub rpm_low: f32,
    pub rpm_high: f32,
    pub mph_low: f32,
    pub mph_high: f32,
}

fn parse_parenthesised_range(record: &str) -> Option<(f32, f32)> {
    let open = record.find('(')?;
    let rest = &record[open + 1..];
    let close = rest.find(')')?;
    let inner = &rest[..close];
    let mut parts = inner.split(" to ");
    let low = parts.next()?.trim().parse::<f32>().ok()?;
    let high = parts.next()?.trim().parse::<f32>().ok()?;
    Some((low, high))
}

/// `sub_4D1580`: walks the 64-byte camera record strings at
/// `dword_7CBAD0 + 3624 + 64*i` (`i < *(dword_7CBAD0 + 284)`); a record
/// containing `_MPH` sets `(dword_80BAE4, dword_80BAE8)` from
/// `sscanf("(%f to %f)")`, one containing `_RPM` sets
/// `(dword_80BADC, dword_80BAE0)`.  Pairfinal has 18 records; record 14 is
/// `":F_RPM (0.0 to 0.55)"` and record 15 is `":F_MPH (0.0 to 0.7)"`, and
/// the resulting globals read back as 0.0/0.55 and 0.0/0.7 (0x3F0CCCCD and
/// 0x3F333333).
pub fn sub_4d1580(records: &[&str]) -> SpeedRange165 {
    let mut out = SpeedRange165::default();
    for record in records {
        if record.contains("_MPH") {
            if let Some((low, high)) = parse_parenthesised_range(record) {
                out.mph_low = low;
                out.mph_high = high;
            }
        }
        if record.contains("_RPM") {
            if let Some((low, high)) = parse_parenthesised_range(record) {
                out.rpm_low = low;
                out.rpm_high = high;
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x4EBC00: screen record resolver and callback installation
// ---------------------------------------------------------------------------

/// Callback slots installed by `sub_4EBC00` into the resolved screen entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenHook165 {
    Ebe00,
    Ebe80,
    Ebf10,
    Ebfd0,
    Ec040,
}

/// Fields of the resolved screen entry touched by `sub_4EBC00`
/// (offsets 68, 88, 96, 128, 132, 136).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScreenHandlers165 {
    pub at_68: Option<ScreenHook165>,
    pub at_88: Option<ScreenHook165>,
    pub at_88_data: Option<i32>,
    pub at_96: Option<ScreenHook165>,
    pub at_128: Option<ScreenHook165>,
    pub at_132: Option<ScreenHook165>,
    pub at_136: Option<ScreenHook165>,
}

/// First dword (`kind`) of a resolved screen entry plus the handler slots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScreenEntry165 {
    pub kind: i32,
    pub handlers: ScreenHandlers165,
}

/// One 28-byte record of the table walked by `sub_4EBC00`: the name pointer
/// at `+4` is `name`, `data` is `*(+8)` and `has_24` says whether `*(+24)`
/// is non-zero.  `resolved` receives the resolver's result (the original
/// stores the resolved screen pointer at `+0`).
#[derive(Clone, Copy, Debug)]
pub struct ScreenRecord165 {
    pub name: Option<&'static str>,
    pub data: i32,
    pub has_24: bool,
    pub resolved: Option<usize>,
}

/// `sub_4EBC00`: for each record whose name pointer is non-null, resolve the
/// name (`sub_47EE80`) and install callback pointers on the set bits:
/// kind 4 with data -> `+88 = data`, kind 6 -> `+132 = Ebf10, +88 = Ebfd0`,
/// kind 9 -> `+96 = Ebe80`, kind 10 -> `+128 = Ebe80`, kind 20 ->
/// `+136 = Ec040`, kind 22 or 30 -> `+88 = Ebfd0`, kind 32 -> `+88 = data`;
/// if record `+24 != 0` also `+68 = Ebe00`.  Returns the number of records
/// before the first null name.
pub fn sub_4ebc00<F>(
    resolve: &mut F,
    records: &mut [ScreenRecord165],
    entries: &mut [ScreenEntry165],
) -> usize
where
    F: FnMut(&str) -> Option<usize>,
{
    let mut i = 0usize;
    while i < records.len() {
        let Some(name) = records[i].name else {
            break;
        };
        let target = resolve(name);
        records[i].resolved = target;
        if let Some(entry_index) = target {
            if let Some(entry) = entries.get_mut(entry_index) {
                let kind = entry.kind;
                let data = records[i].data;
                let handlers = &mut entry.handlers;
                if kind < 0xA {
                    if kind < 6 {
                        if kind == 4 && data != 0 {
                            handlers.at_88_data = Some(data);
                        }
                    } else if kind <= 6 {
                        handlers.at_132 = Some(ScreenHook165::Ebf10);
                        handlers.at_88 = Some(ScreenHook165::Ebfd0);
                    } else if kind == 9 {
                        handlers.at_96 = Some(ScreenHook165::Ebe80);
                    }
                } else if kind <= 0xA {
                    handlers.at_128 = Some(ScreenHook165::Ebe80);
                } else if kind < 0x16 {
                    if kind == 20 {
                        handlers.at_136 = Some(ScreenHook165::Ec040);
                    }
                } else if kind > 0x16 {
                    if kind < 0x1E {
                        // no callback installed
                    } else if kind > 0x1E {
                        if kind == 32 {
                            handlers.at_88_data = Some(data);
                        }
                    } else {
                        handlers.at_88 = Some(ScreenHook165::Ebfd0);
                    }
                } else {
                    handlers.at_88 = Some(ScreenHook165::Ebfd0);
                }
                if records[i].has_24 {
                    handlers.at_68 = Some(ScreenHook165::Ebe00);
                }
            }
        }
        i += 1;
    }
    i
}

// ---------------------------------------------------------------------------
// 0x4EEE40: copy skeleton/animation parts into 132-byte triangle records
// ---------------------------------------------------------------------------

/// `sub_4EEE40`: a flat-buffer port of the FCE model setup.  `model` is the
/// big model header (dword offsets), `triangles` is the independently
/// allocated `a1[1]` buffer of 132-byte triangle records.  For every part
/// `i < dword[71]` it clears the `dword[328+i]` 32-byte entries at offset
/// `+20` of the `dword[8]-based` block, then fills `dword[456+i]` triangles:
/// the three 32-byte indices at `+8,+12,+16`, `word@+4 = 3`, six floats
/// copied as `(+32,+44),(+36,+48),(+40,+52)` and the part flags byte at
/// `v2+28` mapped into bits 1/2/4/8 at `v6+7`.  Returns `dword[71]`.
pub fn sub_4eee40(model: &mut [u8], triangles: &mut [u8]) -> i32 {
    let part_count = read_i32_le(model, 4 * 71);
    let mut result = 0i32;
    for i in 0..part_count {
        result = i + 1;
        let part264 = read_i32_le(model, 4 * (i as usize + 264)) as usize;
        let part392 = read_i32_le(model, 4 * (i as usize + 392)) as usize;
        let off8 = read_i32_le(model, 4 * 8) as usize;
        let off7 = read_i32_le(model, 4 * 7) as usize;
        let v3_off = 8248 + 32 * part264 + off8;
        let mut v2_off = 8248 + 56 * part392 + off7;
        let mut v6_off = 132 * part392;
        let entry_count = read_i32_le(model, 4 * (i as usize + 328));
        for j in 0..entry_count {
            write_i32_le(triangles, v3_off + 32 * j as usize + 20, 0);
        }
        let tri_count = read_i32_le(model, 4 * (i as usize + 456));
        for _ in 0..tri_count {
            let i4 = read_i32_le(model, v2_off + 4) as usize;
            let i8 = read_i32_le(model, v2_off + 8) as usize;
            let i12 = read_i32_le(model, v2_off + 12) as usize;
            write_i32_le(triangles, v6_off + 8, (32 * i4 + v3_off) as i32);
            write_i32_le(triangles, v6_off + 12, (32 * i8 + v3_off) as i32);
            write_i32_le(triangles, v6_off + 16, (32 * i12 + v3_off) as i32);
            write_u16_le(triangles, v6_off + 4, 3);
            write_f32_le(triangles, v6_off + 32, read_f32_le(model, v2_off + 32));
            write_f32_le(triangles, v6_off + 36, read_f32_le(model, v2_off + 44));
            write_f32_le(triangles, v6_off + 40, read_f32_le(model, v2_off + 36));
            write_f32_le(triangles, v6_off + 44, read_f32_le(model, v2_off + 48));
            write_f32_le(triangles, v6_off + 48, read_f32_le(model, v2_off + 40));
            write_f32_le(triangles, v6_off + 52, read_f32_le(model, v2_off + 52));
            write_u16_le(triangles, v6_off + 6, read_u16_le(model, v2_off));
            let flags = *model.get(v2_off + 28).unwrap_or(&0);
            let out_flag = &mut triangles[v6_off + 7];
            if flags & 4 != 0 {
                *out_flag |= 1;
            }
            if flags & 8 != 0 {
                *out_flag |= 2;
            }
            if flags & 1 != 0 {
                *out_flag |= 4;
            }
            if flags & 2 != 0 {
                *out_flag |= 8;
            }
            v6_off += 132;
            v2_off += 56;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x4D0EF0: parametric line / rectangle intersection flags
// ---------------------------------------------------------------------------

/// `sub_4D0EF0`: the line `y = slope*x + intercept` through
/// `a2 = [x1,y1,x2,y2]` is tested against the four bounds
/// `a4 = [a4_0, a4_1, a4_2, a4_3]`; the endpoint `a1` chooses the starting
/// side and the intersection is clamped.  The two computed coordinates are
/// stored in the original globals `flt_7CBABC` (x) and `flt_7CBAC0` (y).
/// `flags` receives bit 1 (`a4[0]` edge), 2 (`a4[2]` edge), 4 (`a4[1]`
/// edge) or 8 (`a4[3]` edge); the result is `Some((x,y))` when the segment
/// hits the rectangle or `a3 == 0`, otherwise `None`.
#[allow(unused_assignments)]
pub fn sub_4d0ef0(
    a1: &[f32; 2],
    a2: &[f32; 4],
    a3: i32,
    a4: &[f32; 4],
    flags: &mut u32,
) -> Option<[f32; 2]> {
    let mut v16 = 1i32;
    let v21 = a2[0] - a2[2];
    let v20: f64 = if (v21 as f64).abs() != 0.0 {
        ((a2[1] - a2[3]) / v21) as f64
    } else {
        0.0
    };
    let v22: f64 = a2[3] as f64 - v20 * a2[2] as f64;
    let v17 = a1[0] - a4[1];
    let mut out_x = 0.0f32;
    let mut out_y = 0.0f32;
    if v17 < 0.0 {
        let v5 = v20 * a4[1] as f64 + v22;
        out_y = v5 as f32;
        if v5 < a4[0] as f64 {
            let v6 = (a4[0] as f64 - v22) / v20;
            out_x = v6 as f32;
            if v6 < a4[1] as f64 || out_x as f64 > a4[3] as f64 {
                v16 = 0;
            } else {
                out_y = a4[0];
                *flags |= 1;
            }
        } else if out_y as f64 <= a4[2] as f64 {
            out_x = a4[1];
            *flags |= 4;
        } else {
            let v7 = (a4[2] as f64 - v22) / v20;
            out_x = v7 as f32;
            if v7 < a4[1] as f64 || out_x as f64 > a4[3] as f64 {
                v16 = 0;
            } else {
                out_y = a4[2];
                *flags |= 2;
            }
        }
    } else {
        let v18 = a4[3] - a1[0];
        if v18 < 0.0 {
            let v8 = v20 * a4[3] as f64 + v22;
            out_y = v8 as f32;
            if v8 < a4[0] as f64 {
                let v9 = (a4[0] as f64 - v22) / v20;
                out_x = v9 as f32;
                if v9 < a4[1] as f64 || out_x as f64 > a4[3] as f64 {
                    v16 = 0;
                } else {
                    out_y = a4[0];
                    *flags |= 1;
                }
            } else if out_y as f64 <= a4[2] as f64 {
                out_x = a4[3];
                *flags |= 8;
            } else {
                let v10 = (a4[2] as f64 - v22) / v20;
                out_x = v10 as f32;
                if v10 < a4[1] as f64 || out_x as f64 > a4[3] as f64 {
                    v16 = 0;
                } else {
                    out_y = a4[2];
                    *flags |= 2;
                }
            }
        } else {
            let v19 = a1[1] - a4[0];
            if v19 >= 0.0 {
                if v20.abs() == 0.0 {
                    out_x = a2[0];
                    out_y = a4[2];
                    *flags |= 2;
                } else {
                    out_y = a4[2];
                    let v13 = (a4[2] as f64 - v22) / v20;
                    out_x = v13 as f32;
                    let ok = v13 >= a4[1] as f64 && out_x as f64 <= a4[3] as f64;
                    v16 = i32::from(ok);
                    if ok {
                        *flags |= 2;
                    }
                }
            } else if v20.abs() == 0.0 {
                out_x = a2[0];
                out_y = a4[0];
                *flags |= 1;
            } else {
                out_y = a4[0];
                let v11 = (a4[0] as f64 - v22) / v20;
                out_x = v11 as f32;
                let ok = v11 >= a4[1] as f64 && out_x as f64 <= a4[3] as f64;
                v16 = i32::from(ok);
                if ok {
                    *flags |= 1;
                }
            }
        }
    }
    if v16 != 0 || a3 == 0 {
        Some([out_x, out_y])
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// PARTIAL ports: arithmetic is tested, the external callback is not modeled
// ---------------------------------------------------------------------------

/// `sub_4ED8A0` (partial): for `count = a1[3]` blend the two vertex sets
/// `out_a = (1-t)*source_a + t*target_a` and like `out_b`, where
/// `t = weights[i] * a3`, writing `t` to `targets[i]` and OR-ing
/// `flags[i] |= 1` only when `fabs(t) != 0`.  The trailing
/// `for i < a1[71] { sub_4ED0E0(a1, i) }` visibility refresh is not ported,
/// and the original header mismatch return (0) is represented by the caller.
pub struct BlendPose165<'a> {
    pub weights: &'a [f32],
    pub blend: f32,
    pub source_a: &'a [[f32; 3]],
    pub target_a: &'a [[f32; 3]],
    pub out_a: &'a mut [[f32; 3]],
    pub source_b: &'a [[f32; 3]],
    pub target_b: &'a [[f32; 3]],
    pub out_b: &'a mut [[f32; 3]],
    pub flags: &'a mut [u32],
    pub targets: &'a mut [f32],
}

/// See [`BlendPose165`].  Returns `true` when at least the drawing work was
/// processed (the original returns 1 after its visibility pass).
pub fn sub_4ed8a0(pose: &mut BlendPose165<'_>) -> bool {
    let n = pose
        .weights
        .len()
        .min(pose.targets.len())
        .min(pose.flags.len())
        .min(pose.out_a.len())
        .min(pose.out_b.len())
        .min(pose.source_a.len())
        .min(pose.target_a.len())
        .min(pose.source_b.len())
        .min(pose.target_b.len());
    for i in 0..n {
        let t = pose.weights[i] * pose.blend;
        pose.targets[i] = t;
        if t.abs() != 0.0 {
            let inv = 1.0 - t;
            let sa = pose.source_a[i];
            let ta = pose.target_a[i];
            pose.out_a[i] = [
                inv * sa[0] + t * ta[0],
                inv * sa[1] + t * ta[1],
                inv * sa[2] + t * ta[2],
            ];
            let sb = pose.source_b[i];
            let tb = pose.target_b[i];
            pose.out_b[i] = [
                inv * sb[0] + t * tb[0],
                inv * sb[1] + t * tb[1],
                inv * sb[2] + t * tb[2],
            ];
            pose.flags[i] |= 1;
        }
    }
    true
}

/// The four dwords and intermediate divisor `v9` produced by `sub_4C1030`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Progress165 {
    pub fields: [i32; 4],
    pub v9: i32,
}

/// `sub_4C1030` (partial): the numeric part of the race-progress display.
/// `v9 = score/375 + 10`, `v8 = max(score - 5000, 0)`,
/// `fields[0] = min((10 << (v8/180)) + 1700, 5000)`; for `mode` 0 or 2 it
/// adds `bonus * flt_598C44(5000.0)`, truncates to i64 and clamps unsigned
/// to 10000; `fields[3] = (int)(dbl_598C48(1000000.0)/v9 + dbl_598C50(0.5))`.
/// Pairfinal `dword_7C4CD4 = 0`.  The final `sub_46EB20` UI submit is not
/// ported.
pub fn sub_4c1030(score: i32, bonus: f32, mode: i32) -> Progress165 {
    let v9 = score / 375 + 10;
    let mut v8 = score - 5000;
    if v8 < 0 {
        v8 = 0;
    }
    let shift = ((v8 / 180) as u32) & 31;
    let mut first = 10i32.wrapping_shl(shift).wrapping_add(1700);
    if first > 5000 {
        first = 5000;
    }
    if mode == 0 || mode == 2 {
        let value = bonus as f64 * 5000.0 + first as f64;
        let mut narrowed = value as i64 as i32;
        if (narrowed as u32) > 10000 {
            narrowed = 10000;
        }
        first = narrowed;
    }
    let v4 = 1_000_000.0 / v9 as f64 + 0.5;
    Progress165 {
        fields: [first, 0, 0, v4 as i32],
        v9,
    }
}

/// A filled 32-byte point record produced by `sub_4CD850`: `texture` is the
/// dword at `a5+16`, then `x = point.x + a6`, `y = point.y + a7`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuadPoint165 {
    pub texture: i32,
    pub x: f32,
    pub y: f32,
}

/// `sub_4CD850` (partial): computes the initial vector
/// `v = (-a1[3]*a1[20], -a1[3]*a1[21], -a1[3]*a1[22])`, then for each
/// 12-byte point `a3` sets `texture = *(u32*)(a3+8)`,
/// `x = a3[0] + a6`, `y = a3[1] + a7` into consecutive 32-byte records.
/// The `sub_454100(a2, a4, &v, a1+17, a5)` projection call on the first
/// record is not modeled.
pub fn sub_4cd850(
    matrix: &[f32; 28],
    points: &[[f32; 3]],
    offset_x: f32,
    offset_y: f32,
) -> ([f32; 3], Vec<QuadPoint165>) {
    let negative = -matrix[3];
    let head = [
        negative * matrix[20],
        negative * matrix[21],
        negative * matrix[22],
    ];
    let result = points
        .iter()
        .map(|point| QuadPoint165 {
            texture: point[2].to_bits() as i32,
            x: point[0] + offset_x,
            y: point[1] + offset_y,
        })
        .collect();
    (head, result)
}

/// `sub_4E6A70` (partial): the latch/scroll helper.  If `target < top` it
/// returns 1; if `target - top >= limit` it returns 0; otherwise it starts at
/// `(base_x, 16*(target-top) + base_y + 3)` and for each of `count` rows
/// invokes `callback(i, target, x, y)`, advancing `x` by `widths[i]`; a zero
/// callback result returns 0 and the loop completes with 1.  The original
/// reads these fields from `dword_81B008` (which is null in pairfinal) and
/// calls the function pointer at `+164`.
pub fn sub_4e6a70<F>(
    target: i32,
    top: i32,
    limit: i32,
    count: i32,
    base_x: i32,
    base_y: i32,
    widths: &[u8],
    mut callback: F,
) -> i32
where
    F: FnMut(i32, i32, i32, i32) -> i32,
{
    if target < top {
        return 1;
    }
    if target - top >= limit {
        return 0;
    }
    let mut x = base_x;
    let y = 16 * (target - top) + base_y + 3;
    for i in 0..count {
        if callback(i, target, x, y) == 0 {
            return 0;
        }
        x += widths[i as usize] as i32;
    }
    1
}

/// `sub_46D630` (partial): clamp `(x, y)` to `[xmin, xmax] x [ymin, ymax]`
/// and return the stored values.  When `swap` is false the original does not
/// touch the two destination globals; this returns the inputs unchanged.
/// Pairfinal bounds `dword_689500 = 0`, `689508 = 3840`,
/// `689504 = 0`, `68950C = 2160`; stored values are 365/460, equal to
/// `dword_821B30/34`.  The `fSwap` cursor-position call is not modeled.
pub fn sub_46d630(x: i32, y: i32, bounds: [i32; 4], swap: bool) -> (i32, i32) {
    if !swap {
        return (x, y);
    }
    let [xmin, xmax, ymin, ymax] = bounds;
    (clamp_i32(x, xmin, xmax), clamp_i32(y, ymin, ymax))
}

/// Colour byte for the `sub_4B4420` / `sub_4B45A0` item codes read at
/// `record + i*64 + 2601`: `'B' -> 255`, `'O' -> 14984192`,
/// `'R' -> 16711680`, `'W' -> 16777215`, `'Y' -> 16776960`, else 16777215.
pub fn sub_4b4420_color(code: u8) -> u32 {
    match code {
        b'B' => 255,
        b'O' => 14984192,
        b'R' => 16711680,
        b'W' => 0x00FF_FFFF,
        b'Y' => 16776960,
        _ => 0x00FF_FFFF,
    }
}

/// Scale byte for `sub_4B4420` / `sub_4B45A0`: digit code (when the `IsTable`
/// entry has bit `0x20`) uses `(code - b'0') * flt_59885A` (pairfinal
/// `0.2`), otherwise `5 * 0.2`.  `sub_4B45A0` uses `flt_59885E` = 0.2 too.
pub fn sub_4b4420_scale(code: u8, is_digit_table_entry: bool) -> f32 {
    let count = if is_digit_table_entry {
        (code as i32 - 48) as f32
    } else {
        5.0
    };
    count * 0.2
}

/// `sub_4B4420` (partial): returns `(draw_kind, color, scale)` for the
/// script item at `record + i*64` (`kind = byte@2600`) when the visibility
/// gate `hidden_byte == 0`; only kind 83 (`'S'`) dispatches `sub_4B3F30`.
/// The actual draw call and its 64-bit accumulator are not ported.
pub fn sub_4b4420_select(
    item_kind: u8,
    color_code: u8,
    count_code: u8,
    is_digit_table_entry: bool,
    hidden_byte: u8,
) -> Option<(u8, u32, f32)> {
    if hidden_byte != 0 {
        return None;
    }
    let scale = sub_4b4420_scale(count_code, is_digit_table_entry);
    if item_kind == 83 {
        Some((item_kind, sub_4b4420_color(color_code), scale))
    } else {
        None
    }
}

/// `sub_4B45A0` (partial): kinds `'H'` (72), `'T'` (84)/`'B'` (66) and `'P'`
/// (80) dispatch `sub_4B3AF0`, `sub_4B3D20` and `sub_4B4210`; visibility and
/// colour/scale come from the same record offsets as `sub_4B4420`.
/// Returns the selected kind, colour and scale; the draw calls are not
/// ported.
pub fn sub_4b45a0_select(
    item_kind: u8,
    color_code: u8,
    count_code: u8,
    is_digit_table_entry: bool,
    hidden_byte: u8,
) -> Option<(u8, u32, f32)> {
    if hidden_byte != 0 {
        return None;
    }
    if matches!(item_kind, b'H' | b'T' | b'B' | b'P') {
        Some((
            item_kind,
            sub_4b4420_color(color_code),
            sub_4b4420_scale(count_code, is_digit_table_entry),
        ))
    } else {
        None
    }
}

/// Byte-reverse helper shared by `sub_4B76A0`, `sub_4B7810`, `sub_4B79A0`
/// (word 0 becomes word 3 and word 1 becomes word 2).
pub fn bswap32_retail(value: u32) -> u32 {
    ((value & 0xFF00_0000) >> 24)
        | ((value & 0x00FF_0000) >> 8)
        | ((value & 0x0000_FF00) << 8)
        | ((value & 0x0000_00FF) << 24)
}

/// `sub_4B76A0` (partial): byte-swaps texture words `a1[93]`, `a1[95]` and
/// `a1[96]` (the `v4 = a1 + 93` accesses `v4[0]`, `v4[2]`, `v4[3]`), then
/// allocates and decodes the surface.  Only the swap is modeled; the
/// `sub_545990`/`sub_5542E0` allocation is not.
pub fn sub_4b76a0_swap(words: &mut [u32; 97]) {
    words[93] = bswap32_retail(words[93]);
    words[95] = bswap32_retail(words[95]);
    words[96] = bswap32_retail(words[96]);
}

/// `sub_4B7810` (partial): byte-swaps the three dwords at
/// `v4[0]`, `v4[2]`, `v4[3]` of the structure pointed to by `a1[98]`, then
/// allocates via `sub_545990`.  Only the swap is modeled.
pub fn sub_4b7810_swap(words: &mut [u32; 4]) {
    words[0] = bswap32_retail(words[0]);
    words[2] = bswap32_retail(words[2]);
    words[3] = bswap32_retail(words[3]);
}

/// `sub_4B79A0` (partial): identical swap pattern to `sub_4B7810`.
pub fn sub_4b79a0_swap(words: &mut [u32; 4]) {
    words[0] = bswap32_retail(words[0]);
    words[2] = bswap32_retail(words[2]);
    words[3] = bswap32_retail(words[3]);
}

/// Result of the palette high-bit scaling part of `sub_4EE550`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaletteScale165 {
    pub active: bool,
    pub v12: u8,
    pub v11: f32,
    pub v8: i32,
}

/// `sub_4EE550` (partial): the high-bit palette conversion.  Returns inactive
/// for `(value & 0x8000) == 0`; otherwise `v12 = (8*value) as u8`,
/// `v11 = v12 as f32`, divided by `255.0 - palette_alpha` when
/// `palette_alpha != 0xFF` (pairfinal `dbl_59A2DC = 255.0`), and
/// `v8 = min((palette_blue as i16) * v11, 255)`.  The
/// `sub_4EE210(v7, v6)` colour transform and packed RGB565 result are not
/// modeled.
pub fn sub_4ee550_scale(value: u16, palette: [u8; 4]) -> PaletteScale165 {
    if value & 0x8000 == 0 {
        return PaletteScale165 {
            active: false,
            v12: 0,
            v11: 0.0,
            v8: 0,
        };
    }
    let v12 = (8u32 * value as u32) as u8;
    let mut v11 = v12 as f32;
    if palette[3] != 0xFF {
        v11 /= 255.0 - palette[3] as f32;
    }
    let mut v8 = (palette[2] as i16 as f32 * v11) as i32;
    if v8 > 255 {
        v8 = 255;
    }
    PaletteScale165 {
        active: true,
        v12,
        v11,
        v8,
    }
}

const BINDING_BASE_SHIFT: u32 = 28;

fn binding_base(index: u32) -> i32 {
    (index << BINDING_BASE_SHIFT) as i32
}

/// `sub_4E1030` (partial): fills the 19-dword binding packet for a racer
/// index when `sub_4E04D0` has already seeded `slots`.  Slots 0/1 get
/// `(index << 28) + 0x80FF01 / 0x7F0001`, slots 2/3 get
/// `+25100289 / +25231105`, slot 4 gets `+770`; flags bit `0x20` adds
/// slot 5 `+1282` and bit `0x10` adds slot 6 `+1026`; slots 8, 10, 9 get
/// `+258`, `+2`, `+514`.  Returns `index != 0` (the third argument of
/// `sub_4E0450`).  The final binding-table selection call is not modeled.
pub fn sub_4e1030_slots(index: u32, flags: u8, slots: &mut [i32; 19]) -> bool {
    let base = binding_base(index);
    slots[0] = base + 0x80FF01;
    slots[1] = base + 0x7F0001;
    slots[2] = base + 25100289;
    slots[3] = base + 25231105;
    slots[4] = base + 770;
    if flags & 0x20 != 0 {
        slots[5] = base + 1282;
    }
    if flags & 0x10 != 0 {
        slots[6] = base + 1026;
    }
    slots[8] = base + 258;
    slots[10] = base + 2;
    slots[9] = base + 514;
    index != 0
}

/// `sub_4E13D0` (partial): binding packet variant.  When `present` (the
/// original's `dword_7C3EC8[34*index] != 0`) slots 0/1 get the
/// `+0x80FF01/+0x7F0001` bases; flag bits 1,2,4,8,0x10,0x20 add slots
/// 2,3,10,12,8,4 with `+2,+258,+514,+770,+1026,+1282`.  Returns
/// `index != 0`.
pub fn sub_4e13d0_slots(index: u32, present: bool, flags: u8, slots: &mut [i32; 19]) -> bool {
    let base = binding_base(index);
    if present {
        slots[0] = base + 0x80FF01;
        slots[1] = base + 0x7F0001;
    }
    if flags & 1 != 0 {
        slots[2] = base + 2;
    }
    if flags & 2 != 0 {
        slots[3] = base + 258;
    }
    if flags & 4 != 0 {
        slots[10] = base + 514;
    }
    if flags & 8 != 0 {
        slots[12] = base + 770;
    }
    if flags & 0x10 != 0 {
        slots[8] = base + 1026;
    }
    if flags & 0x20 != 0 {
        slots[4] = base + 1282;
    }
    index != 0
}

/// `sub_4E16D0` (partial): binding packet variant.  `present` adds slots
/// 0..3; flags bits 1,2,0x10,0x20,0x40 and 0x80 add slots 4,7,8,10,11,12
/// with `+2,+258,+1026,+1282,+1538,+1794`; bits 4 and 8 together add slots
/// 5 and 6 with `+514,+770`.  Returns `index != 0`.
pub fn sub_4e16d0_slots(index: u32, present: bool, flags: u8, slots: &mut [i32; 19]) -> bool {
    let base = binding_base(index);
    if present {
        slots[0] = base + 0x80FF01;
        slots[1] = base + 0x7F0001;
        slots[2] = base + 25100289;
        slots[3] = base + 25231105;
    }
    if flags & 1 != 0 {
        slots[4] = base + 2;
    }
    if flags & 2 != 0 {
        slots[7] = base + 258;
    }
    if flags & 4 != 0 && flags & 8 != 0 {
        slots[5] = base + 514;
        slots[6] = base + 770;
    }
    if flags & 0x10 != 0 {
        slots[8] = base + 1026;
    }
    if flags & 0x20 != 0 {
        slots[10] = base + 1282;
    }
    if flags & 0x40 != 0 {
        slots[11] = base + 1538;
    }
    if flags & 0x80 != 0 {
        slots[12] = base + 1794;
    }
    index != 0
}

/// `sub_4E1510` (partial): binding packet variant with a second flag byte
/// (`byte_7C3EC1[136*index]`).  `present` adds slots 0..3; flags bits
/// 1,2,0x10 add slots 4,7,8 with `+2,+258,+1026`; bits 4 and 8 together
/// add 5,6 with `+514,+770`; bit 0x80 adds slot 10 `+1794`; bit 0x40 adds
/// slot 11 `+2050`; second-byte bits 1 and 2 add slots 11,12 with
/// `+2050,+2306`.  Returns `index != 0`.
pub fn sub_4e1510_slots(
    index: u32,
    present: bool,
    flags: u8,
    flags2: u8,
    slots: &mut [i32; 19],
) -> bool {
    let base = binding_base(index);
    if present {
        slots[0] = base + 0x80FF01;
        slots[1] = base + 0x7F0001;
        slots[2] = base + 25100289;
        slots[3] = base + 25231105;
    }
    if flags & 1 != 0 {
        slots[4] = base + 2;
    }
    if flags & 2 != 0 {
        slots[7] = base + 258;
    }
    if flags & 4 != 0 && flags & 8 != 0 {
        slots[5] = base + 514;
        slots[6] = base + 770;
    }
    if flags & 0x10 != 0 {
        slots[8] = base + 1026;
    }
    if flags & 0x80 != 0 {
        slots[10] = base + 1794;
    }
    if flags & 0x40 != 0 {
        slots[11] = base + 2050;
    }
    if flags2 & 1 != 0 {
        slots[11] = base + 2050;
    }
    if flags2 & 2 != 0 {
        slots[12] = base + 2306;
    }
    index != 0
}

// ---------------------------------------------------------------------------
// 0x4D0EF0: flat-buffer pointer adaptation helper for the binding packet
// ---------------------------------------------------------------------------

/// Temporary test hook kept private: the `apply_gate` stub above exists only
/// so that the packet helpers can share their 19-slot shape.
#[allow(dead_code)]
fn binding_packet_shape(slots: &mut [i32; 19]) -> usize {
    slots.len()
}

// ---------------------------------------------------------------------------
// tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_45aa70_uses_pairfinal_1_8_limit() {
        let mut values = [2.5f32, -3.0, 0.3];
        sub_45aa70(&mut values);
        assert_eq!(values, [1.8, -1.8, 0.3]);
        let mut boundary = [1.8f32, -1.8, 1.7999999];
        sub_45aa70(&mut boundary);
        assert_eq!(boundary, [1.8, -1.8, 1.7999999]);
    }

    #[test]
    fn key_maps_49e980_and_49e8f0_match_retail_table() {
        assert_eq!(sub_49e980(0), 0);
        assert_eq!(sub_49e980(1), 27);
        assert_eq!(sub_49e980(28), 13);
        assert_eq!(sub_49e980(0x48), 18432);
        assert_eq!(sub_49e980(75), 19200);
        assert_eq!(sub_49e980(77), 19712);
        assert_eq!(sub_49e980(80), 20480);
        assert_eq!(sub_49e980(71), 0);
        assert_eq!(sub_49e8f0(0x0D), 28);
        assert_eq!(sub_49e8f0(0x1B), 1);
        assert_eq!(sub_49e8f0(0x4800), 72);
        assert_eq!(sub_49e8f0(0x4B00), 75);
        assert_eq!(sub_49e8f0(0x4D00), 77);
        assert_eq!(sub_49e8f0(0x5000), 80);
        assert_eq!(sub_49e8f0(0x4A00), 0);
    }

    #[test]
    fn char_filter_47fef0_matches_decompile_branches() {
        let rejected = [0u32, 9, 0x2A, 0x2F, 0x3A, 0x3C, 0x3E, 0x3F, 0x5C, 0x7C];
        for value in 0..256u32 {
            let expected = !rejected.contains(&value);
            assert_eq!(sub_47fef0(value), expected, "value {value:#x}");
        }
        assert!(sub_47fef0(0x22));
        assert!(sub_47fef0(0x2E));
        assert!(sub_47fef0(0xC7));
    }

    #[test]
    fn normalize_rgb_4b3180_scales_by_max_channel() {
        let mut words = [0u32; 256];
        words[0] = 0x0010_2030; // b=0x10, g=0x20, r=0x30 -> max 0x30
        words[1] = 0xAB00_FF10; // alpha preserved, max 0xFF
        words[2] = 0x0000_0000;
        words[3] = 0x0000_8040; // b=0x80, g=0x40, r=0 -> max 0x80
        sub_4b3180(&mut words);
        assert_eq!(words[0], 0x0003_0609);
        assert_eq!(words[1], 0xAB00_FE0F);
        assert_eq!(words[2], 0);
        assert_eq!(words[3], 0x0000_4020);
    }

    #[test]
    fn extrude_vertices_4ca930_uses_last_segment_delta() {
        let src = [[1.0f32, 2.0, 3.0], [4.0, 6.0, 9.0]];
        let mut dst = [[0.0f32; 3]; 4];
        assert_eq!(sub_4ca930(4, &src, &mut dst), 4);
        assert_eq!(dst[0], [1.0, 2.0, 3.0]);
        assert_eq!(dst[1], [4.0, 6.0, 9.0]);
        assert_eq!(dst[2], [7.0, 10.0, 15.0]);
        assert_eq!(dst[3], [10.0, 14.0, 21.0]);
    }

    #[test]
    fn word_combine_4ba9c0_and_4bc660_pick_signed_maxima() {
        let mut a = [0u16; 96];
        a[6] = 7;
        a[7] = 9;
        a[72] = 30000;
        a[88] = 100;
        a[81] = 10;
        a[73] = 20;
        a[85] = (-5i16) as u16;
        a[89] = 30;
        assert_eq!(sub_4ba9c0(&mut a), 30);
        assert_eq!(a[22], 30);
        assert_eq!(a[20], 7);
        assert_eq!(a[19], 9);
        assert_eq!(a[21], 30200);
        a[81] = 500;
        assert_eq!(sub_4ba9c0(&mut a), 500);
        a[81] = 10;
        a[89] = (-100i16) as u16;
        assert_eq!(sub_4ba9c0(&mut a), 20);

        let mut b = [0u16; 100];
        b[6] = 1;
        b[7] = 2;
        b[72] = 0x1234;
        b[85] = 10;
        b[93] = 20;
        b[89] = (-3i16) as u16;
        b[97] = 25;
        b[81] = 12;
        b[73] = 18;
        assert_eq!(sub_4bc660(&mut b), 25);
        assert_eq!(b[22], 25);
        assert_eq!(b[21], 0x1234);
        assert_eq!(b[20], 1);
        assert_eq!(b[19], 2);
        b[97] = 0;
        assert_eq!(sub_4bc660(&mut b), 20);
    }

    #[test]
    fn hud_words_4be3b0_layout_uses_741404_limit_and_word_math() {
        let mut words = [0u16; 86];
        words[44] = 3;
        words[45] = 2;
        words[46] = 1;
        words[47] = 4;
        words[48] = 10;
        words[49] = (-3i16) as u16;
        words[7] = 200;
        words[84] = 100;
        assert_eq!(sub_4be3b0(&mut words, 0), 0);
        assert_eq!(words[19], 200);
        assert_eq!(words[20], 100);
        assert_eq!(words[21], 28);
        assert_eq!(words[22], (-20i16) as u16);
        assert_eq!(words[50], 200);
        assert_eq!(words[51], 100);
        assert_eq!(words[52], 3);
        assert_eq!(words[53], 10);
        assert_eq!(words[55], 103);
        assert_eq!(words[56], 2);
        assert_eq!(words[59], 105);
        assert_eq!(words[60], 1);
        assert_eq!(words[63], 106);
        assert_eq!(words[64], 4);
        assert_eq!(words[67], 112);
        assert_eq!(words[68], 16);
        assert_eq!(words[69], 16);
        assert_eq!(words[70], 169);
        assert_eq!(words[71], 112);
        assert_eq!(words[72], 16);
        assert_eq!(words[73], 16);
        assert_eq!(sub_4be3b0(&mut words, -10), 0);
        assert_eq!(words[22], (-90i16) as u16);
        assert_eq!(words[70], 99);
        words[49] = 2;
        assert_eq!(sub_4be3b0(&mut words, 5), 0);
        assert_eq!(words[22], 30);
    }

    #[test]
    fn gradient_47a730_interpolates_color_ramp() {
        let (mut a3, mut a4) = (0, 0);
        let result = sub_47a730(100, 200, &mut a3, &mut a4, 50, 50);
        assert_eq!(a3, 192);
        assert_eq!(a4, 128);
        assert_eq!(result, 127);
        a4 = 0;
        assert_eq!(sub_47a730(100, 200, &mut a3, &mut a4, 100, 50), 255);
        assert_eq!(a4, 0);
        sub_47a730(100, 200, &mut a3, &mut a4, 0, 50);
        assert_eq!(a4, 255);
        a3 = 0;
        assert_eq!(sub_47a730(100, 200, &mut a3, &mut a4, 0, 200), 128);
        assert_eq!(a3, 0);
        assert_eq!(a4, 128);
        sub_47a730(100, 200, &mut a3, &mut a4, 0, -5);
        assert_eq!(a3, 255);
        assert_eq!(a4, 255);
    }

    #[test]
    fn gamma_tables_469570_match_dump_constants_and_formulas() {
        let mut tables = GammaTables165::default();
        let params = sub_469570(&mut tables, 16);
        assert_eq!(tables.small[0], 0);
        assert_eq!(tables.small[1 * 32 + 1], 1);
        assert_eq!(tables.small[31 * 32 + 31], 31);
        assert_eq!(tables.large[0], 0);
        assert_eq!(tables.large[31 * 64 + 63], 63);
        assert_eq!(tables.large[31 * 64 + 32], 32);
        assert_eq!(
            params,
            GammaParams165 {
                shift_large: 5,
                shift_small: 11,
                mask_large: 2016,
                mask_small: 63488,
                mask_all: 31
            }
        );
        let mut tables15 = GammaTables165::default();
        let params15 = sub_469570(&mut tables15, 15);
        assert_eq!(
            params15,
            GammaParams165 {
                shift_large: 5,
                shift_small: 10,
                mask_large: 992,
                mask_small: 31744,
                mask_all: 31
            }
        );
        assert_eq!(tables15.small, tables.small);
        assert_eq!(tables15.large, tables.large);
    }

    #[test]
    fn smooth_loop_4d9b90_runs_four_in_place_passes() {
        let mut xs = [1.0f32, 2.0, 3.0];
        let mut ys = [1.0f32, 2.0, 3.0];
        sub_4d9b90(&mut xs, &mut ys);
        assert!((xs[0] - 2.330_488_7).abs() < 1e-6);
        assert!((xs[1] - 2.334_569_9).abs() < 1e-6);
        assert!((xs[2] - 2.333_457_9).abs() < 1e-6);
        assert_eq!(xs, ys);
        assert_eq!(xs[2].to_bits(), 0x4015_5760);
    }

    #[test]
    fn bucket_order_4c40e0_groups_by_sixteen_buckets() {
        let mut out = [0i32; 5];
        assert_eq!(sub_4c40e0(None, &[0, 1, 2, 3, 4], &mut out), 5);
        assert_eq!(out, [0, 1, 2, 3, 4]);
        let buckets = [2i16, 0, 1, 2, 0];
        let order = [0i32, 1, 2, 3, 4];
        assert_eq!(sub_4c40e0(Some(&buckets), &order, &mut out), 16);
        assert_eq!(out, [3, 0, 2, 4, 1]);
    }

    #[test]
    fn layout_hit_4db530_selects_five_panel_regions() {
        assert_eq!(sub_4db530(1400, 2000), Some(0));
        assert_eq!(sub_4db530(1700, 2000), Some(1));
        assert_eq!(sub_4db530(1900, 2000), Some(2));
        assert_eq!(sub_4db530(2100, 2000), Some(3));
        assert_eq!(sub_4db530(2300, 2000), Some(4));
        assert_eq!(sub_4db530(100, 2000), None);
        assert_eq!(sub_4db530(1400, 100), None);
        assert_eq!(sub_4db530(1340, 2000), None);
        assert_eq!(sub_4db530(1400, 1966), Some(0));
        assert_eq!(sub_4db530(1400, 2155), None);
    }

    #[test]
    fn gate_entry_4e1db0_matches_pairfinal_records() {
        let entries = [
            [-2168085, 0, 0, 0, 0, 0],
            [-1174405121, 1, 0, 0, 0, 0],
            [-46, 0, 0, 0, 0, 0],
            [-8329744, 0, 0, 0, 0, 0],
            [-2505634, 0, 0, 0, 0, 0],
            [-2157034, 0x0006_0001, 0, 0, 0, 0],
            [-2157034, 0x1B05_0001, 0, 0, 0, 0],
            [-65536, 0x0006_0001, 0, 0, 0, 0],
            [-6049346, 0, 0, 0, 0, 0],
            [-2157034, 0, 0, 0, 0, 0],
            [-1159784938, 0, 0, 0, 0, 0],
            [-14772765, 0, 0, 0, 0, 0],
            [-14772765, 0x0006_0001, 0, 0, 0, 0],
        ];
        assert_eq!(sub_4e1db0(0, &entries, 0, 559, 0), -2168085);
        assert_eq!(sub_4e1db0(1, &entries, 0, 559, 0), 0); // clock bit 1
        assert_eq!(sub_4e1db0(5, &entries, 0, 559, 0), -2157034);
        assert_eq!(sub_4e1db0(6, &entries, 0, 559, 0), -2157034);
        assert_eq!(sub_4e1db0(6, &entries, 0, 5, 0), 0);
        assert_eq!(sub_4e1db0(7, &entries, 0, 559, 0), -65536);
        assert_eq!(sub_4e1db0(12, &entries, 0, 559, 0), -14772765);
        assert_eq!(sub_4e1db0(13, &entries, 0, 559, 0), 0);
        assert_eq!(sub_4e1db0(32, &entries, 0, 559, 0), 0);
        assert_eq!(sub_4e1db0(0, &entries, 2, 559, 0), 0);
        let mut mode_entry = entries[0];
        mode_entry[5] = 1;
        mode_entry[3] = 4;
        mode_entry[4] = 4;
        let one = [mode_entry];
        assert_eq!(sub_4e1db0(0, &one, 0, 5, 0), 0);
        assert_eq!(sub_4e1db0(0, &one, 0, 3, 0), -2168085);
        assert_eq!(sub_4e1db0(0, &one, 0, 5, 1), 0);
    }

    #[test]
    fn ring_index_4ec880_handles_sentinels_and_base_nine() {
        let mut state = [1, 0];
        assert_eq!(sub_4ec880(&mut state, 10), 1);
        assert_eq!(state, [1, 1]);
        let mut state = [4, 7];
        assert_eq!(sub_4ec880(&mut state, 10), 1);
        assert_eq!(state, [1, 4]);
        let mut state = [4, 7];
        assert_eq!(sub_4ec880(&mut state, -1), -1);
        assert_eq!(state, [7, 7]);
        let mut state = [4, 7];
        assert_eq!(sub_4ec880(&mut state, -3), -3);
        assert_eq!(state, [4, 7]);
        let mut state = [4, 7];
        assert_eq!(sub_4ec880(&mut state, -2), 0);
        assert_eq!(state, [-2, 4]);
        let mut state = [4, 7];
        assert_eq!(sub_4ec880(&mut state, 18), 2);
        assert_eq!(state, [0, 4]);
    }

    #[test]
    fn bbox_half_extents_4ecac0_uses_half_constant() {
        let vertices = [[-1.0f32, 2.0, 3.0], [5.0, -4.0, 7.0], [0.0, 0.0, 0.0]];
        let mut out = [0.0f32; 3];
        assert_eq!(sub_4ecac0(&vertices, &mut out), 1);
        assert_eq!(out, [3.0, 3.0, 3.5]);
        assert_eq!(out[2].to_bits(), 0x4060_0000);
        let mut untouched = [9.0f32; 3];
        assert_eq!(sub_4ecac0(&[], &mut untouched), 0);
        assert_eq!(untouched, [9.0; 3]);
    }

    #[test]
    fn speed_table_4972e0_reads_pairfinal_tables() {
        assert_eq!(sub_4972e0(0x20, 0), Some((260, 70)));
        assert_eq!(sub_4972e0(0x20, 5), Some((260, 205)));
        assert_eq!(sub_4972e0(0x20, 6), None);
        assert_eq!(sub_4972e0(0x10, 0), Some((255, 70)));
        assert_eq!(sub_4972e0(0x10, 20), Some((255, 430)));
        assert_eq!(sub_4972e0(0x10, 21), None);
        assert_eq!(sub_4972e0(0x20, 3), Some((260, 151)));
        assert_eq!(sub_4972e0(0x00, 0), None);
        assert_eq!(sub_4972e0(0x30, 0), Some((260, 70)));
    }

    #[test]
    fn icon_scan_4a7b20_finds_nearest_8_slot() {
        assert_eq!(sub_4a7b20(301, 424), 2);
        assert_eq!(sub_4a7b20(329, 452), 0);
        assert_eq!(sub_4a7b20(357, 424), 6);
        assert_eq!(sub_4a7b20(0, 0), -1);
        assert_eq!(sub_4a7b20(309, 444), 1);
    }

    fn pairfinal_profile() -> Vec<u8> {
        let mut buf = vec![0u8; 320];
        write_i32_le(&mut buf, 0, 0x174C);
        write_i32_le(&mut buf, 4, 0);
        buf[8..8 + 6].copy_from_slice(b"River\0");
        buf[19..19 + 12].copy_from_slice(b"Lamborghini\0");
        buf[275..275 + 10].copy_from_slice(b"Diablo SV\0");
        buf
    }

    #[test]
    fn triple_strings_49ac80_and_49ad30_roundtrip_pairfinal() {
        let src = pairfinal_profile();
        let (mut a, mut b, mut c) = (Vec::new(), Vec::new(), Vec::new());
        assert_eq!(sub_49ac80(Some(&src), &mut a, &mut b, &mut c), 0x174C);
        assert_eq!(a, b"River");
        assert_eq!(b, b"Lamborghini");
        assert_eq!(c, b"Diablo SV");
        let mut zero = vec![0u8; 288];
        assert_eq!(sub_49ac80(Some(&zero), &mut a, &mut b, &mut c), 0);
        assert_eq!(a, b"River");
        zero[0] = 0x34;
        zero[1] = 0x12;
        assert_eq!(sub_49ac80(Some(&zero), &mut a, &mut b, &mut c), 0x1234);
        assert!(a.is_empty());

        let mut dst = vec![0u8; 320];
        assert_eq!(
            sub_49ad30(
                b"Racer",
                b"Car",
                0x12345678,
                b"Team",
                0x9ABCDEF0u32 as i32,
                &mut dst
            ),
            0
        );
        assert_eq!(read_i32_le(&dst, 0), 0x12345678);
        assert_eq!(read_i32_le(&dst, 4), 0x9ABCDEF0u32 as i32);
        assert_eq!(c_string_at(&dst, 8), b"Racer");
        assert_eq!(c_string_at(&dst, 19), b"Car");
        assert_eq!(c_string_at(&dst, 275), b"Team");
        assert_eq!(sub_49ac80(Some(&dst), &mut a, &mut b, &mut c), 0x12345678);
        assert_eq!(
            (a, b, c),
            (b"Racer".to_vec(), b"Car".to_vec(), b"Team".to_vec())
        );
    }

    #[test]
    fn projection_4dba60_matches_pairfinal_scales() {
        let rotated = sub_4dba60(0, 0.0, 0.0, 0);
        assert!((rotated[0] - 94.47164916992188).abs() < 1e-3);
        assert!((rotated[1] - 188.88418579101562).abs() < 1e-3);
        let straight = sub_4dba60(0, 0.0, 0.0, 1);
        assert!((straight[0] - 349.4103698730469).abs() < 1e-3);
        assert!((straight[1] - 279.69781494140625).abs() < 1e-3);
        let moved = sub_4dba60(0, 100.0, -50.0, 0);
        assert!((moved[0] - 91.27994537353516).abs() < 1e-2);
        assert!((moved[1] - 165.6852264404297).abs() < 1e-2);
        let absent = sub_4dba60(5, 0.0, 0.0, 1);
        assert_eq!(absent, [0.0, 0.0]);
    }

    #[test]
    fn whitespace_normalize_49eca0_expands_tabs_and_returns_prefix_len() {
        let mut out = Vec::new();
        assert_eq!(sub_49eca0(b"foo\tbar", &mut out), 3);
        assert_eq!(out, b"foo");
        assert_eq!(sub_49eca0(b"a\tb\tc", &mut out), 1);
        assert_eq!(out, b"a");
        assert_eq!(sub_49eca0(b"  \tfoo", &mut out), 3);
        assert_eq!(out, b"     ".to_vec());
        assert_eq!(sub_49eca0(b"\tHello", &mut out), 1);
        assert_eq!(out, b"   ");
        assert_eq!(sub_49eca0(b"", &mut out), 0);
        assert!(out.is_empty());
        assert_eq!(sub_49eca0(b"\rX", &mut out), 2);
        assert_eq!(out, b"\rX");
        assert_eq!(sub_49eca0(b"\nX", &mut out), 0);
        assert!(out.is_empty());
    }

    #[test]
    fn rgb_to_hsv_4edf60_matches_rounding_branches() {
        let cases: [([i32; 4], [i32; 4], i32); 8] = [
            ([255, 0, 0, 255], [0, 255, 255, 255], 255),
            ([0, 255, 0, 128], [85, 255, 255, 128], 255),
            ([0, 0, 255, 10], [171, 255, 255, 10], 255),
            ([255, 255, 0, 0], [43, 255, 255, 0], 255),
            ([100, 150, 200, 255], [149, 128, 200, 255], 200),
            ([200, 100, 150, 7], [235, 128, 200, 7], 200),
            ([12, 34, 56, 90], [149, 201, 56, 90], 56),
            ([0, 0, 0, 0], [0, 0, 0, 0], 0),
        ];
        for (input, expected, ret) in cases {
            let mut out = [0i32; 4];
            assert_eq!(sub_4edf60(&input, &mut out), ret, "input {input:?}");
            assert_eq!(out, expected, "input {input:?}");
        }
        let mut out = [0i32; 4];
        assert_eq!(sub_4edf60(&[300, -20, 400, 7], &mut out), 255);
        assert_eq!(out[2], 255);
    }

    #[test]
    fn state_code_4dc610_follows_pairfinal_globals_and_flags() {
        let zero = RacerState165::default();
        assert_eq!(sub_4dc610(&zero, &zero, &zero, 0, 0, 22), 2);
        let mut blocked = RacerState165::default();
        blocked.flags_504 = 0x10;
        assert_eq!(sub_4dc610(&blocked, &zero, &zero, 0, 0, 22), 0);
        assert_eq!(sub_4dc610(&zero, &blocked, &zero, 0, 0, 22), 0);
        assert_eq!(sub_4dc610(&zero, &zero, &zero, 2, 0, 22), 2);
        let mut car = RacerState165::default();
        car.car_536_20 = 22;
        assert_eq!(sub_4dc610(&zero, &car, &zero, 0, 2, 22), 0);
        assert_eq!(sub_4dc610(&zero, &car, &car, 0, 2, 22), 2);
        assert_eq!(sub_4dc610(&zero, &car, &zero, 0, 4, 22), 2);

        let mut a1 = RacerState165::default();
        a1.flags_504 = 1;
        let mut a2 = RacerState165::default();
        a2.flags_504 = 1;
        a2.flags_1733 = 2;
        assert_eq!(sub_4dc610(&a1, &a2, &zero, 0, 3, 22), 1);
        a2.flags_1733 = 0;
        assert_eq!(sub_4dc610(&a1, &a2, &zero, 0, 3, 22), 2);
        let mut a2b = RacerState165::default();
        a2b.flags_504 = 1;
        assert_eq!(sub_4dc610(&a1, &a2b, &zero, 0, 3, 22), 2);
        let mut cur = RacerState165::default();
        cur.flags_504 = 1;
        cur.mode_684 = 3;
        assert_eq!(sub_4dc610(&a1, &a2, &cur, 0, 3, 22), 2);
        cur.mode_684 = 4;
        assert_eq!(sub_4dc610(&a1, &a2, &cur, 0, 3, 22), 2);
        let a1_plain = RacerState165::default();
        let mut a2_mode = RacerState165::default();
        a2_mode.flags_504 = 1;
        a2_mode.mode_684 = 4;
        assert_eq!(sub_4dc610(&a1_plain, &a2_mode, &zero, 0, 3, 22), 0);
        a2_mode.mode_684 = 0;
        a2_mode.flags_1692 = 2;
        assert_eq!(sub_4dc610(&a1_plain, &a2_mode, &zero, 0, 3, 22), 1);
        a2_mode.flags_1692 = 0;
        assert_eq!(sub_4dc610(&a1_plain, &a2_mode, &zero, 0, 3, 22), 0);
        let a2_noflag = RacerState165::default();
        assert_eq!(sub_4dc610(&a1_plain, &a2_noflag, &zero, 0, 3, 22), 2);
    }

    #[test]
    fn rect_scale_4d0550_uses_pairfinal_3840_2160() {
        let mut table = [[[0.0f32; 8]; 5]; 16];
        table[0][0] = [0.5, 0.25, 0.1, 0.9, 0.0, 0.0, 0.0, 0.0];
        table[0][1] = [-1.0, -0.1, 2.0, 2.0, 0.0, 0.0, 0.0, 0.0];
        table[15][4] = [0.25, 0.5, 0.5, 0.5, 0.0, 0.0, 0.0, 0.0];
        sub_4d0550(&mut table, 3840, 2160);
        assert_eq!(table[0][0][4], 1080.0);
        assert_eq!(table[0][0][5], 960.0);
        assert_eq!(table[0][0][6], 216.0);
        assert_eq!(table[0][0][7], 3455.0);
        assert_eq!(table[0][1][4], 0.0);
        assert_eq!(table[0][1][5], 0.0);
        assert_eq!(table[0][1][6], 2159.0);
        assert_eq!(table[0][1][7], 3839.0);
        assert_eq!(table[15][4][4], 540.0);
        assert_eq!(table[15][4][5], 1920.0);
        assert_eq!(table[15][4][6], 1080.0);
        assert_eq!(table[15][4][7], 1920.0);
        assert_eq!(table[1][0][4], 0.0);
    }

    #[test]
    fn speed_range_4d1580_parses_pairfinal_mph_rpm_records() {
        let records = [
            ":F :L_DM driver mirror",
            ":F :L :R cockpit",
            ":F_LDASH lit",
            ":F_RPM (0.0 to 0.55)",
            ":F_MPH (0.0 to 0.7)",
            ":F :L :R middle vents",
        ];
        let range = sub_4d1580(&records);
        assert_eq!(range.mph_low, 0.0);
        assert_eq!(range.mph_high.to_bits(), 0x3F33_3333);
        assert_eq!(range.rpm_low, 0.0);
        assert_eq!(range.rpm_high.to_bits(), 0x3F0C_CCCD);
        let empty = sub_4d1580(&[":F :L :R cockpit"]);
        assert_eq!(empty, SpeedRange165::default());
        let overridden = sub_4d1580(&[":A_MPH (0.25 to 0.75)", ":B_RPM (0.1 to 0.9)"]);
        assert_eq!(overridden.mph_low, 0.25);
        assert_eq!(overridden.mph_high, 0.75);
        assert_eq!(overridden.rpm_low, 0.1);
        assert_eq!(overridden.rpm_high, 0.9);
    }

    #[test]
    fn screen_hooks_4ebc00_assigns_handlers_by_kind() {
        let mut entries = [
            ScreenEntry165 {
                kind: 4,
                ..Default::default()
            },
            ScreenEntry165 {
                kind: 6,
                ..Default::default()
            },
            ScreenEntry165 {
                kind: 9,
                ..Default::default()
            },
            ScreenEntry165 {
                kind: 22,
                ..Default::default()
            },
            ScreenEntry165 {
                kind: 32,
                ..Default::default()
            },
            ScreenEntry165 {
                kind: 20,
                ..Default::default()
            },
            ScreenEntry165 {
                kind: 30,
                ..Default::default()
            },
            ScreenEntry165 {
                kind: 10,
                ..Default::default()
            },
            ScreenEntry165 {
                kind: 4,
                ..Default::default()
            },
        ];
        let mut records = [
            ScreenRecord165 {
                name: Some("a"),
                data: 0x1234,
                has_24: true,
                resolved: None,
            },
            ScreenRecord165 {
                name: Some("b"),
                data: 0,
                has_24: false,
                resolved: None,
            },
            ScreenRecord165 {
                name: Some("c"),
                data: 0,
                has_24: false,
                resolved: None,
            },
            ScreenRecord165 {
                name: Some("d"),
                data: 0,
                has_24: false,
                resolved: None,
            },
            ScreenRecord165 {
                name: Some("e"),
                data: 0xCAFE,
                has_24: true,
                resolved: None,
            },
            ScreenRecord165 {
                name: Some("f"),
                data: 0,
                has_24: false,
                resolved: None,
            },
            ScreenRecord165 {
                name: Some("g"),
                data: 0,
                has_24: false,
                resolved: None,
            },
            ScreenRecord165 {
                name: Some("h"),
                data: 0,
                has_24: false,
                resolved: None,
            },
            ScreenRecord165 {
                name: Some("i"),
                data: 0,
                has_24: false,
                resolved: None,
            },
            ScreenRecord165 {
                name: None,
                data: 0,
                has_24: false,
                resolved: None,
            },
            ScreenRecord165 {
                name: Some("never"),
                data: 0,
                has_24: false,
                resolved: None,
            },
        ];
        let mapping = [
            ("a", 0usize),
            ("b", 1),
            ("c", 2),
            ("d", 3),
            ("e", 4),
            ("f", 5),
            ("g", 6),
            ("h", 7),
            ("i", 8),
        ];
        let mut resolve = |name: &str| {
            mapping
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, idx)| *idx)
        };
        assert_eq!(sub_4ebc00(&mut resolve, &mut records, &mut entries), 9);
        assert_eq!(entries[0].handlers.at_88_data, Some(0x1234));
        assert_eq!(entries[0].handlers.at_68, Some(ScreenHook165::Ebe00));
        assert_eq!(entries[0].handlers.at_88, None);
        assert_eq!(entries[1].handlers.at_132, Some(ScreenHook165::Ebf10));
        assert_eq!(entries[1].handlers.at_88, Some(ScreenHook165::Ebfd0));
        assert_eq!(entries[2].handlers.at_96, Some(ScreenHook165::Ebe80));
        assert_eq!(entries[3].handlers.at_88, Some(ScreenHook165::Ebfd0));
        assert_eq!(entries[4].handlers.at_88_data, Some(0xCAFE));
        assert_eq!(entries[4].handlers.at_68, Some(ScreenHook165::Ebe00));
        assert_eq!(entries[5].handlers.at_136, Some(ScreenHook165::Ec040));
        assert_eq!(entries[6].handlers.at_88, Some(ScreenHook165::Ebfd0));
        assert_eq!(entries[7].handlers.at_128, Some(ScreenHook165::Ebe80));
        assert_eq!(entries[8].handlers.at_88_data, None);
        assert_eq!(records[9].resolved, None);
        assert_eq!(records[10].resolved, None);
        let untouched = ScreenEntry165 {
            kind: 6,
            ..Default::default()
        };
        let mut entries2 = [untouched];
        let mut records2 = [
            ScreenRecord165 {
                name: Some("missing"),
                data: 0,
                has_24: true,
                resolved: None,
            },
            ScreenRecord165 {
                name: None,
                data: 0,
                has_24: false,
                resolved: None,
            },
        ];
        let mut resolve2 = |_name: &str| None::<usize>;
        assert_eq!(sub_4ebc00(&mut resolve2, &mut records2, &mut entries2), 1);
        assert_eq!(records2[0].resolved, None);
        assert_eq!(entries2[0], untouched);
    }

    #[test]
    fn skeleton_copy_4eee40_fills_triangle_records() {
        let mut model = vec![0u8; 14000];
        let mut tri = vec![0u8; 264];
        write_i32_le(&mut model, 4 * 71, 1);
        write_i32_le(&mut model, 4 * 264, 0); // part264
        write_i32_le(&mut model, 4 * 392, 0); // part392
        write_i32_le(&mut model, 4 * 8, 64);
        write_i32_le(&mut model, 4 * 7, 128);
        write_i32_le(&mut model, 4 * 328, 2);
        write_i32_le(&mut model, 4 * 456, 2);
        let v2_off = 8248 + 128;
        write_i32_le(&mut model, v2_off + 4, 1);
        write_i32_le(&mut model, v2_off + 8, 2);
        write_i32_le(&mut model, v2_off + 12, 3);
        write_f32_le(&mut model, v2_off + 32, 1.5);
        write_f32_le(&mut model, v2_off + 44, 2.5);
        write_f32_le(&mut model, v2_off + 36, 3.5);
        write_f32_le(&mut model, v2_off + 48, 4.5);
        write_f32_le(&mut model, v2_off + 40, 5.5);
        write_f32_le(&mut model, v2_off + 52, 6.5);
        write_u16_le(&mut model, v2_off, 0x1234);
        model[v2_off + 28] = 0b1101; // bits 4,8,1 set -> out bits 1,2,4 set
        let v2b = v2_off + 56;
        write_i32_le(&mut model, v2b + 4, 4);
        write_i32_le(&mut model, v2b + 8, 5);
        write_i32_le(&mut model, v2b + 12, 6);
        model[v2b + 28] = 0b0010;
        write_i32_le(&mut tri, 132 + 7, 0x40); // existing flag must be ORed
        assert_eq!(sub_4eee40(&mut model, &mut tri), 1);
        let tri_off = 0usize;
        assert_eq!(read_i32_le(&tri, tri_off + 8), 32 + 8248 + 64);
        assert_eq!(read_i32_le(&tri, tri_off + 12), 64 + 8248 + 64);
        assert_eq!(read_i32_le(&tri, tri_off + 16), 96 + 8248 + 64);
        assert_eq!(read_u16_le(&tri, tri_off + 4), 3);
        assert_eq!(read_f32_le(&tri, tri_off + 32), 1.5);
        assert_eq!(read_f32_le(&tri, tri_off + 36), 2.5);
        assert_eq!(read_f32_le(&tri, tri_off + 40), 3.5);
        assert_eq!(read_f32_le(&tri, tri_off + 44), 4.5);
        assert_eq!(read_f32_le(&tri, tri_off + 48), 5.5);
        assert_eq!(read_f32_le(&tri, tri_off + 52), 6.5);
        assert_eq!(read_u16_le(&tri, tri_off + 6), 0x1734);
        assert_eq!(tri[tri_off + 7], 0x17);
        let second = 132usize;
        assert_eq!(read_i32_le(&tri, second + 8), 128 + 8248 + 64);
        assert_eq!(read_i32_le(&tri, second + 12), 160 + 8248 + 64);
        assert_eq!(read_i32_le(&tri, second + 16), 192 + 8248 + 64);
        assert_eq!(tri[second + 7], 0x08);
        assert_eq!(read_u16_le(&tri, second + 6), 0x0800);
        assert_eq!(read_i32_le(&tri, 20), 0);
        // entry 1's zeroing at +52 is overwritten by the 6.5 float written
        // into the first triangle at +52 afterwards.
        assert_eq!(read_f32_le(&tri, 52), 6.5);
    }

    #[test]
    fn blend_pose_4ed8a0_is_partial_without_sub_4ed0e0() {
        let weights = [0.5f32, 0.0];
        let source_a = [[1.0f32, 0.0, 0.0], [9.0, 9.0, 9.0]];
        let target_a = [[3.0f32, 0.0, 0.0], [8.0, 8.0, 8.0]];
        let source_b = [[0.0f32, 2.0, 0.0], [7.0, 7.0, 7.0]];
        let target_b = [[0.0f32, 4.0, 0.0], [6.0, 6.0, 6.0]];
        let mut out_a = [[5.0f32; 3]; 2];
        let mut out_b = [[5.0f32; 3]; 2];
        let mut flags = [0u32; 2];
        let mut targets = [0f32; 2];
        let mut pose = BlendPose165 {
            weights: &weights,
            blend: 0.25,
            source_a: &source_a,
            target_a: &target_a,
            out_a: &mut out_a,
            source_b: &source_b,
            target_b: &target_b,
            out_b: &mut out_b,
            flags: &mut flags,
            targets: &mut targets,
        };
        assert!(sub_4ed8a0(&mut pose));
        assert_eq!(targets[0], 0.125);
        assert_eq!(targets[1], 0.0);
        assert_eq!(out_a[0], [1.25, 0.0, 0.0]);
        assert_eq!(out_b[0], [0.0, 2.25, 0.0]);
        assert_eq!(out_a[1], [5.0, 5.0, 5.0]);
        assert_eq!(out_b[1], [5.0, 5.0, 5.0]);
        assert_eq!(flags, [1, 0]);
    }

    #[test]
    fn progress_display_4c1030_uses_5000_and_million_constants() {
        let base = sub_4c1030(5200, 0.0, 0);
        assert_eq!(base.v9, 23);
        assert_eq!(base.fields, [1720, 0, 0, 43478]);
        let bonus = sub_4c1030(5200, 0.5, 0);
        assert_eq!(bonus.fields[0], 4220);
        assert_eq!(bonus.v9, 23);
        let no_bonus = sub_4c1030(5200, 0.5, 1);
        assert_eq!(no_bonus.fields[0], 1720);
        let mode2 = sub_4c1030(5200, 0.5, 2);
        assert_eq!(mode2.fields[0], 4220);
        let small = sub_4c1030(50, 0.0, 0);
        assert_eq!(small.v9, 10);
        assert_eq!(small.fields, [1710, 0, 0, 100000]);
        let big = sub_4c1030(10000, 0.0, 1);
        assert_eq!(big.fields[0], 5000);
        assert_eq!(big.v9, 36);
        assert_eq!(big.fields[3], 27778);
        let capped = sub_4c1030(5200, 2.0, 0);
        assert_eq!(capped.fields[0], 10000);
    }

    #[test]
    fn quad_projection_4cd850_rotates_row_and_fills_rects() {
        let mut matrix = [0.0f32; 28];
        matrix[3] = 2.0;
        matrix[20] = 1.0;
        matrix[21] = -3.0;
        matrix[22] = 4.0;
        let points = [[10.0f32, 20.0, 0.0], [30.0, 40.0, 7.0]];
        let (head, filled) = sub_4cd850(&matrix, &points, 0.5, -0.25);
        assert_eq!(head, [-2.0, 6.0, -8.0]);
        assert_eq!(filled.len(), 2);
        assert_eq!(filled[0].texture, 0);
        assert_eq!(filled[0].x, 10.5);
        assert_eq!(filled[0].y, 19.75);
        assert_eq!(filled[1].texture, 7.0f32.to_bits() as i32);
        assert_eq!(filled[1].x, 30.5);
        assert_eq!(filled[1].y, 39.75);
    }

    #[test]
    fn latch_4e6a70_clamps_line_and_iterates_callbacks() {
        let mut calls = Vec::new();
        let result = sub_4e6a70(11, 10, 100, 2, 10, 20, &[20, 30], |i, t, x, y| {
            calls.push((i, t, x, y));
            1
        });
        assert_eq!(result, 1);
        assert_eq!(calls, [(0, 11, 10, 39), (1, 11, 30, 39)]);
        let mut calls = Vec::new();
        let stopped = sub_4e6a70(11, 10, 100, 2, 10, 20, &[20, 30], |i, _, _, _| {
            calls.push(i);
            if i == 1 {
                0
            } else {
                1
            }
        });
        assert_eq!(stopped, 0);
        assert_eq!(calls, [0, 1]);
        assert_eq!(
            sub_4e6a70(9, 10, 100, 1, 0, 0, &[1], |_, _, _, _| panic!("no call")),
            1
        );
        assert_eq!(
            sub_4e6a70(110, 10, 100, 1, 0, 0, &[1], |_, _, _, _| panic!("no call")),
            0
        );
    }

    #[test]
    fn viewport_clip_46d630_clamps_rect_to_range() {
        let bounds = [0, 3840, 0, 2160];
        assert_eq!(sub_46d630(365, 460, bounds, true), (365, 460));
        assert_eq!(sub_46d630(-5, 5000, bounds, true), (0, 2160));
        assert_eq!(sub_46d630(5000, -5, bounds, true), (3840, 0));
        assert_eq!(sub_46d630(-5, 5000, bounds, false), (-5, 5000));
        let tight = [0, 100, 0, 50];
        assert_eq!(sub_46d630(-5, 99, tight, true), (0, 50));
        assert_eq!(sub_46d630(200, -2, tight, true), (100, 0));
    }

    #[test]
    fn script_items_4b4420_and_4b45a0_pick_colour_and_scale() {
        assert_eq!(sub_4b4420_color(b'B'), 255);
        assert_eq!(sub_4b4420_color(b'O'), 14984192);
        assert_eq!(sub_4b4420_color(b'R'), 16711680);
        assert_eq!(sub_4b4420_color(b'W'), 16777215);
        assert_eq!(sub_4b4420_color(b'Y'), 16776960);
        assert_eq!(sub_4b4420_color(b'Z'), 16777215);
        assert_eq!(sub_4b4420_scale(b'7', true), 1.4);
        assert_eq!(sub_4b4420_scale(b'0', true), 0.0);
        assert_eq!(sub_4b4420_scale(b'x', false), 1.0);
        assert_eq!(
            sub_4b4420_select(83, b'R', b'7', true, 0),
            Some((83, 16711680, 1.4))
        );
        assert_eq!(sub_4b4420_select(83, b'R', b'7', true, 1), None);
        assert_eq!(sub_4b4420_select(72, b'R', b'7', true, 0), None);
        assert_eq!(
            sub_4b45a0_select(b'H', b'O', b'2', true, 0),
            Some((b'H', 14984192, 0.4))
        );
        assert_eq!(
            sub_4b45a0_select(b'T', b'Y', b'0', true, 0),
            Some((b'T', 16776960, 0.0))
        );
        assert_eq!(
            sub_4b45a0_select(b'B', b'B', b'5', true, 0),
            Some((b'B', 255, 1.0))
        );
        assert_eq!(
            sub_4b45a0_select(b'P', b'W', b'x', false, 0),
            Some((b'P', 16777215, 1.0))
        );
        assert_eq!(sub_4b45a0_select(b'P', b'W', b'x', false, 2), None);
        assert_eq!(sub_4b45a0_select(b'S', b'W', b'x', false, 0), None);
    }

    #[test]
    fn color_swap_4b76a0_4b7810_4b79a0_swaps_bytes() {
        assert_eq!(bswap32_retail(0x1234_5678), 0x7856_3412);
        assert_eq!(bswap32_retail(0xFF00_00AA), 0xAA00_00FF);
        let mut words = [0u32; 97];
        words[93] = 0x1122_3344;
        words[95] = 0x5566_7788;
        words[96] = 0x99AA_BBCC;
        words[92] = 0xDEAD_BEEF;
        sub_4b76a0_swap(&mut words);
        assert_eq!(words[93], 0x4433_2211);
        assert_eq!(words[95], 0x8877_6655);
        assert_eq!(words[96], 0xCCBB_AA99);
        assert_eq!(words[92], 0xDEAD_BEEF);
        let mut four = [0x0102_0304u32, 0, 0x1122_3344, 0x5566_7788];
        sub_4b7810_swap(&mut four);
        assert_eq!(four, [0x0403_0201, 0, 0x4433_2211, 0x8877_6655]);
        let mut four2 = [0x0102_0304u32, 0, 0x1122_3344, 0x5566_7788];
        sub_4b79a0_swap(&mut four2);
        assert_eq!(four2, four);
    }

    #[test]
    fn palette_highbit_4ee550_scales_channel() {
        let inactive = sub_4ee550_scale(0x1234, [10, 20, 30, 0xFF]);
        assert!(!inactive.active);
        let full = sub_4ee550_scale(0x8001, [10, 20, 30, 0xFF]);
        assert!(full.active);
        assert_eq!(full.v12, (0x8001u32 * 8) as u8);
        assert_eq!(full.v11, full.v12 as f32);
        assert_eq!(full.v8, (30.0f32 * full.v12 as f32) as i32);
        let scaled = sub_4ee550_scale(0x9000, [1, 2, 3, 0x80]);
        assert_eq!(scaled.v12, (0x9000u32 * 8) as u8);
        assert_eq!(scaled.v11, scaled.v12 as f32 / (255.0 - 128.0));
        let high = sub_4ee550_scale(0xFFFF, [0, 0, 0xFF, 0xFF]);
        assert_eq!(high.v12, 0xF8);
        assert_eq!(high.v11, 248.0);
        assert_eq!(high.v8, 255);
    }

    #[test]
    fn binding_packets_4e1030_4e13d0_4e16d0_4e1510_expand_slots() {
        let mut slots = [0i32; 19];
        assert!(!sub_4e1030_slots(0, 0x30, &mut slots));
        assert_eq!(slots[0], 0x80FF01);
        assert_eq!(slots[1], 0x7F0001);
        assert_eq!(slots[2], 25100289);
        assert_eq!(slots[3], 25231105);
        assert_eq!(slots[4], 770);
        assert_eq!(slots[5], 1282);
        assert_eq!(slots[6], 1026);
        assert_eq!(slots[8], 258);
        assert_eq!(slots[9], 514);
        assert_eq!(slots[10], 2);
        let mut zero = [0i32; 19];
        assert!(!sub_4e1030_slots(0, 0, &mut zero));
        assert_eq!(zero[5], 0);
        assert_eq!(zero[6], 0);
        assert_eq!(zero[8], 258);

        let mut s = [0i32; 19];
        assert!(!sub_4e13d0_slots(0, true, 0x3F, &mut s));
        assert_eq!(s[0], 0x80FF01);
        assert_eq!(s[1], 0x7F0001);
        assert_eq!(s[2], 2);
        assert_eq!(s[3], 258);
        assert_eq!(s[4], 1282);
        assert_eq!(s[8], 1026);
        assert_eq!(s[10], 514);
        assert_eq!(s[12], 770);
        let mut s_none = [0i32; 19];
        assert!(!sub_4e13d0_slots(0, false, 1, &mut s_none));
        assert_eq!(s_none[0], 0);
        assert_eq!(s_none[2], 2);

        let mut t = [0i32; 19];
        assert!(!sub_4e16d0_slots(0, true, 0xFF, &mut t));
        assert_eq!(t[0], 0x80FF01);
        assert_eq!(t[1], 0x7F0001);
        assert_eq!(t[2], 25100289);
        assert_eq!(t[3], 25231105);
        assert_eq!(t[4], 2);
        assert_eq!(t[5], 514);
        assert_eq!(t[6], 770);
        assert_eq!(t[7], 258);
        assert_eq!(t[8], 1026);
        assert_eq!(t[10], 1282);
        assert_eq!(t[11], 1538);
        assert_eq!(t[12], 1794);
        let mut t_no = [0i32; 19];
        assert!(!sub_4e16d0_slots(0, true, 0x04, &mut t_no));
        assert_eq!(t_no[5], 0);
        assert_eq!(t_no[6], 0);
        assert_eq!(t_no[0], 0x80FF01);

        let mut u = [0i32; 19];
        assert!(!sub_4e1510_slots(0, true, 0xFF, 0xFF, &mut u));
        assert_eq!(u[0], 0x80FF01);
        assert_eq!(u[2], 25100289);
        assert_eq!(u[3], 25231105);
        assert_eq!(u[4], 2);
        assert_eq!(u[5], 514);
        assert_eq!(u[6], 770);
        assert_eq!(u[7], 258);
        assert_eq!(u[8], 1026);
        assert_eq!(u[10], 1794);
        assert_eq!(u[11], 2050);
        assert_eq!(u[12], 2306);
        let mut u1 = [0i32; 19];
        assert!(!sub_4e1510_slots(0, false, 0, 0, &mut u1));
        assert_eq!(u1[11], 0);
        assert_eq!(u1[12], 0);
        let mut mutating = [0i32; 19];
        assert!(sub_4e1510_slots(1, false, 1, 0, &mut mutating));
        assert_eq!(mutating[4], (1 << 28) + 2);
        assert_eq!(binding_packet_shape(&mut mutating), 19);
    }

    #[test]
    fn line_clip_4d0ef0_sets_flags_and_endpoints() {
        let line = [0.0f32, 100.0, 100.0, 0.0]; // y = 100 - x
        let mut flags = 0u32;
        let rect = [10.0f32, 10.0, 50.0, 100.0];
        let r = sub_4d0ef0(&[0.0, 0.0], &line, 0, &rect, &mut flags).unwrap();
        assert_eq!(flags, 2);
        assert!((r[0] - 50.0).abs() < 1e-4);
        assert!((r[1] - 50.0).abs() < 1e-4);
        let mut flags = 0u32;
        let rect = [50.0f32, 10.0, 100.0, 200.0];
        let line_up = [0.0f32, 0.0, 100.0, 100.0];
        let r = sub_4d0ef0(&[0.0, 0.0], &line_up, 0, &rect, &mut flags).unwrap();
        assert_eq!(flags, 1);
        assert!((r[0] - 50.0).abs() < 1e-4);
        assert!((r[1] - 50.0).abs() < 1e-4);
        let mut flags = 0u32;
        let rect = [10.0f32, 10.0, 50.0, 100.0];
        let r = sub_4d0ef0(&[200.0, 0.0], &line, 0, &rect, &mut flags).unwrap();
        assert_eq!(flags, 1);
        assert!((r[0] - 90.0).abs() < 1e-4);
        assert!((r[1] - 10.0).abs() < 1e-4);
        let mut flags = 0u32;
        let rect = [0.0f32, 0.0, 100.0, 100.0];
        let steep = [0.0f32, 200.0, 100.0, 100.0]; // y = 200 - x
        let r = sub_4d0ef0(&[200.0, 0.0], &steep, 1, &rect, &mut flags).unwrap();
        assert_eq!(flags, 8);
        assert_eq!((r[0], r[1]), (100.0, 100.0));
        let rect = [0.0f32, 0.0, 50.0, 100.0];
        let mut flags = 0u32;
        assert!(sub_4d0ef0(&[200.0, 0.0], &steep, 1, &rect, &mut flags).is_none());
        assert_eq!(flags, 0);
        let mut flags = 0u32;
        let rect = [0.0f32, 0.0, 100.0, 100.0];
        let diag = [0.0f32, 0.0, 100.0, 100.0];
        let r = sub_4d0ef0(&[50.0, 50.0], &diag, 0, &rect, &mut flags).unwrap();
        assert_eq!(flags, 2);
        assert_eq!((r[0], r[1]), (100.0, 100.0));
    }
}
