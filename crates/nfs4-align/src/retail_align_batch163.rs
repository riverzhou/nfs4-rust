//! Range-4 small-function alignment batch (retail addresses `0x00555000..0x00586000`).
//!
//! Every item is a deterministic, safe Rust re-expression of one Hex-Rays
//! function from `re/decompiled/all/`.  Tests pin either decompiler literals or
//! numeric data read from `build/rdc/pairfinal.full.bin` / `pairfinal_state.json`.
#![allow(dead_code)]

/// `sub_555540`: nearest enabled entry in the 256-entry colour table
/// `dword_A1133C`, using squared BGR distance.  The initial best distance is
/// 99999 and ties keep the first index, exactly as in the retail loop.
pub fn sub_555540_nearest_palette_index(
    color: u32,
    palette: &[u32; 256],
    enabled: &[u8; 256],
) -> usize {
    let b = (color & 0xFF) as i32;
    let g = ((color >> 8) & 0xFF) as i32;
    let r = ((color >> 16) & 0xFF) as i32;
    let mut best = 99_999_i32;
    let mut best_index = 0usize;
    for (index, &entry) in palette.iter().enumerate() {
        if enabled[index] == 0 {
            continue;
        }
        let db = b - ((entry & 0xFF) as i32);
        let dg = g - (((entry >> 8) & 0xFF) as i32);
        let dr = r - (((entry >> 16) & 0xFF) as i32);
        let distance = db * db + dg * dg + dr * dr;
        if distance < best {
            best = distance;
            best_index = index;
        }
    }
    best_index
}

/// `sub_5555E0`: decode a packed colour according to `byte_5C448C`.
///
/// For formats up to 8 the retail code reads from the byte table at
/// `dword_5C4754`; `Ok/None` here is the seam for that optional table.  `None`
/// means "call `sub_555540` with the original value" (the `dword_5C4754 == 0`
/// path).  Formats 15 and 16 use the two decompiled bit formulas; other
/// formats below 0x18 return zero and 0x18+ returns the input unchanged.
pub fn sub_5555e0_convert(value: u32, format: u8, palette_table: Option<&[u8]>) -> Option<u32> {
    if format <= 8 {
        return palette_table.map(|table| {
            let index = ((((value & 0xF800) as u16) >> 6) as usize)
                + (((value & 0xF8_0000) >> 9) as usize)
                + ((((value & 0xFF) as u8) >> 3) as usize);
            table[index] as u32
        });
    }
    if format == 15 {
        if value != 0 {
            Some(
                ((((value as u8) >> 3) as u32)
                    + ((value & 0xF8_0000) >> 9)
                    + ((((value & 0xF800) as u16) >> 6) as u32))
                    + 0x8000,
            )
        } else {
            Some(value)
        }
    } else if format == 16 {
        Some(
            (((value & 0xFC00) >> 5) as u32)
                + (((value as u8) >> 3) as u32)
                + ((value & 0xF8_0000) >> 8),
        )
    } else if format < 0x18 {
        Some(0)
    } else {
        Some(value)
    }
}

/// `sub_5556F0`: forward byte copy with the caller-supplied prefix length.
/// The retail routine copies `head` bytes byte-wise, then copies the remaining
/// `count - head` bytes in aligned four-byte chunks.  For the forward-safe
/// ranges for which `sub_555810` calls it, this is equivalent to a forward
/// sequential copy.
pub fn sub_5556f0_forward_copy(
    buffer: &mut [u8],
    src: usize,
    dst: usize,
    head: usize,
    count: usize,
) {
    let head = head.min(count);
    for i in 0..head {
        let byte = buffer[src + i];
        buffer[dst + i] = byte;
    }
    for i in head..count {
        let byte = buffer[src + i];
        buffer[dst + i] = byte;
    }
}

/// `sub_555810`: memmove-style copy.  Non-overlapping (or destination-before-
/// source) runs of at least four bytes take the aligned forward path with
/// `head = (4 - (src & 3)) & 3`; every other case copies bytes backwards.
pub fn sub_555810_memmove(buffer: &mut [u8], src: usize, dst: usize, count: usize) {
    if count >= 4 && (dst <= src || dst >= src + count) {
        let head = (4 - (src & 3)) & 3;
        sub_5556f0_forward_copy(buffer, src, dst, head, count);
    } else {
        for i in (0..count).rev() {
            let byte = buffer[src + i];
            buffer[dst + i] = byte;
        }
    }
}

/// `sub_555880`: copy `count` 16-bit elements from `src` to `dest`, using the
/// `sub_555810` memmove core with `count * 2` bytes.
pub fn sub_555880_memmove_u16(buffer: &mut [u8], dest: usize, src: usize, count: usize) {
    sub_555810_memmove(buffer, src, dest, count * 2);
}

/// `sub_555890`: copy `count` 3-byte elements from `src` to `dest`.
pub fn sub_555890_memmove_3byte(buffer: &mut [u8], dest: usize, src: usize, count: usize) {
    sub_555810_memmove(buffer, src, dest, count * 3);
}

/// `sub_5558B0`: copy `count` 32-bit elements from `src` to `dest`.
pub fn sub_5558b0_memmove_u32(buffer: &mut [u8], dest: usize, src: usize, count: usize) {
    sub_555810_memmove(buffer, src, dest, count * 4);
}

/// `sub_5558D0`: replace the two 12-bit payload fields (bits 0..11 from `a2`,
/// bits 16..27 from `a3`) while preserving the nibbles at bits 12..15 and
/// 28..31 of the dword at `a1 + 12`.
pub fn sub_5558d0_set_fields(old: u32, a2: u16, a3: u16) -> u32 {
    (old & 0xF000_F000) | u32::from(a2 & 0x0FFF) | (u32::from(a3 & 0x0FFF) << 16)
}

/// `sub_555920`: feed the two sign-extended 12-bit fields back through
/// `sub_5558D0`; the net effect is the identity on the packed dword.
pub fn sub_555920_normalize(old: u32) -> u32 {
    let a2 = (((old as u16).wrapping_shl(4)) as i16 >> 4) as u16;
    let a3 = (((old >> 12) as u16) as i16 >> 4) as u16;
    sub_5558d0_set_fields(old, a2, a3)
}

/// `sub_555960`: the second retail copy of the same 12-bit field normalisation
/// (identical decompiled code to `sub_555920`).
pub fn sub_555960_normalize(old: u32) -> u32 {
    let a2 = (((old as u16).wrapping_shl(4)) as i16 >> 4) as u16;
    let a3 = (((old >> 12) as u16) as i16 >> 4) as u16;
    sub_5558d0_set_fields(old, a2, a3)
}

