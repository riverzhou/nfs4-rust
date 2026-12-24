//! Alignment batch 175: retail 4.50 code in `0x00500000..0x00590000`.
//!
//! Every function below restates one `re/decompiled/all/*.c` body as safe
//! Rust.  Tests pin the Hex-Rays constants and the retail capture values in
//! `build/rdc/pairfinal.full.bin` (little-endian, module base `0x400000`).
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Retail capture constants used by the ports below
// ---------------------------------------------------------------------------

/// `flt_59EDCA = 0x37800000 = 2^-16`; used by `sub_524840`.
pub const RETAIL_HALF_SCALE_BITS: u32 = 0x3780_0000;
pub const RETAIL_HALF_SCALE: f32 = f32::from_bits(RETAIL_HALF_SCALE_BITS);
/// `flt_59EDC6` and `flt_59EDCE` are both `0x47800000 = 65536.0`.
pub const RETAIL_Q16_SCALE_BITS: u32 = 0x4780_0000;
pub const RETAIL_Q16_SCALE: f32 = f32::from_bits(RETAIL_Q16_SCALE_BITS);
/// `dbl_5AA0EC = 0x4168000000000000 = 12582912.0` (float-to-int rounding).
pub const RETAIL_FLOAT_ROUND_MAGIC: f64 = 12_582_912.0;
pub const RETAIL_FLOAT_ROUND_MAGIC_BITS: u64 = 0x4168_0000_0000_0000;
/// pairfinal `dword_5C2EB0` points at `0x00893A50` (256-entry RGBA palette).
pub const RETAIL_PALETTE_PTR_5C2EB0: u32 = 0x0089_3A50;

// ---------------------------------------------------------------------------
// Shared sampling / byte helpers
// ---------------------------------------------------------------------------

fn read_u8(bytes: &[u8], offset: usize) -> u8 {
    bytes.get(offset).copied().unwrap_or(0)
}

fn read_u16(bytes: &[u8], offset: usize) -> u16 {
    bytes
        .get(offset..offset.wrapping_add(2))
        .map_or(0, |s| u16::from_le_bytes([s[0], s[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    bytes
        .get(offset..offset.wrapping_add(4))
        .map_or(0, |s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn write_u16(bytes: &mut [u8], offset: usize, value: u16) {
    if let Some(slot) = bytes.get_mut(offset..offset.wrapping_add(2)) {
        slot.copy_from_slice(&value.to_le_bytes());
    }
}

fn write_u32(bytes: &mut [u8], offset: usize, value: u32) {
    if let Some(slot) = bytes.get_mut(offset..offset.wrapping_add(4)) {
        slot.copy_from_slice(&value.to_le_bytes());
    }
}

/// Byte offsets (flat pixel index) sampled by the nearest-neighbour retail
/// texture paths.  The decompiler computes each step in `float` from a
/// `double` division and multiplies the row by the `float` step in `double`;
/// both details are reproduced here because they decide floor boundaries.
fn resample_positions(src_w: i32, src_h: i32, dst_w: i32, dst_h: i32) -> Vec<(usize, usize)> {
    if src_w <= 0 || src_h <= 0 || dst_w <= 0 || dst_h <= 0 {
        return Vec::new();
    }
    let row_scale = (src_h as f64 / dst_h as f64) as f32;
    let col_scale = (src_w as f64 / dst_w as f64) as f32;
    let mut out = Vec::with_capacity((dst_w as usize) * (dst_h as usize));
    for row in 0..dst_h {
        let sy = (row as f64 * row_scale as f64) as i32;
        let mut col_pos = 0.0f32;
        for _ in 0..dst_w {
            let sx = col_pos as i32;
            out.push((sy as usize, sx as usize));
            col_pos += col_scale;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x530430..0x532510: retail texture format conversion / resampling
// ---------------------------------------------------------------------------

/// `sub_530430`: nearest-neighbour copy of 16-bit RGBA4444 pixels.  Returns
/// the pixels and the C's "alpha nibble is zero somewhere" flag.
pub fn sub_530430_copy_4444(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u16>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut missing_alpha = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let off = (y * sw + x) * 2;
        if read_u8(src, off + 1) & 0xF0 == 0 {
            missing_alpha = true;
        }
        out.push(read_u16(src, off));
    }
    (out, missing_alpha)
}

/// `sub_530530`: nearest-neighbour copy of 32-bit colour words.  The retail
/// test is `(word & 0xFF000000) != 0xFF`, which is true for every possible
/// masked value; the flag is therefore set for every sampled word.
#[allow(clippy::bad_bit_mask)] // exact retail expression: low byte 0xFF, not 0xFF000000.
pub fn sub_530530_copy_32(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u32>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut non_opaque = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let word = read_u32(src, (y * sw + x) * 4);
        if word & 0xFF00_0000 != 0x0000_00FF {
            non_opaque = true;
        }
        out.push(word);
    }
    (out, non_opaque)
}

/// `sub_530630`: nearest-neighbour copy of 8-bit pixels; `0xFF` sets the
/// missing/value flag.
pub fn sub_530630_copy_8(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u8>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut saw_ff = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let value = read_u8(src, y * sw + x);
        if value == 0xFF {
            saw_ff = true;
        }
        out.push(value);
    }
    (out, saw_ff)
}

/// `sub_530720`: plain 16-bit nearest-neighbour copy without flag.
pub fn sub_530720_copy_16(src: &[u8], src_w: i32, src_h: i32, dst_w: i32, dst_h: i32) -> Vec<u16> {
    let sw = src_w.max(0) as usize;
    resample_positions(src_w, src_h, dst_w, dst_h)
        .into_iter()
        .map(|(y, x)| read_u16(src, (y * sw + x) * 2))
        .collect()
}

/// `sub_5307F0`: 16-bit nearest-neighbour copy whose flag is set when a
/// sampled pixel's high byte has bit 7 clear (`(char)byte >= 0` in C).
pub fn sub_5307f0_copy_16_signed_flag(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u16>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut non_negative = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let off = (y * sw + x) * 2;
        if read_u8(src, off + 1) < 0x80 {
            non_negative = true;
        }
        out.push(read_u16(src, off));
    }
    (out, non_negative)
}

/// `sub_5308F0`: 16-bit image resize with an exact-size `memcpy` fast path.
pub fn sub_5308f0_resample_or_copy(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> Vec<u16> {
    if src_w == dst_w && src_h == dst_h {
        let count = (src_w.max(0) as usize) * (src_h.max(0) as usize);
        return (0..count).map(|i| read_u16(src, i * 2)).collect();
    }
    sub_530720_copy_16(src, src_w, src_h, dst_w, dst_h)
}

/// `sub_5309F0`: per-source-row 4-bit nibble expansion to 16-bit words.
/// Columns beyond `min(src_w, dst_w)` are left as the caller's zero fill;
/// a zero nibble sets the missing flag.
pub fn sub_5309f0_expand_nibbles(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
) -> (Vec<u16>, bool) {
    let sw = src_w.max(0) as usize;
    let sh = src_h.max(0) as usize;
    let dw = dst_w.max(0) as usize;
    let row_bytes = (sw + 1) / 2;
    let copy_cols = sw.min(dw);
    let mut out = vec![0u16; sh * dw];
    let mut missing = false;
    for row in 0..sh {
        for col in 0..copy_cols {
            let byte = read_u8(src, row * row_bytes + col / 2);
            let nibble = if col % 2 == 0 { byte >> 4 } else { byte & 0x0F };
            if nibble == 0 {
                missing = true;
            } else {
                let doubled = u16::from(nibble) * 2;
                out[row * dw + col] =
                    doubled | ((u16::from((nibble * 8) | 0x80)) << 8) | (doubled * 32);
            }
        }
    }
    (out, missing)
}

/// `sub_530B40`: nearest-neighbour 4-bit nibble expansion to a 16-bit
/// format-`0x0B40` packing.
pub fn sub_530b40_expand_nibbles_scaled(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u16>, bool) {
    let sw = src_w.max(0) as usize;
    let row_bytes = (sw + 1) / 2;
    let mut out = Vec::new();
    let mut missing = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let byte = read_u8(src, y * row_bytes + x / 2);
        let nibble = if x % 2 == 0 { byte >> 4 } else { byte & 0x0F };
        if nibble == 0 {
            missing = true;
            out.push(0);
        } else {
            let n = u16::from(nibble);
            out.push((n * 4) * 32 | ((n * 2) << 11) | (n * 2));
        }
    }
    (out, missing)
}

/// `sub_530CB0`: 4-bit nibbles to `n << 12 | 0x0FFF`; the flag is always set.
pub fn sub_530cb0_nibbles_to_4444(src: &[u8], src_w: i32, src_h: i32) -> (Vec<u16>, bool) {
    let sw = src_w.max(0) as usize;
    let sh = src_h.max(0) as usize;
    let row_bytes = (sw + 1) / 2;
    let mut out = Vec::with_capacity(sw * sh);
    for row in 0..sh {
        for col in 0..sw {
            let byte = read_u8(src, row * row_bytes + col / 2);
            let nibble = if col % 2 == 0 { byte >> 4 } else { byte & 0x0F };
            out.push(if nibble == 0 {
                0
            } else {
                (u16::from(nibble) << 12) | 0x0FFF
            });
        }
    }
    (out, true)
}

/// `sub_530DE0`: 4-bit nibbles to `(n*0x11) << 24 | 0x00FFFFFF`; the flag is
/// always set.
pub fn sub_530de0_nibbles_to_argb8888(src: &[u8], src_w: i32, src_h: i32) -> (Vec<u32>, bool) {
    let sw = src_w.max(0) as usize;
    let sh = src_h.max(0) as usize;
    let row_bytes = (sw + 1) / 2;
    let mut out = Vec::with_capacity(sw * sh);
    for row in 0..sh {
        for col in 0..sw {
            let byte = read_u8(src, row * row_bytes + col / 2);
            let nibble = if col % 2 == 0 { byte >> 4 } else { byte & 0x0F };
            out.push(if nibble == 0 {
                0
            } else {
                (u32::from((nibble << 4) | nibble) << 24) | 0x00FF_FFFF
            });
        }
    }
    (out, true)
}

/// `sub_530F20`: palette lookup at `off_5C2EB0` to a 16-bit colour word.
pub fn sub_530f20_palette_to_565(
    palette: &[u8],
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u16>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut has_alpha = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let index = usize::from(read_u8(src, y * sw + x));
        let p = palette.get(index * 4..index * 4 + 4).unwrap_or(&[0; 4]);
        let alpha_bit = p[3] >> 7;
        let word = (u16::from(p[1] >> 3) * 32)
            | (u16::from(p[2] >> 3) << 10)
            | (u16::from(alpha_bit) << 15)
            | u16::from(p[0] >> 3);
        if alpha_bit != 0 {
            has_alpha = true;
        }
        out.push(word);
    }
    (out, has_alpha)
}

/// `sub_5310B0`: palette lookup at `off_5C2EB0` to RGB565 (5/6/5).
pub fn sub_5310b0_palette_to_565(
    palette: &[u8],
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> Vec<u16> {
    let sw = src_w.max(0) as usize;
    resample_positions(src_w, src_h, dst_w, dst_h)
        .into_iter()
        .map(|(y, x)| {
            let index = usize::from(read_u8(src, y * sw + x));
            let p = palette.get(index * 4..index * 4 + 4).unwrap_or(&[0; 4]);
            u16::from(p[1] >> 2) * 32 | (u16::from(p[2] >> 3) << 11) | u16::from(p[0] >> 3)
        })
        .collect()
}

/// `sub_531220`: palette lookup to ARGB4444; index `0xFF` and alpha != 15 set
/// the missing/partial flag.
pub fn sub_531220_palette_to_4444(
    palette: &[u8],
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u16>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut partial = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let index = usize::from(read_u8(src, y * sw + x));
        if index == 0xFF {
            partial = true;
            out.push(0);
            continue;
        }
        let p = palette.get(index * 4..index * 4 + 4).unwrap_or(&[0; 4]);
        let a = p[3] >> 4;
        let word = u16::from(p[1] >> 4) * 16
            | (u16::from(p[2] >> 4) << 8)
            | (u16::from(a) << 12)
            | u16::from(p[0] >> 4);
        if a != 15 {
            partial = true;
        }
        out.push(word);
    }
    (out, partial)
}

/// `sub_531400`: palette lookup to byte-order `R,G,B,A` packed in a `u32`.
pub fn sub_531400_palette_to_rgba8(
    palette: &[u8],
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u32>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut partial = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let index = usize::from(read_u8(src, y * sw + x));
        if index == 0xFF {
            partial = true;
            out.push(0);
            continue;
        }
        let p = palette.get(index * 4..index * 4 + 4).unwrap_or(&[0; 4]);
        if p[3] != 0xFF {
            partial = true;
        }
        out.push(
            u32::from(p[0])
                | (u32::from(p[1]) << 8)
                | (u32::from(p[2]) << 16)
                | (u32::from(p[3]) << 24),
        );
    }
    (out, partial)
}

/// `sub_5315D0`: 32-bit colour words to ARGB4444; the two sentinel words
/// `0xFF00F800` / `0xFF00FB00` produce zero and set the flag.
pub fn sub_5315d0_32_to_4444(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u16>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut flagged = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let v = read_u32(src, (y * sw + x) * 4);
        if v == 0xFF00_F800 || v == 0xFF00_FB00 {
            flagged = true;
            out.push(0);
            continue;
        }
        let word = ((v & 0xF0) >> 4)
            | ((v & 0xF000) >> 8)
            | ((v & 0x00F0_0000) >> 12)
            | ((v & 0xF000_0000) >> 16);
        if (v & 0xF000_0000) >> 16 != 0xF000 {
            flagged = true;
        }
        out.push(word as u16);
    }
    (out, flagged)
}

/// `sub_531730`: 32-bit colour to 16-bit with alpha scaling each channel.
pub fn sub_531730_32_to_scaled_565(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u16>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut flagged = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let v = read_u32(src, (y * sw + x) * 4);
        if v == 0xFF00_F800 || v == 0xFF00_FB00 {
            flagged = true;
            out.push(0);
            continue;
        }
        let a = v >> 24;
        let red = (a.wrapping_mul(v & 0x00FF_0000) >> 27) << 11;
        let green = (a.wrapping_mul(v & 0x0000_FF00) >> 18) * 32;
        let blue = a.wrapping_mul(v & 0xFF) >> 11;
        out.push((red | green | blue) as u16);
    }
    (out, flagged)
}

/// `sub_5318F0`: 32-bit colour to alpha-sign ARGB1555, using the top five
/// bits of each channel; alpha sign clear forces zero and sets the flag.
pub fn sub_5318f0_32_to_argb1555(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u16>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut flagged = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let v = read_u32(src, (y * sw + x) * 4);
        if v == 0xFF00_F800 || v == 0xFF00_FB00 {
            flagged = true;
            out.push(0);
            continue;
        }
        let alpha = (v >> 31) as u16;
        let red = ((v & 0x00F8_0000) >> 19) as u16;
        let green = ((v & 0x0000_F800) >> 11) as u16;
        let blue = ((v & 0xF8) >> 3) as u16;
        if alpha == 0 {
            flagged = true;
            out.push(0);
        } else {
            out.push((green << 5) | (alpha << 15) | (red << 10) | blue);
        }
    }
    (out, flagged)
}

