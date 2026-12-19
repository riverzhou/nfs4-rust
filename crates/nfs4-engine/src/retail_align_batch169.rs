//! Alignment batch 169: retail 4.50 functions in `0x00500000..0x00590000`.
//!
//! Each item re-expresses one `re/decompiled/all/` Hex-Rays body as safe Rust.
//! The tests pin the decompiler's constants and arithmetic, plus the
//! `build/rdc/pairfinal.full.bin` values noted on the individual functions.
#![allow(dead_code)]

/// Result of the `sub_583xxx` / `sub_584xxx` / `sub_587xxx` object initialisers:
/// the object size returned in `eax`, and the two callback slots they fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InitCallbacks {
    pub size: u32,
    pub first: u32,
    pub second: u32,
}

fn put_u16_le(bytes: &mut [u8], offset: usize, value: u16) {
    bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn put_u32_le(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

// ---------------------------------------------------------------------------
// Sparse intrusive-list builders (0x522EF0, 0x523290, 0x523450)
// ---------------------------------------------------------------------------

fn link_nonzero_pairs(
    mut head: u32,
    mut tail: u32,
    pairs: &[[u32; 2]],
) -> (u32, u32, Vec<(u32, u32)>) {
    let mut writes = Vec::new();
    for &[node, next_tail] in pairs {
        if node == 0 {
            continue;
        }
        if head != 0 {
            // `*(u32 *)tail = node`
            writes.push((tail, node));
        } else {
            head = node;
        }
        tail = next_tail;
    }
    (head, tail, writes)
}

/// `sub_522EF0`: thread the non-zero `(node, tail)` pairs of a 1600-entry table
/// (walked backwards in retail) onto an existing head/tail pair.  The caller's
/// `qword_829058` supplies the initial head/tail and receives the result.
pub fn sub_522ef0_link_sparse(
    head: u32,
    tail: u32,
    pairs: &[[u32; 2]],
) -> (u32, u32, Vec<(u32, u32)>) {
    link_nonzero_pairs(head, tail, &pairs[..pairs.len().min(1600)])
}

/// `sub_523290`: the 4000-entry variant, active only when `dword_8287C8 == 0`.
/// Unlike 0x522EF0, its head-is-null branch copies both words of every pair
/// before a non-zero node sticks in the head.
pub fn sub_523290_link_sparse(
    head: u32,
    tail: u32,
    enabled_when_flag_zero: bool,
    pairs: &[[u32; 2]],
) -> (u32, u32, Vec<(u32, u32)>) {
    if !enabled_when_flag_zero {
        return (head, tail, Vec::new());
    }
    let mut low = head;
    let mut high = tail;
    let mut writes = Vec::new();
    for &[node, next_tail] in pairs.iter().take(4000) {
        if low != 0 {
            if node != 0 {
                writes.push((high, node));
                high = next_tail;
            }
        } else {
            low = node;
            high = next_tail;
        }
    }
    (low, high, writes)
}

/// `sub_523450`: the second 1600-entry variant, active when `dword_8287C8 != 0`.
pub fn sub_523450_link_sparse(
    head: u32,
    tail: u32,
    enabled_when_flag_nonzero: bool,
    pairs: &[[u32; 2]],
) -> (u32, u32, Vec<(u32, u32)>) {
    if !enabled_when_flag_nonzero {
        return (head, tail, Vec::new());
    }
    link_nonzero_pairs(head, tail, &pairs[..pairs.len().min(1600)])
}

// ---------------------------------------------------------------------------
// Doubly-linked list helpers (0x52C9F0, 0x545520)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Node52c9f0 {
    pub prev: Option<usize>,
    pub next: Option<usize>,
    pub value: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct List52c9f0 {
    pub head: Option<usize>,
    pub cursor: Option<usize>,
    pub tail: Option<usize>,
    pub free: Option<usize>,
    pub nodes: Vec<Node52c9f0>,
}

/// `sub_52C9F0`: unlink `index` from the doubly-linked list at `a1[19]` /
/// `a1[21]`, repair the cursor at `a1[20]`, clear node dword 1 and push the
/// node onto the free list at `a1[22]`.
pub fn sub_52c9f0_unlink(list: &mut List52c9f0, index: usize) {
    let node = list.nodes[index].clone();
    if list.head == Some(index) {
        list.head = node.next;
    } else if let Some(prev) = node.prev {
        list.nodes[prev].next = node.next;
    }
    if list.tail == Some(index) {
        list.tail = node.prev;
    } else if let Some(next) = node.next {
        list.nodes[next].prev = node.prev;
    }
    if list.cursor == Some(index) {
        list.cursor = node.next.or(node.prev);
    }
    list.nodes[index].value = 0;
    list.nodes[index].next = list.free;
    list.free = Some(index);
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkNode545520 {
    pub prev: Option<usize>,
    pub next: Option<usize>,
    pub word0: u16,
    pub byte3: u8,
}

/// `sub_545520`: unlink a node through its `+16` (prev) and `+20` (next)
/// fields, zero its first word and clear bit 6 (`0x40`) of byte 3.
pub fn sub_545520_unlink(nodes: &mut [LinkNode545520], index: usize) -> u8 {
    let prev = nodes[index].prev;
    let next = nodes[index].next;
    if let Some(prev) = prev {
        nodes[prev].next = next;
    }
    if let Some(next) = next {
        nodes[next].prev = prev;
    }
    nodes[index].word0 = 0;
    let byte3 = nodes[index].byte3 & !0x40;
    nodes[index].byte3 = byte3;
    byte3
}

// ---------------------------------------------------------------------------
// Palette / pixel formats (0x532450, 0x534BA0, 0x568CB8, 0x568D33,
// 0x568E5D, 0x56B930)
// ---------------------------------------------------------------------------

/// `sub_532450`: one byte of the object at `+16` becomes a 16-bit colour by
/// picking nibbles 4..7, 12..15 and 20..23 of `palette[index]`; index `0xFF`
/// produces zero.  The function finally writes header byte `0x6D`.
pub const SUB_532450_HEADER: u8 = 0x6D;

pub fn sub_532450_expand_palette(indices: &[u8], palette: &[u32; 256]) -> Vec<u16> {
    indices
        .iter()
        .map(|&index| {
            if index == 0xFF {
                0
            } else {
                let colour = palette[index as usize];
                let low = ((colour & 0x0000_00F0) >> 4) as u16;
                let mid = ((colour & 0x0000_F000) >> 8) as u16;
                let high = (((colour & 0x00F0_0000) >> 12) | 0x8000) as u16;
                low | mid | high
            }
        })
        .collect()
}

/// `sub_534BA0`: copy a `size x size` rectangle whose top-left is `(x0, y0)`
/// from a `width x height` word array, zero-filling samples outside the source.
pub fn sub_534ba0_copy_rect(
    src: &[u16],
    width: usize,
    height: usize,
    x0: usize,
    y0: usize,
    size: usize,
) -> Vec<u16> {
    let mut out = Vec::with_capacity(size.saturating_mul(size));
    for row in y0..y0 + size {
        for column in x0..x0 + size {
            if column < width && row < height {
                out.push(src.get(column + width * row).copied().unwrap_or(0));
            } else {
                out.push(0);
            }
        }
    }
    out
}

/// `sub_568CB8`: for every 16-bit word, keep bits 0..4 and move bits 6..15
/// down by one: `(word & 0x1F) | ((word & 0xFFC0) >> 1)`.
pub fn sub_568cb8_compress_words(src: &[u16]) -> Vec<u16> {
    src.iter()
        .map(|&word| (word & 0x1F) | ((word & 0xFFC0) >> 1))
        .collect()
}

/// `sub_568D33`: for every 16-bit word, keep bits 0..4 and move bits 5..14
/// up by one: `(word & 0x1F) | ((word & 0x7FE0) << 1)`.
pub fn sub_568d33_expand_words(src: &[u16]) -> Vec<u16> {
    src.iter()
        .map(|&word| (word & 0x1F) | ((word & 0x7FE0) << 1))
        .collect()
}

/// `sub_568E5D`: turn `count` packed 24-bit pixels into dwords.  The retail
/// body reads an unaligned 32-bit word at every 3-byte input stride, byte
/// swaps it and ORs `0xFF00_0000`, so the fourth byte overlaps the next pixel.
pub fn sub_568e5d_rgb24_to_argb(src: &[u8], count: usize) -> Vec<u32> {
    let mut out = Vec::with_capacity(count);
    for pixel in 0..count {
        let offset = pixel * 3;
        let word = u32::from_le_bytes([
            src[offset],
            src[offset + 1],
            src[offset + 2],
            src[offset + 3],
        ]);
        out.push(word.swap_bytes() | 0xFF00_0000);
    }
    out
}

/// `dword_5C6D80` read from `pairfinal.full.bin` is `0`.
pub const SUB_56B930_TRANSPARENT_KEY: u32 = 0;

/// `sub_56B930`: convert 16-bit colours using source bits 15..12, 10..7 and
/// 4..1; a value equal to `key` becomes zero and the output always has 0xF000.
pub fn sub_56b930_convert(src: &[u16], key: u32) -> Vec<u16> {
    src.iter()
        .map(|&word| {
            let value = word as u32;
            if value == key {
                0
            } else {
                let high = ((value >> 12) & 0xF) << 8;
                let mid = ((value >> 7) & 0xF) << 4;
                let low = (value >> 1) & 0xF;
                (0xF000 | high | mid | low) as u16
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Mode reset / layout parameters (0x5398C0, 0x53E0B0, 0x542AB0)
// ---------------------------------------------------------------------------

/// `sub_5398C0`: clear `last_index + 1` dwords and reset the four mode bytes.
/// `pairfinal.full.bin` has `dword_655B9C = 0x87` (135) and `dword_7C4CE4 = 0`.
pub fn sub_5398c0_reset(mode: i32, last_index: i32) -> (usize, [u8; 4]) {
    let cleared = if last_index >= 0 {
        last_index as usize + 1
    } else {
        0
    };
    let mode_bytes = if mode == 4 {
        [0x00, 0x00, 0x00, 0x00]
    } else {
        [0xFF, 0x7F, 0x00, 0x00]
    };
    (cleared, mode_bytes)
}

/// `sub_53E0B0`: compute the eight arguments handed to `sub_5378D0`:
/// `96*a1+249`, `90*a2+60+a4`, `a3+90*a2+60+a4`, `96*a1+345`, then four
/// copies of `335544319` (`0x13FFFFFF`).
pub fn sub_53e0b0_rect_args(a1: i32, a2: i32, a3: i32, a4: i32) -> [i32; 8] {
    let top = a2.wrapping_mul(90).wrapping_add(60).wrapping_add(a4);
    [
        a1.wrapping_mul(96).wrapping_add(249),
        top,
        a3.wrapping_add(top),
        a1.wrapping_mul(96).wrapping_add(345),
        0x13FF_FFFF,
        0x13FF_FFFF,
        0x13FF_FFFF,
        0x13FF_FFFF,
    ]
}

/// `sub_542AB0`: when `dword_853B5C & 1` is set, scale the `sub_54CE80`
/// result by `200 / 65536`, truncated toward zero.  The gate is 1 in the
/// pairfinal dump (`dword_853B5C = 0x22F`).
pub fn sub_542ab0_scale(enabled: bool, value: i32) -> Option<i32> {
    enabled.then(|| value.wrapping_mul(200) / 65536)
}

// ---------------------------------------------------------------------------
// Small affine helpers (0x54AF73..0x54AF9A)
// ---------------------------------------------------------------------------

/// `sub_54AF73`: `512 - a1`.
pub fn sub_54af73(a1: i32) -> i32 {
    512_i32.wrapping_sub(a1)
}

/// `sub_54AF7D`: `a1 + 256`.
pub fn sub_54af7d(a1: i32) -> i32 {
    a1.wrapping_add(256)
}

/// `sub_54AF85`: `-a1`.
pub fn sub_54af85(a1: i32) -> i32 {
    a1.wrapping_neg()
}

/// `sub_54AF8A`: `a1 - 256`.
pub fn sub_54af8a(a1: i32) -> i32 {
    a1.wrapping_sub(256)
}

/// `sub_54AF92`: `a1 - 512`.
pub fn sub_54af92(a1: i32) -> i32 {
    a1.wrapping_sub(512)
}

/// `sub_54AF9A`: `-a1 - 256`.
pub fn sub_54af9a(a1: i32) -> i32 {
    a1.wrapping_neg().wrapping_sub(256)
}

// ---------------------------------------------------------------------------
// Matrix transform, split helper, 64-bit shifts, audio scale
// ---------------------------------------------------------------------------

/// `sub_54BB90`: transform `vectors` (groups of three floats) by the
/// column-strided 3x3 matrix and add the translation.  Products accumulate in
/// the x87 double temporaries before being stored back as `f32`.
pub fn sub_54bb90_transform(
    vectors: &[f32],
    matrix: &[f32; 9],
    translation: &[f32; 3],
) -> Vec<f32> {
    let mut out = Vec::with_capacity(vectors.len());
    for vector in vectors.chunks_exact(3) {
        let x = f64::from(vector[0]);
        let y = f64::from(vector[1]);
        let z = f64::from(vector[2]);
        let rx = x * f64::from(matrix[0]) + y * f64::from(matrix[3]) + z * f64::from(matrix[6]);
        let ry = x * f64::from(matrix[1]) + y * f64::from(matrix[4]) + z * f64::from(matrix[7]);
        let rz = x * f64::from(matrix[2]) + y * f64::from(matrix[5]) + z * f64::from(matrix[8]);
        out.push(rx as f32 + translation[0]);
        out.push(ry as f32 + translation[1]);
        out.push(rz as f32 + translation[2]);
    }
    out
}

/// `sub_557550`: split `packed` into the 8-bit and 24-bit masks passed with
/// `context` to `sub_56F9F0`.
pub fn sub_557550_split(packed: u32, context: u32) -> (u32, u32, u32) {
    (packed & 0xFF00_0000, packed & 0x00FF_FFFF, context)
}

/// `sub_568950`: 64-bit left shift of `(high << 32) | low`; returns the new
/// low and high dwords.  The shift count is the x86-masked low six bits.
pub fn sub_568950_shl64(low: u32, high: u32, count: u32) -> (u32, u32) {
    let shift = count & 63;
    if shift >= 32 {
        (0, low << (shift - 32))
    } else if shift == 0 {
        (low, high)
    } else {
        (low << shift, (low >> (32 - shift)) | (high << shift))
    }
}

/// `sub_5689D0`: 64-bit right shift of `(high << 32) | low`.  The decompiled
/// `shift >= 32` branch uses a signed right shift of the high dword, while the
/// `shift < 32` branch shifts the high dword logically.
pub fn sub_5689d0_shr64(low: u32, high: u32, count: u32) -> (u32, u32) {
    let shift = count & 63;
    if shift >= 32 {
        (((high as i32) >> (shift - 32)) as u32, 0)
    } else if shift == 0 {
        (low, high)
    } else {
        (((high << (32 - shift)) | (low >> shift)), high >> shift)
    }
}

/// `sub_579530`: centre a 15-bit sample around `0x4000` and multiply by the
/// second operand, arithmetic-shifting the product right by 14.
pub fn sub_579530_scale(sample: i32, gain: i32) -> i32 {
    gain.wrapping_mul((sample & 0x7FFF) - 0x4000) >> 14
}

// ---------------------------------------------------------------------------
// Formatting and sorting helpers (0x5706F0, 0x515270)
// ---------------------------------------------------------------------------

/// `sub_5706F0`: render a 16-byte signature as the retail `EAGAME:` string.
pub fn sub_5706f0_format(signature: &[u8; 16]) -> String {
    let dword = u32::from_le_bytes([signature[0], signature[1], signature[2], signature[3]]);
    let word0 = u16::from_le_bytes([signature[4], signature[5]]);
    let word1 = u16::from_le_bytes([signature[6], signature[7]]);
    format!(
        "EAGAME:{:08x}.{:04x}{:04x}.{:02x}{:02x}{:02x}{:02x}.{:02x}{:02x}{:02x}{:02x}",
        dword,
        word0,
        word1,
        signature[8],
        signature[9],
        signature[10],
        signature[11],
        signature[12],
        signature[13],
        signature[14],
        signature[15]
    )
}

/// `sub_515270`: descending comparator.  When `rank_mode` is set (a4 non-null
/// and word `+156 == 1`) compare the unsigned words at `+50`; otherwise
/// compare the two C strings (`left_name` is a3, `right_name` is a2).
/// Returns 0 for equal, -1 when the left item sorts first, else 1.
pub fn sub_515270_compare(
    left_rank: u16,
    right_rank: u16,
    left_name: &[u8],
    right_name: &[u8],
    rank_mode: bool,
) -> i32 {
    if rank_mode {
        if left_rank == right_rank {
            0
        } else if left_rank > right_rank {
            -1
        } else {
            1
        }
    } else {
        match left_name.cmp(right_name) {
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => -1,
            std::cmp::Ordering::Less => 1,
        }
    }
}

// ---------------------------------------------------------------------------
// Structured object initialisers (0x583368..0x587D38)
// ---------------------------------------------------------------------------

/// `sub_583368`: initialise nine dwords and return 144 with callbacks
/// `0x005831D4` / `0x005831D0`.
pub fn sub_583368_init(fields: &mut [u32; 9], a2: u32, a3: u32) -> InitCallbacks {
    fields[7] = 0;
    fields[8] = 0;
    fields[1] = 0;
    fields[2] = 0;
    fields[5] = a3;
    fields[6] = a2;
    InitCallbacks {
        size: 144,
        first: 0x0058_31D4,
        second: 0x0058_31D0,
    }
}

/// `sub_5839BC`: initialise nine dwords, set field 5 to 1 and field 6 to a1;
/// the first callback is `0x00583800`, the second output is zero.
pub fn sub_5839bc_init(fields: &mut [u32; 9], a1: u32) -> InitCallbacks {
    fields[5] = 1;
    fields[7] = 0;
    fields[8] = 0;
    fields[1] = 0;
    fields[2] = 0;
    fields[6] = a1;
    InitCallbacks {
        size: 144,
        first: 0x0058_3800,
        second: 0,
    }
}

/// `sub_583E38`: initialise eleven dwords and return 260 with callbacks
/// `0x00583C84` / `0x00583C80`.
pub fn sub_583e38_init(fields: &mut [u32; 11], a2: u32, a3: u32) -> InitCallbacks {
    fields[9] = 0;
    fields[10] = 0;
    fields[1] = 0;
    fields[2] = 0;
    fields[3] = 0;
    fields[4] = 0;
    fields[7] = a3;
    fields[8] = a2;
    InitCallbacks {
        size: 260,
        first: 0x0058_3C84,
        second: 0x0058_3C80,
    }
}

/// `sub_58452C`: set field 7 to 1, clear fields 1..4 and 9..10, store a1 in
/// field 8; returns 260 with first callback `0x00584380`.
pub fn sub_58452c_init(fields: &mut [u32; 11], a1: u32) -> InitCallbacks {
    fields[7] = 1;
    fields[9] = 0;
    fields[10] = 0;
    fields[1] = 0;
    fields[2] = 0;
    fields[3] = 0;
    fields[4] = 0;
    fields[8] = a1;
    InitCallbacks {
        size: 260,
        first: 0x0058_4380,
        second: 0,
    }
}

/// `sub_584984`: byte-addressed initialiser at offsets 4, 6, 16, 20, 24 and
/// 28; returns 84 with callbacks `0x005847F4` / `0x005847F0`.
pub fn sub_584984_init(bytes: &mut [u8], a2: u32, a3: u32) -> InitCallbacks {
    put_u32_le(bytes, 24, 0);
    put_u16_le(bytes, 28, 0);
    put_u16_le(bytes, 6, 0);
    put_u16_le(bytes, 4, 0);
    put_u32_le(bytes, 16, a3);
    put_u32_le(bytes, 20, a2);
    InitCallbacks {
        size: 84,
        first: 0x0058_47F4,
        second: 0x0058_47F0,
    }
}

/// `sub_584FF8`: the byte-addressed twin of 0x584984 with field `+16 = 1`,
/// field `+20 = a1` and single callback `0x00584E10`.
pub fn sub_584ff8_init(bytes: &mut [u8], a1: u32) -> InitCallbacks {
    put_u32_le(bytes, 16, 1);
    put_u32_le(bytes, 24, 0);
    put_u16_le(bytes, 28, 0);
    put_u16_le(bytes, 6, 0);
    put_u16_le(bytes, 4, 0);
    put_u32_le(bytes, 20, a1);
    InitCallbacks {
        size: 84,
        first: 0x0058_4E10,
        second: 0,
    }
}

/// `sub_5854AC`: initialise bytes/dwords at 4, 6, 8, 10, 20, 24, 28 and 32;
/// returns 144 with callbacks `0x005852D4` / `0x005852D0`.
pub fn sub_5854ac_init(bytes: &mut [u8], a2: u32, a3: u32) -> InitCallbacks {
    put_u32_le(bytes, 28, 0);
    put_u16_le(bytes, 32, 0);
    put_u16_le(bytes, 6, 0);
    put_u16_le(bytes, 4, 0);
    put_u16_le(bytes, 10, 0);
    put_u16_le(bytes, 8, 0);
    put_u32_le(bytes, 20, a3);
    put_u32_le(bytes, 24, a2);
    InitCallbacks {
        size: 144,
        first: 0x0058_52D4,
        second: 0x0058_52D0,
    }
}

/// `sub_585BD4`: set dword `+20 = 1`, clear `+28` and `+32` plus words 4..10
/// and store a1 at `+24`; returns 144 with first callback `0x00585A20`.
pub fn sub_585bd4_init(bytes: &mut [u8], a1: u32) -> InitCallbacks {
    put_u32_le(bytes, 20, 1);
    put_u32_le(bytes, 28, 0);
    put_u32_le(bytes, 32, 0);
    put_u16_le(bytes, 6, 0);
    put_u16_le(bytes, 4, 0);
    put_u16_le(bytes, 10, 0);
    put_u16_le(bytes, 8, 0);
    put_u32_le(bytes, 24, a1);
    InitCallbacks {
        size: 144,
        first: 0x0058_5A20,
        second: 0,
    }
}

/// `sub_5861F0`: set dwords 849..852 to 1,0,0,0 and return 3412 with first
/// callback `0x00586060`.
pub fn sub_5861f0_init(fields: &mut [u32]) -> InitCallbacks {
    fields[849] = 1;
    fields[850] = 0;
    fields[851] = 0;
    fields[852] = 0;
    InitCallbacks {
        size: 3412,
        first: 0x0058_6060,
        second: 0,
    }
}

/// `sub_5867B0`: same field writes as 0x5861F0, first callback `0x005865F0`.
pub fn sub_5867b0_init(fields: &mut [u32]) -> InitCallbacks {
    fields[849] = 1;
    fields[850] = 0;
    fields[851] = 0;
    fields[852] = 0;
    InitCallbacks {
        size: 3412,
        first: 0x0058_65F0,
        second: 0,
    }
}

/// `sub_587B34`: fill seven dwords (`a3+a5`, `a5+2`, ...) and return 28 with
/// callbacks `0x00587A54` / `0x00587A50`.
pub fn sub_587b34_init(fields: &mut [u32; 7], a2: u32, a3: u32, a4: u32, a5: u32) -> InitCallbacks {
    fields[1] = 0;
    fields[0] = a2;
    fields[2] = a4;
    fields[3] = a3.wrapping_add(a5);
    fields[5] = a3;
    fields[4] = a5.wrapping_add(2);
    fields[6] = a5;
    InitCallbacks {
        size: 28,
        first: 0x0058_7A54,
        second: 0x0058_7A50,
    }
}

/// `sub_587C10`: fill eight dwords (`a6+a5`, `a6+2`, ...) and return 32 with
/// callback `0x00587B80`.
pub fn sub_587c10_init(
    fields: &mut [u32; 8],
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
) -> InitCallbacks {
    fields[1] = 0;
    fields[0] = a2;
    fields[2] = a4;
    fields[3] = a3;
    fields[4] = a6.wrapping_add(a5);
    fields[5] = a6.wrapping_add(2);
    fields[7] = a6;
    fields[6] = a5;
    InitCallbacks {
        size: 32,
        first: 0x0058_7B80,
        second: 0,
    }
}

/// `sub_587D38`: set the leading dword to 1, fill the remaining six and return
/// 28 with callback `0x00587C50`.
pub fn sub_587d38_init(fields: &mut [u32; 7], a2: u32, a4: u32) -> InitCallbacks {
    fields[0] = 1;
    fields[1] = 0;
    fields[2] = 0;
    fields[3] = a2.wrapping_add(a4);
    fields[5] = a2;
    fields[4] = a4.wrapping_add(2);
    fields[6] = a4;
    InitCallbacks {
        size: 28,
        first: 0x0058_7C50,
        second: 0,
    }
}

/// `sub_585E98`: clamp 17-bit inputs; values in `0x8000..0x10000` become
/// `0x7FFF`, values in `0x10000..0x18000` become `0x8000`, the rest is stored
/// as the low 16 bits of the masked value.
pub fn sub_585e98_clamp_words(src: &[u32]) -> Vec<u16> {
    src.iter()
        .map(|&raw| {
            let masked = raw & 0x1FFFF;
            let value = if masked > 0x7FFF && masked < 0x18000 {
                if masked >= 0x10000 {
                    0x8000
                } else {
                    0x7FFF
                }
            } else {
                masked
            };
            value as u16
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sparse_link_522ef0_523290_523450_take_1600_or_4000() {
        let pairs = [[0u32, 99], [0x100, 0x120], [0x200, 0x220], [0, 0]];
        let (head, tail, writes) = sub_522ef0_link_sparse(0, 0, &pairs);
        assert_eq!((head, tail), (0x100, 0x220));
        assert_eq!(writes, vec![(0x120, 0x200)]);

        let (head, tail, writes) = sub_522ef0_link_sparse(0x50, 0x70, &pairs);
        assert_eq!((head, tail), (0x50, 0x220));
        assert_eq!(writes, vec![(0x70, 0x100), (0x120, 0x200)]);

        // 522EF0 and 523450 read exactly 1600 entries; 523290 reads 4000.
        let mut many = vec![[0u32, 0u32]; 4001];
        many[1599] = [0x10, 0x11];
        many[1600] = [0x20, 0x21];
        many[3999] = [0x30, 0x31];
        many[4000] = [0x40, 0x41];
        let (head, tail, _) = sub_522ef0_link_sparse(0, 0, &many);
        assert_eq!((head, tail), (0x10, 0x11));
        let (head, tail, _) = sub_523450_link_sparse(0, 0, true, &many);
        assert_eq!((head, tail), (0x10, 0x11));
        let (head, tail, _) = sub_523290_link_sparse(0, 0, true, &many);
        assert_eq!((head, tail), (0x10, 0x31));
        assert_eq!(
            sub_523290_link_sparse(0x50, 0x70, false, &many),
            (0x50, 0x70, Vec::new())
        );
        assert_eq!(
            sub_523450_link_sparse(0x50, 0x70, false, &many),
            (0x50, 0x70, Vec::new())
        );
    }

    #[test]
    fn list_52c9f0_unlink_repairs_links_cursor_and_free_list() {
        let mut list = List52c9f0 {
            head: Some(0),
            cursor: Some(1),
            tail: Some(2),
            free: None,
            nodes: vec![
                Node52c9f0 {
                    prev: None,
                    next: Some(1),
                    value: 10,
                },
                Node52c9f0 {
                    prev: Some(0),
                    next: Some(2),
                    value: 20,
                },
                Node52c9f0 {
                    prev: Some(1),
                    next: None,
                    value: 30,
                },
            ],
        };
        sub_52c9f0_unlink(&mut list, 1);
        assert_eq!(list.head, Some(0));
        assert_eq!(list.tail, Some(2));
        assert_eq!(list.cursor, Some(2));
        assert_eq!(list.free, Some(1));
        assert_eq!(list.nodes[0].next, Some(2));
        assert_eq!(list.nodes[2].prev, Some(0));
        assert_eq!(list.nodes[1].value, 0);
        assert_eq!(list.nodes[1].next, None);

        sub_52c9f0_unlink(&mut list, 2);
        assert_eq!(list.head, Some(0));
        assert_eq!(list.tail, Some(0));
        assert_eq!(list.free, Some(2));
        assert_eq!(list.nodes[2].next, Some(1));
        assert_eq!(list.nodes[0].next, None);
    }

    #[test]
    fn unlink_545520_clears_word_and_bit6() {
        let mut nodes = vec![
            LinkNode545520 {
                prev: None,
                next: Some(1),
                word0: 0x1111,
                byte3: 0x00,
            },
            LinkNode545520 {
                prev: Some(0),
                next: Some(2),
                word0: 0xBEEF,
                byte3: 0x7F,
            },
            LinkNode545520 {
                prev: Some(1),
                next: None,
                word0: 0x2222,
                byte3: 0x00,
            },
        ];
        assert_eq!(sub_545520_unlink(&mut nodes, 1), 0x3F);
        assert_eq!(nodes[0].next, Some(2));
        assert_eq!(nodes[2].prev, Some(0));
        assert_eq!(nodes[1].word0, 0);
        assert_eq!(nodes[1].byte3, 0x3F);
        assert_eq!(nodes[1].next, Some(2));
        assert_eq!(nodes[0].word0, 0x1111);
        assert_eq!(nodes[2].word0, 0x2222);
    }

    #[test]
    fn palette_expand_532450_matches_nibble_constants() {
        let mut palette = [0u32; 256];
        palette[0x01] = 0x00A0_B0C0;
        palette[0x02] = 0xFFFF_FFFF;
        palette[0x03] = 0x0012_3450;
        let expanded = sub_532450_expand_palette(&[0x01, 0x02, 0x03, 0xFF], &palette);
        assert_eq!(expanded, vec![0x8ABC, 0x8FFF, 0x8135, 0]);
        assert_eq!(SUB_532450_HEADER, 0x6D);
    }

    #[test]
    fn clip_534ba0_zero_pads_outside_bounds() {
        let src = [1u16, 2, 3, 4, 5, 6];
        let out = sub_534ba0_copy_rect(&src, 3, 2, 1, 0, 3);
        assert_eq!(out, vec![2, 3, 0, 5, 6, 0, 0, 0, 0]);
        assert_eq!(sub_534ba0_copy_rect(&src, 3, 2, 0, 0, 1), vec![1]);
    }

    #[test]
    fn reset_5398c0_matches_pairfinal_135_and_mode() {
        assert_eq!(sub_5398c0_reset(0, 135), (136, [0xFF, 0x7F, 0, 0]));
        assert_eq!(sub_5398c0_reset(4, 135), (136, [0, 0, 0, 0]));
        assert_eq!(sub_5398c0_reset(0, -1), (0, [0xFF, 0x7F, 0, 0]));
        assert_eq!(sub_5398c0_reset(4, 0), (1, [0, 0, 0, 0]));
    }

    #[test]
    fn rect_53e0b0_uses_96_90_and_335544319() {
        assert_eq!(
            sub_53e0b0_rect_args(2, 3, 5, 7),
            [
                441,
                337,
                342,
                537,
                0x13FF_FFFF,
                0x13FF_FFFF,
                0x13FF_FFFF,
                0x13FF_FFFF
            ]
        );
        assert_eq!(sub_53e0b0_rect_args(0, 0, 0, 0)[..4], [249, 60, 60, 345]);
    }

    #[test]
    fn scale_542ab0_truncates_200_over_65536() {
        assert_eq!(sub_542ab0_scale(false, 1000), None);
        assert_eq!(sub_542ab0_scale(true, 0), Some(0));
        assert_eq!(sub_542ab0_scale(true, 327), Some(0));
        assert_eq!(sub_542ab0_scale(true, 328), Some(1));
        assert_eq!(sub_542ab0_scale(true, 1000), Some(3));
        assert_eq!(sub_542ab0_scale(true, -328), Some(-1));
        assert_eq!(sub_542ab0_scale(true, -1000), Some(-3));
    }

    #[test]
    fn affine_54af_helpers_match_256_512_constants() {
        assert_eq!(sub_54af73(100), 412);
        assert_eq!(sub_54af7d(100), 356);
        assert_eq!(sub_54af85(100), -100);
        assert_eq!(sub_54af8a(100), -156);
        assert_eq!(sub_54af92(100), -412);
        assert_eq!(sub_54af9a(100), -356);
        assert_eq!(sub_54af73(-100), 612);
        assert_eq!(sub_54af7d(-100), 156);
        assert_eq!(sub_54af85(-100), 100);
        assert_eq!(sub_54af9a(-100), -156);
    }

    #[test]
    fn matrix_54bb90_transforms_and_translates_vectors() {
        let matrix = [1.0f32, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 3.0];
        let translation = [10.0f32, 20.0, 30.0];
        let vectors = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0];
        assert_eq!(
            sub_54bb90_transform(&vectors, &matrix, &translation),
            vec![11.0f32, 24.0, 39.0, 14.0, 30.0, 48.0]
        );
        assert!(sub_54bb90_transform(&[], &matrix, &translation).is_empty());
    }

    #[test]
    fn split_557550_masks_24_and_8_bits() {
        assert_eq!(
            sub_557550_split(0xDEAD_BEEF, 0x1234),
            (0xDE00_0000, 0x00AD_BEEF, 0x1234)
        );
        assert_eq!(sub_557550_split(0x00FF_FFFF, 0), (0, 0x00FF_FFFF, 0));
        assert_eq!(sub_557550_split(0, 7), (0, 0, 7));
    }

    #[test]
    fn shifts_568950_5689d0_match_64bit_halves() {
        let (low, high) = (0x9ABC_DEF0u32, 0x1234_5678u32);
        assert_eq!(sub_568950_shl64(low, high, 0), (low, high));
        assert_eq!(sub_568950_shl64(low, high, 8), (0xBCDE_F000, 0x3456_789A));
        assert_eq!(sub_568950_shl64(low, high, 31), (0, 0x4D5E_6F78));
        assert_eq!(sub_568950_shl64(low, high, 40), (0, 0xBCDE_F000));
        assert_eq!(sub_568950_shl64(low, high, 63), (0, 0));
        assert_eq!(sub_5689d0_shr64(low, high, 0), (low, high));
        assert_eq!(sub_5689d0_shr64(low, high, 1), (0x4D5E_6F78, 0x091A_2B3C));
        assert_eq!(sub_5689d0_shr64(low, high, 8), (0x789A_BCDE, 0x0012_3456));
        assert_eq!(sub_5689d0_shr64(low, high, 31), (0x2468_ACF1, 0));
        assert_eq!(sub_5689d0_shr64(low, high, 40), (0x0012_3456, 0));
        assert_eq!(sub_5689d0_shr64(low, 0x9234_5678, 40), (0xFF92_3456, 0));
    }

    #[test]
    fn expand_568cb8_and_568d33_match_bit_constants() {
        assert_eq!(
            sub_568cb8_compress_words(&[0xFFFF, 0x7FE0, 0x0020, 0x8421]),
            vec![0x7FFF, 0x3FE0, 0x0000, 0x4201]
        );
        assert_eq!(
            sub_568d33_expand_words(&[0xFFFF, 0x7FE0, 0x0020, 0x8421]),
            vec![0xFFDF, 0xFFC0, 0x0040, 0x0841]
        );
        assert_eq!(
            sub_568cb8_compress_words(&[0xFFFF, 0x7FE0, 0x0020, 0x8421]).len(),
            4
        );
    }

    #[test]
    fn rgb24_568e5d_overlaps_and_sets_alpha() {
        let src = [
            0x10u8, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90, 0xA0, 0xB0, 0xC0, 0xD0, 0xE0,
        ];
        assert_eq!(
            sub_568e5d_rgb24_to_argb(&src, 4),
            vec![0xFF20_3040, 0xFF50_6070, 0xFF80_90A0, 0xFFB0_C0D0]
        );
        assert_eq!(sub_568e5d_rgb24_to_argb(&src, 1), vec![0xFF20_3040]);
    }

    #[test]
    fn color_56b930_uses_pairfinal_key_and_bitfields() {
        assert_eq!(SUB_56B930_TRANSPARENT_KEY, 0);
        let converted = sub_56b930_convert(
            &[0, 0xFFFF, 0x8421, 0x7BDE, 0x0001, 0x1234],
            SUB_56B930_TRANSPARENT_KEY,
        );
        assert_eq!(converted, vec![0, 0xFFFF, 0xF880, 0xF77F, 0xF000, 0xF14A]);
        assert_eq!(
            sub_56b930_convert(&[0x1234, 0x8421], 0x1234),
            vec![0, 0xF880]
        );
    }

    #[test]
    fn eagame_5706f0_formats_16_bytes() {
        let signature: [u8; 16] = std::array::from_fn(|index| index as u8);
        let text = sub_5706f0_format(&signature);
        assert_eq!(text, "EAGAME:03020100.05040706.08090a0b.0c0d0e0f");
        assert_eq!(text.len(), 42);
    }

    #[test]
    fn audio_579530_scales_15bit_sample() {
        assert_eq!(sub_579530_scale(0x4000, 16384), 0);
        assert_eq!(sub_579530_scale(0x7FFF, 16384), 16383);
        assert_eq!(sub_579530_scale(0x0000, 16384), -16384);
        assert_eq!(sub_579530_scale(0xFFFF, 16384), 16383);
        assert_eq!(sub_579530_scale(0x0000, -16384), 16384);
        assert_eq!(sub_579530_scale(0x4000, 0), 0);
    }

    #[test]
    fn init_583x_match_retail_layouts_and_sizes() {
        let mut f368 = [0xAAAA_AAAAu32; 9];
        let r = sub_583368_init(&mut f368, 0x1111, 0x2222);
        assert_eq!(
            r,
            InitCallbacks {
                size: 144,
                first: 0x0058_31D4,
                second: 0x0058_31D0
            }
        );
        assert_eq!(
            f368,
            [
                0xAAAA_AAAA,
                0,
                0,
                0xAAAA_AAAA,
                0xAAAA_AAAA,
                0x2222,
                0x1111,
                0,
                0
            ]
        );

        let mut f9bc = [0xBBBB_BBBBu32; 9];
        let r = sub_5839bc_init(&mut f9bc, 0x3333);
        assert_eq!(
            r,
            InitCallbacks {
                size: 144,
                first: 0x0058_3800,
                second: 0
            }
        );
        assert_eq!(
            f9bc,
            [0xBBBB_BBBB, 0, 0, 0xBBBB_BBBB, 0xBBBB_BBBB, 1, 0x3333, 0, 0]
        );

        let mut f3e = [0xCCCC_CCCCu32; 11];
        let r = sub_583e38_init(&mut f3e, 0x4444, 0x5555);
        assert_eq!(
            r,
            InitCallbacks {
                size: 260,
                first: 0x0058_3C84,
                second: 0x0058_3C80
            }
        );
        assert_eq!(
            f3e,
            [
                0xCCCC_CCCC,
                0,
                0,
                0,
                0,
                0xCCCC_CCCC,
                0xCCCC_CCCC,
                0x5555,
                0x4444,
                0,
                0
            ]
        );

        let mut f452 = [0xDDDD_DDDDu32; 11];
        let r = sub_58452c_init(&mut f452, 0x6666);
        assert_eq!(
            r,
            InitCallbacks {
                size: 260,
                first: 0x0058_4380,
                second: 0
            }
        );
        assert_eq!(
            f452,
            [
                0xDDDD_DDDD,
                0,
                0,
                0,
                0,
                0xDDDD_DDDD,
                0xDDDD_DDDD,
                1,
                0x6666,
                0,
                0
            ]
        );
    }

    #[test]
    fn init_584x_585x_match_byte_layouts_and_sizes() {
        let mut b984 = [0xAAu8; 84];
        let r = sub_584984_init(&mut b984, 0x1122_3344, 0x5566_7788);
        assert_eq!(
            r,
            InitCallbacks {
                size: 84,
                first: 0x0058_47F4,
                second: 0x0058_47F0
            }
        );
        assert_eq!(b984[0], 0xAA);
        assert_eq!(&b984[4..8], &[0, 0, 0, 0]);
        assert_eq!(&b984[16..20], &0x5566_7788u32.to_le_bytes());
        assert_eq!(&b984[20..24], &0x1122_3344u32.to_le_bytes());
        assert_eq!(b984[24], 0);
        assert_eq!(&b984[28..30], &[0, 0]);

        let mut bff8 = [0xAAu8; 84];
        let r = sub_584ff8_init(&mut bff8, 0x1234_5678);
        assert_eq!(
            r,
            InitCallbacks {
                size: 84,
                first: 0x0058_4E10,
                second: 0
            }
        );
        assert_eq!(&bff8[16..20], &1u32.to_le_bytes());
        assert_eq!(&bff8[20..24], &0x1234_5678u32.to_le_bytes());
        assert_eq!(&bff8[24..30], &[0u8; 6]);

        let mut b4ac = [0xBBu8; 144];
        let r = sub_5854ac_init(&mut b4ac, 0x0A0B_0C0D, 0x1122_3344);
        assert_eq!(
            r,
            InitCallbacks {
                size: 144,
                first: 0x0058_52D4,
                second: 0x0058_52D0
            }
        );
        assert_eq!(&b4ac[20..24], &0x1122_3344u32.to_le_bytes());
        assert_eq!(&b4ac[24..28], &0x0A0B_0C0Du32.to_le_bytes());
        assert_eq!(&b4ac[28..34], &[0u8; 6]);

        let mut bbd4 = [0xCCu8; 144];
        let r = sub_585bd4_init(&mut bbd4, 0x5566_7788);
        assert_eq!(
            r,
            InitCallbacks {
                size: 144,
                first: 0x0058_5A20,
                second: 0
            }
        );
        assert_eq!(&bbd4[20..24], &1u32.to_le_bytes());
        assert_eq!(&bbd4[24..28], &0x5566_7788u32.to_le_bytes());
        assert_eq!(&bbd4[28..36], &[0u8; 8]);
    }

    #[test]
    fn init_586x_587x_match_retail_layouts_and_sizes() {
        let mut f1f0 = vec![0xAAAA_AAAAu32; 900];
        let r = sub_5861f0_init(&mut f1f0);
        assert_eq!(
            r,
            InitCallbacks {
                size: 3412,
                first: 0x0058_6060,
                second: 0
            }
        );
        assert_eq!(&f1f0[849..853], &[1, 0, 0, 0]);
        assert_eq!(f1f0[848], 0xAAAA_AAAA);

        let mut f7b0 = vec![0xBBBB_BBBBu32; 900];
        let r = sub_5867b0_init(&mut f7b0);
        assert_eq!(
            r,
            InitCallbacks {
                size: 3412,
                first: 0x0058_65F0,
                second: 0
            }
        );
        assert_eq!(&f7b0[849..853], &[1, 0, 0, 0]);

        let mut f7b34 = [0xEEEE_EEEEu32; 7];
        let r = sub_587b34_init(&mut f7b34, 11, 22, 33, 44);
        assert_eq!(
            r,
            InitCallbacks {
                size: 28,
                first: 0x0058_7A54,
                second: 0x0058_7A50
            }
        );
        assert_eq!(f7b34, [11, 0, 33, 66, 46, 22, 44]);

        let mut f7c10 = [0xEEEE_EEEEu32; 8];
        let r = sub_587c10_init(&mut f7c10, 11, 22, 33, 44, 55);
        assert_eq!(
            r,
            InitCallbacks {
                size: 32,
                first: 0x0058_7B80,
                second: 0
            }
        );
        assert_eq!(f7c10, [11, 0, 33, 22, 99, 57, 44, 55]);

        let mut f7d38 = [0xEEEE_EEEEu32; 7];
        let r = sub_587d38_init(&mut f7d38, 11, 33);
        assert_eq!(
            r,
            InitCallbacks {
                size: 28,
                first: 0x0058_7C50,
                second: 0
            }
        );
        assert_eq!(f7d38, [1, 0, 0, 44, 35, 11, 33]);
    }

    #[test]
    fn init_585e98_clamps_17bit_values() {
        assert_eq!(
            sub_585e98_clamp_words(&[
                0x00000, 0x07FFF, 0x08000, 0x0FFFF, 0x10000, 0x17FFF, 0x18000, 0x1FFFF, 0x20001
            ]),
            vec![0x0000, 0x7FFF, 0x7FFF, 0x7FFF, 0x8000, 0x8000, 0x8000, 0xFFFF, 0x0001]
        );
    }

    #[test]
    fn sort_515270_descending_rank_or_name() {
        assert_eq!(sub_515270_compare(5, 3, b"", b"", true), -1);
        assert_eq!(sub_515270_compare(3, 5, b"", b"", true), 1);
        assert_eq!(sub_515270_compare(5, 5, b"", b"", true), 0);
        assert_eq!(sub_515270_compare(0, 0, b"abd", b"abc", false), -1);
        assert_eq!(sub_515270_compare(0, 0, b"abc", b"abd", false), 1);
        assert_eq!(sub_515270_compare(0, 0, b"abc", b"abc", false), 0);
    }
}