/// `sub_556880`: rearrange eight rows of 32-byte groups.  Each row spans
/// `4 * a4` input bytes and writes a 64-byte output row: offsets
/// `{2,6,10,14,18,22,26,30}` receive the selected bytes plus the signed bias
/// `a5`.  `swapped == (a2 != 0)` chooses source offsets
/// `{2,7,6,11,10,15,14,19}`, otherwise `{3,2,7,6,11,10,15,14}`.
pub fn sub_556880_reorder(input: &[u8], a4: usize, output: &mut [u8], swapped: bool, bias: i8) {
    let stride = 4 * a4;
    let sources: [usize; 8] = if swapped {
        [2, 7, 6, 11, 10, 15, 14, 19]
    } else {
        [3, 2, 7, 6, 11, 10, 15, 14]
    };
    let destinations: [usize; 8] = [2, 6, 10, 14, 18, 22, 26, 30];
    for row in 0..8 {
        for k in 0..8 {
            let src = input[row * stride + sources[k]];
            output[row * 64 + destinations[k]] = (bias as u8).wrapping_add(src);
        }
    }
}

/// `sub_556EA0`: compare the 16-byte key as dword @0, word @4, word @6 and
/// eight bytes @8 (equivalent to bytewise equality).
pub fn sub_556ea0_equal(a: &[u8; 16], b: &[u8; 16]) -> bool {
    a == b
}

/// `sub_559170`: the second copy of the same 16-byte key comparison.
pub fn sub_559170_equal(a: &[u8; 16], b: &[u8; 16]) -> bool {
    a == b
}

/// Capture arrays that `sub_5585B0` appends to inside its context object.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CaptureState5585b0 {
    /// `a2[197...]`, indexed by `a2[196]`; the retail code does not cap it.
    pub objects: Vec<u32>,
    /// `a2[2...]`, indexed by `a2[1]`; capacity 0x40.
    pub handles_a: Vec<u32>,
    /// `a2[132...]`, indexed by `a2[131]`; capacity 0x40.
    pub handles_b: Vec<u32>,
    /// `a2[67...]`, indexed by `a2[66]`; capacity 0x40.
    pub handles_c: Vec<u32>,
}

/// `sub_5585B0`: record an object pointer and its `+76` handle in up to three
/// capped 64-entry lists.  The function always returns 1.  It bails out when
/// the object's kind word is not 1, its handle is -1, or it is the context's
/// self object.  `word6_nonzero` mirrors `*(WORD *)(*(a1 + 20) + 6) != 0`.
pub fn sub_5585b0_capture(
    kind_word_is_one: bool,
    object: u32,
    handle: u32,
    object_is_self: bool,
    word6_nonzero: bool,
    state: &mut CaptureState5585b0,
) -> bool {
    if !kind_word_is_one || handle == u32::MAX || object_is_self {
        return true;
    }
    state.objects.push(object);
    if state.handles_a.len() < 0x40 {
        state.handles_a.push(handle);
    }
    if state.handles_b.len() < 0x40 {
        state.handles_b.push(handle);
    }
    if !word6_nonzero || state.handles_c.len() >= 0x40 {
        return true;
    }
    state.handles_c.push(handle);
    true
}

/// `sub_55B780`: scale the eight texture-coordinate floats of every 32-float
/// record by `1.0 / *(int *)(dword_5C597C + 12)`.  The retail constant at that
/// address is 256 in the pairfinal dump.  The operation is in place.
pub fn sub_55b780_scale_uv(vertices: &mut [f32], count: usize, denominator: i32) -> bool {
    let factor = (1.0_f64 / f64::from(denominator)) as f32;
    for group in 0..count {
        let base = group * 32;
        for &offset in &[6usize, 7, 14, 15, 22, 23, 30, 31] {
            vertices[base + offset] =
                (f64::from(vertices[base + offset]) * f64::from(factor)) as f32;
        }
    }
    true
}

/// `sub_55E280`: true when the blob is at least 12 bytes and the dword twelve
/// bytes before its end equals the little-endian `CRCF` tag (`aCrcf` at
/// 0x5AA7E0).  The decompiled double byte-swap is a no-op on equality.
pub fn sub_55e280_has_crcf(data: &[u8]) -> bool {
    if data.len() < 12 {
        return false;
    }
    let at = data.len() - 12;
    let tag = u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]);
    tag == u32::from_le_bytes(*b"CRCF")
}

/// `sub_55F310`: absolute value of the value returned by `sub_576330`.
pub fn sub_55f310_abs(value: i32) -> i32 {
    value.wrapping_abs()
}

/// `sub_55F530`: second copy of the same absolute-value wrapper.
pub fn sub_55f530_abs(value: i32) -> i32 {
    value.wrapping_abs()
}

/// `sub_560490`: convert degrees to the 1024-units-per-turn domain by
/// `(degrees << 10) / 360` before calling `sub_560350`.
pub fn sub_560490_angle_units(degrees: i32) -> i32 {
    degrees.wrapping_shl(10) / 360
}

/// `sub_560630`: expand a colour for the active `byte_5C448C` format.  The
/// returned bool mirrors the `dword_5C5F34 = sub_5605C0` hook installation
/// (`format == 16 && dword_5C5F18 != 0`).
pub fn sub_560630_expand(value: u32, format: u8, has_5f18: bool) -> (u32, bool) {
    let mut expanded = value;
    if format >= 8 {
        if format <= 8 {
            let v2 = (((value as u8) as u32) << 8) | u32::from(value as u8);
            let v3 = v2 << 16;
            expanded = v3 | v2;
        } else if (15..=16).contains(&format) {
            let v2 = value & 0xFFFF;
            let v3 = value << 16;
            expanded = v3 | v2;
        }
    } else if format == 4 {
        let v2 = value & 0xF;
        let v3 = 16 * v2;
        expanded = v3 | v2;
    }
    (expanded, format == 16 && has_5f18)
}

/// `sub_5659A0`: map `input` bytes through the 256-dword table at
/// `dword_A12FB0` (the loop is unrolled by four in the retail code).
pub fn sub_5659a0_map(input: &[u8], table: &[u32; 256], output: &mut [u32]) {
    for (i, &byte) in input.iter().enumerate() {
        output[i] = table[byte as usize];
    }
}

/// `sub_565A20`: widen each signed 16-bit sample to `f32`; the retail loop is
/// unrolled by eight but has the same elementwise meaning.
pub fn sub_565a20_convert(input: &[i16], output: &mut [f32]) {
    for (i, &sample) in input.iter().enumerate() {
        output[i] = f32::from(sample);
    }
}