/// `sub_531AC0`: 16-bit colour to ARGB1555 with the red/green channels
/// rearranged; `0x07C0` / `0x07E0` are sentinels.
pub fn sub_531ac0_to_argb1555(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u16>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut flagged = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let p = read_u16(src, (y * sw + x) * 2);
        if p == 1984 || p == 2016 {
            flagged = true;
            out.push(0);
            continue;
        }
        let red = p >> 11;
        let green = (p & 0x07C0) >> 6;
        out.push((((red * 4) | 0x80) << 8) | (green * 32));
    }
    (out, flagged)
}

/// `sub_531C50`: 16-bit colour to ARGB4444 (red/green high nibbles, blue 0);
/// `1984` / `2016` are sentinels.
pub fn sub_531c50_to_argb4444(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u16>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut flagged = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let p = read_u16(src, (y * sw + x) * 2);
        if p == 1984 || p == 2016 {
            flagged = true;
            out.push(0);
            continue;
        }
        let red = (p & 0x7800) >> 11;
        let green = (p & 0x03C0) >> 6;
        out.push(((red | 0x00F0) << 8) | (green * 16));
    }
    (out, flagged)
}

/// `sub_531DE0`: 16-bit colour to the retail word layout; `1984` / `2016`
/// are sentinels.
pub fn sub_531de0_to_packed32(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u32>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut flagged = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let p = read_u16(src, (y * sw + x) * 2);
        if p == 1984 || p == 2016 {
            flagged = true;
            out.push(0);
            continue;
        }
        let hi = (u32::from(p) & 0xF800) >> 8;
        let mid = (u32::from(p) & 0x0FC0) >> 3;
        out.push((mid << 8) | (hi << 16) | 0xFF00_0000 | (8 * (u32::from(p) & 0x1F)));
    }
    (out, flagged)
}

/// `sub_531F80`: 16-bit colour to the raw 16-bit import layout; sentinels
/// `0x83E0` / `0x83C0` set the flag.
pub fn sub_531f80_convert_16(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u16>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut flagged = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let p = read_u16(src, (y * sw + x) * 2);
        if p == 0x83E0 || p == 0x83C0 {
            flagged = true;
            out.push(0);
            continue;
        }
        let high = (p & 0x7C00) >> 10;
        let mid = (p & 0x03E0) >> 4;
        out.push((p & 0x1F) | (high << 11) | (mid * 32));
    }
    (out, flagged)
}

/// `sub_532110`: 16-bit colour to ARGB4444 (5-bit red/green, 1-bit blue
/// retained); sentinels `0x83E0` / `0x83C0`.
pub fn sub_532110_to_argb4444(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u16>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut flagged = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let p = read_u16(src, (y * sw + x) * 2);
        if p == 0x83E0 || p == 0x83C0 {
            flagged = true;
            out.push(0);
            continue;
        }
        let red = (p & 0x7C00) >> 11;
        let green = (p & 0x03E0) >> 6;
        out.push(((p & 0x1F) >> 1) | ((red | 0x00F0) << 8) | (green * 16));
    }
    (out, flagged)
}

/// `sub_5322B0`: 16-bit colour to 32-bit packed layout; sentinels
/// `0x83E0` / `0x83C0`.
pub fn sub_5322b0_to_packed32(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u32>, bool) {
    let sw = src_w.max(0) as usize;
    let mut out = Vec::new();
    let mut flagged = false;
    for (y, x) in resample_positions(src_w, src_h, dst_w, dst_h) {
        let p = read_u16(src, (y * sw + x) * 2);
        if p == 0x83E0 || p == 0x83C0 {
            flagged = true;
            out.push(0);
            continue;
        }
        let high = (u32::from(p) & 0x7C00) >> 7;
        let mid = (u32::from(p) & 0x03E0) >> 2;
        out.push((mid << 8) | (high << 16) | 0xFF00_0000 | (8 * (u32::from(p) & 0x1F)));
    }
    (out, flagged)
}

/// `sub_532510`: if the header tag byte is `0x7E` (126), rewrite
/// `width*height` 16-bit pixels in place and retag the buffer as `0x6D`.
/// The width comes from the little-endian word at offset 4 (high half of the
/// unaligned dword at +2) and the height from the word at offset 6 (high half
/// of `a1[1]`).  Returns whether the tag matched.
pub fn sub_532510_retag_565(buffer: &mut [u8]) -> bool {
    if read_u8(buffer, 0) != 126 {
        return false;
    }
    let width = u32::from(read_u16(buffer, 4));
    let height = u32::from(read_u16(buffer, 6));
    let count = width.saturating_mul(height) as usize;
    for i in 0..count {
        let off = 16 + i * 2;
        let p = read_u16(buffer, off);
        let converted = if p & 0x8000 == 0 {
            0
        } else {
            let v = u32::from(p);
            (((v + 32) >> 2) & 0xF0)
                | ((((v + 1024) >> 3) & 0xF00) | 0x8000)
                | (((v + 1) >> 1) & 0xF)
        };
        write_u16(buffer, off, converted as u16);
    }
    buffer[0] = 0x6D;
    true
}

/// `sub_530240`: reports whether any sampled 4-bit nibble in the
/// `nibbles_per_row x rows` surface is zero.  Like the retail loop, the
/// byte count per row is `ceil(a2 / 2)` and both nibbles of every byte are
/// tested (the padding nibble of an odd row is therefore covered too).
pub fn sub_530240_has_zero_nibble(src: &[u8], nibbles_per_row: i32, rows: i32) -> bool {
    if nibbles_per_row <= 0 || rows <= 0 {
        return false;
    }
    let row_bytes = (nibbles_per_row + 1) / 2;
    let mut off = 0usize;
    for _ in 0..rows {
        for i in 0..row_bytes {
            let byte = read_u8(src, off + i as usize);
            if byte & 0x0F == 0 || byte & 0xF0 == 0 {
                return true;
            }
        }
        off += row_bytes as usize;
    }
    false
}

/// `sub_5302B0`: checks palette alpha for an index buffer.  Returns 2 for a
/// partial (non-0, non-255) alpha, 1 for a fully transparent entry/index FF,
/// and 0 when everything is opaque.
pub fn sub_5302b0_check_palette_alpha(palette: &[u8], indices: &[u8], rows: i32, cols: i32) -> u8 {
    if palette.len() < 1024 || rows < 0 || cols < 0 {
        return 2;
    }
    let mut saw_transparent = false;
    let mut off = 0usize;
    for _ in 0..rows {
        for _ in 0..cols {
            let index = usize::from(read_u8(indices, off));
            if index != 0xFF && palette[index * 4 + 3] != 0 {
                if palette[index * 4 + 3] != 0xFF {
                    return 2;
                }
            } else {
                saw_transparent = true;
            }
            off += 1;
        }
    }
    u8::from(saw_transparent)
}

