//! Round 58: complete retail models for remaining partial rows in
//! `0x004D3CF0..=0x005354F0`, re-derived from `re/decompiled/all/` and the
//! matching disassembly.  The two large stateful routines (`sub_4D3CF0` and
//! `sub_4F5480`) are deliberately not represented here: their remaining
//! branches still need a full state model.

#![allow(dead_code, clippy::too_many_arguments)]

use crate::retail_align_batch221::sub_4ee210_hsv;
use nfs4_engine::retail_math::retail_vec3_length;

fn rd_i32(mem: &[u8], off: usize) -> i32 {
    i32::from_le_bytes(mem[off..off + 4].try_into().expect("4 bytes"))
}

fn wr_i32(mem: &mut [u8], off: usize, v: i32) {
    mem[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

fn rd_f32(mem: &[u8], off: usize) -> f32 {
    f32::from_bits(rd_i32(mem, off) as u32)
}

fn wr_f32(mem: &mut [u8], off: usize, v: f32) {
    wr_i32(mem, off, v.to_bits() as i32);
}

// ---------------------------------------------------------------------------
// 0x004ED390 -- influence blend over the per-slot record arrays
// ---------------------------------------------------------------------------

/// `sub_4ED390` (`0x004ED390`): `a1` is one flat byte image.  The dword at
/// `+0x11c` is the slot limit; slot `a2` contributes `count` at `+0x520` and
/// the group cursor at `+0x420`.  The record base offsets at `+0x14`, `+0x18`,
/// `+0x2c`, `+0x30`, `+0x34`, `+0x38`, `+0x3c`, `+0x40` and `+0x24` are
/// relative to `a1 + 0x2038`; `+0x120` is a header position.  The helper at
/// `0x546E80` copies `count` 3-float records from the A-position array plus
/// `(header_pos[a2] - (a3,a4,a5))` into the working array.  Each record whose
/// weight is strictly below `clamp(a6,0,1)` and whose squared offset is
/// strictly below `a7*a7` gets weight `v31`, flag bit 0, blended position and
/// direction (`A*v30 + B*v31`) and result bit 2; the tail call `sub_4ED0E0`
/// is passed through as `tail(mem, a2)`.
pub fn sub_4ed390_upgrade<F>(
    mem: &mut [u8],
    a2: i32,
    a3: f32,
    a4: f32,
    a5: f32,
    a6: f32,
    a7: f32,
    tail: F,
) -> i32
where
    F: FnOnce(&mut [u8], i32) -> i32,
{
    let v31 = if a6 >= 0.0 {
        if a6 > 1.0 {
            1.0
        } else {
            a6
        }
    } else {
        0.0
    };
    let v30 = 1.0 - v31;
    if a2 < 0 || a2 >= rd_i32(mem, 0x11c) {
        return 0;
    }
    let count = rd_i32(mem, 0x520 + 4 * a2 as usize);
    if count == 0 {
        return 0;
    }
    let group = rd_i32(mem, 0x420 + 4 * a2 as usize) as usize;
    let base = 0x2038usize;
    let off = |dword: usize, stride: usize| -> usize {
        base + rd_i32(mem, dword) as usize + stride * group
    };
    let pos_out = off(0x14, 12);
    let dir_out = off(0x18, 12);
    let pos_src_a = off(0x2c, 12);
    let dir_src_a = off(0x30, 12);
    let pos_src_b = off(0x34, 12);
    let dir_src_b = off(0x38, 12);
    let weights = off(0x3c, 4);
    let flags = off(0x40, 4);
    let work = base + rd_i32(mem, 0x24) as usize;
    let hdr_pos = 0x120 + 12 * a2 as usize;
    let delta = [
        rd_f32(mem, hdr_pos) - a3,
        rd_f32(mem, hdr_pos + 4) - a4,
        rd_f32(mem, hdr_pos + 8) - a5,
    ];
    let n = count as usize;
    for i in 0..n {
        for c in 0..3 {
            let v = rd_f32(mem, pos_src_a + 12 * i + 4 * c) + delta[c];
            wr_f32(mem, work + 12 * i + 4 * c, v);
        }
    }
    let mut result_bits = 0i32;
    let dist_limit = a7 * a7;
    for i in 0..n {
        let weight = rd_f32(mem, weights + 4 * i);
        if weight >= v31 {
            continue;
        }
        let (y, x, z) = (
            rd_f32(mem, work + 12 * i + 4),
            rd_f32(mem, work + 12 * i),
            rd_f32(mem, work + 12 * i + 8),
        );
        if y * y + x * x + z * z >= dist_limit {
            continue;
        }
        wr_f32(mem, weights + 4 * i, v31);
        mem[flags + 4 * i] |= 1;
        for c in 0..3 {
            let a = rd_f32(mem, pos_src_a + 12 * i + 4 * c);
            let b = rd_f32(mem, pos_src_b + 12 * i + 4 * c);
            wr_f32(mem, pos_out + 12 * i + 4 * c, v30 * a + v31 * b);
            let da = rd_f32(mem, dir_src_a + 12 * i + 4 * c);
            let db = rd_f32(mem, dir_src_b + 12 * i + 4 * c);
            wr_f32(mem, dir_out + 12 * i + 4 * c, v30 * da + v31 * db);
        }
        result_bits |= 2;
    }
    tail(mem, a2) | result_bits
}

// ---------------------------------------------------------------------------
// 0x004EDD70 -- CARS.FCE colour channel extraction
// ---------------------------------------------------------------------------

/// The three fields read from the `CARS.FCE` entry: the dword at `+0x820`,
/// the 16 four-byte samples at `+0x824`, and the twelve bytes at `+0x4c`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4edd70Fce {
    pub tag: u32,
    pub channels: [[u8; 4]; 16],
    pub extra12: [u8; 12],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4edd70Out {
    pub filename: String,
    pub tag: u32,
    pub bytes: Vec<[u8; 4]>,
    pub extra12: [u8; 12],
}

/// `sub_4EDD70` (`0x004EDD70`): builds `"<name>.viv"`, opens the archive and
/// looks up `CARS.FCE`; a missing entry returns `None` after the close/error
/// path.  A present entry is read at the fixed offsets above (`0x820` tag,
/// `0x824` channels, `0x4c` twelve-byte side buffer); `*a3` receives the tag.
/// At most `a4.min(16)` samples are converted with `sub_4EE210` and the first
/// byte of each of its four output words is stored at `out[4*i..4*i+4]`.
pub fn sub_4edd70_upgrade(
    name: &str,
    fce: Option<&Sub4edd70Fce>,
    count: usize,
    extra12: &mut [u8; 12],
) -> Option<Sub4edd70Out> {
    let filename = format!("{name}.viv");
    let fce = fce?;
    let mut bytes = Vec::new();
    for channel in fce.channels.iter().take(count.min(16)) {
        let input = [
            i32::from(channel[0]),
            i32::from(channel[1]),
            i32::from(channel[2]),
            i32::from(channel[3]),
        ];
        let mut out = [0i32; 4];
        sub_4ee210_hsv(input, &mut out);
        bytes.push([out[0] as u8, out[1] as u8, out[2] as u8, out[3] as u8]);
    }
    *extra12 = fce.extra12;
    Some(Sub4edd70Out {
        filename,
        tag: fce.tag,
        bytes,
        extra12: fce.extra12,
    })
}

// ---------------------------------------------------------------------------
// 0x004EF920 -- TGA object initialisation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4ef920Decode {
    pub src_offset: usize,
    pub width: i32,
    pub height: i32,
    pub flip_x: bool,
    pub flip_y: bool,
    pub size: i32,
    pub initial: Option<[u8; 4]>,
    pub palette1: i32,
    pub palette2: i32,
    pub palette3: i32,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sub4ef920Decoded {
    pub header: [i32; 2],
    pub pixels: Vec<i16>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sub4ef920Out {
    pub returned: i32,
    pub requested_size: Option<u32>,
    pub freed: bool,
    pub decode: Option<Sub4ef920Decode>,
    pub header: [i32; 2],
    pub pixels: Vec<i16>,
    pub slot: i32,
    pub uploaded: Option<(i32, Vec<i16>, i32, i32)>,
    pub make_id_args: Option<(i32, i32)>,
    pub error_count: Option<i32>,
    pub other_called: Option<i32>,
}

fn hsv_distance(initial: [i32; 4], sample: [i32; 4]) -> f64 {
    let mut a = [0i32; 4];
    let mut b = [0i32; 4];
    sub_4ee210_hsv(initial, &mut a);
    sub_4ee210_hsv(sample, &mut b);
    let d = [
        b[0] as f32 - a[0] as f32,
        b[1] as f32 - a[1] as f32,
        b[2] as f32 - a[2] as f32,
    ];
    retail_vec3_length(d)
}

/// `sub_4EF920` (`0x004EF920`): allocation is `2*a4*a4+8` bytes through the
/// supplied allocator; `a5 != 0` selects the nearest palette sample via the
/// `sub_4EF310` loop (count at `obj+2080`, RGBA bytes at `obj+2084`, three
/// dword table entries at `+2148/+2212/+2276` indexed by the winning sample).
/// When `obj+16 == 1` the TGA header at `+12/+14` yields width/height,
/// `+17` bit 0x10 is `flip_x` and bit 0x20 inverted is `flip_y`; zero
/// dimensions store slot 0.  Otherwise the `sub_4EEC50` decode arguments are
/// passed to `decode` (the verified decoder seam), `header[1] == 0` sets the
/// slot, `a3 == 0` asks `make_id(header[0], header[1])`, an id of 0 returns
/// -1 without freeing, `a6` triggers `upload(id, pixels, header[1], header[0])`,
/// and `a7` triggers the extra callback.  On completion the allocation is
/// freed and 0 is returned; a failed allocation returns -1.
pub fn sub_4ef920_upgrade(
    obj: &mut [u8],
    tga: &[u8],
    a3: i32,
    a4: i32,
    a5: Option<&[u8]>,
    a6: bool,
    a7: i32,
    alloc: impl FnOnce(i32, u32) -> Option<usize>,
    mut make_id: impl FnMut(i32, i32) -> i32,
    mut decode: impl FnMut(&Sub4ef920Decode) -> Sub4ef920Decoded,
    mut upload: impl FnMut(i32, &[i16], i32, i32),
    mut free: impl FnOnce(usize),
    mut error: impl FnMut(i32),
    mut other: impl FnMut(i32),
) -> Sub4ef920Out {
    let mut out = Sub4ef920Out::default();
    let raw = 2i64 * a4 as i64 * a4 as i64 + 8;
    let Ok(size) = u32::try_from(raw) else {
        out.returned = -1;
        return out;
    };
    out.requested_size = Some(size);
    let Some(handle) = alloc(a3, size) else {
        out.returned = -1;
        return out;
    };
    let (width, height, flip_x, flip_y) = if tga.len() >= 18 {
        (
            i32::from(tga[12]) | (i32::from(tga[13]) << 8),
            i32::from(tga[14]) | (i32::from(tga[15]) << 8),
            tga[17] & 0x10 != 0,
            tga[17] & 0x20 == 0,
        )
    } else {
        (0, 0, false, true)
    };
    let mut initial = None;
    let mut palette1 = 0;
    let mut palette2 = 0;
    let mut palette3 = 0;
    if let Some(ptr) = a5 {
        if ptr.len() >= 16 {
            let ints = [
                i32::from_le_bytes(ptr[0..4].try_into().expect("4")),
                i32::from_le_bytes(ptr[4..8].try_into().expect("4")),
                i32::from_le_bytes(ptr[8..12].try_into().expect("4")),
                i32::from_le_bytes(ptr[12..16].try_into().expect("4")),
            ];
            initial = Some([ptr[0], ptr[4], ptr[8], ptr[12]]);
            let count = rd_i32(obj, 2080).max(0) as usize;
            let mut best = 1000.0f64;
            let mut best_index = 0i32;
            for i in 0..count {
                let at = 2084 + 4 * i;
                if at + 4 > obj.len() {
                    break;
                }
                let sample = [
                    i32::from(obj[at]),
                    i32::from(obj[at + 1]),
                    i32::from(obj[at + 2]),
                    i32::from(obj[at + 3]),
                ];
                let d = hsv_distance(ints, sample);
                if d < best {
                    best = d;
                    best_index = i as i32;
                }
            }
            palette1 = rd_i32(obj, 2148 + 4 * best_index as usize);
            palette2 = rd_i32(obj, 2212 + 4 * best_index as usize);
            palette3 = rd_i32(obj, 2276 + 4 * best_index as usize);
        }
    }
    let args = Sub4ef920Decode {
        src_offset: tga.first().copied().unwrap_or(0) as usize + 18,
        width,
        height,
        flip_x,
        flip_y,
        size: a4,
        initial,
        palette1,
        palette2,
        palette3,
    };
    out.decode = Some(args.clone());
    let texture_count = rd_i32(obj, 16);
    if texture_count == 1 {
        if width != 0 && height != 0 {
            let decoded = decode(&args);
            out.header = decoded.header;
            out.pixels = decoded.pixels.clone();
            let mut id = a3;
            if id == 0 {
                out.make_id_args = Some((decoded.header[0], decoded.header[1]));
                id = make_id(decoded.header[0], decoded.header[1]);
            }
            if id == 0 {
                out.returned = -1;
                return out;
            }
            out.slot = id;
            wr_i32(obj, 7992, id);
            if a6 {
                out.uploaded = Some((
                    id,
                    decoded.pixels.clone(),
                    decoded.header[1],
                    decoded.header[0],
                ));
                upload(id, &decoded.pixels, decoded.header[1], decoded.header[0]);
            }
        } else {
            out.slot = 0;
            wr_i32(obj, 7992, 0);
        }
    } else {
        out.error_count = Some(texture_count);
        error(texture_count);
    }
    if a7 != 0 {
        out.other_called = Some(a7);
        other(a7);
    }
    free(handle);
    out.freed = true;
    out.returned = 0;
    out
}

// ---------------------------------------------------------------------------
// 0x00521B00 -- brush-stamp polygon emission
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub521b00Entry {
    pub pos: [f32; 3],
    pub index: i32,
    pub count: i32,
    pub quads: Vec<[i16; 12]>,
    pub flags: Vec<u8>,
    pub colors: Vec<[u8; 2]>,
}

impl Sub521b00Entry {
    pub fn new() -> Self {
        Self {
            pos: [0.0; 3],
            index: 0,
            count: 0,
            quads: vec![[0; 12]; 512],
            flags: vec![0; 512],
            colors: vec![[0; 2]; 512],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub521b00Result {
    pub emitted: bool,
    pub distance_gate: bool,
    pub initialized: bool,
    pub returned_ax: i32,
    pub index: i32,
    pub count: i32,
    pub flag: Option<u8>,
    pub quad: Option<[i16; 12]>,
}

fn project_quad(a1: &[f32; 6], a2: &[f32; 6], pos: [f32; 3]) -> [i16; 12] {
    let y_add = 0.075f32;
    let p0 = [a1[0], a1[1] + y_add, a1[2]];
    let p1 = [a1[3], a1[4] + y_add, a1[5]];
    let p2 = [a2[3], a2[4] + y_add, a2[5]];
    let p3 = [a2[0], a2[1] + y_add, a2[2]];
    let mut out = [0i16; 12];
    for (i, p) in [p0, p1, p2, p3].iter().enumerate() {
        for c in 0..3 {
            let scaled = (p[c] - pos[c]) * 256.0f32;
            out[3 * i + c] = scaled.round_ties_even() as i32 as i16;
        }
    }
    out
}

/// `sub_521B00` (`0x00521B00`): brush = `clamp(a8,1,15)`.  `a5 == 0` returns
/// the low word of the bit pattern of `a1[5]` and changes nothing.  Otherwise
/// the entry at `a7` is loaded (`count == 0` copies its default position from
/// the 1512-byte table); both x/z distances to the first point of `a1` and
/// `a2` must be at most 100.0.  On success the four points
/// `a1[0..3], a1[3..6], a2[3..6], a2[0..3]` (all y values plus 0.075) are
/// stored as 16-bit differences from the entry position times 256.0 in a
/// 24-byte polygon at `index`; the flag byte high nibble becomes the brush,
/// the low nibble becomes 2 when `a6 == 2` else bit 0 of `rand_value`.
/// `index` advances modulo 512 and `count` increments while below 512.
/// The returned low word is the low 16 bits of the entry pointer.
pub fn sub_521b00_upgrade(
    entry: &mut Sub521b00Entry,
    a1: &[f32; 6],
    a2: &[f32; 6],
    a5: bool,
    a6: i32,
    a7: usize,
    a8: i32,
    default_xyz: &[[f32; 3]],
    entry_addr: i32,
    rand_value: u8,
) -> Sub521b00Result {
    let brush = a8.clamp(1, 15) as u8;
    let mut result = Sub521b00Result {
        emitted: false,
        distance_gate: false,
        initialized: false,
        returned_ax: 0,
        index: entry.index,
        count: entry.count,
        flag: None,
        quad: None,
    };
    if !a5 {
        result.returned_ax = (a1[5].to_bits() & 0xffff) as i32;
        return result;
    }
    if entry.count == 0 {
        if let Some(d) = default_xyz.get(a7) {
            entry.pos = *d;
        }
        result.initialized = true;
    }
    let p = entry.pos;
    let dx1 = p[0] - a1[0];
    let dz1 = p[2] - a1[2];
    let dx2 = p[0] - a2[0];
    let dz2 = p[2] - a2[2];
    let d1 = (dz1 * dz1 + dx1 * dx1).sqrt();
    let d2 = (dz2 * dz2 + dx2 * dx2).sqrt();
    if d1 <= 100.0 && d2 <= 100.0 {
        result.distance_gate = true;
        let quad = project_quad(a1, a2, p);
        let idx = entry.index.rem_euclid(512) as usize;
        entry.quads[idx] = quad;
        let low = if a6 == 2 { 2 } else { rand_value & 1 };
        let flag = (brush << 4) | (low & 0x0f);
        entry.flags[idx] = flag;
        result.flag = Some(flag);
        result.quad = Some(quad);
        entry.index = (entry.index + 1).rem_euclid(512);
        if entry.count < 512 {
            entry.count += 1;
        }
        result.emitted = true;
    }
    result.index = entry.index;
    result.count = entry.count;
    result.returned_ax = entry_addr & 0xffff;
    result
}

// ---------------------------------------------------------------------------
// 0x00521E80 -- far-vehicle range sweep and display-list record build
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub521e80Entry {
    pub x: f32,
    pub z: f32,
    pub count: i32,
    pub flags: Vec<u8>,
    pub colors: Vec<[u8; 2]>,
}

impl Sub521e80Entry {
    pub fn new(x: f32, z: f32, count: i32) -> Self {
        Self {
            x,
            z,
            count,
            flags: vec![0; 512],
            colors: vec![[0; 2]; 512],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub521e80Record {
    pub address: i32,
    pub bytes: [u8; 192],
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sub521e80Out {
    pub early: bool,
    pub scaled_distance: f32,
    pub visited: Vec<i32>,
    pub calls_521a50: usize,
    pub records: Vec<Sub521e80Record>,
    pub head: i32,
    pub tail: i32,
    pub exit: Option<&'static str>,
    pub overflow_count: usize,
}

/// `sub_521E80` (`0x00521E80`): the scaled distance is derived from `mode`
/// (`dword_7C3D44`): mode 1 multiplies by 0.75 and returns early for kind 1,
/// mode 2 returns early unchanged, mode 0 multiplies by 0.3 only for kind 1.
/// The id table is the i16 table starting at `dword_5E05B4 + 1512*(node>>3)
/// + 180`; ids outside `0..=limit` are skipped.  An entry within
/// `d * 120.0` (inclusive) with a non-zero count first checks
/// `cursor + 192*count - base <= limit`, then asks `fill_records` for the
/// `sub_521A50` 128-byte records.  Per record, if the AND of bytes 20, 52, 84
/// and 116 is zero a 192-byte display record is emitted (four 32-byte
/// copies, pointer slots, palette slot 12*(flags&0xf), alpha colours
/// `(byte<<24)|0xffffff`, alpha scale (flags>>4) as f32, and the fixed
/// zero/one fields) and linked after the tail.  After an entry, the cursor
/// advances by 192*created rounded up to 32; passing `base+limit` calls
/// `overflow`.  The list is terminated and the exit is `510C90` when
/// `dword_8287C8 != 0`, otherwise `523520`.
pub fn sub_521e80_upgrade(
    kind: i32,
    a1_x: f32,
    a1_z: f32,
    distance: f32,
    mode: i32,
    ids: &[i16],
    limit: i32,
    entries: &[Sub521e80Entry],
    scale_075: f64,
    scale_030: f32,
    factor: f32,
    cursor: &mut i32,
    dword_828fd0: i32,
    dword_828fd4: i32,
    mut fill_records: impl FnMut(usize, i32, &mut Vec<[u8; 128]>),
    mut overflow: impl FnMut(),
    dword_8287c8: bool,
) -> Sub521e80Out {
    let mut out = Sub521e80Out::default();
    let mut d = distance;
    if mode == 1 {
        d = (f64::from(distance) * scale_075) as f32;
        if kind == 1 {
            out.early = true;
            out.scaled_distance = d;
            out.exit = Some("early");
            return out;
        }
    } else if mode == 2 {
        out.early = true;
        out.scaled_distance = d;
        out.exit = Some("early");
        return out;
    } else if mode == 0 && kind == 1 {
        d = distance * scale_030;
    }
    out.scaled_distance = d;
    let threshold = d * factor;
    if limit >= 0 {
        for (idx, &raw) in ids.iter().enumerate() {
            if idx as i32 > limit {
                break;
            }
            let id = i32::from(raw);
            if id < 0 || id > limit {
                continue;
            }
            let Some(entry) = entries.get(id as usize) else {
                continue;
            };
            out.visited.push(id);
            let dz = entry.z - a1_z;
            let dx = entry.x - a1_x;
            let dist = (dz * dz + dx * dx).sqrt();
            if dist > threshold {
                continue;
            }
            let count = entry.count;
            if count <= 0 {
                continue;
            }
            let reserve = cursor
                .wrapping_add(192i32.wrapping_mul(count))
                .wrapping_sub(dword_828fd0);
            if reserve > dword_828fd4 {
                continue;
            }
            let mut filled = Vec::new();
            fill_records(id as usize, count * 4, &mut filled);
            filled.resize(count as usize, [0u8; 128]);
            out.calls_521a50 += 1;
            let base_addr = *cursor;
            let mut created = 0i32;
            for r in 0..count as usize {
                let src = &filled[r];
                if (src[20] & src[52] & src[84] & src[116]) != 0 {
                    continue;
                }
                let flags = entry.flags.get(r).copied().unwrap_or(0);
                let colors = entry.colors.get(r).copied().unwrap_or([0, 0]);
                let addr = base_addr.wrapping_add(192 * created);
                let mut bytes = [0u8; 192];
                bytes[4..6].copy_from_slice(&0u16.to_le_bytes());
                bytes[6..8].copy_from_slice(&192u16.to_le_bytes());
                bytes[8..12].copy_from_slice(&(addr + 64).to_le_bytes());
                bytes[12..16].copy_from_slice(&(addr + 96).to_le_bytes());
                bytes[16..20].copy_from_slice(&(addr + 128).to_le_bytes());
                bytes[20..24].copy_from_slice(&(addr + 160).to_le_bytes());
                bytes[64..96].copy_from_slice(&src[0..32]);
                bytes[96..128].copy_from_slice(&src[32..64]);
                bytes[128..160].copy_from_slice(&src[64..96]);
                bytes[160..192].copy_from_slice(&src[96..128]);
                let low = i32::from(flags & 0x0f);
                let high = i32::from(flags >> 4);
                bytes[24..28].copy_from_slice(&(12 * low).to_le_bytes());
                bytes[88..92].copy_from_slice(&0i32.to_le_bytes());
                bytes[92..96].copy_from_slice(&0i32.to_le_bytes());
                bytes[120..124].copy_from_slice(&1.0f32.to_le_bytes());
                bytes[124..128].copy_from_slice(&0i32.to_le_bytes());
                bytes[152..156].copy_from_slice(&1.0f32.to_le_bytes());
                bytes[156..160].copy_from_slice(&(high as f32).to_le_bytes());
                bytes[184..188].copy_from_slice(&0i32.to_le_bytes());
                bytes[188..192].copy_from_slice(&(high as f32).to_le_bytes());
                let primary = (u32::from(colors[0]) << 24) | 0x00ff_ffff;
                let secondary = (u32::from(colors[1]) << 24) | 0x00ff_ffff;
                bytes[112..116].copy_from_slice(&primary.to_le_bytes());
                bytes[80..84].copy_from_slice(&primary.to_le_bytes());
                bytes[176..180].copy_from_slice(&secondary.to_le_bytes());
                bytes[144..148].copy_from_slice(&secondary.to_le_bytes());
                if out.head == 0 {
                    out.head = addr;
                } else if let Some(prev) = out.records.last_mut() {
                    prev.bytes[0..4].copy_from_slice(&addr.to_le_bytes());
                }
                out.tail = addr;
                out.records.push(Sub521e80Record {
                    address: addr,
                    bytes,
                });
                created += 1;
            }
            let new_cursor = base_addr.wrapping_add(192 * created).wrapping_add(31) & !31;
            *cursor = new_cursor;
            if new_cursor.wrapping_sub(dword_828fd0) > dword_828fd4 {
                out.overflow_count += 1;
                overflow();
            }
        }
    }
    if let Some(last) = out.records.last_mut() {
        last.bytes[0..4].copy_from_slice(&0i32.to_le_bytes());
    }
    out.exit = Some(if dword_8287c8 { "510C90" } else { "523520" });
    out
}

// ---------------------------------------------------------------------------
// 0x005354F0 -- angled tile grid quad projection and clip flags
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub5354f0Record {
    pub flags0: u16,
    pub flags1: u16,
    pub rows: i16,
    pub cols: i16,
    pub x_off: i16,
    pub y_off: i16,
    pub start_tile: i16,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub5354f0Limits {
    pub w_limit: f32,
    pub y_min: f32,
    pub y_max: f32,
    pub x_min: f32,
    pub x_max: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub5354f0Cell {
    pub corners: [[f32; 2]; 4],
    pub clips: [u8; 4],
    pub texture: i32,
    pub draw: Option<[usize; 4]>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sub5354f0Out {
    pub returned: i32,
    pub active: bool,
    pub cells: Vec<Sub5354f0Cell>,
}

fn clip_corner(p: [f32; 2], w: f32, lim: &Sub5354f0Limits) -> u8 {
    if w < 0.0 || w >= lim.w_limit {
        return 16;
    }
    let mut f = 0u8;
    if p[1] < 0.0 || p[1] < lim.y_min {
        f |= 8;
    } else if p[1] > lim.y_max {
        f |= 4;
    }
    if p[0] < 0.0 || p[0] < lim.x_min {
        f |= 1;
    } else if p[0] > lim.x_max {
        f |= 2;
    }
    f
}

/// `sub_5354F0` (`0x005354F0`): returns `a5` when `a1 < 0` or
/// `dword_729284 != 0`, otherwise reads the 20-byte record `a1` (word flags
/// at +0/+2 bit 0 shift the x/y origin by 0.5; i16 rows at +4, columns at +6,
/// x/y origins at +8/+10, starting tile at +12; -1 returns -1).  Cell size is
/// `a6*32`, angle is `a5*(1/360)` turns.  The origin is
/// `a3 - rows*cell*0.5 + x_off`, `a4` plus the matching y terms, with the
/// half-unit flag shifts.  For every row/column cell the four corners are
/// rotated about the origin (`x = a2 + cos*u - sin*v`,
/// `y = a4 + sin*u + cos*v`) and each corner's clip byte is 16 when
/// `w<0` or `w>=w_limit`, else 8/4 for y and 1/2 for x edges.  Each cell takes
/// the next texture table entry `[3*tile]` and, when `dword_8287C0 & 1 == 0`,
/// calls the draw hook with corners 0,1,3,2.  The return value is the row
/// count.
pub fn sub_5354f0_upgrade(
    records: &[Sub5354f0Record],
    a1: i32,
    a2: f32,
    a3: f32,
    a4: f32,
    a5: i32,
    a6: f32,
    z_w: (f32, f32),
    limits: &Sub5354f0Limits,
    texture_table: &[i32],
    dword_729284: i32,
    dword_8287c0: i32,
) -> Sub5354f0Out {
    let mut out = Sub5354f0Out {
        returned: a5,
        active: false,
        cells: Vec::new(),
    };
    if a1 < 0 || dword_729284 != 0 {
        return out;
    }
    let Some(rec) = records.get(a1 as usize) else {
        return out;
    };
    out.returned = i32::from(rec.start_tile);
    if rec.start_tile == -1 {
        return out;
    }
    out.active = true;
    let cell = (f64::from(a6) * 32.0) as f32;
    // `sub_5471E0/5471C0` take turns and scale by the retail 2*pi constant.
    let turns = f64::from(a5) * 0.0027777777777777775;
    let angle = (turns * 6.283184714) as f32;
    let mut x_origin =
        (f64::from(a3) - f64::from(rec.rows) * f64::from(cell) * 0.5 + f64::from(rec.x_off)) as f32;
    let mut y_origin =
        (0.5 * (-(f64::from(rec.cols) * f64::from(cell))) + f64::from(rec.y_off)) as f32;
    if rec.flags0 & 1 != 0 {
        x_origin += 0.5;
    }
    if rec.flags1 & 1 != 0 {
        y_origin += 0.5;
    }
    let (sin, cos) = angle.sin_cos();
    let mut tile = i32::from(rec.start_tile);
    for i in 0..i32::from(rec.rows) {
        let u0 = i as f32 * cell + x_origin;
        let u1 = u0 + cell;
        for j in 0..i32::from(rec.cols) {
            let v0 = j as f32 * cell + y_origin;
            let v1 = v0 + cell;
            let corners = [
                [cos * u0 + a2 - sin * v0, sin * u0 + a4 + cos * v0],
                [cos * u1 + a2 - sin * v0, sin * u1 + a4 + cos * v0],
                [cos * u1 + a2 - sin * v1, sin * u1 + a4 + cos * v1],
                [cos * u0 + a2 - sin * v1, sin * u0 + a4 + cos * v1],
            ];
            let clips = [
                clip_corner(corners[0], z_w.1, limits),
                clip_corner(corners[1], z_w.1, limits),
                clip_corner(corners[2], z_w.1, limits),
                clip_corner(corners[3], z_w.1, limits),
            ];
            let texture = texture_table.get(3 * tile as usize).copied().unwrap_or(0);
            let draw = if dword_8287c0 & 1 == 0 {
                Some([0usize, 1, 3, 2])
            } else {
                None
            };
            out.cells.push(Sub5354f0Cell {
                corners,
                clips,
                texture,
                draw,
            });
            tile += 1;
        }
    }
    out.returned = i32::from(rec.rows);
    out
}

// ---------------------------------------------------------------------------
// tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn put_cell(mem: &mut [u8], off: usize, v: [f32; 3]) {
        for c in 0..3 {
            wr_f32(mem, off + 4 * c, v[c]);
        }
    }

    #[test]
    fn sub_4ed390_upgrade_blend_gates_and_offsets() {
        let mut mem = vec![0u8; 0x2038 + 0x400];
        wr_i32(&mut mem, 0x11c, 4);
        wr_i32(&mut mem, 0x520, 2);
        wr_i32(&mut mem, 0x420, 1);
        wr_i32(&mut mem, 0x14, 0x100);
        wr_i32(&mut mem, 0x18, 0x140);
        wr_i32(&mut mem, 0x2c, 0x180);
        wr_i32(&mut mem, 0x34, 0x1c0);
        wr_i32(&mut mem, 0x30, 0x200);
        wr_i32(&mut mem, 0x38, 0x240);
        wr_i32(&mut mem, 0x3c, 0x280);
        wr_i32(&mut mem, 0x40, 0x2a0);
        wr_i32(&mut mem, 0x24, 0x2c0);
        put_cell(&mut mem, 0x120, [5.0, 6.0, 7.0]);
        put_cell(&mut mem, 0x2038 + 0x180 + 12, [1.0, 2.0, 3.0]);
        put_cell(&mut mem, 0x2038 + 0x180 + 24, [10.0, 20.0, 30.0]);
        put_cell(&mut mem, 0x2038 + 0x1c0 + 12, [101.0, 102.0, 103.0]);
        put_cell(&mut mem, 0x2038 + 0x200 + 12, [10.0, 20.0, 30.0]);
        put_cell(&mut mem, 0x2038 + 0x240 + 12, [110.0, 120.0, 130.0]);
        wr_f32(&mut mem, 0x2038 + 0x280 + 4, 0.2);
        wr_f32(&mut mem, 0x2038 + 0x280 + 8, 0.1);

        let r = sub_4ed390_upgrade(&mut mem, 0, 1.0, 1.0, 1.0, 0.25, 12.5, |_, _| 8);
        assert_eq!(r, 10);
        assert_eq!(rd_f32(&mem, 0x2038 + 0x100 + 12), 26.0);
        assert_eq!(rd_f32(&mem, 0x2038 + 0x100 + 16), 27.0);
        assert_eq!(rd_f32(&mem, 0x2038 + 0x100 + 20), 28.0);
        assert_eq!(rd_f32(&mem, 0x2038 + 0x140 + 12), 35.0);
        assert_eq!(rd_f32(&mem, 0x2038 + 0x140 + 16), 45.0);
        assert_eq!(rd_f32(&mem, 0x2038 + 0x140 + 20), 55.0);
        assert_eq!(mem[0x2038 + 0x2a0 + 4], 1);
        assert_eq!(mem[0x2038 + 0x2a0 + 8], 0);
        assert_eq!(rd_f32(&mem, 0x2038 + 0x280 + 4), 0.25);
        assert_eq!(rd_f32(&mem, 0x2038 + 0x280 + 8), 0.1);

        // Invalid slot and empty count return zero without invoking the tail.
        let mut called = false;
        let r = sub_4ed390_upgrade(&mut mem, 4, 0.0, 0.0, 0.0, 0.25, 12.5, |_, _| {
            called = true;
            1
        });
        assert_eq!(r, 0);
        assert!(!called);
        wr_i32(&mut mem, 0x520, 0);
        let r = sub_4ed390_upgrade(&mut mem, 0, 0.0, 0.0, 0.0, 0.25, 12.5, |_, _| 1);
        assert_eq!(r, 0);
    }

    #[test]
    fn sub_4ed390_upgrade_clamps_and_branch_low_high() {
        let mut mem = vec![0u8; 0x2038 + 0x400];
        wr_i32(&mut mem, 0x11c, 4);
        wr_i32(&mut mem, 0x520, 1);
        wr_i32(&mut mem, 0x420, 0);
        wr_i32(&mut mem, 0x14, 0x100);
        wr_i32(&mut mem, 0x18, 0x140);
        wr_i32(&mut mem, 0x2c, 0x180);
        wr_i32(&mut mem, 0x34, 0x1c0);
        wr_i32(&mut mem, 0x30, 0x200);
        wr_i32(&mut mem, 0x38, 0x240);
        wr_i32(&mut mem, 0x3c, 0x280);
        wr_i32(&mut mem, 0x40, 0x2a0);
        wr_i32(&mut mem, 0x24, 0x2c0);
        put_cell(&mut mem, 0x120, [0.0, 0.0, 0.0]);
        put_cell(&mut mem, 0x2038 + 0x180, [1.0, 2.0, 3.0]);
        put_cell(&mut mem, 0x2038 + 0x1c0, [10.0, 20.0, 30.0]);
        put_cell(&mut mem, 0x2038 + 0x200, [4.0, 5.0, 6.0]);
        put_cell(&mut mem, 0x2038 + 0x240, [40.0, 50.0, 60.0]);
        wr_f32(&mut mem, 0x2038 + 0x280, 0.5);

        // a6 > 1 clamps to one: v30 = 0, so the output is the B side.
        assert_eq!(
            sub_4ed390_upgrade(&mut mem, 0, 0.0, 0.0, 0.0, 2.0, 4.0, |_, _| 0),
            2
        );
        assert_eq!(rd_f32(&mem, 0x2038 + 0x100), 10.0);
        assert_eq!(rd_f32(&mem, 0x2038 + 0x140), 40.0);
        assert_eq!(mem[0x2038 + 0x2a0], 1);
        assert_eq!(rd_f32(&mem, 0x2038 + 0x280), 1.0);

        // a6 < 0 clamps to zero: a negative weight still updates with v30 = 1.
        wr_f32(&mut mem, 0x2038 + 0x280, -0.5);
        assert_eq!(
            sub_4ed390_upgrade(&mut mem, 0, 0.0, 0.0, 0.0, -1.0, 4.0, |_, _| 4),
            6
        );
        assert_eq!(rd_f32(&mem, 0x2038 + 0x100), 1.0);
        assert_eq!(rd_f32(&mem, 0x2038 + 0x140), 4.0);
        assert_eq!(rd_f32(&mem, 0x2038 + 0x280), 0.0);
    }

    #[test]
    fn sub_4edd70_upgrade_name_channels_and_extra() {
        let mut channels = [[0u8; 4]; 16];
        channels[0] = [0, 255, 255, 42];
        channels[1] = [85, 255, 255, 7];
        channels[14] = [1, 2, 0, 4];
        channels[15] = [5, 6, 0, 8];
        let fce = Sub4edd70Fce {
            tag: 0x1234_5678,
            channels,
            extra12: [9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 11, 12],
        };
        let mut extra = [0u8; 12];
        let out = sub_4edd70_upgrade("CARS", Some(&fce), 20, &mut extra).expect("found");
        assert_eq!(out.filename, "CARS.viv");
        assert_eq!(out.tag, 0x1234_5678);
        assert_eq!(out.bytes.len(), 16);
        assert_eq!(out.bytes[0], [255, 0, 0, 42]);
        assert_eq!(out.bytes[1], [2, 255, 0, 7]);
        assert_eq!(out.bytes[14], [0, 0, 0, 4]);
        assert_eq!(out.bytes[15], [0, 0, 0, 8]);
        assert_eq!(extra, fce.extra12);
        assert_eq!(out.extra12, fce.extra12);
        let mut extra2 = [0u8; 12];
        assert!(sub_4edd70_upgrade("CARS", None, 4, &mut extra2).is_none());
        assert_eq!(extra2, [0u8; 12]);
        let out = sub_4edd70_upgrade("CARS", Some(&fce), 1, &mut extra).expect("found");
        assert_eq!(out.bytes.len(), 1);
    }

    fn tga_fixture(width: u16, height: u16, flags: u8) -> Vec<u8> {
        let mut tga = vec![0u8; 64];
        tga[12..14].copy_from_slice(&width.to_le_bytes());
        tga[14..16].copy_from_slice(&height.to_le_bytes());
        tga[17] = flags;
        tga
    }

    #[test]
    fn sub_4ef920_upgrade_alloc_decode_upload_paths() {
        let mut obj = vec![0u8; 8100];
        wr_i32(&mut obj, 16, 1);
        let tga = tga_fixture(2, 3, 0);
        let mut alloc_args = (0, 0u32);
        let mut make_args = None;
        let mut decode_args = None;
        let mut upload_args = None;
        let mut freed = None;
        let mut errors = 0;
        let mut other = None;
        let out = sub_4ef920_upgrade(
            &mut obj,
            &tga,
            0,
            2,
            None,
            true,
            5,
            |key, size| {
                alloc_args = (key, size);
                Some(77)
            },
            |w, h| {
                make_args = Some((w, h));
                0x1234
            },
            |args| {
                decode_args = Some(args.clone());
                Sub4ef920Decoded {
                    header: [2, 2],
                    pixels: vec![1, 2, 3, 4],
                }
            },
            |id, pixels, count, width| {
                upload_args = Some((id, pixels.to_vec(), count, width));
            },
            |h| freed = Some(h),
            |_| errors += 1,
            |a| other = Some(a),
        );
        assert_eq!(alloc_args, (0, 16));
        assert_eq!(make_args, Some((2, 2)));
        let args = decode_args.expect("decode");
        assert_eq!(args.src_offset, 18);
        assert_eq!((args.width, args.height), (2, 3));
        assert!(!args.flip_x);
        assert!(args.flip_y);
        assert_eq!(args.size, 2);
        assert_eq!(args.initial, None);
        assert_eq!(upload_args, Some((0x1234, vec![1, 2, 3, 4], 2, 2)));
        assert_eq!(freed, Some(77));
        assert_eq!(errors, 0);
        assert_eq!(other, Some(5));
        assert_eq!(rd_i32(&obj, 7992), 0x1234);
        assert_eq!(out.returned, 0);
        assert_eq!(out.slot, 0x1234);
        assert!(out.freed);
    }

    #[test]
    fn sub_4ef920_upgrade_errors_zero_size_and_palette_branch() {
        let tga = tga_fixture(2, 2, 0x30);
        // Allocation failure.
        let mut obj = vec![0u8; 8100];
        let out = sub_4ef920_upgrade(
            &mut obj,
            &tga,
            9,
            2,
            None,
            false,
            0,
            |_, _| None,
            |_, _| 1,
            |_| Sub4ef920Decoded::default(),
            |_, _, _, _| {},
            |_| panic!("must not free"),
            |_| {},
            |_| {},
        );
        assert_eq!(out.returned, -1);
        assert_eq!(out.requested_size, Some(16));

        // Wrong texture count: error callback + free, no decode.
        wr_i32(&mut obj, 16, 3);
        let mut decode = false;
        let mut err = None;
        let mut freed = false;
        let out = sub_4ef920_upgrade(
            &mut obj,
            &tga,
            0,
            2,
            None,
            false,
            0,
            |_, _| Some(5),
            |_, _| 7,
            |_| {
                decode = true;
                Sub4ef920Decoded::default()
            },
            |_, _, _, _| {},
            |_| freed = true,
            |n| err = Some(n),
            |_| {},
        );
        assert_eq!(out.returned, 0);
        assert!(!decode);
        assert_eq!(err, Some(3));
        assert!(freed);

        // Zero dimensions: slot becomes zero, decode not called, still freed.
        wr_i32(&mut obj, 16, 1);
        let zero = tga_fixture(0, 5, 0);
        let mut decoded = false;
        let out = sub_4ef920_upgrade(
            &mut obj,
            &zero,
            0,
            2,
            None,
            false,
            0,
            |_, _| Some(5),
            |_, _| 7,
            |_| {
                decoded = true;
                Sub4ef920Decoded::default()
            },
            |_, _, _, _| {},
            |_| {},
            |_| {},
            |_| {},
        );
        assert!(!decoded);
        assert_eq!(out.slot, 0);
        assert_eq!(rd_i32(&obj, 7992), 0);
        assert_eq!(out.returned, 0);

        // Header flag decode and a5 nearest-sample selection.
        wr_i32(&mut obj, 2080, 2);
        obj[2084..2088].copy_from_slice(&[0, 255, 255, 42]);
        obj[2088..2092].copy_from_slice(&[0, 0, 255, 0]);
        wr_i32(&mut obj, 2148, 0x1111);
        wr_i32(&mut obj, 2212, 0x2222);
        wr_i32(&mut obj, 2276, 0x3333);
        let mut a5 = vec![0u8; 16];
        a5[0..4].copy_from_slice(&0i32.to_le_bytes());
        a5[4..8].copy_from_slice(&255i32.to_le_bytes());
        a5[8..12].copy_from_slice(&255i32.to_le_bytes());
        a5[12..16].copy_from_slice(&42i32.to_le_bytes());
        let tga30 = tga_fixture(1, 1, 0x30);
        let mut decode_args = None;
        let mut make_id_called = false;
        let out = sub_4ef920_upgrade(
            &mut obj,
            &tga30,
            5,
            1,
            Some(&a5),
            false,
            0,
            |_, _| Some(5),
            |_, _| {
                make_id_called = true;
                5
            },
            |args| {
                decode_args = Some(args.clone());
                Sub4ef920Decoded {
                    header: [1, 1],
                    pixels: vec![9],
                }
            },
            |_, _, _, _| {},
            |_| {},
            |_| {},
            |_| {},
        );
        let args = decode_args.expect("decode");
        assert_eq!(args.initial, Some([0, 255, 255, 42]));
        assert_eq!(
            (args.palette1, args.palette2, args.palette3),
            (0x1111, 0x2222, 0x3333)
        );
        assert!(args.flip_x);
        assert!(!args.flip_y);
        assert!(!make_id_called);
        assert_eq!(out.returned, 0);
    }

    #[test]
    fn sub_521b00_upgrade_quad_flags_and_wrap() {
        let mut entry = Sub521b00Entry::new();
        entry.pos = [1.0, 2.0, 3.0];
        entry.count = 4;
        entry.index = 511;
        let defaults = [[9.0, 9.0, 9.0]];
        let a1 = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let a2 = [7.0, 8.0, 9.0, 10.0, 11.0, 12.0];
        let r = sub_521b00_upgrade(&mut entry, &a1, &a2, true, 2, 0, 20, &defaults, 0x1000, 7);
        assert!(r.emitted);
        assert_eq!(r.returned_ax, 0x1000);
        assert_eq!(r.index, 0);
        assert_eq!(r.count, 5);
        assert_eq!(r.flag, Some(0xf2));
        assert_eq!(entry.index, 0);
        assert_eq!(entry.count, 5);
        assert_eq!(r.quad, Some(entry.quads[511]));
        let q = entry.quads[511];
        assert_eq!((q[0], q[1], q[2]), (0, 19, 0));
        assert_eq!((q[3], q[4], q[5]), (768, 787, 768));
        assert_eq!((q[6], q[7], q[8]), (2304, 2323, 2304));
        assert_eq!((q[9], q[10], q[11]), (1536, 1555, 1536));
    }

    #[test]
    fn sub_521b00_upgrade_gates_defaults_and_ax() {
        let a1 = [10.0, 0.0, 20.0, 0.0, 0.0, 0.0];
        let a2 = [30.0, 0.0, 40.0, 0.0, 0.0, 0.0];
        let defaults = [[0.0, 0.0, 0.0], [200.0, 0.0, 0.0]];
        let mut entry = Sub521b00Entry::new();
        entry.pos = [100.0, 0.0, 0.0];
        entry.count = 0;
        let r = sub_521b00_upgrade(&mut entry, &a1, &a2, true, 0, 1, 0, &defaults, 7, 0);
        assert!(r.initialized);
        assert_eq!(entry.pos, [200.0, 0.0, 0.0]);
        assert!(!r.distance_gate);
        assert!(!r.emitted);
        assert_eq!(r.returned_ax, 7);
        assert_eq!(entry.count, 0);

        // a5 == false returns low 16 bits of a1[5]'s bit pattern and does nothing.
        let mut a1b = a1;
        a1b[5] = f32::from_bits(0x3f80_1234);
        let before = entry.clone();
        let r = sub_521b00_upgrade(&mut entry, &a1b, &a2, false, 0, 0, 0, &defaults, 9, 1);
        assert_eq!(r.returned_ax, 0x1234);
        assert!(!r.emitted);
        assert_eq!(entry, before);

        // Count stays at 512 and index still wraps.
        entry.pos = [10.0, 0.0, 20.0];
        entry.count = 512;
        entry.index = 511;
        let r = sub_521b00_upgrade(&mut entry, &a1, &a2, true, 0, 0, 0, &defaults, 9, 3);
        assert!(r.emitted);
        assert_eq!(entry.count, 512);
        assert_eq!(entry.index, 0);
        assert_eq!(r.flag, Some(0x11));
    }

    fn record_with(and_bytes: [u8; 4]) -> [u8; 128] {
        let mut r = [0u8; 128];
        r[20] = and_bytes[0];
        r[52] = and_bytes[1];
        r[84] = and_bytes[2];
        r[116] = and_bytes[3];
        for (i, b) in r.iter_mut().enumerate() {
            if i != 20 && i != 52 && i != 84 && i != 116 {
                *b = (i % 251) as u8;
            }
        }
        r
    }

    #[test]
    fn sub_521e80_upgrade_scaling_gate_and_record_fields() {
        let mut entries = vec![Sub521e80Entry::new(0.0, 0.0, 2)];
        entries[0].flags[1] = 0x21;
        entries[0].colors[1] = [0x7f, 0x80];
        let mut cursor = 0x10000i32;
        let mut overflow = 0;
        let mut fill_calls = 0;
        let out = sub_521e80_upgrade(
            0,
            0.0,
            0.0,
            10.0,
            0,
            &[0],
            0,
            &entries,
            0.75,
            0.3,
            120.0,
            &mut cursor,
            0,
            1000000,
            |_, n, dst| {
                fill_calls += 1;
                assert_eq!(n, 8);
                dst.push(record_with([1, 1, 1, 1]));
                dst.push(record_with([0xff, 0, 0, 0]));
            },
            || overflow += 1,
            true,
        );
        assert_eq!(fill_calls, 1);
        assert_eq!(out.calls_521a50, 1);
        assert_eq!(out.records.len(), 1);
        assert_eq!(out.head, 0x10000);
        assert_eq!(out.tail, 0x10000);
        assert_eq!(out.exit, Some("510C90"));
        assert_eq!(overflow, 0);
        assert_eq!(cursor, 0x100c0);
        let rec = &out.records[0];
        assert_eq!(&rec.bytes[0..4], &0i32.to_le_bytes());
        assert_eq!(&rec.bytes[4..6], &0u16.to_le_bytes());
        assert_eq!(&rec.bytes[6..8], &192u16.to_le_bytes());
        assert_eq!(&rec.bytes[24..28], &12i32.to_le_bytes());
        assert_eq!(&rec.bytes[88..92], &0i32.to_le_bytes());
        assert_eq!(&rec.bytes[120..124], &1.0f32.to_le_bytes());
        assert_eq!(&rec.bytes[152..156], &1.0f32.to_le_bytes());
        assert_eq!(&rec.bytes[156..160], &2.0f32.to_le_bytes());
        assert_eq!(&rec.bytes[188..192], &2.0f32.to_le_bytes());
        assert_eq!(&rec.bytes[112..116], &0x7fffffff_u32.to_le_bytes());
        assert_eq!(&rec.bytes[80..84], &0x7fffffff_u32.to_le_bytes());
        assert_eq!(&rec.bytes[176..180], &0x80ffffff_u32.to_le_bytes());
        assert_eq!(&rec.bytes[144..148], &0x80ffffff_u32.to_le_bytes());
        let src = record_with([0xff, 0, 0, 0]);
        // The trailing field writes overlap the copied 32-byte blocks.
        assert_eq!(&rec.bytes[64..80], &src[0..16]);
        assert_eq!(&rec.bytes[84..88], &src[20..24]);
        assert_eq!(&rec.bytes[96..112], &src[32..48]);
        assert_eq!(&rec.bytes[116..120], &src[52..56]);
        assert_eq!(&rec.bytes[128..144], &src[64..80]);
        assert_eq!(&rec.bytes[148..152], &src[84..88]);
        assert_eq!(&rec.bytes[160..176], &src[96..112]);
        assert_eq!(&rec.bytes[180..184], &src[116..120]);
    }

    #[test]
    fn sub_521e80_upgrade_modes_limits_list_and_overflow() {
        let entries = vec![
            Sub521e80Entry::new(0.0, 60.0, 1),
            Sub521e80Entry::new(100.0, 0.0, 1),
        ];
        // inclusive distance boundary: d=60 * factor 1.0, entry at z=60 passes.
        let mut cursor = 0x20000i32;
        let out = sub_521e80_upgrade(
            0,
            0.0,
            0.0,
            60.0,
            0,
            &[-1, 0, 1],
            1,
            &entries,
            0.75,
            0.3,
            1.0,
            &mut cursor,
            0,
            1000000,
            |_, _, dst| dst.extend([record_with([1, 1, 1, 0]), record_with([1, 1, 1, 0])]),
            || {},
            false,
        );
        assert_eq!(out.visited, vec![0]);
        assert_eq!(out.records.len(), 1);
        assert_eq!(out.exit, Some("523520"));
        assert_eq!(cursor, 0x200c0);

        // mode scaling and early returns.
        let mut cursor = 0x30000i32;
        let out = sub_521e80_upgrade(
            1,
            0.0,
            0.0,
            4.0,
            0,
            &[],
            0,
            &entries,
            0.75,
            0.3,
            1.0,
            &mut cursor,
            0,
            100000,
            |_, _, _| {},
            || {},
            false,
        );
        assert_eq!(out.scaled_distance, 1.2);
        let out = sub_521e80_upgrade(
            0,
            0.0,
            0.0,
            4.0,
            1,
            &[],
            0,
            &entries,
            0.75,
            0.3,
            1.0,
            &mut cursor,
            0,
            100000,
            |_, _, _| {},
            || {},
            false,
        );
        assert_eq!(out.scaled_distance, 3.0);
        let out = sub_521e80_upgrade(
            1,
            0.0,
            0.0,
            4.0,
            1,
            &[0],
            0,
            &entries,
            0.75,
            0.3,
            1.0,
            &mut cursor,
            0,
            100000,
            |_, _, _| panic!("early"),
            || {},
            false,
        );
        assert!(out.early);
        assert_eq!(out.scaled_distance, 3.0);
        assert!(out.visited.is_empty());
        let out = sub_521e80_upgrade(
            0,
            0.0,
            0.0,
            4.0,
            2,
            &[0],
            0,
            &entries,
            0.75,
            0.3,
            1.0,
            &mut cursor,
            0,
            100000,
            |_, _, _| panic!("early"),
            || {},
            false,
        );
        assert!(out.early);
        assert_eq!(out.scaled_distance, 4.0);

        // list linking over two entries.
        let entries2 = vec![
            Sub521e80Entry::new(0.0, 0.0, 1),
            Sub521e80Entry::new(10.0, 0.0, 1),
        ];
        let mut cursor = 0x40000i32;
        let out = sub_521e80_upgrade(
            0,
            0.0,
            0.0,
            100.0,
            0,
            &[0, 1],
            1,
            &entries2,
            0.75,
            0.3,
            1.0,
            &mut cursor,
            0,
            1000000,
            |_, _, dst| dst.push(record_with([1, 1, 1, 0])),
            || {},
            false,
        );
        assert_eq!(out.records.len(), 2);
        assert_eq!(out.head, 0x40000);
        assert_eq!(out.tail, 0x400c0);
        assert_eq!(&out.records[0].bytes[0..4], &0x400c0i32.to_le_bytes());
        assert_eq!(&out.records[1].bytes[0..4], &0i32.to_le_bytes());
        assert_eq!(cursor, 0x40180);

        // entry-level space check skips before asking for records.
        let mut cursor = 0x50000i32;
        let mut filled = false;
        let out = sub_521e80_upgrade(
            0,
            0.0,
            0.0,
            100.0,
            0,
            &[0],
            0,
            &entries2,
            0.75,
            0.3,
            1.0,
            &mut cursor,
            0,
            100,
            |_, _, _| filled = true,
            || {},
            false,
        );
        assert!(!filled);
        assert!(out.records.is_empty());
        assert_eq!(cursor, 0x50000);
    }

    fn limits() -> Sub5354f0Limits {
        Sub5354f0Limits {
            w_limit: 100.0,
            y_min: 0.0,
            y_max: 100.0,
            x_min: 0.0,
            x_max: 100.0,
        }
    }

    #[test]
    fn sub_5354f0_upgrade_zero_angle_quad_clip_and_skip() {
        let rec = Sub5354f0Record {
            rows: 1,
            cols: 1,
            start_tile: 0,
            ..Default::default()
        };
        let out = sub_5354f0_upgrade(
            &[rec],
            0,
            100.0,
            0.0,
            0.0,
            0,
            1.0,
            (0.25, 1.0),
            &limits(),
            &[111, 222, 333],
            0,
            0,
        );
        assert_eq!(out.returned, 1);
        assert!(out.active);
        assert_eq!(out.cells.len(), 1);
        let c = &out.cells[0];
        assert_eq!(
            c.corners,
            [[84.0, -16.0], [116.0, -16.0], [116.0, 16.0], [84.0, 16.0]]
        );
        // x=116 > 100 on corners 1,2; y=-16 < 0 on corners 0,1.
        assert_eq!(c.clips, [8, 10, 2, 0]);
        assert_eq!(c.texture, 111);
        assert_eq!(c.draw, Some([0, 1, 3, 2]));

        let out = sub_5354f0_upgrade(
            &[rec],
            0,
            100.0,
            0.0,
            0.0,
            0,
            1.0,
            (0.25, 1.0),
            &limits(),
            &[111, 222, 333],
            0,
            1,
        );
        assert_eq!(out.cells[0].draw, None);

        // Negative w and w >= limit both force clip 16.
        for w in [-0.5f32, 100.0f32] {
            let out = sub_5354f0_upgrade(
                &[rec],
                0,
                100.0,
                0.0,
                0.0,
                0,
                1.0,
                (0.25, w),
                &limits(),
                &[111, 222, 333],
                0,
                0,
            );
            assert_eq!(out.cells[0].clips, [16, 16, 16, 16]);
        }
        // Early exits return a5.
        assert_eq!(
            sub_5354f0_upgrade(
                &[rec],
                -1,
                0.0,
                0.0,
                0.0,
                9,
                1.0,
                (0.25, 1.0),
                &limits(),
                &[],
                0,
                0
            )
            .returned,
            9
        );
        assert_eq!(
            sub_5354f0_upgrade(
                &[rec],
                0,
                0.0,
                0.0,
                0.0,
                9,
                1.0,
                (0.25, 1.0),
                &limits(),
                &[],
                1,
                0
            )
            .returned,
            9
        );
        let minus = Sub5354f0Record {
            start_tile: -1,
            ..rec
        };
        assert_eq!(
            sub_5354f0_upgrade(
                &[minus],
                0,
                0.0,
                0.0,
                0.0,
                0,
                1.0,
                (0.25, 1.0),
                &limits(),
                &[],
                0,
                0
            )
            .returned,
            -1
        );
    }

    #[test]
    fn sub_5354f0_upgrade_grid_rotation_flags_and_tiles() {
        let rec = Sub5354f0Record {
            flags0: 1,
            flags1: 1,
            rows: 2,
            cols: 2,
            start_tile: 2,
            ..Default::default()
        };
        let out = sub_5354f0_upgrade(
            &[rec],
            0,
            100.0,
            0.0,
            0.0,
            0,
            1.0,
            (0.25, 1.0),
            &limits(),
            &[0, 0, 0, 0, 0, 0, 10, 0, 0, 20, 0, 0],
            0,
            0,
        );
        assert_eq!(out.cells.len(), 4);
        assert_eq!(out.returned, 2);
        assert_eq!(out.cells[0].texture, 10);
        assert_eq!(out.cells[1].texture, 20);
        assert_eq!(out.cells[3].texture, 0);
        assert_eq!(
            out.cells[0].corners,
            [[68.5, -31.5], [100.5, -31.5], [100.5, 0.5], [68.5, 0.5]]
        );
        assert_eq!(
            out.cells[1].corners,
            [[68.5, 0.5], [100.5, 0.5], [100.5, 32.5], [68.5, 32.5]]
        );
        assert_eq!(out.cells[2].corners[0], [100.5, -31.5]);

        // 90 degrees: quarter turn with the retail 1/360 turn angle.
        let out = sub_5354f0_upgrade(
            &[Sub5354f0Record {
                rows: 1,
                cols: 1,
                start_tile: 0,
                ..Default::default()
            }],
            0,
            100.0,
            0.0,
            0.0,
            90,
            1.0,
            (0.25, 1.0),
            &limits(),
            &[111, 0, 0],
            0,
            0,
        );
        let c = &out.cells[0].corners;
        assert!((c[0][0] - 116.0).abs() < 0.01, "{:?}", c[0]);
        assert!((c[0][1] + 16.0).abs() < 0.01, "{:?}", c[0]);
        assert!((c[2][0] - 84.0).abs() < 0.01, "{:?}", c[2]);
        assert!((c[2][1] - 16.0).abs() < 0.01, "{:?}", c[2]);
    }
}