/// `sub_5779E0`: expand 6-bit RGB triples to RGBA8, rounding with
/// `(255 * channel + 32) / 63`.  Output order is R,G,B,A from source B,G,R.
/// The alpha byte is 0 only for the 256th output element (index 255);
/// otherwise it is 255.  Returns the last computed red channel.
pub fn sub_5779e0_expand6(input: &[[u8; 3]], output: &mut [[u8; 4]]) -> u8 {
    let count = input.len().min(output.len());
    let mut last = 0u8;
    for i in 0..count {
        let source = input[i];
        let red = ((255 * u32::from(source[2]) + 32) / 63) as u8;
        let green = ((255 * u32::from(source[1]) + 32) / 63) as u8;
        let blue = ((255 * u32::from(source[0]) + 32) / 63) as u8;
        output[i] = [red, green, blue, if i == 255 { 0 } else { 0xFF }];
        last = red;
    }
    last
}

/// `sub_577AE0`: copy 8-bit BGR triples to RGBA8 without scaling.  The alpha
/// rule (index 255 becomes 0, all others 255) and channel order match
/// `sub_5779E0`.
pub fn sub_577ae0_expand8(input: &[[u8; 3]], output: &mut [[u8; 4]]) -> usize {
    let count = input.len().min(output.len());
    for i in 0..count {
        let source = input[i];
        output[i] = [
            source[2],
            source[1],
            source[0],
            if i == 255 { 0 } else { 0xFF },
        ];
    }
    count
}

/// `sub_57AFC0`: select the converter class for a new size and report whether
/// the retail function clears its counters.  Class 0 is `< 0x10000`, class 1 is
/// `== 0x10000`, class 2 is `> 0x10000`.  Reset happens when either size is at
/// least 0x10000, the size changed, and at least one side is `<= 0x10000`.
pub fn sub_57afc0_select(old_size: u32, new_size: u32) -> (bool, u8) {
    let reset = if old_size >= 0x10000 || new_size >= 0x10000 {
        new_size != old_size && (old_size <= 0x10000 || new_size <= 0x10000)
    } else {
        false
    };
    let class = if new_size < 0x10000 {
        0
    } else if new_size == 0x10000 {
        1
    } else {
        2
    };
    (reset, class)
}

/// `sub_57B1A0`: double every signed 16-bit lane with MMX `paddsw` saturation
/// (16383 -> 32766, 16384 -> 32767, -16384 -> -32768).
pub fn sub_57b1a0_saturating_double(input: &[i16], output: &mut [i16]) {
    for (dst, &sample) in output.iter_mut().zip(input) {
        *dst = sample.saturating_mul(2);
    }
}

/// `sub_57B220`: zero `count` dwords (the retail loop clears eight qwords at a
/// time and then a dword tail).
pub fn sub_57b220_zero_dwords(buffer: &mut [u32], count: usize) {
    for slot in buffer.iter_mut().take(count) {
        *slot = 0;
    }
}

/// `sub_57B400`: elementwise add `src` into `dst` over pairs of floats.  The
/// retail loop unrolls two pairs per iteration but adds every float in order.
pub fn sub_57b400_add_pairs(dst: &mut [f32], src: &[f32]) {
    let count = dst.len().min(src.len());
    for i in 0..count {
        dst[i] += src[i];
    }
}

/// `sub_57C150`: zero `count` dwords (the retail loop clears sixteen dwords at
/// a time and then a dword tail).
pub fn sub_57c150_zero_dwords(buffer: &mut [u32], count: usize) {
    for slot in buffer.iter_mut().take(count) {
        *slot = 0;
    }
}

/// `sub_57CD30`: write a colour into a surface addressed by coordinate offset
/// tables.  Bounds are `(x_min, x_max, y_min, y_max)` and the in-bounds test is
/// half-open.  `format` is `byte_5C448C`.  The return value reports whether the
/// coordinate was in bounds.
pub fn sub_57cd30_store_color(
    buffer: &mut [u8],
    x: i32,
    y: i32,
    bounds: (i32, i32, i32, i32),
    x_offsets: &[u32],
    y_offsets: &[u32],
    format: u8,
    color: u32,
) -> bool {
    let (x_min, x_max, y_min, y_max) = bounds;
    if x < x_min || x >= x_max || y < y_min || y >= y_max {
        return false;
    }
    let offset = (x_offsets[x as usize] + y_offsets[y as usize]) as usize;
    let c0 = color as u8;
    if format < 0xF {
        if format >= 4 {
            if format > 4 {
                if format == 8 {
                    buffer[offset] = c0;
                }
            } else if (x & 1) != 0 {
                buffer[offset] = c0.wrapping_shl(4) | (buffer[offset] & 0x0F);
            } else {
                buffer[offset] = c0 | (buffer[offset] & 0xF0);
            }
        }
        return true;
    }
    if format == 15 {
        buffer[offset] = c0;
        buffer[offset + 1] = (color >> 8) as u8;
        return true;
    }
    if format < 0x18 {
        if format == 16 {
            buffer[offset] = c0;
            buffer[offset + 1] = (color >> 8) as u8;
        }
        return true;
    }
    if format <= 0x18 {
        buffer[offset] = c0;
        buffer[offset + 1] = (color >> 8) as u8;
        buffer[offset + 2] = (color >> 16) as u8;
        return true;
    }
    if format == 32 {
        buffer[offset] = c0;
        buffer[offset + 1] = (color >> 8) as u8;
        buffer[offset + 2] = (color >> 16) as u8;
        buffer[offset + 3] = (color >> 24) as u8;
    }
    true
}

/// `sub_57CDE0`: convert a packed 16-bit value to the destination 32-bit
/// format, or index the 256-dword palette at `dword_A1133C` for formats that
/// use an indexed lookup.  Formats 24 and 32 pass through unchanged.
pub fn sub_57cde0_to_argb(value: u32, format: u8, palette: &[u32; 256]) -> u32 {
    if format < 0xF {
        return palette[value as usize];
    }
    if format <= 0xF {
        let alpha = if (value & 0x8000) != 0 { 255 } else { 0 };
        return (((value >> 5) & 0x1F) << 11)
            | (((value >> 10) & 0x1F) << 19)
            | (alpha << 24)
            | (8 * (value & 0x1F));
    }
    if format >= 0x18 {
        if format <= 0x18 || format == 32 {
            return value;
        }
        return palette[value as usize];
    }
    if format != 16 {
        return palette[value as usize];
    }
    let alpha = if value != 0 { 255 } else { 0 };
    (((value >> 5) & 0x3F) << 10)
        | (((value >> 11) & 0x1F) << 19)
        | (alpha << 24)
        | (8 * (value & 0x1F))
}