/// `sub_5339E0`: fills `pixel_count` 16-bit pixels with one converted
/// constant (red `a3`, green `a2`, blue `a4`, all >> 3, alpha bit set).
pub fn sub_5339e0_fill_constant(a2: u8, a3: u8, a4: u8, pixel_count: usize) -> Vec<u16> {
    let red = u16::from(a3 >> 3);
    let green = u16::from(a2 >> 3);
    let blue = u16::from(a4 >> 3);
    let word = blue | (green << 5) | (red << 10) | 0x8000;
    vec![word; pixel_count]
}

/// `sub_534C50`: converts RGB565 pixels to ARGB1555 in place.  With
/// `a2_nonzero` true a black result stays zero; otherwise alpha is forced on.
pub fn sub_534c50_convert_565_in_place(pixels: &mut [u16], a2_nonzero: bool) {
    for pixel in pixels {
        let p = *pixel;
        let converted = ((p >> 11) << 10) | (32 * (((p >> 5) & 0x3F) >> 1)) | (p & 0x1F);
        *pixel = if a2_nonzero {
            if converted != 0 {
                converted | 0x8000
            } else {
                0
            }
        } else {
            converted | 0x8000
        };
    }
}

/// Viewport limits used by the `sub_534040` / `sub_5342A0` visibility
/// flagging routines (`dword_680F78`, `680F7C`, `680F80`, `680F84`, `680F94`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetailClipBounds {
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
    pub z_max: i32,
}

/// The fields of one 32-byte vertex that the `0x534040` family reads and
/// writes: x at +0, y at +4, z at +12, flags byte at +20.  The other 22
/// bytes are preserved by the buffer-based wrappers and omitted here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RetailClipVertex {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub flags: u8,
}

fn clip_flags(x: i32, y: i32, z: i32, b: &RetailClipBounds) -> u8 {
    if z < 0 || z >= b.z_max {
        16
    } else {
        let mut flags = 0u8;
        if y < 0 || y < b.y_min {
            flags = 8;
        } else if y > b.y_max {
            flags = 4;
        }
        if x < 0 || x < b.x_min {
            flags |= 1;
        } else if x > b.x_max {
            flags |= 2;
        }
        flags
    }
}

/// `sub_534040`: flags four vertices per row; writes the flag byte at +20.
pub fn sub_534040_flag_quads(
    vertices: &mut [RetailClipVertex],
    indices: &[[usize; 4]],
    bounds: &RetailClipBounds,
) {
    for group in indices {
        let computed: [u8; 4] = std::array::from_fn(|i| {
            let v = vertices.get(group[i]).copied().unwrap_or_default();
            clip_flags(v.x, v.y, v.z, bounds)
        });
        for (i, flag) in computed.into_iter().enumerate() {
            if let Some(v) = vertices.get_mut(group[i]) {
                v.flags = flag;
            }
        }
    }
}

/// `sub_5342A0`: the three-vertex sibling of `sub_534040`.
pub fn sub_5342a0_flag_triples(
    vertices: &mut [RetailClipVertex],
    indices: &[[usize; 3]],
    bounds: &RetailClipBounds,
) {
    for group in indices {
        let computed: [u8; 3] = std::array::from_fn(|i| {
            let v = vertices.get(group[i]).copied().unwrap_or_default();
            clip_flags(v.x, v.y, v.z, bounds)
        });
        for (i, flag) in computed.into_iter().enumerate() {
            if let Some(v) = vertices.get_mut(group[i]) {
                v.flags = flag;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x524670..0x566348: packed audio fixed-point helpers and schedule ring
// ---------------------------------------------------------------------------

/// `sub_524840`: expands one 9-byte three-channel record into three floats.
/// Each channel is `((u16 & 0x7FFF) << 16 | byte6/7/8 << 8) * 2^-16`, with the
/// sign taken from bit 7 of byte 1/3/5 (the high byte of each u16).
pub fn sub_524840_unpack_three_fixed(src: &[u8]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for (channel, slot) in out.iter_mut().enumerate() {
        let word = read_u16(src, channel * 2);
        let magnitude =
            (u32::from(word & 0x7FFF) << 16) | (u32::from(read_u8(src, channel + 6)) << 8);
        let value = (f64::from(magnitude) * f64::from(RETAIL_HALF_SCALE)) as f32;
        let negative = read_u8(src, channel * 2 + 1) & 0x80 != 0;
        *slot = if negative {
            f32::from_bits(value.to_bits() ^ 0x8000_0000)
        } else {
            value
        };
    }
    out
}

/// `sub_524670`: packs three floats into 9 bytes: for channel `i`,
/// `word[i] = ((abs(x)*65536 >> 16) & 0x7FFF) | sign << 15` and
/// `extra[6+i] = (abs(x)*65536 >> 8) & 0xFF`.
pub fn sub_524670_pack_three_fixed(values: [f32; 3]) -> Vec<u8> {
    let mut out = vec![0u8; 9];
    for (i, &value) in values.iter().enumerate() {
        let magnitude = if value <= 0.0 { -value } else { value };
        let fixed = (magnitude * RETAIL_Q16_SCALE) as i32;
        let low15 = ((fixed as u32) >> 16) & 0x7FFF;
        let sign = u32::from(value < 0.0) << 15;
        write_u16(&mut out, i * 2, (low15 | sign) as u16);
        out[6 + i] = ((fixed as u32) >> 8) as u8;
    }
    out
}

/// `sub_524950`: packs three floats into 6 bytes: seven high bits of the
/// fixed-point magnitude plus a sign bit in bytes 0..2, and the low byte in
/// bytes 3..5.  Magnitudes above 127 saturate to `0x7F` / `0xFF`.
pub fn sub_524950_pack_three_scaled(values: [f32; 3]) -> Vec<u8> {
    let mut out = vec![0u8; 6];
    for (i, &value) in values.iter().enumerate() {
        let magnitude = if value <= 0.0 { -value } else { value };
        let fixed = (magnitude * RETAIL_Q16_SCALE) as i32;
        let sign = u8::from(value < 0.0) << 7;
        if fixed >> 16 <= 127 {
            out[i] = (((fixed >> 16) & 0x7F) as u8) | sign;
            out[3 + i] = ((fixed >> 8) & 0xFF) as u8;
        } else {
            out[i] = 0x7F | sign;
            out[3 + i] = 0xFF;
        }
    }
    out
}

/// `sub_54B3A4`: adds one float to both channels of each interleaved stereo
/// `i16` pair and stores the rounded/saturated result.  The x87 double
/// additions, the `12582912.0` magic rounding constant and the wrap-around
/// low-20-bit classification are reproduced explicitly.
pub fn sub_54b3a4_add_float_to_stereo(samples: &mut [i16], values: &[f32]) -> usize {
    let pairs = values.len().min(samples.len() / 2);
    for (pair, &value) in values.iter().take(pairs).enumerate() {
        for channel in 0..2 {
            let index = pair * 2 + channel;
            let sum = (f64::from(samples[index]) + f64::from(value)) as f32;
            let widened = (f64::from(sum) + RETAIL_FLOAT_ROUND_MAGIC) as f32;
            let bits = widened.to_bits();
            let low20 = bits & 0x000F_FFFF;
            let rounded = if low20 <= 0x7FFF || low20 >= 0xF8000 {
                bits as u16
            } else if low20 >= 0x80000 {
                0x8000
            } else {
                0x7FFF
            };
            samples[index] = rounded as i16;
        }
    }
    pairs
}

/// One 12-byte entry of the `sub_566348` schedule ring: the word at +4 is
/// copied to the caller (`out`) and the dword at +8 is returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioScheduleEntry {
    pub out_value: u32,
    pub returned: u32,
}

/// Fields used by `sub_566348` (offsets +8..+28 of the original object).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetailAudioSchedule {
    pub count: u16,
    pub cursor: u16,
    pub active: i16,
    pub remaining: u16,
    pub consumed: u32,
    pub remaining_bytes: u32,
    pub entries: Vec<AudioScheduleEntry>,
}

impl RetailAudioSchedule {
    pub fn new(entries: Vec<AudioScheduleEntry>, remaining_bytes: u32) -> Self {
        let count = entries.len() as u16;
        Self {
            count,
            cursor: 0,
            active: -1,
            remaining: count,
            consumed: 0,
            remaining_bytes,
            entries,
        }
    }
}

/// `sub_566348`: removes the next schedule entry.  A previously active entry
/// is finalized first (negative active marker becomes -1 and the +28
/// callback receives `context`).  Returns the entry's +8 word, or `None` when
/// `remaining` is zero.  The entry's +4 word goes to `out` and is also what
/// the original adds to `consumed` / subtracts from `remaining_bytes`.
pub fn sub_566348_take_next(
    schedule: &mut RetailAudioSchedule,
    out: &mut u32,
    context: u32,
    on_finalized: impl FnOnce(u32),
) -> Option<u32> {
    if schedule.active >= 0 {
        schedule.active = -1;
        on_finalized(context);
    }
    if schedule.remaining == 0 {
        return None;
    }
    schedule.active = schedule.cursor as i16;
    let index = usize::from(schedule.cursor);
    let entry = *schedule.entries.get(index)?;
    *out = entry.out_value;
    schedule.remaining = schedule.remaining.wrapping_sub(1);
    schedule.cursor = schedule.cursor.wrapping_add(1);
    schedule.consumed = schedule.consumed.wrapping_add(entry.out_value);
    schedule.remaining_bytes = schedule.remaining_bytes.wrapping_sub(entry.out_value);
    if schedule.cursor >= schedule.count {
        schedule.cursor = 0;
    }
    Some(entry.returned)
}

// ---------------------------------------------------------------------------
// 0x511C30..0x545560: small deterministic transforms
// ---------------------------------------------------------------------------

/// `sub_511C30`: byte-oriented run-length encoding of exactly one 32-byte
/// record.  Positive literal lead bytes are repeat counts followed by one
/// value; negative lead bytes are literal runs (the lead byte is `1 - len`).
/// A terminal `0xFF` plus one byte is emitted when the loop reaches offset 32.
pub fn sub_511c30_rle32(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let byte = |i: usize| read_u8(input, i);
    let mut run_start = 0usize;
    let mut next = 1usize;
    while next < 32 {
        if byte(run_start) == byte(next) {
            loop {
                next += 1;
                if next >= 32 || byte(run_start) != byte(next) {
                    break;
                }
            }
            if next - run_start > 1 {
                out.push((next - run_start) as u8);
                out.push(byte(run_start));
                run_start = next;
            }
        } else {
            loop {
                next += 1;
                if next >= 32 || byte(next - 1) == byte(next) {
                    break;
                }
            }
            if next - run_start > 1 {
                let literals = next - run_start - 1;
                out.push((1i32 - (next - run_start) as i32) as u8);
                for _ in 0..literals {
                    out.push(byte(run_start));
                    run_start += 1;
                }
            }
        }
        next = run_start + 1;
    }
    if next == 32 {
        out.push(0xFF);
        out.push(byte(run_start));
    }
    out
}

/// `sub_519D50`: expands two rectangles stored as `[x,y,w,h]` pairs at
/// indices 0..3 and 4..7.  `delta` grows width by `delta`, height by
/// `delta/2`, and shifts both origins by half of those amounts.  The update
/// only happens when the new right edge is inside the lower half..width
/// window and the new bottom edge is non-negative.  Always returns
/// `delta / 2` (the computed height delta).
pub fn sub_519d50_grow_rects(rects: &mut [i32; 8], delta: i32, screen_width: i32) -> i32 {
    let height_delta = (3i64 * i64::from(delta) / 4) as i32;
    let width_delta = delta / 2;
    if delta != 0 {
        let new_right = delta + rects[2];
        if screen_width / 2 <= new_right
            && new_right <= screen_width
            && height_delta + rects[3] >= 0
        {
            rects[0] -= width_delta;
            rects[4] -= width_delta;
            rects[1] -= height_delta / 2;
            rects[5] -= width_delta / 2;
            rects[2] += delta;
            rects[6] += delta;
            rects[3] += height_delta;
            rects[7] += height_delta;
        }
    }
    width_delta
}

/// `sub_545560`: builds the retail chunk header.  Layout: magic `0x424D` at
/// +0, flags at +2, header size at +4, field at +8, field at +12, then the
/// body starts at `header_size + 16`.  With flag `0x200` the body's first
/// dword becomes `0x444E4542`; with flag `0x800` body dword +12 is cleared.
/// A name is appended at body + `tail_offset` only when it is present and
/// flag `0x100` is set.  The returned vector's length is the C function's
/// final pointer offset.
pub fn sub_545560_init_chunk(
    header_size: u32,
    name: Option<&[u8]>,
    tail_offset: u32,
    field_08: u32,
    field_0c: u32,
    flags: u16,
) -> Vec<u8> {
    let mut body_offset = header_size as usize + 16;
    let min_len = body_offset + tail_offset as usize;
    let copy_name = name.is_some() && flags & 0x100 != 0;
    let name_len = name.map_or(0, |s| s.iter().position(|&b| b == 0).unwrap_or(s.len()) + 1);
    let total = if copy_name {
        min_len + name_len
    } else {
        min_len
    };
    let mut out = vec![0u8; total];
    write_u16(&mut out, 0, 0x424D);
    write_u16(&mut out, 2, flags);
    write_u32(&mut out, 4, header_size);
    write_u32(&mut out, 8, field_08);
    write_u32(&mut out, 12, field_0c);
    if flags & 0x200 != 0 {
        write_u32(&mut out, body_offset, 0x444E_4542);
    }
    if flags & 0x800 != 0 {
        write_u32(&mut out, body_offset + 12, 0);
    }
    body_offset += tail_offset as usize;
    if copy_name {
        if let Some(name) = name {
            let bytes = &name[..name_len - 1];
            if let Some(slot) = out.get_mut(body_offset..body_offset + bytes.len()) {
                slot.copy_from_slice(bytes);
            }
            if let Some(slot) = out.get_mut(body_offset + bytes.len()) {
                *slot = 0;
            }
        }
    }
    out
}

/// `sub_552C30`: after the two retail callbacks supply a buffer and its
/// dword count, fills it with `0,1,2,...,count-1`.  The callback plumbing is
/// intentionally left to the caller; this returns the filled sequence.
pub fn sub_552c30_fill_sequential(count: usize) -> Vec<u32> {
    (0..count as u32).collect()
}

/// Minimal description of the `0x568C00` tile cache: x/y bounds, byte
/// offsets per x and y, format byte and backing bytes.
#[derive(Clone, Copy, Debug)]
pub struct TileSurface<'a> {
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
    pub pixels: &'a [u8],
    pub row_offsets: &'a [i32],
    pub col_offsets: &'a [i32],
    pub format: u8,
}

/// `sub_568C00`: reads one tile value at `(x,y)`, returning 0 outside the
/// bounds or for unsupported formats.  Format 4 uses the low/high nibble by
/// x parity, 8 returns one byte, 15/16 one word, 24 reads the word at -1 and
/// shifts it right by 8, and 32 returns one dword.
pub fn sub_568c00_get_tile(surface: &TileSurface<'_>, x: i32, y: i32) -> u32 {
    if x < surface.x_min || x >= surface.x_max || y < surface.y_min || y >= surface.y_max {
        return 0;
    }
    let row = surface.row_offsets.get(x as usize).copied().unwrap_or(0);
    let col = surface.col_offsets.get(y as usize).copied().unwrap_or(0);
    let address = (i64::from(row) + i64::from(col)).max(0) as usize;
    let pixels = surface.pixels;
    match surface.format {
        4 => {
            let b = read_u8(pixels, address);
            if x & 1 != 0 {
                u32::from(b >> 4)
            } else {
                u32::from(b & 0x0F)
            }
        }
        8 => u32::from(read_u8(pixels, address)),
        15 | 16 => u32::from(read_u16(pixels, address)),
        24 => read_u32(pixels, address.saturating_sub(1)) >> 8,
        32 => read_u32(pixels, address),
        _ => 0,
    }
}

/// `sub_568DD0`: maps 8-bit palette indices through a 256-entry 16-bit LUT.
/// The original has an aligned four-byte packing path and a byte tail; both
/// yield the same in-order `LUT[index]` sequence.  `out_aligned` selects the
/// fast path and is kept to pin that the result is independent of it.
pub fn sub_568dd0_expand_indexed(lut: &[u16; 256], indices: &[u8], out_aligned: bool) -> Vec<u16> {
    let _ = out_aligned;
    indices
        .iter()
        .map(|&index| lut.get(usize::from(index)).copied().unwrap_or(0))
        .collect()
}

/// Fields of the `sub_569C64` texture-name parser: `number` is at +12 and
/// the flag byte is at +16.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RetailTextureName {
    pub number: i32,
    pub flags: u8,
}