/// `sub_5833B0`: flush at most `capacity` floats from the front of `src` into
/// `dest` at `cursor` (in float units), then shift any leftover source floats
/// to the front of `src`.  Returns the number of floats flushed.
pub fn sub_5833b0_flush_floats(
    src: &mut [f32],
    capacity: usize,
    dest: &mut [f32],
    cursor: &mut usize,
) -> usize {
    let flushed = src.len().min(capacity);
    for i in 0..flushed {
        dest[*cursor + i] = src[i];
    }
    *cursor += flushed;
    if flushed < src.len() {
        src.copy_within(flushed.., 0);
    }
    flushed
}

/// `sub_583E90`: the float-pair variant of `sub_5833B0`.
pub fn sub_583e90_flush_pairs(
    src: &mut [f32],
    capacity_pairs: usize,
    dest: &mut [f32],
    cursor_pairs: &mut usize,
) -> usize {
    let pairs = src.len() / 2;
    let flushed = pairs.min(capacity_pairs);
    let dest_start = *cursor_pairs * 2;
    for i in 0..flushed * 2 {
        dest[dest_start + i] = src[i];
    }
    *cursor_pairs += flushed;
    if flushed < pairs {
        src.copy_within(flushed * 2.., 0);
    }
    flushed
}

/// `sub_5849C0`: the signed 16-bit element variant of `sub_5833B0`.
pub fn sub_5849c0_flush_i16(
    src: &mut [i16],
    capacity: usize,
    dest: &mut [i16],
    cursor: &mut usize,
) -> usize {
    let flushed = src.len().min(capacity);
    for i in 0..flushed {
        dest[*cursor + i] = src[i];
    }
    *cursor += flushed;
    if flushed < src.len() {
        src.copy_within(flushed.., 0);
    }
    flushed
}

/// `sub_585500`: the signed 16-bit pair variant of `sub_5833B0`.
pub fn sub_585500_flush_i16_pairs(
    src: &mut [i16],
    capacity_pairs: usize,
    dest: &mut [i16],
    cursor_pairs: &mut usize,
) -> usize {
    let pairs = src.len() / 2;
    let flushed = pairs.min(capacity_pairs);
    let dest_start = *cursor_pairs * 2;
    for i in 0..flushed * 2 {
        dest[dest_start + i] = src[i];
    }
    *cursor_pairs += flushed;
    if flushed < pairs {
        src.copy_within(flushed * 2.., 0);
    }
    flushed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `pairfinal.full.bin`: 256-entry colour table at VA `0xA1133C`.
    const PAIRFINAL_PALETTE: [u32; 256] = [
        0x00000000, 0x1F000000, 0x3F000000, 0x5F000000, 0x7F000000, 0x9F000000, 0xBF000000,
        0xDF000000, 0xFF000000, 0xFF242424, 0xFF484848, 0xFF6D6D6D, 0xFF919191, 0xFFB6B6B6,
        0xFFDADADA, 0xFFFFFFFF, 0xFFFCFCFC, 0xFFDCDCDC, 0xFFCCCCCC, 0xFFC0C0C0, 0xFFB0B0B0,
        0xFFA4A4A4, 0xFF989898, 0xFF888888, 0xFF7C7C7C, 0xFF707070, 0xFF606060, 0xFF545454,
        0xFF484848, 0xFF383838, 0xFF2C2C2C, 0xFF202020, 0xFFFCD8D8, 0xFFFCB8B8, 0xFFFC9C9C,
        0xFFFC7C7C, 0xFFFC5C5C, 0xFFFC4040, 0xFFFC2020, 0xFFFC0000, 0xFFE40000, 0xFFCC0000,
        0xFFB40000, 0xFF9C0000, 0xFF840000, 0xFF700000, 0xFF580000, 0xFF400000, 0xFFFCE8D8,
        0xFFFCDCC0, 0xFFFCD4AC, 0xFFFCC894, 0xFFFCC080, 0xFFFCB868, 0xFFFCAC54, 0xFFFCA43C,
        0xFFFC9C28, 0xFFE08820, 0xFFC4781C, 0xFFA86414, 0xFF905410, 0xFF744008, 0xFF583004,
        0xFF402000, 0xFFFCFCD8, 0xFFFCFCB8, 0xFFFCFC9C, 0xFFFCFC7C, 0xFFFCF85C, 0xFFFCF440,
        0xFFFCF420, 0xFFFCF400, 0xFFE4D800, 0xFFCCC000, 0xFFB4A400, 0xFF9C8C00, 0xFF847400,
        0xFF6C5800, 0xFF544000, 0xFF402800, 0xFFF8FCD8, 0xFFF4FCB8, 0xFFE8FC9C, 0xFFE0FC7C,
        0xFFD0FC5C, 0xFFC4FC40, 0xFFB4FC20, 0xFFA0FC00, 0xFF90E400, 0xFF80CC00, 0xFF74B400,
        0xFF609C00, 0xFF508400, 0xFF447000, 0xFF345800, 0xFF284000, 0xFFD8FCD8, 0xFF9CFC9C,
        0xFF90EC90, 0xFF84E084, 0xFF78D078, 0xFF70C46C, 0xFF64B864, 0xFF58A858, 0xFF509C4C,
        0xFF449040, 0xFF388034, 0xFF2C742C, 0xFF246820, 0xFF185814, 0xFF0C4C08, 0xFF044000,
        0xFFD8FCFC, 0xFFB8FCFC, 0xFF9CFCFC, 0xFF7CFCF8, 0xFF5CFCFC, 0xFF40FCFC, 0xFF20FCFC,
        0xFF00FCFC, 0xFF00E4E4, 0xFF00CCCC, 0xFF00B4B4, 0xFF009C9C, 0xFF008484, 0xFF007070,
        0xFF005858, 0xFF004040, 0xFFD8ECFC, 0xFFB8E0FC, 0xFF9CD4FC, 0xFF7CC8FC, 0xFF5CBCFC,
        0xFF40B0FC, 0xFF009CFC, 0xFF008CE4, 0xFF0080D0, 0xFF0074BC, 0xFF0064A8, 0xFF005890,
        0xFF004C7C, 0xFF003C68, 0xFF003054, 0xFF002440, 0xFFD8D8FC, 0xFFB8BCFC, 0xFF9C9CFC,
        0xFF7C80FC, 0xFF5C60FC, 0xFF4040FC, 0xFF0004FC, 0xFF0000E4, 0xFF0000D0, 0xFF0000BC,
        0xFF0000A8, 0xFF000090, 0xFF00007C, 0xFF000068, 0xFF000054, 0xFF000040, 0xFFF0D8FC,
        0xFFE4B8FC, 0xFFD89CFC, 0xFFD07CFC, 0xFFC85CFC, 0xFFBC40FC, 0xFFB420FC, 0xFFA800FC,
        0xFF9800E4, 0xFF8000CC, 0xFF7400B4, 0xFF60009C, 0xFF500084, 0xFF440070, 0xFF340058,
        0xFF280040, 0xFFFCD8FC, 0xFFFCB8FC, 0xFFFC9CFC, 0xFFFC7CFC, 0xFFFC5CFC, 0xFFFC40FC,
        0xFFFC20FC, 0xFFE000E4, 0xFFCC00CC, 0xFFB800B8, 0xFFA400A4, 0xFF900090, 0xFF7C007C,
        0xFF680068, 0xFF540054, 0xFF400040, 0xFFFCE8DC, 0xFFF0D4C4, 0xFFE4C4AC, 0xFFD8B498,
        0xFFCCA080, 0xFFC0906C, 0xFFB48054, 0xFFAC7040, 0xFF9C6438, 0xFF8C5C34, 0xFF80542C,
        0xFF704C28, 0xFF604020, 0xFF54381C, 0xFF443014, 0xFF382810, 0xFFFCD8CC, 0xFFF8CCB8,
        0xFFF4C0A8, 0xFFF0B494, 0xFFECA884, 0xFFE89C74, 0xFFE49464, 0xFFE08C58, 0xFFD8804C,
        0xFFD47840, 0xFFC86C34, 0xFFC0602C, 0xFFB45424, 0xFFA8481C, 0xFF9C3C14, 0xFF94300C,
        0xFF000000, 0xFF080808, 0xFF101010, 0xFF181818, 0xFF202020, 0xFF282828, 0xFF303030,
        0xFF383838, 0xFF404040, 0xFF484848, 0xFF505050, 0xFF585858, 0xFF606060, 0xFF686868,
        0xFF707070, 0xFF787878, 0xFF808080, 0xFF888888, 0xFF909090, 0xFF989898, 0xFFA0A0A0,
        0xFFA8A8A8, 0xFFB0B0B0, 0xFFB8B8B8, 0xFFC0C0C0, 0xFFC8C8C8, 0xFFD0D0D0, 0xFFD8D8D8,
        0xFFE0E0E0, 0xFFE8E8E8, 0xFFF0F0F0, 0xFFFFFFFF,
    ];

    /// `pairfinal_state.json` `sky.palette[:8]`.
    const PAIRFINAL_SKY_PALETTE: [u32; 8] = [
        0x00A0A0C8, 0x00DCDC64, 0x00CDCD6E, 0x00BEBE78, 0x00AFAF82, 0x00A0A08C, 0x00919196,
        0x008282A0,
    ];

    /// `pairfinal.full.bin`: `0x5C4758[254] == 0` and `[255] == 0`.
    fn pairfinal_enabled() -> [u8; 256] {
        let mut enabled = [1u8; 256];
        enabled[254] = 0;
        enabled[255] = 0;
        enabled
    }

    fn pairfinal_bytes(entries: &[u32]) -> Vec<u8> {
        entries
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect()
    }

    #[test]
    fn nearest_palette_index_matches_pairfinal_palette() {
        let enabled = pairfinal_enabled();
        for (color, expected) in [
            (0x00A0A0C8u32, 20usize),
            (0x00DCDC64, 84),
            (0x00CDCD6E, 196),
            (0x00BEBE78, 196),
            (0x00AFAF82, 196),
            (0x00A0A08C, 22),
        ] {
            assert_eq!(
                sub_555540_nearest_palette_index(color, &PAIRFINAL_PALETTE, &enabled),
                expected
            );
        }
        assert_eq!(PAIRFINAL_PALETTE[20], 0xFFB0B0B0);
        assert_eq!(PAIRFINAL_PALETTE[84], 0xFFD0FC5C);
    }

    #[test]
    fn format_decode_matches_pairfinal_format16_and_palette_fallback() {
        // pairfinal byte_5C448C = 0x10, dword_5C4754 = 0.
        assert_eq!(sub_5555e0_convert(0x00A0A0C8, 16, None), Some(42265));
        assert_eq!(sub_5555e0_convert(0xA0C8, 16, None), Some(1305));
        assert_eq!(sub_5555e0_convert(0xA0C8, 15, None), Some(33433));
        assert_eq!(sub_5555e0_convert(0x1234, 17, None), Some(0));
        assert_eq!(sub_5555e0_convert(0x1234, 24, None), Some(0x1234));
        assert_eq!(sub_5555e0_convert(0x00A0A0C8, 8, None), None);
        assert_eq!(
            sub_555540_nearest_palette_index(0x00A0A0C8, &PAIRFINAL_PALETTE, &pairfinal_enabled()),
            20
        );
        let mut table = vec![0u8; 32768];
        table[21145] = 0x5A;
        assert_eq!(sub_5555e0_convert(0x00A0A0C8, 8, Some(&table)), Some(0x5A));
    }

    #[test]
    fn forward_copy_5556f0_matches_pairfinal_palette_bytes() {
        let source = pairfinal_bytes(&PAIRFINAL_SKY_PALETTE[..2]);
        assert_eq!(source, [0xC8, 0xA0, 0xA0, 0x00, 0x64, 0xDC, 0xDC, 0x00]);
        let mut buffer = source.clone();
        buffer.extend_from_slice(&[0u8; 8]);
        sub_5556f0_forward_copy(&mut buffer, 0, 8, 1, 8);
        assert_eq!(&buffer[8..16], &source[..]);
    }

    #[test]
    fn memmove_555810_handles_forward_and_backward_overlap() {
        let base = pairfinal_bytes(&PAIRFINAL_SKY_PALETTE[..2]);
        let mut backward = base.clone();
        backward.extend_from_slice(&base);
        sub_555810_memmove(&mut backward, 0, 2, 4);
        assert_eq!(
            &backward[..8],
            &[0xC8, 0xA0, 0xC8, 0xA0, 0xA0, 0x00, 0xDC, 0x00]
        );

        let mut forward = base.clone();
        forward.extend_from_slice(&base);
        sub_555810_memmove(&mut forward, 2, 0, 4);
        assert_eq!(
            &forward[..8],
            &[0xA0, 0x00, 0x64, 0xDC, 0x64, 0xDC, 0xDC, 0x00]
        );

        let mut short = base.clone();
        short.extend_from_slice(&base);
        sub_555810_memmove(&mut short, 0, 1, 2);
        assert_eq!(&short[..4], &[0xC8, 0xC8, 0xA0, 0x00]);
    }

    #[test]
    fn memmove_u16_555880_scales_count_by_two() {
        let mut data = [0u8; 64];
        for (i, value) in PAIRFINAL_PALETTE[16..32].iter().enumerate() {
            data[i * 4..i * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        let original = data;
        sub_555880_memmove_u16(&mut data, 0, 16, 4);
        assert_eq!(&data[..8], &original[16..24]);
    }

    #[test]
    fn memmove_3byte_555890_scales_count_by_three() {
        let mut data = [0u8; 64];
        for (i, value) in PAIRFINAL_PALETTE[16..32].iter().enumerate() {
            data[i * 4..i * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        let original = data;
        sub_555890_memmove_3byte(&mut data, 0, 24, 4);
        assert_eq!(&data[..12], &original[24..36]);
    }

    #[test]
    fn memmove_u32_5558b0_scales_count_by_four() {
        let mut data = [0u8; 64];
        for (i, value) in PAIRFINAL_PALETTE[16..32].iter().enumerate() {
            data[i * 4..i * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        let original = data;
        sub_5558b0_memmove_u32(&mut data, 8, 32, 4);
        assert_eq!(&data[8..24], &original[32..48]);
    }

    #[test]
    fn bitfield_pack_roundtrips_pairfinal_sky_palette_word() {
        let old = 0x00A0A0C8u32;
        let packed = sub_5558d0_set_fields(old, 0xABC, 0xDEF);
        assert_eq!(packed, 0x0DEFAABC);
        assert_eq!(sub_555920_normalize(packed), packed);
        assert_eq!(sub_555920_normalize(old), old);
        assert_eq!(sub_555960_normalize(old), old);
    }

    #[test]
    fn channel_reorder_and_bias_match_pairfinal_sky_palette_bytes() {
        let row = pairfinal_bytes(&PAIRFINAL_SKY_PALETTE);
        let mut input = Vec::with_capacity(256);
        for _ in 0..8 {
            input.extend_from_slice(&row);
        }
        let mut swapped_out = [0u8; 512];
        sub_556880_reorder(&input, 8, &mut swapped_out, true, 5);
        assert_eq!(
            [
                swapped_out[2],
                swapped_out[6],
                swapped_out[10],
                swapped_out[14],
                swapped_out[18],
                swapped_out[22],
                swapped_out[26],
                swapped_out[30],
            ],
            [0xA5, 0x05, 0xE1, 0x05, 0xD2, 0x05, 0xC3, 0x05]
        );
        assert_eq!(&swapped_out[448 + 2..448 + 31], &swapped_out[2..31]);

        let mut plain_out = [0u8; 512];
        sub_556880_reorder(&input, 8, &mut plain_out, false, 5);
        assert_eq!(
            [
                plain_out[2],
                plain_out[6],
                plain_out[10],
                plain_out[14],
                plain_out[18],
                plain_out[22],
                plain_out[26],
                plain_out[30],
            ],
            [0x05, 0xA5, 0x05, 0xE1, 0x05, 0xD2, 0x05, 0xC3]
        );
    }

    #[test]
    fn sixteen_byte_keys_match_pairfinal_palette_words() {
        let a: [u8; 16] = pairfinal_bytes(&PAIRFINAL_PALETTE[20..24])
            .try_into()
            .unwrap();
        let b: [u8; 16] = pairfinal_bytes(&PAIRFINAL_PALETTE[84..88])
            .try_into()
            .unwrap();
        assert!(sub_556ea0_equal(&a, &a));
        assert!(!sub_556ea0_equal(&a, &b));
        for index in [0usize, 4, 6, 8, 15] {
            let mut changed = a;
            changed[index] ^= 0x01;
            assert!(!sub_556ea0_equal(&a, &changed));
            assert!(!sub_559170_equal(&a, &changed));
        }
        assert!(sub_559170_equal(&a, &a));
    }

    #[test]
    fn capture_state_appends_pairfinal_racer_slots_until_cap() {
        let racers = [
            6_692_248u32,
            6_695_020,
            6_697_792,
            6_700_564,
            6_703_336,
            6_706_108,
            6_708_880,
            6_711_652,
        ];
        let handles = [
            0x00A0A0C8u32,
            0x00DCDC64,
            0x00CDCD6E,
            0x00BEBE78,
            0x00AFAF82,
            0x00A0A08C,
            0x00919196,
            0x008282A0,
        ];
        let mut state = CaptureState5585b0::default();
        for (&object, &handle) in racers.iter().zip(handles.iter()) {
            assert!(sub_5585b0_capture(
                true, object, handle, false, true, &mut state
            ));
        }
        assert_eq!(state.objects, racers);
        assert_eq!(state.handles_a, handles);
        assert_eq!(state.handles_b, handles);
        assert_eq!(state.handles_c, handles);

        let before = state.clone();
        sub_5585b0_capture(false, 99, 7, false, true, &mut state);
        sub_5585b0_capture(true, 99, u32::MAX, false, true, &mut state);
        sub_5585b0_capture(true, 99, 7, true, true, &mut state);
        assert_eq!(state, before);
        sub_5585b0_capture(true, 99, 77, false, false, &mut state);
        assert_eq!(state.objects.len(), 9);
        assert_eq!(state.handles_a.len(), 9);
        assert_eq!(state.handles_b.len(), 9);
        assert_eq!(state.handles_c.len(), 8);

        let mut capped = CaptureState5585b0::default();
        for i in 0..70u32 {
            sub_5585b0_capture(true, 2000 + i, 1000 + i, false, true, &mut capped);
        }
        assert_eq!(capped.objects.len(), 70);
        assert_eq!(capped.objects[69], 2069);
        assert_eq!(capped.handles_a.len(), 64);
        assert_eq!(capped.handles_b.len(), 64);
        assert_eq!(capped.handles_c.len(), 64);
        assert_eq!(capped.handles_c[63], 1063);
    }

    #[test]
    fn uv_scale_matches_pairfinal_256_denominator() {
        let seed = [
            0.8035888671875f32,
            -0.12615966796875,
            -0.581573486328125,
            0.1021728515625,
            0.991973876953125,
            -0.073944091796875,
            1446.825927734375,
            -1446.825927734375,
        ];
        let mut vertices = [0f32; 64];
        for (i, value) in vertices.iter_mut().enumerate() {
            *value = seed[i % seed.len()];
        }
        assert!(sub_55b780_scale_uv(&mut vertices, 2, 256));
        assert_eq!(vertices[6].to_bits(), 0x40B4DA6E);
        assert_eq!(vertices[7].to_bits(), 0xC0B4DA6E);
        assert_eq!(vertices[32 + 22].to_bits(), 0x40B4DA6E);
        assert_eq!(vertices[32 + 23].to_bits(), 0xC0B4DA6E);
        assert_eq!(vertices[0], 0.8035888671875);
        assert_eq!(vertices[4], 0.991973876953125);
    }

    #[test]
    fn crcf_suffix_matches_pairfinal_literal() {
        let mut data = pairfinal_bytes(&PAIRFINAL_SKY_PALETTE[..2]);
        data.extend_from_slice(b"CRCF");
        data.extend_from_slice(&[0u8; 8]);
        assert_eq!(data.len(), 20);
        assert!(sub_55e280_has_crcf(&data));
        assert_eq!(u32::from_le_bytes(*b"CRCF"), 0x4643_5243);
        assert!(!sub_55e280_has_crcf(&data[..19]));
        let mut bad = data.clone();
        bad[8] = 0;
        assert!(!sub_55e280_has_crcf(&bad));
        assert!(!sub_55e280_has_crcf(&[0u8; 11]));
    }

    #[test]
    fn abs_wrappers_match_pairfinal_magnitudes() {
        // pairfinal racer0.progress_nodes = -22, race.sim_tick = 559.
        assert_eq!(sub_55f310_abs(-22), 22);
        assert_eq!(sub_55f310_abs(559), 559);
        assert_eq!(sub_55f530_abs(-22), 22);
        assert_eq!(sub_55f530_abs(559), 559);
        assert_eq!(sub_55f310_abs(0), 0);
        assert_eq!(sub_55f310_abs(i32::MIN), i32::MIN);
    }

    #[test]
    fn angle_units_use_decompiled_360_and_pairfinal_accumulator() {
        assert_eq!(sub_560490_angle_units(360), 1024);
        assert_eq!(sub_560490_angle_units(90), 256);
        assert_eq!(sub_560490_angle_units(-90), -256);
        assert_eq!(sub_560490_angle_units(45), 128);
        assert_eq!(sub_560490_angle_units(0), 0);
        // pairfinal racer0.steering_accumulator = 256.
        assert_eq!(sub_560490_angle_units(256), 728);
    }

    #[test]
    fn format_expand_matches_pairfinal_format16() {
        // pairfinal byte_5C448C = 0x10 and sky.palette[0] = 0x00A0A0C8.
        assert_eq!(sub_560630_expand(0x00A0A0C8, 16, true), (0xA0C8_A0C8, true));
        assert_eq!(
            sub_560630_expand(0x12345678, 15, false),
            (0x5678_5678, false)
        );
        assert_eq!(sub_560630_expand(0x5A, 8, true), (0x5A5A_5A5A, false));
        assert_eq!(sub_560630_expand(0xA, 4, true), (0xAA, false));
        assert_eq!(sub_560630_expand(0xDEADBEEF, 24, true), (0xDEADBEEF, false));
    }

    #[test]
    fn table_byte_map_uses_pairfinal_a12fb0() {
        let mut table = [0u32; 256];
        table[0xC8] = 0xC6600000;
        table[0xA0] = 0xC6C00000;
        table[0x64] = 0x46C80000;
        table[0xDC] = 0xC6100000;
        let input = pairfinal_bytes(&PAIRFINAL_SKY_PALETTE[..2]);
        let mut output = [0u32; 8];
        sub_5659a0_map(&input, &table, &mut output);
        assert_eq!(
            output,
            [0xC6600000, 0xC6C00000, 0xC6C00000, 0, 0x46C80000, 0xC6100000, 0xC6100000, 0]
        );
    }

    #[test]
    fn int16_unpack_to_float_matches_pairfinal_words() {
        // 0x00A0A0C8 yields i16 words -24376 and 160; -22 is racer0.progress_nodes.
        let input = [-24376i16, 160, -22, 559];
        let mut output = [0f32; 4];
        sub_565a20_convert(&input, &mut output);
        assert_eq!(output, [-24376.0, 160.0, -22.0, 559.0]);
    }

    #[test]
    fn rgb6_expand_rounding_matches_pairfinal_channels() {
        // sky.palette[0] = 0x00A0A0C8 -> 6-bit (B,G,R) = (50,40,40).
        let input = [[50u8, 40, 40], [63, 0, 32]];
        let mut output = [[0u8; 4]; 2];
        assert_eq!(sub_5779e0_expand6(&input, &mut output), 130);
        assert_eq!(output[0], [162, 162, 202, 255]);
        assert_eq!(output[1], [130, 0, 255, 255]);

        let mut all = vec![[0u8, 0, 0]; 256];
        all[255] = [63, 0, 32];
        let mut out_all = vec![[0u8; 4]; 256];
        sub_5779e0_expand6(&all, &mut out_all);
        assert_eq!(out_all[254][3], 0xFF);
        assert_eq!(out_all[255][3], 0x00);
    }

    #[test]
    fn rgb8_expand_matches_pairfinal_sky_palette_bytes() {
        let bytes = PAIRFINAL_SKY_PALETTE[0].to_le_bytes();
        let input = [[bytes[0], bytes[1], bytes[2]]];
        let mut output = [[0u8; 4]; 1];
        assert_eq!(sub_577ae0_expand8(&input, &mut output), 1);
        assert_eq!(output[0], [0xA0, 0xA0, 0xC8, 0xFF]);
    }

    #[test]
    fn converter_threshold_reset_matches_decompiled_0x10000() {
        assert_eq!(sub_57afc0_select(0, 0xFFFF), (false, 0));
        assert_eq!(sub_57afc0_select(0, 0x10000), (true, 1));
        assert_eq!(sub_57afc0_select(0, 0x10001), (true, 2));
        assert_eq!(sub_57afc0_select(0x20000, 0x30000), (false, 2));
        assert_eq!(sub_57afc0_select(0x10000, 0x10001), (true, 2));
        assert_eq!(sub_57afc0_select(0x10000, 0x10000), (false, 1));
        assert_eq!(sub_57afc0_select(0x20000, 0x10000), (true, 1));
        // pairfinal sky.palette[0] = 0x00A0A0C8 is above the threshold.
        assert_eq!(sub_57afc0_select(0x00A0A0C8, 0x00A0A0C8), (false, 2));
    }

    #[test]
    fn saturating_double_matches_pairfinal_palette_words() {
        let input = [
            0xA0C8u16 as i16, // pairfinal sky.palette[0] low word = -24376
            0x00A0u16 as i16,
            16383,
            16384,
            -16384,
            -16385,
        ];
        let mut output = [0i16; 6];
        sub_57b1a0_saturating_double(&input, &mut output);
        assert_eq!(output, [i16::MIN, 320, 32766, 32767, i16::MIN, i16::MIN]);
    }

    #[test]
    fn zero_helpers_clear_pairfinal_palette_slice() {
        let mut a = [0xFFB0B0B0u32, 0xFFD0FC5C, 0xFFCCA080, 0xFF989898];
        sub_57b220_zero_dwords(&mut a, 2);
        assert_eq!(a, [0, 0, 0xFFCCA080, 0xFF989898]);

        let mut b = [0xFFB0B0B0u32, 0xFFD0FC5C, 0xFFCCA080, 0xFF989898];
        sub_57c150_zero_dwords(&mut b, 3);
        assert_eq!(b, [0, 0, 0, 0xFF989898]);
    }

    #[test]
    fn vec2_accumulate_matches_pairfinal_camera_vectors() {
        let mut dst = [
            -79.74755096435547f32,
            8.628524780273438,
            64.19690704345703,
            -0.5862345099449158,
        ];
        let src = [
            0.8035888671875f32,
            -0.12615966796875,
            0.1021728515625,
            0.991973876953125,
        ];
        sub_57b400_add_pairs(&mut dst, &src);
        assert_eq!(
            dst,
            [
                -78.94396209716797f32,
                8.502365112304688,
                64.29907989501953,
                0.40573936700820923
            ]
        );
    }

    #[test]
    fn color_writer_matches_pairfinal_format16_offsets() {
        let mut buffer = [0u8; 32];
        let x_offsets = [0u32, 4, 8];
        let y_offsets = [0u32, 16];
        assert!(sub_57cd30_store_color(
            &mut buffer,
            1,
            1,
            (0, 3, 0, 2),
            &x_offsets,
            &y_offsets,
            16,
            0x00A0A0C8
        ));
        assert_eq!(&buffer[20..22], &[0xC8, 0xA0]);
        assert_eq!(buffer[22], 0);
        assert!(!sub_57cd30_store_color(
            &mut buffer,
            1,
            2,
            (0, 3, 0, 2),
            &x_offsets,
            &y_offsets,
            16,
            0xFFFF_FFFF
        ));
        assert!(sub_57cd30_store_color(
            &mut buffer,
            0,
            0,
            (0, 3, 0, 2),
            &x_offsets,
            &y_offsets,
            32,
            0x00A0A0C8
        ));
        assert_eq!(&buffer[0..4], &0x00A0A0C8u32.to_le_bytes());
        buffer[4] = 0x5A;
        assert!(sub_57cd30_store_color(
            &mut buffer,
            1,
            0,
            (0, 3, 0, 2),
            &x_offsets,
            &y_offsets,
            4,
            0x03
        ));
        assert_eq!(buffer[4], 0x3A); // odd x writes the high nibble
        buffer[8] = 0x5A;
        assert!(sub_57cd30_store_color(
            &mut buffer,
            2,
            0,
            (0, 3, 0, 2),
            &x_offsets,
            &y_offsets,
            4,
            0x07
        ));
        assert_eq!(buffer[8], 0x57); // even x writes the low nibble
        assert_eq!(&buffer[5..8], &[0, 0, 0]);
        assert!(sub_57cd30_store_color(
            &mut buffer,
            0,
            1,
            (0, 3, 0, 2),
            &x_offsets,
            &y_offsets,
            24,
            0x00A0A0C8
        ));
        assert_eq!(&buffer[16..19], &[0xC8, 0xA0, 0xA0]);
    }

    #[test]
    fn color_decoder_matches_pairfinal_format16_and_palette() {
        assert_eq!(
            sub_57cde0_to_argb(0xA0C8, 16, &PAIRFINAL_PALETTE),
            0xFFA01840
        );
        assert_eq!(
            sub_57cde0_to_argb(0xA0C8, 15, &PAIRFINAL_PALETTE),
            0xFF403040
        );
        assert_eq!(sub_57cde0_to_argb(0, 16, &PAIRFINAL_PALETTE), 0);
        assert_eq!(sub_57cde0_to_argb(20, 8, &PAIRFINAL_PALETTE), 0xFFB0B0B0);
        assert_eq!(
            sub_57cde0_to_argb(0x00A0A0C8, 24, &PAIRFINAL_PALETTE),
            0x00A0A0C8
        );
        assert_eq!(
            sub_57cde0_to_argb(0x00A0A0C8, 32, &PAIRFINAL_PALETTE),
            0x00A0A0C8
        );
    }

    #[test]
    fn flush_floats_5833b0_matches_pairfinal_camera_values() {
        let mut src = [0.8035888671875f32, -0.12615966796875, -0.581573486328125];
        let mut dest = [0f32; 4];
        let mut cursor = 0usize;
        assert_eq!(
            sub_5833b0_flush_floats(&mut src, 2, &mut dest, &mut cursor),
            2
        );
        assert_eq!(&dest[..2], &[0.8035888671875, -0.12615966796875]);
        assert_eq!(src[0], -0.581573486328125);
        assert_eq!(src[1], -0.12615966796875);
        assert_eq!(cursor, 2);

        let mut all_src = [1446.825927734375f32, -1446.825927734375];
        let mut all_dest = [0f32; 2];
        let mut all_cursor = 0usize;
        assert_eq!(
            sub_5833b0_flush_floats(&mut all_src, 4, &mut all_dest, &mut all_cursor),
            2
        );
        assert_eq!(all_dest, [1446.825927734375, -1446.825927734375]);
        assert_eq!(all_cursor, 2);
    }

    #[test]
    fn flush_pairs_583e90_matches_pairfinal_forward_values() {
        let mut src = [
            0.8035888671875f32,
            -0.12615966796875,
            -0.581573486328125,
            0.1021728515625,
        ];
        let mut dest = [0f32; 4];
        let mut cursor = 0usize;
        assert_eq!(
            sub_583e90_flush_pairs(&mut src, 1, &mut dest, &mut cursor),
            1
        );
        assert_eq!(&dest[..2], &[0.8035888671875, -0.12615966796875]);
        assert_eq!(&src[..2], &[-0.581573486328125, 0.1021728515625]);
        assert_eq!(cursor, 1);
    }

    #[test]
    fn flush_i16_5849c0_matches_pairfinal_progress_nodes() {
        let mut src = [-22i16, -19, -16, -13, -10, -7, -4, -1];
        let mut dest = [0i16; 8];
        let mut cursor = 0usize;
        assert_eq!(sub_5849c0_flush_i16(&mut src, 3, &mut dest, &mut cursor), 3);
        assert_eq!(&dest[..3], &[-22, -19, -16]);
        assert_eq!(&src[..5], &[-13, -10, -7, -4, -1]);
        assert_eq!(cursor, 3);
    }

    #[test]
    fn flush_i16_pairs_585500_matches_pairfinal_progress_nodes() {
        let mut src = [-22i16, -19, -16, -13];
        let mut dest = [0i16; 4];
        let mut cursor = 0usize;
        assert_eq!(
            sub_585500_flush_i16_pairs(&mut src, 1, &mut dest, &mut cursor),
            1
        );
        assert_eq!(&dest[..2], &[-22, -19]);
        assert_eq!(&src[..2], &[-16, -13]);
        assert_eq!(cursor, 1);
    }
}