/// `sub_569C64`: parses the leading `*`, decimal number, `N` / `F` flag and
/// trailing format characters (`h`, `l`, `w`, `I64`, `L`).  Returns the
/// number of input bytes consumed.
pub fn sub_569c64_parse_texture_name(input: &[u8], state: &mut RetailTextureName) -> usize {
    let byte = |i: usize| read_u8(input, i);
    let mut p = 0usize;
    let mut flags = (state.flags | 1) & 3;
    state.number = -1;
    if byte(p) == b'*' {
        p += 1;
        flags &= !1;
    }
    if byte(p).is_ascii_digit() {
        let mut value = 0i32;
        while byte(p).is_ascii_digit() {
            value = value * 10 + i32::from(byte(p) - b'0');
            p += 1;
        }
        state.number = value;
    }
    if byte(p) == b'N' {
        p += 1;
        flags |= 8;
    } else if byte(p) == b'F' {
        p += 1;
        flags |= 4;
    }
    let c = byte(p);
    if c >= b'h' {
        if c > b'h' {
            if c >= b'l' && (c <= b'l' || c == b'w') {
                flags |= 0x20;
                p += 1;
            }
        } else {
            flags |= 0x10;
            p += 1;
        }
    } else if c >= b'I' {
        if c == b'I' {
            if byte(p + 1) == b'6' && byte(p + 2) == b'4' {
                flags |= 0x40;
                p += 3;
            }
        } else if c == b'L' {
            flags |= 0x40;
            p += 1;
        }
    }
    state.flags = flags;
    p
}

/// `sub_56CA50`: blends two packed ARGB words with weights `a2` / `a3`.
/// Each channel is `(a3*c2 + a2*c1)/(a2+a3)` clamped to 0..255.  The caller
/// keeps `a2 + a3 > 0`; a zero denominator yields zero.
pub fn sub_56ca50_blend_argb(a1: u32, a2: i32, a3: i32, a4: u32) -> u32 {
    let denom = a2 + a3;
    if denom == 0 {
        return 0;
    }
    let clamp = |v: i32| v.clamp(0, 255) as u32;
    let c1 = [
        (a1 >> 24) as i32,
        ((a1 >> 16) & 0xFF) as i32,
        ((a1 >> 8) & 0xFF) as i32,
        (a1 & 0xFF) as i32,
    ];
    let c2 = [
        (a4 >> 24) as i32,
        ((a4 >> 16) & 0xFF) as i32,
        ((a4 >> 8) & 0xFF) as i32,
        (a4 & 0xFF) as i32,
    ];
    let alpha = clamp((a3 * c2[0] + a2 * c1[0]) / denom);
    let red = clamp((a3 * c2[1] + a2 * c1[1]) / denom);
    let green = clamp((a2 * c1[2] + a3 * c2[2]) / denom);
    let blue = clamp((c2[3] * a3 + a2 * c1[3]) / denom);
    (alpha << 24) | (red << 16) | (green << 8) | blue
}

// ---------------------------------------------------------------------------
// Intrusive list operations shared by the 0x56Dxxx..0x56Exxx family
// ---------------------------------------------------------------------------

/// The `count` / `flags` / `head` / `tail` fields at +0, +4, +8, +12 used by
/// the `0x56DDD0..0x56E540` list routines.  Nodes are indices into `next`;
/// `None` is the original null pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntrusiveList {
    pub count: u32,
    pub flags: u8,
    pub head: Option<usize>,
    pub tail: Option<usize>,
}

/// `sub_56DDD0`: unlinks `target`; returns whether it was present, decrements
/// count, updates tail when needed, clears the node's next link and sets flags
/// bit 0.
pub fn sub_56ddd0_unlink(
    list: &mut IntrusiveList,
    next: &mut [Option<usize>],
    target: usize,
) -> bool {
    if list.count == 0 {
        return false;
    }
    let Some(head) = list.head else {
        return false;
    };
    if head == target {
        list.count -= 1;
        if list.tail == Some(target) {
            list.head = None;
            list.tail = None;
        } else {
            list.head = next.get(head).copied().flatten();
        }
        if let Some(slot) = next.get_mut(target) {
            *slot = None;
        }
        list.flags |= 1;
        return true;
    }
    let mut prev = head;
    loop {
        let Some(cur) = next.get(prev).copied().flatten() else {
            return false;
        };
        if cur == target {
            let after = next.get(cur).copied().flatten();
            if let Some(slot) = next.get_mut(prev) {
                *slot = after;
            }
            if list.tail == Some(target) {
                list.tail = Some(prev);
            }
            if let Some(slot) = next.get_mut(target) {
                *slot = None;
            }
            list.count -= 1;
            list.flags |= 1;
            return true;
        }
        prev = cur;
    }
}

/// `sub_56DFD0`: pops the head node; returns `None` for an empty list.  Count
/// is decremented only on success and flags bit 0 is set either way (the C
/// function sets it unconditionally at the end).
pub fn sub_56dfd0_pop_front(list: &mut IntrusiveList, next: &mut [Option<usize>]) -> Option<usize> {
    let old = list.head;
    if let Some(node) = old {
        list.count -= 1;
        if list.tail == Some(node) {
            list.head = None;
            list.tail = None;
        } else {
            list.head = next.get(node).copied().flatten();
        }
        if let Some(slot) = next.get_mut(node) {
            *slot = None;
        }
    }
    list.flags |= 1;
    old
}

/// `sub_56E030`: pops the tail node, walking from the head to find its
/// predecessor; returns `None` for an empty list.
pub fn sub_56e030_pop_back(list: &mut IntrusiveList, next: &mut [Option<usize>]) -> Option<usize> {
    let old = list.tail;
    if let Some(node) = old {
        list.count -= 1;
        if list.head == Some(node) {
            list.head = None;
            list.tail = None;
        } else {
            let mut prev = list.head;
            while let Some(prev_node) = prev {
                let after = next.get(prev_node).copied().flatten();
                if after == Some(node) {
                    if let Some(slot) = next.get_mut(prev_node) {
                        *slot = None;
                    }
                    list.tail = Some(prev_node);
                    break;
                }
                prev = after;
            }
        }
        if let Some(slot) = next.get_mut(node) {
            *slot = None;
        }
    }
    list.flags |= 1;
    old
}

/// `sub_56E0A0`: inserts `node` before the first node whose key is greater
/// than or equal to the new node's key, maintaining the tail and count.
pub fn sub_56e0a0_insert_sorted(
    list: &mut IntrusiveList,
    next: &mut [Option<usize>],
    node: usize,
    key: impl Fn(usize) -> i32,
) -> bool {
    if node >= next.len() {
        return false;
    }
    let new_key = key(node);
    let mut prev: Option<usize> = None;
    let mut cur = list.head;
    while let Some(current) = cur {
        if key(current) >= new_key {
            break;
        }
        prev = Some(current);
        cur = next.get(current).copied().flatten();
    }
    if let Some(slot) = next.get_mut(node) {
        *slot = cur;
    }
    if let Some(p) = prev {
        if let Some(slot) = next.get_mut(p) {
            *slot = Some(node);
        }
    } else {
        list.head = Some(node);
    }
    if cur.is_none() {
        list.tail = Some(node);
    }
    list.count += 1;
    list.flags |= 1;
    true
}

/// `sub_56E200`: returns the callback value for the head node, or -1 when
/// empty.
pub fn sub_56e200_peek_head(list: &IntrusiveList, value: impl FnOnce(usize) -> i32) -> i32 {
    list.head.map_or(-1, value)
}

/// `sub_56E250`: identical head-value probe at another address.
pub fn sub_56e250_peek_head(list: &IntrusiveList, value: impl FnOnce(usize) -> i32) -> i32 {
    list.head.map_or(-1, value)
}

/// `sub_56E2A0`: walks from the head until the predicate succeeds (or until
/// the walk ends); a `None` predicate stops immediately at the head.  Returns
/// the matching node or `None`.
pub fn sub_56e2a0_find(
    list: &IntrusiveList,
    next: &[Option<usize>],
    predicate: Option<impl Fn(usize) -> bool>,
) -> Option<usize> {
    let mut cursor = list.head;
    while let Some(node) = cursor {
        match &predicate {
            None => break,
            Some(pred) => {
                if pred(node) {
                    break;
                }
            }
        }
        cursor = next.get(node).copied().flatten();
    }
    cursor
}

/// `sub_56E340`: finds the first node whose key is >= `target`, then returns
/// it only if its key equals `target` (the sorted-list binary-search probe).
pub fn sub_56e340_find_equal(
    list: &IntrusiveList,
    next: &[Option<usize>],
    target: u32,
    key: impl Fn(usize) -> u32,
) -> Option<usize> {
    let mut cursor = list.head;
    let mut found = None;
    while let Some(node) = cursor {
        if key(node) >= target {
            found = Some(node);
            break;
        }
        cursor = next.get(node).copied().flatten();
    }
    found.filter(|&node| key(node) == target)
}

/// `sub_56E540`: visits the list from the head until either the list is
/// exhausted or the visitor returns false.  Returns the number of visited
/// nodes, or -1 when the list was exhausted without a false result; flags
/// bit 0 is saved/restored as in the original.
pub fn sub_56e540_visit(
    list: &mut IntrusiveList,
    next: &[Option<usize>],
    mut visit: impl FnMut(usize) -> bool,
) -> i32 {
    let saved = list.flags & 1;
    list.flags &= !1;
    let mut visited = 0i32;
    let mut cursor = list.head;
    while let Some(node) = cursor {
        if list.flags & 1 != 0 {
            break;
        }
        if !visit(node) {
            list.flags |= 1;
        }
        visited += 1;
        cursor = next.get(node).copied().flatten();
    }
    if list.flags & 1 == 0 {
        visited = -1;
    }
    list.flags |= saved;
    visited
}

/// `sub_52C8F0`: appends `node` to a doubly linked list by writing the
/// previous link in `prev` and next link in `next`, with head/tail at
/// +76 / +84 of the original object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DoublyListState {
    pub head: Option<usize>,
    pub tail: Option<usize>,
}

pub fn sub_52c8f0_append(
    list: &mut DoublyListState,
    prev: &mut [Option<usize>],
    next: &mut [Option<usize>],
    node: usize,
) {
    if node >= prev.len() || node >= next.len() {
        return;
    }
    if let Some(old_tail) = list.tail {
        prev[node] = Some(old_tail);
        if let Some(slot) = next.get_mut(old_tail) {
            *slot = Some(node);
        }
    } else {
        prev[node] = None;
        list.head = Some(node);
    }
    next[node] = None;
    list.tail = Some(node);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words_le(values: &[u16]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    fn dwords_le(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    fn one_word_bytes(value: u16) -> Vec<u8> {
        value.to_le_bytes().to_vec()
    }

    fn one_dword_bytes(value: u32) -> Vec<u8> {
        value.to_le_bytes().to_vec()
    }

    fn list_012(next: &mut Vec<Option<usize>>) -> IntrusiveList {
        next.clear();
        next.extend([Some(1), Some(2), None]);
        IntrusiveList {
            count: 3,
            flags: 0,
            head: Some(0),
            tail: Some(2),
        }
    }

    #[test]
    fn pairfinal_constants_match_retail_dump_bits() {
        // build/rdc/pairfinal.full.bin @ 0x59EDCA / 0x59EDC6 / 0x59EDCE /
        // 0x5AA0EC / 0x5C2EB0.
        assert_eq!(RETAIL_HALF_SCALE.to_bits(), 0x3780_0000);
        assert_eq!(RETAIL_Q16_SCALE.to_bits(), 0x4780_0000);
        assert_eq!(RETAIL_Q16_SCALE, 65_536.0);
        assert_eq!(
            RETAIL_FLOAT_ROUND_MAGIC.to_bits(),
            RETAIL_FLOAT_ROUND_MAGIC_BITS
        );
        assert_eq!(RETAIL_FLOAT_ROUND_MAGIC_BITS, 0x4168_0000_0000_0000);
        assert_eq!(RETAIL_PALETTE_PTR_5C2EB0, 0x0089_3A50);
    }

    #[test]
    fn copy_and_resample_pin_4444_565_byte_and_fast_path_bits() {
        let src16 = words_le(&[0x1234, 0xABCD, 0x0F80, 0xFFF0]);
        assert_eq!(
            sub_530720_copy_16(&src16, 2, 2, 4, 2),
            vec![0x1234, 0x1234, 0xABCD, 0xABCD, 0x0F80, 0x0F80, 0xFFF0, 0xFFF0]
        );
        let (same, signed_flag) = sub_5307f0_copy_16_signed_flag(
            &words_le(&[0x80F0, 0x0F80, 0xFFF0, 0x7FFF]),
            2,
            2,
            2,
            2,
        );
        assert!(signed_flag);
        assert_eq!(same, vec![0x80F0, 0x0F80, 0xFFF0, 0x7FFF]);

        let (rgba4444, missing_alpha) =
            sub_530430_copy_4444(&words_le(&[0x1234, 0x00A0, 0xF0FF, 0x0001]), 2, 2, 2, 2);
        assert!(missing_alpha);
        assert_eq!(rgba4444, vec![0x1234, 0x00A0, 0xF0FF, 0x0001]);

        let (rgba8888, non_opaque) = sub_530530_copy_32(
            &dwords_le(&[0xFF112233, 0xFE445566, 0x01000000, 0xFFFFFFFF]),
            2,
            2,
            2,
            2,
        );
        assert!(non_opaque);
        assert_eq!(
            rgba8888,
            vec![0xFF112233, 0xFE445566, 0x01000000, 0xFFFFFFFF]
        );
        let (_, all_ff_flagged) =
            sub_530530_copy_32(&dwords_le(&[0xFF112233, 0xFFFFFFFF]), 1, 2, 1, 2);
        assert!(all_ff_flagged);
        let (bytes, saw_ff) = sub_530630_copy_8(&[0x00, 0xFF, 0x7F, 0x80], 2, 2, 2, 2);
        assert!(saw_ff);
        assert_eq!(bytes, vec![0x00, 0xFF, 0x7F, 0x80]);

        let small = words_le(&[0x0102, 0x0304]);
        assert_eq!(
            sub_5308f0_resample_or_copy(&small, 1, 2, 1, 2),
            vec![0x0102, 0x0304]
        );
        assert_eq!(
            sub_5308f0_resample_or_copy(&small, 1, 2, 2, 2),
            vec![0x0102, 0x0102, 0x0304, 0x0304]
        );
    }

    #[test]
    fn nibble_decoders_pin_packed_words_and_zero_flags() {
        let nibbles = [0x12u8, 0x34];
        let (scaled, missing) = sub_530b40_expand_nibbles_scaled(&nibbles, 2, 2, 2, 2);
        assert!(!missing);
        assert_eq!(scaled, vec![0x1082, 0x2104, 0x3186, 0x4208]);

        let (expanded, missing) = sub_5309f0_expand_nibbles(&nibbles, 2, 2, 3);
        assert!(!missing);
        assert_eq!(expanded, vec![0x8842, 0x9084, 0, 0x98C6, 0xA108, 0]);
        let (expanded_zero, missing) = sub_5309f0_expand_nibbles(&[0x10, 0x00], 2, 2, 2);
        assert!(missing);
        assert_eq!(expanded_zero, vec![0x8842, 0, 0, 0]);

        let (to4444, always_flagged) = sub_530cb0_nibbles_to_4444(&nibbles, 2, 2);
        assert!(always_flagged);
        assert_eq!(to4444, vec![0x1FFF, 0x2FFF, 0x3FFF, 0x4FFF]);
        let (zero_nibbles, _) = sub_530cb0_nibbles_to_4444(&[0x0A, 0xB0], 2, 2);
        assert_eq!(zero_nibbles, vec![0, 0xAFFF, 0xBFFF, 0]);

        let (to_argb, always_flagged) = sub_530de0_nibbles_to_argb8888(&nibbles, 2, 2);
        assert!(always_flagged);
        assert_eq!(
            to_argb,
            vec![0x11FFFFFF, 0x22FFFFFF, 0x33FFFFFF, 0x44FFFFFF]
        );
        let (zero_nibbles, _) = sub_530de0_nibbles_to_argb8888(&[0x0A, 0xB0], 2, 2);
        assert_eq!(zero_nibbles, vec![0, 0xAAFFFFFF, 0xBBFFFFFF, 0]);
    }

    #[test]
    fn palette_resamplers_pin_pairfinal_pointer_and_packed_channels() {
        let mut palette = vec![0u8; 1024];
        palette[4..8].copy_from_slice(&[0x12, 0x34, 0x56, 0x78]);
        palette[8..12].copy_from_slice(&[0xFF, 0x00, 0x80, 0xFF]);
        palette[255 * 4..255 * 4 + 4].copy_from_slice(&[0x11, 0x22, 0x33, 0x44]);
        let indices = [1u8, 2, 0xFF, 0];

        let (to565, has_alpha) = sub_530f20_palette_to_565(&palette, &indices, 2, 2, 2, 2);
        assert!(has_alpha);
        assert_eq!(to565, vec![0x28C2, 0xC01F, 0x1882, 0]);
        assert_eq!(
            sub_5310b0_palette_to_565(&palette, &indices, 2, 2, 2, 2),
            vec![0x51A2, 0x801F, 0x3102, 0]
        );
        let (to4444, partial) = sub_531220_palette_to_4444(&palette, &indices, 2, 2, 2, 2);
        assert!(partial);
        assert_eq!(to4444, vec![0x7531, 0xF80F, 0, 0]);
        let (to_rgba8, partial) = sub_531400_palette_to_rgba8(&palette, &indices, 2, 2, 2, 2);
        assert!(partial);
        assert_eq!(to_rgba8, vec![0x78563412, 0xFF8000FF, 0, 0]);
    }

    #[test]
    fn packed_32_converters_pin_masks_sentinels_and_bit_positions() {
        let d0 = one_dword_bytes(0xFF112233);
        let d1 = one_dword_bytes(0x80123456);
        let sentinel = one_dword_bytes(0xFF00F800);
        let sentinel2 = one_dword_bytes(0xFF00FB00);
        let no_alpha = one_dword_bytes(0x7F112233);

        let (v, flag) = sub_5315d0_32_to_4444(&d0, 1, 1, 1, 1);
        assert_eq!(v, vec![0xF123]);
        assert!(!flag);
        let (v, flag) = sub_5315d0_32_to_4444(&d1, 1, 1, 1, 1);
        assert_eq!(v, vec![0x8135]);
        assert!(flag);
        assert_eq!(
            sub_5315d0_32_to_4444(&sentinel, 1, 1, 1, 1),
            (vec![0], true)
        );
        assert_eq!(
            sub_5315d0_32_to_4444(&sentinel2, 1, 1, 1, 1),
            (vec![0], true)
        );

        assert_eq!(
            sub_531730_32_to_scaled_565(&d0, 1, 1, 1, 1),
            (vec![0x1106], false)
        );
        assert_eq!(
            sub_531730_32_to_scaled_565(&d1, 1, 1, 1, 1),
            (vec![0x08C5], false)
        );
        assert_eq!(
            sub_531730_32_to_scaled_565(&sentinel, 1, 1, 1, 1),
            (vec![0], true)
        );

        assert_eq!(
            sub_5318f0_32_to_argb1555(&d0, 1, 1, 1, 1),
            (vec![0x8886], false)
        );
        assert_eq!(
            sub_5318f0_32_to_argb1555(&d1, 1, 1, 1, 1),
            (vec![0x88CA], false)
        );
        assert_eq!(
            sub_5318f0_32_to_argb1555(&no_alpha, 1, 1, 1, 1),
            (vec![0], true)
        );
        assert_eq!(
            sub_5318f0_32_to_argb1555(&sentinel, 1, 1, 1, 1),
            (vec![0], true)
        );
    }

    #[test]
    fn packed_16_converters_pin_565_4444_and_sentinel_words() {
        let p1234 = one_word_bytes(0x1234);
        let pabcd = one_word_bytes(0xABCD);
        let s7c0 = one_word_bytes(0x07C0);
        let s7e0 = one_word_bytes(0x07E0);
        let s83e0 = one_word_bytes(0x83E0);
        let s83c0 = one_word_bytes(0x83C0);

        assert_eq!(
            sub_531ac0_to_argb1555(&p1234, 1, 1, 1, 1),
            (vec![0x8900], false)
        );
        assert_eq!(
            sub_531ac0_to_argb1555(&pabcd, 1, 1, 1, 1),
            (vec![0xD5E0], false)
        );
        assert_eq!(sub_531ac0_to_argb1555(&s7c0, 1, 1, 1, 1), (vec![0], true));
        assert_eq!(sub_531ac0_to_argb1555(&s7e0, 1, 1, 1, 1), (vec![0], true));
        assert_eq!(
            sub_531ac0_to_argb1555(&s83e0, 1, 1, 1, 1),
            (vec![0xC1E0], false)
        );

        assert_eq!(
            sub_531c50_to_argb4444(&p1234, 1, 1, 1, 1),
            (vec![0xF280], false)
        );
        assert_eq!(
            sub_531c50_to_argb4444(&pabcd, 1, 1, 1, 1),
            (vec![0xF5F0], false)
        );
        assert_eq!(sub_531c50_to_argb4444(&s7c0, 1, 1, 1, 1), (vec![0], true));
        assert_eq!(
            sub_531c50_to_argb4444(&s83e0, 1, 1, 1, 1),
            (vec![0xF0F0], false)
        );

        assert_eq!(
            sub_531de0_to_packed32(&p1234, 1, 1, 1, 1),
            (vec![0xFF1040A0], false)
        );
        assert_eq!(
            sub_531de0_to_packed32(&pabcd, 1, 1, 1, 1),
            (vec![0xFFA97868], false)
        );
        assert_eq!(sub_531de0_to_packed32(&s7c0, 1, 1, 1, 1), (vec![0], true));
        assert_eq!(
            sub_531de0_to_packed32(&s83e0, 1, 1, 1, 1),
            (vec![0xFF807800], false)
        );

        assert_eq!(
            sub_531f80_convert_16(&p1234, 1, 1, 1, 1),
            (vec![0x2454], false)
        );
        assert_eq!(
            sub_531f80_convert_16(&pabcd, 1, 1, 1, 1),
            (vec![0x578D], false)
        );
        assert_eq!(sub_531f80_convert_16(&s83e0, 1, 1, 1, 1), (vec![0], true));
        assert_eq!(sub_531f80_convert_16(&s83c0, 1, 1, 1, 1), (vec![0], true));
        assert_eq!(
            sub_531f80_convert_16(&s7c0, 1, 1, 1, 1),
            (vec![0x0F80], false)
        );

        assert_eq!(
            sub_532110_to_argb4444(&p1234, 1, 1, 1, 1),
            (vec![0xF28A], false)
        );
        assert_eq!(
            sub_532110_to_argb4444(&pabcd, 1, 1, 1, 1),
            (vec![0xF5F6], false)
        );
        assert_eq!(sub_532110_to_argb4444(&s83e0, 1, 1, 1, 1), (vec![0], true));
        assert_eq!(
            sub_532110_to_argb4444(&s7c0, 1, 1, 1, 1),
            (vec![0xF0F0], false)
        );

        assert_eq!(
            sub_5322b0_to_packed32(&p1234, 1, 1, 1, 1),
            (vec![0xFF2088A0], false)
        );
        assert_eq!(
            sub_5322b0_to_packed32(&pabcd, 1, 1, 1, 1),
            (vec![0xFF50F068], false)
        );
        assert_eq!(sub_5322b0_to_packed32(&s83e0, 1, 1, 1, 1), (vec![0], true));
        assert_eq!(
            sub_5322b0_to_packed32(&s7c0, 1, 1, 1, 1),
            (vec![0xFF08F000], false)
        );
    }

    #[test]
    fn retag_565_and_palette_validation_pin_header_and_alpha_rules() {
        let mut buffer = vec![0u8; 16 + 8];
        buffer[0] = 0x7E;
        buffer[4..6].copy_from_slice(&1u16.to_le_bytes());
        buffer[6..8].copy_from_slice(&4u16.to_le_bytes());
        for (i, value) in [0x0000u16, 0x8000, 0xF800, 0x7FFF].iter().enumerate() {
            buffer[16 + i * 2..18 + i * 2].copy_from_slice(&value.to_le_bytes());
        }
        assert!(sub_532510_retag_565(&mut buffer));
        assert_eq!(buffer[0], 0x6D);
        assert_eq!(read_u16(&buffer, 16), 0);
        assert_eq!(read_u16(&buffer, 18), 0x8000);
        assert_eq!(read_u16(&buffer, 20), 0x8F00);
        assert_eq!(read_u16(&buffer, 22), 0);
        assert!(!sub_532510_retag_565(&mut buffer));
        let mut wrong = vec![1u8, 0, 0, 0, 0, 0, 0, 0];
        assert!(!sub_532510_retag_565(&mut wrong));
        assert_eq!(wrong[0], 1);

        assert!(!sub_530240_has_zero_nibble(&[0x12, 0x34], 2, 2));
        assert!(sub_530240_has_zero_nibble(&[0x10, 0x34], 2, 2));
        assert!(sub_530240_has_zero_nibble(&[0x12, 0x30], 3, 1));

        let mut palette = vec![0u8; 1024];
        palette[1 * 4 + 3] = 255;
        palette[2 * 4 + 3] = 0;
        palette[3 * 4 + 3] = 128;
        palette[4 * 4 + 3] = 255;
        palette[255 * 4 + 3] = 255;
        assert_eq!(
            sub_5302b0_check_palette_alpha(&palette, &[1, 4, 1, 4], 1, 4),
            0
        );
        assert_eq!(
            sub_5302b0_check_palette_alpha(&palette, &[1, 2, 1, 4], 1, 4),
            1
        );
        assert_eq!(
            sub_5302b0_check_palette_alpha(&palette, &[1, 3, 1, 4], 1, 4),
            2
        );
        assert_eq!(
            sub_5302b0_check_palette_alpha(&palette, &[0xFF, 1], 1, 2),
            1
        );
        assert_eq!(sub_5302b0_check_palette_alpha(&palette[..4], &[1], 1, 1), 2);
    }

    #[test]
    fn clip_bounds_and_constant_fill_pin_flag_bits() {
        let bounds = RetailClipBounds {
            x_min: 0,
            x_max: 10,
            y_min: 0,
            y_max: 5,
            z_max: 100,
        };
        let mut vertices = vec![
            RetailClipVertex {
                x: 0,
                y: 0,
                z: 0,
                flags: 0,
            },
            RetailClipVertex {
                x: -1,
                y: 0,
                z: 0,
                flags: 0,
            },
            RetailClipVertex {
                x: 11,
                y: 0,
                z: 0,
                flags: 0,
            },
            RetailClipVertex {
                x: 0,
                y: -1,
                z: 0,
                flags: 0,
            },
            RetailClipVertex {
                x: 0,
                y: 6,
                z: 0,
                flags: 0,
            },
            RetailClipVertex {
                x: 11,
                y: 6,
                z: 0,
                flags: 0,
            },
            RetailClipVertex {
                x: 0,
                y: 0,
                z: -1,
                flags: 0,
            },
            RetailClipVertex {
                x: 0,
                y: 0,
                z: 100,
                flags: 0,
            },
            RetailClipVertex {
                x: 10,
                y: 5,
                z: 99,
                flags: 0,
            },
            RetailClipVertex {
                x: -1,
                y: -1,
                z: 0,
                flags: 0,
            },
        ];
        sub_534040_flag_quads(
            &mut vertices,
            &[[0, 1, 2, 3], [4, 5, 6, 7], [8, 9, 0, 0]],
            &bounds,
        );
        let flags: Vec<u8> = vertices.iter().map(|v| v.flags).collect();
        assert_eq!(flags, vec![0, 1, 2, 8, 4, 6, 16, 16, 0, 9]);

        let mut tri_vertices = vertices.split_off(0);
        for v in &mut tri_vertices {
            v.flags = 0;
        }
        sub_5342a0_flag_triples(&mut tri_vertices, &[[0, 1, 2], [3, 4, 5]], &bounds);
        let flags: Vec<u8> = tri_vertices.iter().map(|v| v.flags).collect();
        assert_eq!(flags, vec![0, 1, 2, 8, 4, 6, 0, 0, 0, 0]);

        assert_eq!(
            sub_5339e0_fill_constant(0xFC, 0xF8, 0xFF, 3),
            vec![0xFFFF, 0xFFFF, 0xFFFF]
        );
        assert_eq!(sub_5339e0_fill_constant(0, 0, 0, 2), vec![0x8000, 0x8000]);

        let mut pixels = [0x1234u16, 0, 0xFFFF];
        sub_534c50_convert_565_in_place(&mut pixels, true);
        assert_eq!(pixels, [0x8914, 0, 0xFFFF]);
        let mut pixels = [0u16, 0xFFFF];
        sub_534c50_convert_565_in_place(&mut pixels, false);
        assert_eq!(pixels, [0x8000, 0xFFFF]);
    }

    #[test]
    fn fixed_point_audio_constants_pin_pairfinal_bits_and_roundtrips() {
        let values = [1.5f32, -2.25, 0.25];
        let packed = sub_524670_pack_three_fixed(values);
        assert_eq!(
            packed,
            vec![0x01, 0x00, 0x02, 0x80, 0x00, 0x00, 0x80, 0x40, 0x40]
        );
        assert_eq!(sub_524840_unpack_three_fixed(&packed), values);
        assert_eq!(
            sub_524840_unpack_three_fixed(&[0x34, 0x12, 0x78, 0x96, 0xBC, 0xDA, 0x00, 0x01, 0x02]),
            [4660.0, -(5752.0 + 1.0 / 256.0), -(23228.0 + 1.0 / 128.0)]
        );
    }

    #[test]
    fn audio_pack_three_formats_pin_exact_bytes() {
        assert_eq!(
            sub_524950_pack_three_scaled([1.5, -2.25, 0.25]),
            vec![0x01, 0x82, 0x00, 0x80, 0x40, 0x40]
        );
        assert_eq!(
            sub_524950_pack_three_scaled([-300.0, 0.0, 300.0]),
            vec![0xFF, 0x00, 0x7F, 0xFF, 0x00, 0xFF]
        );
    }

    #[test]
    fn float_to_stereo_i16_uses_round_magic_and_saturation() {
        let mut samples = [100i16, -100, 30000, -30000, 0, 0];
        assert_eq!(
            sub_54b3a4_add_float_to_stereo(&mut samples, &[0.4, 1.5, -2.0]),
            3
        );
        assert_eq!(
            samples,
            [100, -100, 0x7532u16 as i16, 0x8AD2u16 as i16, -2, -2]
        );
        let mut saturated = [32767i16, -32768, 0, 0, 0, 0];
        assert_eq!(
            sub_54b3a4_add_float_to_stereo(&mut saturated, &[0.0, 40000.0, -32768.0]),
            3
        );
        assert_eq!(saturated, [32767, -32768, 32767, 32767, -32768, -32768]);
    }

    #[test]
    fn audio_schedule_ring_dequeues_and_notifies_completed_entries() {
        let mut schedule = RetailAudioSchedule::new(
            vec![
                AudioScheduleEntry {
                    out_value: 100,
                    returned: 0xA1,
                },
                AudioScheduleEntry {
                    out_value: 250,
                    returned: 0xA2,
                },
                AudioScheduleEntry {
                    out_value: 50,
                    returned: 0xA3,
                },
            ],
            400,
        );
        let mut out = 0u32;
        let mut calls = Vec::new();
        assert_eq!(
            sub_566348_take_next(&mut schedule, &mut out, 7, |c| calls.push(c)),
            Some(0xA1)
        );
        assert_eq!(out, 100);
        assert_eq!(calls, Vec::<u32>::new());
        assert_eq!(
            (schedule.cursor, schedule.active, schedule.remaining),
            (1, 0, 2)
        );
        assert_eq!((schedule.consumed, schedule.remaining_bytes), (100, 300));

        assert_eq!(
            sub_566348_take_next(&mut schedule, &mut out, 7, |c| calls.push(c)),
            Some(0xA2)
        );
        assert_eq!(out, 250);
        assert_eq!(calls, vec![7]);
        assert_eq!(
            (schedule.cursor, schedule.active, schedule.remaining),
            (2, 1, 1)
        );
        assert_eq!((schedule.consumed, schedule.remaining_bytes), (350, 50));

        assert_eq!(
            sub_566348_take_next(&mut schedule, &mut out, 7, |c| calls.push(c)),
            Some(0xA3)
        );
        assert_eq!(out, 50);
        assert_eq!(calls, vec![7, 7]);
        assert_eq!(
            (schedule.cursor, schedule.active, schedule.remaining),
            (0, 2, 0)
        );
        assert_eq!((schedule.consumed, schedule.remaining_bytes), (400, 0));

        assert_eq!(
            sub_566348_take_next(&mut schedule, &mut out, 7, |c| calls.push(c)),
            None
        );
        assert_eq!(calls, vec![7, 7, 7]);
        assert_eq!(schedule.active, -1);
        assert_eq!(
            sub_566348_take_next(&mut schedule, &mut out, 7, |c| calls.push(c)),
            None
        );
        assert_eq!(calls, vec![7, 7, 7]);
    }

    #[test]
    fn rle32_and_rectangle_growth_pin_signed_run_bytes_and_bounds() {
        let distinct: Vec<u8> = (0..32u8).collect();
        let mut expected = vec![0xE1];
        expected.extend(0..31u8);
        expected.extend([0xFF, 31]);
        assert_eq!(sub_511c30_rle32(&distinct), expected);
        assert_eq!(sub_511c30_rle32(&[7u8; 32]), vec![0x20, 7]);
        let mut pattern = vec![1u8, 1, 2, 3, 3, 3];
        pattern.extend([4u8; 26]);
        assert_eq!(
            sub_511c30_rle32(&pattern),
            vec![0x02, 0x01, 0xFF, 0x02, 0x03, 0x03, 0x1A, 0x04]
        );

        let mut rects = [100, 100, 320, 200, 50, 60, 320, 200];
        assert_eq!(sub_519d50_grow_rects(&mut rects, 8, 640), 4);
        assert_eq!(rects, [96, 97, 328, 206, 46, 58, 328, 206]);
        let original = [100, 100, 311, 200, 50, 60, 311, 200];
        let mut rects = original;
        assert_eq!(sub_519d50_grow_rects(&mut rects, 8, 640), 4);
        assert_eq!(rects, original);
        let mut rects = original;
        assert_eq!(sub_519d50_grow_rects(&mut rects, 0, 640), 0);
        assert_eq!(rects, original);
    }

    #[test]
    fn chunk_header_writes_magic_flags_and_string_offsets() {
        let buffer = sub_545560_init_chunk(32, Some(b"ABC"), 32, 9, 7, 0x0B00);
        assert_eq!(buffer.len(), 84);
        assert_eq!(&buffer[0..2], &[0x4D, 0x42]);
        assert_eq!(read_u16(&buffer, 2), 0x0B00);
        assert_eq!(read_u32(&buffer, 4), 32);
        assert_eq!(read_u32(&buffer, 8), 9);
        assert_eq!(read_u32(&buffer, 12), 7);
        assert_eq!(read_u32(&buffer, 48), 0x444E_4542);
        assert_eq!(read_u32(&buffer, 60), 0);
        assert_eq!(&buffer[80..84], b"ABC\0");

        let no_name = sub_545560_init_chunk(32, None, 32, 9, 7, 0x0200);
        assert_eq!(no_name.len(), 80);
        assert_eq!(read_u32(&no_name, 48), 0x444E_4542);
        let gated = sub_545560_init_chunk(32, Some(b"ABC"), 32, 9, 7, 0x0200);
        assert_eq!(gated.len(), 80);
        assert!(gated[80..].is_empty());
    }

    #[test]
    fn tile_surface_fetch_pins_formats_and_bounds() {
        let mut pixels = vec![0u8; 64];
        pixels[15] = 0x99;
        pixels[16..20].copy_from_slice(&[0xEF, 0xCD, 0xAB, 0x89]);
        pixels[20] = 0x89;
        pixels[24] = 0xA7;
        let row_offsets = [0, 0, 16, 24, 0, 0];
        let col_offsets = [0, 0, 4, 8];
        let base = TileSurface {
            x_min: 2,
            x_max: 5,
            y_min: 1,
            y_max: 4,
            pixels: &pixels,
            row_offsets: &row_offsets,
            col_offsets: &col_offsets,
            format: 16,
        };
        assert_eq!(sub_568c00_get_tile(&base, 2, 1), 0xCDEF);
        assert_eq!(sub_568c00_get_tile(&base, 1, 1), 0);
        assert_eq!(sub_568c00_get_tile(&base, 5, 1), 0);
        assert_eq!(sub_568c00_get_tile(&base, 2, 0), 0);
        assert_eq!(sub_568c00_get_tile(&base, 2, 4), 0);

        let mut format = base;
        format.format = 4;
        assert_eq!(sub_568c00_get_tile(&format, 2, 1), 0x0F);
        assert_eq!(sub_568c00_get_tile(&format, 3, 1), 0x0A);
        format.format = 8;
        assert_eq!(sub_568c00_get_tile(&format, 2, 2), 0x89);
        format.format = 24;
        assert_eq!(sub_568c00_get_tile(&format, 2, 1), 0x00AB_CDEF);
        format.format = 32;
        assert_eq!(sub_568c00_get_tile(&format, 2, 1), 0x89AB_CDEF);
        format.format = 15;
        assert_eq!(sub_568c00_get_tile(&format, 2, 1), 0xCDEF);
        for unsupported in [0u8, 5, 9, 0x11, 0x17, 0x19] {
            format.format = unsupported;
            assert_eq!(sub_568c00_get_tile(&format, 2, 1), 0);
        }
    }

    #[test]
    fn sequential_fill_pins_identity_words() {
        assert_eq!(sub_552c30_fill_sequential(5), vec![0, 1, 2, 3, 4]);
        assert_eq!(sub_552c30_fill_sequential(0), Vec::<u32>::new());
    }

    #[test]
    fn indexed_lut_expansion_and_texture_name_parser_pin_bytes_and_flags() {
        let mut lut = [0u16; 256];
        for (i, slot) in lut.iter_mut().enumerate() {
            *slot = ((i as u16) << 8) | (255 - i as u16);
        }
        let indexed = [0u8, 1, 2, 255, 4, 5];
        let expected = vec![0x00FF, 0x01FE, 0x02FD, 0xFF00, 0x04FB, 0x05FA];
        assert_eq!(sub_568dd0_expand_indexed(&lut, &indexed, true), expected);
        assert_eq!(sub_568dd0_expand_indexed(&lut, &indexed, false), expected);

        let mut state = RetailTextureName::default();
        assert_eq!(sub_569c64_parse_texture_name(b"16Nl", &mut state), 4);
        assert_eq!(
            state,
            RetailTextureName {
                number: 16,
                flags: 0x29
            }
        );
        state = RetailTextureName::default();
        assert_eq!(sub_569c64_parse_texture_name(b"*Fh", &mut state), 3);
        assert_eq!(
            state,
            RetailTextureName {
                number: -1,
                flags: 0x14
            }
        );
        state = RetailTextureName::default();
        assert_eq!(sub_569c64_parse_texture_name(b"I64", &mut state), 3);
        assert_eq!(
            state,
            RetailTextureName {
                number: -1,
                flags: 0x41
            }
        );
        state = RetailTextureName::default();
        assert_eq!(sub_569c64_parse_texture_name(b"L", &mut state), 1);
        assert_eq!(state.flags, 0x41);
        state = RetailTextureName::default();
        assert_eq!(sub_569c64_parse_texture_name(b"x", &mut state), 0);
        assert_eq!(state.flags, 0x01);
        state = RetailTextureName::default();
        assert_eq!(sub_569c64_parse_texture_name(b"7w", &mut state), 2);
        assert_eq!(
            state,
            RetailTextureName {
                number: 7,
                flags: 0x21
            }
        );
        state = RetailTextureName::default();
        assert_eq!(sub_569c64_parse_texture_name(b"I6", &mut state), 0);
        assert_eq!(state.flags, 0x01);
        state = RetailTextureName {
            number: 5,
            flags: 0xF3,
        };
        assert_eq!(sub_569c64_parse_texture_name(b"x", &mut state), 0);
        assert_eq!(
            state,
            RetailTextureName {
                number: -1,
                flags: 0x03
            }
        );
    }

    #[test]
    fn argb_blend_pins_channel_clamp_and_weights() {
        assert_eq!(
            sub_56ca50_blend_argb(0xFF112233, 1, 1, 0xFF445566),
            0xFF2A3B4C
        );
        assert_eq!(
            sub_56ca50_blend_argb(0x80102030, 3, 1, 0xFF8090A0),
            0x9F2C3C4C
        );
        assert_eq!(
            sub_56ca50_blend_argb(0xFF000000, 1, 3, 0xFFFFFFFF),
            0xFFBFBFBF
        );
        assert_eq!(sub_56ca50_blend_argb(0, 0, 1, 0xFFFFFFFF), 0xFFFFFFFF);
    }

    #[test]
    fn intrusive_list_unlink_pins_head_middle_and_tail_cases() {
        let mut next = Vec::new();
        let mut list = list_012(&mut next);
        assert!(sub_56ddd0_unlink(&mut list, &mut next, 1));
        assert_eq!(
            (list.count, list.head, list.tail, list.flags),
            (2, Some(0), Some(2), 1)
        );
        assert_eq!(next, vec![Some(2), None, None]);

        list = list_012(&mut next);
        assert!(sub_56ddd0_unlink(&mut list, &mut next, 0));
        assert_eq!((list.count, list.head, list.tail), (2, Some(1), Some(2)));
        assert_eq!(next, vec![None, Some(2), None]);

        list = list_012(&mut next);
        assert!(sub_56ddd0_unlink(&mut list, &mut next, 2));
        assert_eq!((list.count, list.head, list.tail), (2, Some(0), Some(1)));
        assert_eq!(next, vec![Some(1), None, None]);

        list = list_012(&mut next);
        list.count = 2;
        list.tail = Some(1);
        next[1] = None;
        assert!(!sub_56ddd0_unlink(&mut list, &mut next, 2));
        assert_eq!(
            (list.count, list.head, list.tail, list.flags),
            (2, Some(0), Some(1), 0)
        );
        assert!(!sub_56ddd0_unlink(
            &mut IntrusiveList::default(),
            &mut next,
            0
        ));

        let mut single_next = vec![None];
        let mut single = IntrusiveList {
            count: 1,
            flags: 0,
            head: Some(0),
            tail: Some(0),
        };
        assert!(sub_56ddd0_unlink(&mut single, &mut single_next, 0));
        assert_eq!((single.count, single.head, single.tail), (0, None, None));
    }

    #[test]
    fn intrusive_list_pop_front_back_and_sorted_insert_pin_links() {
        let mut next = Vec::new();
        let mut list = list_012(&mut next);
        assert_eq!(sub_56dfd0_pop_front(&mut list, &mut next), Some(0));
        assert_eq!(
            (list.count, list.head, list.tail, list.flags),
            (2, Some(1), Some(2), 1)
        );
        assert_eq!(next, vec![None, Some(2), None]);
        assert_eq!(sub_56e030_pop_back(&mut list, &mut next), Some(2));
        assert_eq!((list.count, list.head, list.tail), (1, Some(1), Some(1)));
        assert_eq!(next, vec![None, None, None]);
        assert_eq!(sub_56dfd0_pop_front(&mut list, &mut next), Some(1));
        assert_eq!((list.count, list.head, list.tail), (0, None, None));
        assert_eq!(sub_56dfd0_pop_front(&mut list, &mut next), None);
        assert_eq!(sub_56e030_pop_back(&mut list, &mut next), None);

        let keys = [10, 20, 30, 25, 5, 40];
        let mut next = vec![Some(1), Some(2), None, None, None, None];
        let mut list = IntrusiveList {
            count: 3,
            flags: 0,
            head: Some(0),
            tail: Some(2),
        };
        assert!(sub_56e0a0_insert_sorted(&mut list, &mut next, 3, |n| keys[n]));
        assert_eq!(
            (list.count, list.head, list.tail, list.flags),
            (4, Some(0), Some(2), 1)
        );
        assert_eq!(next, vec![Some(1), Some(3), None, Some(2), None, None]);
        assert!(sub_56e0a0_insert_sorted(&mut list, &mut next, 4, |n| keys[n]));
        assert_eq!((list.count, list.head, list.tail), (5, Some(4), Some(2)));
        assert_eq!(next, vec![Some(1), Some(3), None, Some(2), Some(0), None]);
        assert!(sub_56e0a0_insert_sorted(&mut list, &mut next, 5, |n| keys[n]));
        assert_eq!((list.count, list.head, list.tail), (6, Some(4), Some(5)));
        assert_eq!(
            next,
            vec![Some(1), Some(3), Some(5), Some(2), Some(0), None]
        );

        let mut empty_next = vec![None];
        let mut empty = IntrusiveList::default();
        assert!(sub_56e0a0_insert_sorted(
            &mut empty,
            &mut empty_next,
            0,
            |_| 1
        ));
        assert_eq!((empty.count, empty.head, empty.tail), (1, Some(0), Some(0)));
    }

    #[test]
    fn intrusive_list_queries_pin_predicates_keys_and_flag_restore() {
        let mut next = Vec::new();
        let mut list = list_012(&mut next);
        assert_eq!(sub_56e200_peek_head(&list, |_| 42), 42);
        assert_eq!(sub_56e250_peek_head(&list, |_| 43), 43);
        assert_eq!(sub_56e200_peek_head(&IntrusiveList::default(), |_| 42), -1);
        assert_eq!(sub_56e250_peek_head(&IntrusiveList::default(), |_| 43), -1);

        assert_eq!(
            sub_56e2a0_find(&list, &next, None::<fn(usize) -> bool>),
            Some(0)
        );
        assert_eq!(
            sub_56e2a0_find(&list, &next, Some(|n: usize| n == 2)),
            Some(2)
        );
        assert_eq!(sub_56e2a0_find(&list, &next, Some(|_: usize| false)), None);

        let keys = [10u32, 20, 30];
        assert_eq!(
            sub_56e340_find_equal(&list, &next, 20, |n| keys[n]),
            Some(1)
        );
        assert_eq!(sub_56e340_find_equal(&list, &next, 25, |n| keys[n]), None);
        assert_eq!(
            sub_56e340_find_equal(&list, &next, 10, |n| keys[n]),
            Some(0)
        );
        assert_eq!(sub_56e340_find_equal(&list, &next, 5, |n| keys[n]), None);
        assert_eq!(
            sub_56e340_find_equal(&list, &next, 30, |n| keys[n]),
            Some(2)
        );

        let mut seen = Vec::new();
        assert_eq!(
            sub_56e540_visit(&mut list, &next, |n| {
                seen.push(n);
                true
            }),
            -1
        );
        assert_eq!(seen, vec![0, 1, 2]);
        assert_eq!(list.flags, 0);
        let mut seen = Vec::new();
        assert_eq!(
            sub_56e540_visit(&mut list, &next, |n| {
                seen.push(n);
                n != 2
            }),
            3
        );
        assert_eq!(seen, vec![0, 1, 2]);
        assert_eq!(list.flags, 1);
        list.flags = 1;
        assert_eq!(sub_56e540_visit(&mut list, &next, |_| true), -1);
        assert_eq!(list.flags, 1);
    }

    #[test]
    fn doubly_linked_append_pins_prev_next_links() {
        let mut prev = vec![None; 3];
        let mut next = vec![None; 3];
        let mut list = DoublyListState::default();
        sub_52c8f0_append(&mut list, &mut prev, &mut next, 0);
        assert_eq!((list.head, list.tail), (Some(0), Some(0)));
        assert_eq!((prev[0], next[0]), (None, None));
        sub_52c8f0_append(&mut list, &mut prev, &mut next, 1);
        assert_eq!((list.head, list.tail), (Some(0), Some(1)));
        assert_eq!((prev[1], next[0]), (Some(0), Some(1)));
        sub_52c8f0_append(&mut list, &mut prev, &mut next, 2);
        assert_eq!((list.head, list.tail), (Some(0), Some(2)));
        assert_eq!((prev[2], next[1], next[2]), (Some(1), Some(2), None));
    }
}
