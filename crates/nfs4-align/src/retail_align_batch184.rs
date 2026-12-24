//! Retail 4.50 alignment batch 184 (`0x00500000..0x00590000`).
//!
//! Each item mirrors a decompiled function from `re/decompiled/all/` and is
//! checked with numeric assertions.  Constants marked as pairfinal values were
//! read from the process-memory dump (`build/rdc/pairfinal.full.bin`); the
//! comments carry the virtual address of the original global.

use nfs4_engine::retail_math::{
    retail_dot3, retail_normalize3, retail_sincos_turns, retail_sqrt, retail_vec3_length,
};

// ---------------------------------------------------------------------------
// 0x0054C8F0 / 0x00546D70: axis-angle Rodrigues matrices (forward/inverse)
// ---------------------------------------------------------------------------

/// Identity matrix copied from pairfinal `unk_5C3A3C` (nine f32 `1,0,0,0,1,0,0,0,1`).
pub const SUB_54C8F0_IDENTITY: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// `sub_54C8F0`: row-major Rodrigues matrix for an axis and a turn angle.
///
/// The angle lives in `turns` (retail `sub_547200`), an all-zero bit pattern
/// (`turns & 0x7fff_ffff == 0`) takes the identity-matrix branch.  The axis is
/// normalised with `sub_547090` before the products.
pub fn sub_54c8f0_axis_angle_matrix(axis: [f32; 3], turns: f32) -> [f32; 9] {
    if turns.to_bits() & 0x7fff_ffff == 0 {
        return SUB_54C8F0_IDENTITY;
    }
    let n = retail_normalize3(axis);
    let (s, c) = retail_sincos_turns(turns);
    let s = f64::from(s);
    let c = f64::from(c);
    let x = f64::from(n[0]);
    let y = f64::from(n[1]);
    let z = f64::from(n[2]);
    let sx = s * x; // v3
    let sy = s * y; // v4
    let sz = s * z; // v5
    let omc = 1.0 - c; // v6
    let px = omc * x; // v7
    let py = omc * y; // v8
    let pz = omc * z; // v9
    let px32 = px as f32; // v14, stored to a float temporary
    [
        (px * x + c) as f32,
        (f64::from(px32) * y - sz) as f32,
        (f64::from(px32) * z + sy) as f32,
        (sz + py * x) as f32,
        (py * y + c) as f32,
        (py * z - sx) as f32,
        (pz * x - sy) as f32,
        (sx + pz * y) as f32,
        (pz * z + c) as f32,
    ]
}

/// `sub_546D70`: the transposed Rodrigues matrix (inverse rotation).
///
/// The decompiled code has the opposite signs on all off-diagonal products
/// compared with `sub_54C8F0`; transposition is the exact same operation.
pub fn sub_546d70_axis_angle_matrix_inverse(axis: [f32; 3], turns: f32) -> [f32; 9] {
    let m = sub_54c8f0_axis_angle_matrix(axis, turns);
    [m[0], m[3], m[6], m[1], m[4], m[7], m[2], m[5], m[8]]
}

// ---------------------------------------------------------------------------
// 0x00547270 / 0x00547120 / 0x005475C0: small matrix/vector helpers
// ---------------------------------------------------------------------------

/// `sub_547270`: left-multiply a row-major 3x3 matrix by the inverse X rotation.
///
/// Row 0 is copied; row 1 becomes `row1*cos + row2*sin` and row 2 becomes
/// `row2*cos - row1*sin` (the decompiled uses `sub_547200` outputs: cos in
/// `v8[0]` and sin in `v7`).
pub fn sub_547270_left_rotate_x_inverse(src: [f32; 9], turns: f32) -> [f32; 9] {
    let (s, c) = retail_sincos_turns(turns);
    let s = f64::from(s);
    let c = f64::from(c);
    let mut out = [0.0_f32; 9];
    for j in 0..3 {
        out[j] = src[j];
        out[3 + j] = (f64::from(src[3 + j]) * c + f64::from(src[6 + j]) * s) as f32;
        out[6 + j] = (f64::from(src[6 + j]) * c - f64::from(src[3 + j]) * s) as f32;
    }
    out
}

/// `sub_547120`: normalise the input axis (`sub_547090`) and scale it by `a1`
/// through `sub_546F20(1, v3, a1, a2)`.
pub fn sub_547120_normalize_scale3(axis: [f32; 3], scale: f32) -> [f32; 3] {
    let n = retail_normalize3(axis);
    [
        (f64::from(n[0]) * f64::from(scale)) as f32,
        (f64::from(n[1]) * f64::from(scale)) as f32,
        (f64::from(n[2]) * f64::from(scale)) as f32,
    ]
}

/// Exact pairfinal `dbl_5A9E80` bits (`0x3fc45f308dcd99b8` = 0.159154958).
pub const SUB_5475C0_TURN_SCALE: f64 = 0.159_154_958;

/// `sub_5475C0`: angle between two 3-vectors, in turns.
///
/// Both vectors are normalised (`sub_547090`), their dot product is taken with
/// `sub_5470C0`, then `acos(dot) * dbl_5A9E80`.
pub fn sub_5475c0_angle_between_turns(a: [f32; 3], b: [f32; 3]) -> f64 {
    let na = retail_normalize3(a);
    let nb = retail_normalize3(b);
    let dot = retail_dot3(na, nb).clamp(-1.0, 1.0);
    dot.acos() * SUB_5475C0_TURN_SCALE
}

/// `sub_546F60`: tail call to `sub_547600` vector length.
pub fn sub_546f60_vector_length(v: [f32; 3]) -> f64 {
    retail_vec3_length(v)
}

// ---------------------------------------------------------------------------
// 0x005070B0: rotation matrix to quaternion
// ---------------------------------------------------------------------------

/// Exact pairfinal `flt_59E107` (`0x3f000000` = 0.5).
pub const SUB_5070B0_QUAT_SCALE: f32 = 0.5;
/// Exact pairfinal `unk_5BEC5C..64` table = [1, 2, 0].
pub const SUB_5070B0_NEXT_AXIS: [usize; 3] = [1, 2, 0];

/// `sub_5070B0`: matrix to quaternion.
///
/// The sign convention mirrors the decompiled expressions (its x/y/z/w are
/// the negative of the usual right-handed formula).  The trace branch uses
/// `sqrt(trace+1)` with the same `0.5` scale; the non-positive trace branch
/// selects the largest diagonal via the dumped [1,2,0] table.
pub fn sub_5070b0_matrix_to_quat(m: [f32; 9]) -> [f32; 4] {
    let trace = m[0] + m[4] + m[8];
    if trace > 0.0 {
        let s = retail_sqrt((trace + 1.0) as f32) as f32;
        let inv = if s != 0.0 { 0.5_f32 / s } else { 0.0 };
        [
            (m[5] - m[7]) * inv,
            (m[6] - m[2]) * inv,
            (m[1] - m[3]) * inv,
            s * 0.5_f32,
        ]
    } else {
        let mut axis = usize::from(m[4] > m[0]);
        if m[8] > m[axis * 3 + axis] {
            axis = 2;
        }
        let second = SUB_5070B0_NEXT_AXIS[axis];
        let third = SUB_5070B0_NEXT_AXIS[second];
        let v5 = m[axis * 3 + axis] - (m[second * 3 + second] + m[third * 3 + third]) + 1.0;
        let s = retail_sqrt(v5) as f32;
        let inv = if s != 0.0 { 0.5_f32 / s } else { 0.0 };
        let mut q = [0.0_f32; 3];
        q[axis] = s * 0.5_f32;
        q[second] = (m[axis * 3 + second] + m[second * 3 + axis]) * inv;
        q[third] = (m[axis * 3 + third] + m[third * 3 + axis]) * inv;
        let w = (m[second * 3 + third] - m[third * 3 + second]) * inv;
        [q[0], q[1], q[2], w]
    }
}

// ---------------------------------------------------------------------------
// 0x0053A0A0: point transform + projection + clip flags
// ---------------------------------------------------------------------------

/// One output record produced by `sub_53A0A0` (32-byte struct in the original).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub53a0a0Point {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub inv_z: f32,
    pub flags: u8,
    pub id: u32,
}

/// Clip flags for a projected point, using the raw integer bit comparisons
/// from the decompiled function:
/// `inv_z` bits >= 0x3f800000 or negative -> 16; y < 120 or y bits negative
/// (in raw signed-int compare) -> 8; y > 2040 -> 4; x bits negative -> 1;
/// x > 3840 -> 2.  A non-16 flag word ORs the x/y bits together.
pub fn sub_53a0a0_clip_flags(x: f32, y: f32, inv_z: f32) -> u8 {
    let xb = x.to_bits() as i32;
    let yb = y.to_bits() as i32;
    let wb = inv_z.to_bits() as i32;
    if wb < 0 || wb >= 0x3f80_0000 {
        return 16;
    }
    let mut flags = 0_u8;
    if yb < 0 || yb < 0x42f0_0000 {
        flags |= 8;
    } else if yb > 0x44ff_0000 {
        flags |= 4;
    }
    if xb < 0 {
        flags |= 1;
    } else if xb > 0x4570_0000 {
        flags |= 2;
    }
    flags
}

/// `sub_53A0A0`: transform points by a row-major matrix and translation, then
/// apply the retail perspective constants: `h = 1446.8259`, `v = -1446.8259`,
/// `cx = 1920`, `cy = 1020`; a zero z is replaced by `0.000015259022`.
///
/// Input and output arrays must pair by index (`a5` carries the ids).
pub fn sub_53a0a0_project_points(
    matrix: [f32; 9],
    translation: [f32; 3],
    points: &[[f32; 3]],
    ids: &[u32],
) -> Vec<Sub53a0a0Point> {
    let h = f64::from(f32::from_bits(0x44b4_da6e));
    let v = f64::from(f32::from_bits(0xc4b4_da6e));
    let cx = f64::from(f32::from_bits(0x44f0_0000));
    let cy = f64::from(f32::from_bits(0x447f_0000));
    let mut out = Vec::with_capacity(points.len());
    for (i, p) in points.iter().enumerate() {
        let px = f64::from(p[0]);
        let py = f64::from(p[1]);
        let pz = f64::from(p[2]);
        // v = p * M (the decompiled accesses column-by-column).
        let sx = px * f64::from(matrix[0]) + py * f64::from(matrix[3]) + pz * f64::from(matrix[6]);
        let sy = px * f64::from(matrix[1]) + py * f64::from(matrix[4]) + pz * f64::from(matrix[7]);
        let sz = px * f64::from(matrix[2]) + py * f64::from(matrix[5]) + pz * f64::from(matrix[8]);
        let x = sx as f32 + translation[0];
        let y = sy as f32 + translation[1];
        let mut z = sz as f32 + translation[2];
        if z.abs() == 0.0 {
            z = 0.000015259022_f32;
        }
        let inv = 1.0_f32 / z;
        let screen_x = ((h * f64::from(inv)) * f64::from(x) + cx) as f32;
        let screen_y = ((v * f64::from(inv)) * f64::from(y) + cy) as f32;
        out.push(Sub53a0a0Point {
            x: screen_x,
            y: screen_y,
            z,
            inv_z: inv,
            flags: sub_53a0a0_clip_flags(screen_x, screen_y, inv),
            id: ids.get(i).copied().unwrap_or(0),
        });
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00522B70 / 0x005084D0 / 0x00521A50 / 0x0050DC00: physics/colour helpers
// ---------------------------------------------------------------------------

/// State layout used by `sub_522B70` (`small` at +20..28, `velocity` at +88..96).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub522B70Fields {
    pub small: [f32; 3],
    pub velocity: [f32; 3],
}

/// `sub_522B70`: when the word at +420 is non-zero, scale the three velocity
/// components by pairfinal `flt_59ED66 = 0.9`.
///
/// Otherwise the called helper (`sub_4F39C0`, caller supplied) runs first,
/// values with `|x| < 0.5` in `small` are zeroed, and `|x| < 0.05` in
/// `velocity` zeroes index **1** (the decompiled function writes +92 in all
/// three tests - including the test of +96).
pub fn sub_522b70_scale_or_snap(
    fields: &mut Sub522B70Fields,
    word_420: u16,
    update: impl FnOnce(&mut Sub522B70Fields),
) {
    if word_420 != 0 {
        for v in &mut fields.velocity {
            *v *= f32::from_bits(0x3f66_6666); // pairfinal 0.9
        }
    } else {
        update(fields);
        for v in &mut fields.small {
            if v.abs() < f32::from_bits(0x3f00_0000) {
                *v = 0.0;
            }
        }
        if fields.velocity[0].abs() < f32::from_bits(0x3d4c_cccd) {
            fields.velocity[1] = 0.0;
        }
        if fields.velocity[1].abs() < f32::from_bits(0x3d4c_cccd) {
            fields.velocity[1] = 0.0;
        }
        if fields.velocity[2].abs() < f32::from_bits(0x3d4c_cccd) {
            fields.velocity[1] = 0.0;
        }
    }
}

/// Result of `sub_5084D0`: two cleared dwords and the selected z value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub5084D0Result {
    pub cleared_a: u32,
    pub cleared_b: u32,
    pub z: f32,
}

/// `sub_5084D0`: choose a vertical speed from state 0/1/2 using pairfinal
/// `dbl_59E187 = 0.85` and `dbl_59E18F = 0.25`, then zero +2756/+2760.
pub fn sub_5084d0_vertical_speed(base: f32, state: u32) -> Sub5084D0Result {
    let z = if state == 0 {
        (f64::from(base) * 0.85) as f32
    } else if state == 1 {
        (-f64::from(base) * 0.25) as f32
    } else if state == 2 {
        (-f64::from(base) * 0.85) as f32
    } else {
        0.0
    };
    Sub5084D0Result {
        cleared_a: 0,
        cleared_b: 0,
        z,
    }
}

/// Exact pairfinal `flt_59ED01` (`0x3b800000` = 1/256).
pub const SUB_521A50_SCALE: f32 = 0.003_906_25;

/// `sub_521A50`: scale three signed words per point by 1/256, add the
/// translation vector, and store to the float buffer consumed by `sub_454100`.
pub fn sub_521a50_scale_points(points: &[[i16; 3]], offset: [f32; 3]) -> Vec<[f32; 3]> {
    points
        .iter()
        .map(|p| {
            [
                (f64::from(p[0]) * f64::from(SUB_521A50_SCALE) + f64::from(offset[0])) as f32,
                (f64::from(p[1]) * f64::from(SUB_521A50_SCALE) + f64::from(offset[1])) as f32,
                (f64::from(p[2]) * f64::from(SUB_521A50_SCALE) + f64::from(offset[2])) as f32,
            ]
        })
        .collect()
}

/// `sub_50DC00`: average up to four ARGB colours (the first is always taken
/// from the base slot; the three optional slots fall back to it), channel by
/// channel with `>> 2`, and force alpha to `0xFF`.
pub fn sub_50dc00_average_colors(base: u32, overrides: [Option<u32>; 3]) -> u32 {
    let c = [
        base,
        overrides[0].unwrap_or(base),
        overrides[1].unwrap_or(base),
        overrides[2].unwrap_or(base),
    ];
    let r = ((c[0] & 0xff) + (c[1] & 0xff) + (c[2] & 0xff) + (c[3] & 0xff)) >> 2;
    let g = (((c[0] & 0xff00) + (c[1] & 0xff00) + (c[2] & 0xff00) + (c[3] & 0xff00)) >> 2) & 0xff00;
    let b = (((c[0] & 0xff0000) + (c[1] & 0xff0000) + (c[2] & 0xff0000) + (c[3] & 0xff0000)) >> 2)
        & 0xff0000;
    0xff00_0000 | b | g | r
}

// ---------------------------------------------------------------------------
// 0x00523340 / 0x00523090 / 0x00522DC0: particle bucket indices and sorting
// ---------------------------------------------------------------------------

/// Exact pairfinal `flt_59ED9A` (`0x41000000` = 8.0).
pub const SUB_523340_INDEX_SCALE: f32 = 8.0;

/// `sub_523340`: `(int)(x * 8.0)` clamped to 0..=1599.
pub fn sub_523340_bucket_index(x: f32) -> usize {
    let v = (x * SUB_523340_INDEX_SCALE) as i32;
    v.clamp(0, 1599) as usize
}

/// Insertion order used by `sub_523340`: descending by `value`, equal values
/// keep insertion order (the new node is placed after existing equals).
pub fn sub_523340_insert_sorted(bucket: &mut Vec<(u32, f32)>, id: u32, value: f32) {
    let pos = bucket
        .iter()
        .position(|&(_, v)| value > v)
        .unwrap_or(bucket.len());
    bucket.insert(pos, (id, value));
}

/// Exact pairfinal `dbl_59ED92` bits (`0x3fd554c985f06f69` = 0.3333).
pub const SUB_523090_SUM3_SCALE: f64 = 0.3333;
/// Exact pairfinal `dbl_59ED82` bits (`0x3fd0000000000000` = 0.25).
pub const SUB_523090_SUM4_SCALE: f64 = 0.25;
/// Exact pairfinal `flt_59ED8A` (`0x41200000` = 10.0).
pub const SUB_523090_FLAG_ADD: f32 = 10.0;
/// Exact pairfinal `flt_59ED8E` (`0x41000000` = 8.0).
pub const SUB_523090_BUCKET_SCALE: f32 = 8.0;
/// Exact pairfinal `flt_86FAB0` (`0x40c00000` = 6.0).
pub const SUB_523090_BIAS: f32 = 6.0;

/// `sub_523090`: pick one of 4000 buckets for a particle node.
///
/// `kind == 0` averages four heights with 0.25 and applies the optional flag
/// byte (bit 0x20 adds 10, bit 0x80 adds `base + 10`); `kind == 1` averages
/// three heights with 0.3333; all other kinds yield 0.  The bucket index is
/// `(int)((value - base + 6.0) * 8.0)` clamped to 0..=3999.
pub fn sub_523090_bucket_index(kind: u16, heights: [f32; 4], flag: Option<u8>, base: f32) -> usize {
    let value: f32 = if kind == 0 {
        let sum = heights[0] + heights[1] + heights[2] + heights[3];
        let mut v = (f64::from(sum) * SUB_523090_SUM4_SCALE) as f32;
        if let Some(flag) = flag {
            if flag & 0x20 != 0 {
                v += SUB_523090_FLAG_ADD;
            }
            if flag & 0x80 != 0 {
                v = base + SUB_523090_FLAG_ADD + v;
            }
        }
        v
    } else if kind == 1 {
        let sum = heights[0] + heights[1] + heights[2];
        (f64::from(sum) * SUB_523090_SUM3_SCALE) as f32
    } else {
        0.0
    };
    (((value - base + SUB_523090_BIAS) * SUB_523090_BUCKET_SCALE) as i32).clamp(0, 3999) as usize
}

/// `sub_522DC0`: `(int)((value - base) * scale)`; the original then inserts
/// the node into that bucket's descending list.
pub fn sub_522dc0_bucket_index(value: f32, base: f32, scale: f32) -> i32 {
    ((value - base) * scale) as i32
}

/// Descending bucket insertion used by `sub_522DC0`.
pub fn sub_522dc0_insert_sorted(bucket: &mut Vec<(u32, f32)>, id: u32, value: f32) {
    let pos = bucket
        .iter()
        .position(|&(_, v)| value > v)
        .unwrap_or(bucket.len());
    bucket.insert(pos, (id, value));
}

// ---------------------------------------------------------------------------
// 0x0052C1F0 / 0x0052F420: number formatting and draw-list ring append
// ---------------------------------------------------------------------------

/// Exact pairfinal `flt_59F088` (`0x40666666` = 3.6, km/h scale).
pub const SUB_52C1F0_KMH_SCALE: f32 = 3.6;
/// Exact pairfinal `flt_59F08C` (`0x400f2ad8` = 2.23699, mph scale).
pub const SUB_52C1F0_MPH_SCALE: f32 = 2.236_989_9;

/// `sub_52C1F0`: format a speed to `%5.2f`; values <= 1.0 render `"---"`.
///
/// The 3.6 factor is chosen for mode 2, mode 3, or mode 4 with the extra flag
/// (`dword_7C3C10 != 0`); all other modes use the 2.23699 factor.
pub fn sub_52c1f0_format_speed(speed: f32, mode: i32, extra_flag: bool) -> String {
    if speed <= 1.0 {
        return "---".to_string();
    }
    let factor = if mode == 2 || mode == 3 || (mode == 4 && extra_flag) {
        SUB_52C1F0_KMH_SCALE
    } else {
        SUB_52C1F0_MPH_SCALE
    };
    format!("{:5.2}", speed * factor)
}

/// Maximum number of active entries in the `sub_52F420` ring (`dword_89A338 >= 511`).
pub const SUB_52F420_MAX: usize = 511;
/// Exact pairfinal `flt_898B28` (`0x40900000` = 4.5) times `flt_59F8BA`
/// (`0x47800000` = 65536.0).
pub const SUB_52F420_TIME_SCALED: i32 = 294_912;
/// Exact pairfinal `dword_5C09A0 | 0xFF000000` (`0xffc0c0c0`).
pub const SUB_52F420_COLOR: u32 = 0xffc0_c0c0;

/// One entry appended by `sub_52F420` (three dwords in three parallel arrays).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub52f420Entry {
    pub time_scaled: i32,
    pub color: u32,
    pub object: i32,
}

/// Result of `sub_52F420`: appended ring index, or the restored previous
/// `dword_5C3998` value when the 511-entry capacity is exhausted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub52f420Append {
    Appended { index: usize },
    Full { previous_cursor: u32 },
}

/// `sub_52F420`: append `{4.5*65536, 0xffc0c0c0, create()}` until 511 entries.
pub fn sub_52f420_append(
    count: &mut usize,
    entries: &mut Vec<Sub52f420Entry>,
    previous_cursor: u32,
    create: impl FnOnce() -> i32,
) -> Sub52f420Append {
    if *count >= SUB_52F420_MAX {
        return Sub52f420Append::Full { previous_cursor };
    }
    let index = 3 * *count;
    entries.push(Sub52f420Entry {
        time_scaled: SUB_52F420_TIME_SCALED,
        color: SUB_52F420_COLOR,
        object: create(),
    });
    *count += 1;
    Sub52f420Append::Appended { index }
}

// ---------------------------------------------------------------------------
// 0x00516DC0 / 0x00512880: configuration decode and slot search
// ---------------------------------------------------------------------------

/// Decoded globals written by `sub_516DC0` (names are the original global
/// suffixes so they stay traceable to the decompiled function).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub516dc0Config {
    pub dword_7c4d0c: u32,
    pub dword_7c4cf4: u32,
    pub dword_7c4cfc: u32,
    pub dword_7c4cf8: u32,
    pub dword_7c4cf0: u32,
    pub dword_7c4bf4: u32,
    pub dword_7c4ce4: u32,
    pub dword_7c4d38: u32,
    pub dword_7c4cec: u32,
    pub dword_7c4ce8: i32,
    pub dword_7c4d04: u32,
    pub dword_7c4d00: u32,
    pub dword_8527c4: u32,
    pub dword_7c4c9c: u32,
    pub dword_7c4d10: u32,
}

/// `sub_516DC0`: validate the 40-byte config block at `unk_853260` and decode
/// its fields.  On rejection returns the byte at offset 2 (`unk_853262`).
///
/// The pairfinal dump has this block all zero, so it follows the rejection
/// branch and returns 0.  Validity checks: byte 0 must be 4, byte 2 <= 4,
/// byte 3 <= 0x12, byte 5 <= 8.
pub fn sub_516dc0_decode(block: &[u8; 40], filter_code: i16) -> Result<Sub516dc0Config, u8> {
    if block[0] != 4 {
        return Err(block[2]);
    }
    if block[5] > 8 || block[3] > 0x12 || block[2] > 4 {
        return Err(block[2]);
    }
    let b1 = block[1];
    Ok(Sub516dc0Config {
        dword_7c4d0c: u32::from(b1 & 1),
        dword_7c4cf4: u32::from((b1 >> 1) & 1),
        dword_7c4cfc: u32::from((b1 >> 2) & 1),
        dword_7c4cf8: u32::from((b1 >> 3) & 1),
        dword_7c4cf0: u32::from((b1 >> 4) & 1),
        dword_7c4bf4: u32::from(block[2]),
        dword_7c4ce4: u32::from(block[3]),
        dword_7c4d38: u32::from(block[4]),
        dword_7c4cec: u32::from(block[5]),
        dword_7c4ce8: i32::from(filter_code),
        dword_7c4d04: u32::from(block[6]),
        dword_7c4d00: u32::from(block[8]),
        dword_8527c4: u32::from((b1 >> 6) & 1),
        dword_7c4c9c: u32::from(block[16]),
        dword_7c4d10: match block[16] {
            0 => 0,
            1 => 1,
            _ => 2,
        },
    })
}

/// Exact pairfinal `dword_5BEE84[0..21]` table.
pub const SUB_512880_SLOT_TABLE: [usize; 21] = [
    1, 1, 8, 14, 8, 9, 8, 8, 13, 12, 8, 9, 8, 6, 12, 8, 8, 7, 8, 9, 8,
];

/// `sub_512880` active branch: advance `(slot + 1) % 21` until
/// `dword_8294DC[36*record + table[slot]]` is non-zero.
///
/// In pairfinal record 0 has all 21 presence dwords = 1 and slot 0, so this
/// returns 1 directly.
pub fn sub_512880_advance_slot(slot: u32, present: &[u32; 21]) -> u32 {
    let mut s = slot;
    loop {
        s = (s + 1) % 21;
        if present[SUB_512880_SLOT_TABLE[s as usize]] != 0 {
            return s;
        }
    }
}

// ---------------------------------------------------------------------------
// Clear / fill wrappers (disassembly confirms constants hidden by IDA)
// ---------------------------------------------------------------------------

fn r25_zero(buf: &mut [u8], bytes: usize) -> usize {
    let n = bytes.min(buf.len());
    buf[..n].fill(0);
    n
}

/// `sub_5014C0`: zero 0x30 (48) bytes at `this`.
pub fn sub_5014c0_clear(buf: &mut [u8]) -> usize {
    r25_zero(buf, 48)
}

/// `sub_505800`: fill eight bytes at global `0x5BE938` with value 1
/// (`memset_` args in disassembly: edx=1, ebx=8, eax=0x5BE938).
pub fn sub_505800_fill_flag_bytes(buf: &mut [u8]) -> usize {
    let n = 8.min(buf.len());
    buf[..n].fill(1);
    n
}

/// `sub_5234E0`: when the global flag is zero nothing is cleared; otherwise
/// optionally clear `0x7d00` (32000) bytes in the first buffer and always
/// clear `0x800` (2048) bytes in the second.
pub fn sub_5234e0_clear(
    flag: bool,
    first_nonzero: bool,
    first: &mut [u8],
    second: &mut [u8],
) -> [usize; 2] {
    if !flag {
        return [0, 0];
    }
    let a = if first_nonzero {
        r25_zero(first, 32000)
    } else {
        0
    };
    let b = r25_zero(second, 2048);
    [a, b]
}

/// `sub_526AB0`: zero `0x280` (640) bytes at global `0x87F364`.
pub fn sub_526ab0_clear(buf: &mut [u8]) -> usize {
    r25_zero(buf, 640)
}

/// `sub_526AD0`: zero `0x280` (640) bytes at global `0x87F364`.
pub fn sub_526ad0_clear(buf: &mut [u8]) -> usize {
    r25_zero(buf, 640)
}

/// `sub_526AF0`: zero `0x280` (640) bytes at global `0x87F364`.
pub fn sub_526af0_clear(buf: &mut [u8]) -> usize {
    r25_zero(buf, 640)
}

/// `sub_528D20`: zero `0x12C00` (76800) bytes at global `0x87F76C`.
pub fn sub_528d20_clear(buf: &mut [u8]) -> usize {
    r25_zero(buf, 76800)
}

/// `sub_539CC0`: zero `0xD00` (3328) bytes at global `0x8AE384`.
pub fn sub_539cc0_clear(buf: &mut [u8]) -> usize {
    r25_zero(buf, 3328)
}

/// `sub_539CA0`: zero `0xD00` (3328) bytes at global `0x8AE384`, then call
/// `sub_4F7340` (modelled as `after`).
pub fn sub_539ca0_clear_and_after(buf: &mut [u8], after: impl FnOnce()) -> usize {
    let n = r25_zero(buf, 3328);
    after();
    n
}

// ---------------------------------------------------------------------------
// 0x005519C0..0x00551AF0: size-converting copy wrappers
// ---------------------------------------------------------------------------

fn r25_copy_prefix(dst: &mut [u8], src: &[u8]) -> usize {
    let n = dst.len().min(src.len());
    dst[..n].copy_from_slice(&src[..n]);
    n
}

fn r25_scaled_len(count: i32, mode: u8) -> usize {
    let n = match mode {
        0 => count >> 1,
        1 => count.wrapping_mul(2),
        2 => count.wrapping_mul(3),
        _ => count.wrapping_mul(4),
    };
    if n <= 0 {
        0
    } else {
        n as usize
    }
}

fn r25_counted_copy(dst: &mut [u8], src: &[u8], count: i32, mode: u8, backend: u8) -> usize {
    let n = r25_scaled_len(count, mode);
    let n = n.min(dst.len()).min(src.len());
    match backend {
        1 => crate::retail_align_batch181::sub_56afac_copy_doubles(&mut dst[..n], &src[..n]),
        2 => crate::retail_align_batch181::sub_564705_copy_qwords(&mut dst[..n], &src[..n]),
        3 => crate::retail_align_batch181::sub_564869_copy_bytes(&mut dst[..n], &src[..n]),
        _ => r25_copy_prefix(&mut dst[..n], &src[..n]),
    }
}

/// `sub_5519C0`: byte-copy backend (`sub_5649F1`), length `count >> 1`.
pub fn sub_5519c0_copy_half_bytes(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 0, 0)
}
/// `sub_5519D0`: byte-copy backend, length `count * 2`.
pub fn sub_5519d0_copy_double_bytes(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 1, 0)
}
/// `sub_5519E0`: byte-copy backend, length `count * 3`.
pub fn sub_5519e0_copy_triple_bytes(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 2, 0)
}
/// `sub_551A00`: byte-copy backend, length `count * 4`.
pub fn sub_551a00_copy_quad_bytes(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 3, 0)
}
/// `sub_551A10`: x87 double-copy backend (`sub_56AFAC`), length `count >> 1`.
pub fn sub_551a10_copy_half_x87(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 0, 1)
}
/// `sub_551A20`: x87 double-copy backend, length `count * 2`.
pub fn sub_551a20_copy_double_x87(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 1, 1)
}
/// `sub_551A30`: x87 double-copy backend, length `count * 3`.
pub fn sub_551a30_copy_triple_x87(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 2, 1)
}
/// `sub_551A50`: x87 double-copy backend, length `count * 4`.
pub fn sub_551a50_copy_quad_x87(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 3, 1)
}
/// `sub_551A60`: qword-copy backend (`sub_564704`), length `count >> 1`.
pub fn sub_551a60_copy_half_qword(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 0, 2)
}
/// `sub_551A70`: qword-copy backend, length `count * 2`.
pub fn sub_551a70_copy_double_qword(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 1, 2)
}
/// `sub_551A80`: qword-copy backend, length `count * 3`.
pub fn sub_551a80_copy_triple_qword(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 2, 2)
}
/// `sub_551AA0`: qword-copy backend, length `count * 4`.
pub fn sub_551aa0_copy_quad_qword(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 3, 2)
}
/// `sub_551AB0`: SSE2-copy backend (`sub_564868`), length `count >> 1`.
pub fn sub_551ab0_copy_half_sse2(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 0, 3)
}
/// `sub_551AC0`: SSE2-copy backend, length `count * 2`.
pub fn sub_551ac0_copy_double_sse2(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 1, 3)
}
/// `sub_551AD0`: SSE2-copy backend, length `count * 3`.
pub fn sub_551ad0_copy_triple_sse2(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 2, 3)
}
/// `sub_551AF0`: SSE2-copy backend, length `count * 4`.
pub fn sub_551af0_copy_quad_sse2(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    r25_counted_copy(dst, src, count, 3, 3)
}

// ---------------------------------------------------------------------------
// 0x00551070..0x00557190: vtable call bridges (external object unmodelled)
// ---------------------------------------------------------------------------

/// `sub_551070`: call vtable slot +0x60 with `this` and return the result.
pub fn sub_551070_vcall96(this: i32, call: impl FnOnce(i32) -> i32) -> i32 {
    call(this)
}

/// `sub_551110`: call vtable slot +0x34 with `(this, 2)`; only the low 16 bits
/// are returned (disassembly ends with `and eax, 0xffff`).
pub fn sub_551110_vcall52(this: i32, call: impl FnOnce(i32, u32) -> u32) -> u16 {
    (call(this, 2) & 0xffff) as u16
}

/// `sub_557160`: call slot +0x10 through the object's second vtable pointer.
pub fn sub_557160_vcall16(this: i32, call: impl FnOnce() -> i32) -> i32 {
    let _ = this;
    call()
}

/// `sub_557170`: call slot +0x14 with one argument.
pub fn sub_557170_vcall20(this: i32, arg: i32, call: impl FnOnce(i32) -> i32) -> i32 {
    let _ = this;
    call(arg)
}

/// `sub_557190`: call slot +0x1c through the object's second vtable pointer.
pub fn sub_557190_vcall28(this: i32, call: impl FnOnce() -> i32) -> i32 {
    let _ = this;
    call()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nfs4_engine::retail_math::{
        retail_mat3_mul, retail_rotation_x, retail_rotation_x_inverse, retail_rotation_y,
        retail_rotation_z,
    };

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1.0e-5
    }

    fn assert_mat_close(a: [f32; 9], b: [f32; 9]) {
        for i in 0..9 {
            assert!(close(a[i], b[i]), "index {i}: {} vs {}", a[i], b[i]);
        }
    }

    #[test]
    fn rodrigues_matrix_matches_axis_rotations_and_identity_dump() {
        assert_eq!(
            SUB_54C8F0_IDENTITY.map(f32::to_bits),
            [0x3f80_0000, 0, 0, 0, 0x3f80_0000, 0, 0, 0, 0x3f80_0000]
        );
        assert_eq!(
            sub_54c8f0_axis_angle_matrix([0.0, 0.0, 0.0], 0.0),
            SUB_54C8F0_IDENTITY
        );
        assert_eq!(
            sub_54c8f0_axis_angle_matrix([3.0, 4.0, 5.0], -0.0),
            SUB_54C8F0_IDENTITY
        );
        assert_mat_close(
            sub_54c8f0_axis_angle_matrix([1.0, 0.0, 0.0], 0.25),
            retail_rotation_x(0.25),
        );
        assert_mat_close(
            sub_54c8f0_axis_angle_matrix([0.0, 1.0, 0.0], 0.25),
            retail_rotation_y(0.25),
        );
        assert_mat_close(
            sub_54c8f0_axis_angle_matrix([0.0, 0.0, 1.0], 0.25),
            retail_rotation_z(0.25),
        );
        let m = sub_54c8f0_axis_angle_matrix([1.0, 2.0, 3.0], 0.3);
        let inv = sub_546d70_axis_angle_matrix_inverse([1.0, 2.0, 3.0], 0.3);
        let product = retail_mat3_mul(inv, m);
        for i in 0..9 {
            let expected = if i % 4 == 0 { 1.0 } else { 0.0 };
            assert!((product[i] - expected).abs() < 1.0e-4);
        }
        assert_mat_close(
            sub_546d70_axis_angle_matrix_inverse([1.0, 0.0, 0.0], 0.25),
            retail_rotation_x_inverse(0.25),
        );
        assert_eq!(inv[1], m[3]);
        assert_eq!(inv[3], m[1]);
    }

    #[test]
    fn left_rotate_x_inverse_matches_decompiled_row_combination() {
        assert_mat_close(
            sub_547270_left_rotate_x_inverse(SUB_54C8F0_IDENTITY, 0.25),
            retail_rotation_x_inverse(0.25),
        );
        let src = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let expected = retail_mat3_mul(retail_rotation_x_inverse(0.125), src);
        assert_mat_close(sub_547270_left_rotate_x_inverse(src, 0.125), expected);
        assert_eq!(sub_547270_left_rotate_x_inverse(src, 0.0)[0], 1.0);
    }

    #[test]
    fn normalize_scale_and_angle_helpers_use_dump_constants() {
        let v = sub_547120_normalize_scale3([3.0, 4.0, 0.0], 2.0);
        assert!(close(v[0], 1.2));
        assert!(close(v[1], 1.6));
        assert_eq!(v[2], 0.0);
        assert_eq!(
            sub_547120_normalize_scale3([0.0, 1.0, 0.0], -2.5),
            [0.0, -2.5, 0.0]
        );
        assert_eq!(SUB_5475C0_TURN_SCALE.to_bits(), 0x3fc4_5f30_8dcd_99b8);
        assert!(sub_5475c0_angle_between_turns([1.0, 0.0, 0.0], [1.0, 0.0, 0.0]).abs() < 1.0e-9);
        let quarter = sub_5475c0_angle_between_turns([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert!((quarter - 0.25).abs() < 1.0e-6);
        let half = sub_5475c0_angle_between_turns([1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]);
        assert!((half - 0.5).abs() < 1.0e-6);
        assert_eq!(sub_546f60_vector_length([3.0, 4.0, 0.0]), 5.0);
        assert_eq!(sub_546f60_vector_length([1.0, 2.0, 2.0]), 3.0);
    }

    #[test]
    fn matrix_to_quat_matches_dumped_table_and_standard_rotations() {
        assert_eq!(SUB_5070B0_QUAT_SCALE.to_bits(), 0x3f00_0000);
        assert_eq!(SUB_5070B0_NEXT_AXIS, [1, 2, 0]);
        assert_eq!(
            sub_5070b0_matrix_to_quat(SUB_54C8F0_IDENTITY),
            [0.0, 0.0, 0.0, 1.0]
        );
        let qx = sub_5070b0_matrix_to_quat(retail_rotation_x(0.25));
        assert!(close(qx[0], -std::f32::consts::FRAC_1_SQRT_2));
        assert!(close(qx[3], std::f32::consts::FRAC_1_SQRT_2));
        assert!(qx[1].abs() < 1.0e-6 && qx[2].abs() < 1.0e-6);
        let qz = sub_5070b0_matrix_to_quat(retail_rotation_z(0.25));
        assert!(close(qz[2], -std::f32::consts::FRAC_1_SQRT_2));
        assert!(close(qz[3], std::f32::consts::FRAC_1_SQRT_2));
        let qpx = sub_5070b0_matrix_to_quat(retail_rotation_x(0.5));
        assert!(close(qpx[0], 1.0));
        assert!(qpx[1].abs() < 1.0e-5 && qpx[2].abs() < 1.0e-5 && qpx[3].abs() < 1.0e-5);
    }

    #[test]
    fn projection_pipeline_matches_dump_constants_and_clip_boundaries() {
        assert_eq!(f32::from_bits(0x44b4_da6e).to_bits(), 0x44b4_da6e);
        assert_eq!(f32::from_bits(0xc4b4_da6e).to_bits(), 0xc4b4_da6e);
        let origin = sub_53a0a0_project_points(
            SUB_54C8F0_IDENTITY,
            [0.0, 0.0, 2.0],
            &[[0.0, 0.0, 0.0]],
            &[7],
        )[0];
        assert_eq!(
            (origin.x, origin.y, origin.z, origin.inv_z),
            (1920.0, 1020.0, 2.0, 0.5)
        );
        assert_eq!(origin.flags, 0);
        assert_eq!(origin.id, 7);
        let moved = sub_53a0a0_project_points(
            SUB_54C8F0_IDENTITY,
            [10.0, 20.0, 30.0],
            &[[1.0, 2.0, 3.0]],
            &[99],
        )[0];
        assert_eq!(moved.z, 33.0);
        let h = f64::from(f32::from_bits(0x44b4_da6e));
        let inv = 1.0_f32 / 33.0;
        assert!(close(
            moved.x,
            ((h * f64::from(inv)) * 11.0 + 1920.0) as f32
        ));
        assert!(close(
            moved.y,
            ((-h * f64::from(inv)) * 22.0 + 1020.0) as f32
        ));
        assert_eq!(moved.flags, 8);
        let zero = sub_53a0a0_project_points(
            SUB_54C8F0_IDENTITY,
            [0.0, 0.0, 0.0],
            &[[0.0, 0.0, 0.0]],
            &[0],
        )[0];
        assert_eq!(zero.z.to_bits(), 0x3780_0080);
        assert_eq!(zero.inv_z, 1.0_f32 / 0.000015259022_f32);
        // Raw-bit boundary checks from the decompiled integer compares.
        assert_eq!(sub_53a0a0_clip_flags(0.0, 120.0, 0.5), 0);
        assert_eq!(sub_53a0a0_clip_flags(-1.0, 120.0, 0.5), 1);
        assert_eq!(sub_53a0a0_clip_flags(3841.0, 120.0, 0.5), 2);
        assert_eq!(sub_53a0a0_clip_flags(0.0, 119.0, 0.5), 8);
        assert_eq!(sub_53a0a0_clip_flags(0.0, 2041.0, 0.5), 4);
        assert_eq!(sub_53a0a0_clip_flags(0.0, 120.0, 1.0), 16);
        assert_eq!(sub_53a0a0_clip_flags(-1.0, 119.0, 1.0), 16);
    }

    #[test]
    fn velocity_helpers_match_dumped_float_constants_and_write_bug() {
        assert_eq!(0.9_f32.to_bits(), 0x3f66_6666);
        assert_eq!(0.5_f32.to_bits(), 0x3f00_0000);
        assert_eq!(0.05_f32.to_bits(), 0x3d4c_cccd);
        let mut f = Sub522B70Fields {
            small: [0.49, -0.5, 0.51],
            velocity: [0.2, 0.2, 0.01],
        };
        let mut touched = false;
        sub_522b70_scale_or_snap(&mut f, 0, |_| touched = true);
        assert!(touched);
        assert_eq!(f.small, [0.0, -0.5, 0.51]);
        assert_eq!(f.velocity, [0.2, 0.0, 0.01]); // +92 write bug leaves +96 intact
        let mut g = Sub522B70Fields {
            small: [1.0, 2.0, 3.0],
            velocity: [1.0, 2.0, 3.0],
        };
        sub_522b70_scale_or_snap(&mut g, 1, |_| panic!("update must not run"));
        assert_eq!(g.velocity, [1.0_f32 * 0.9, 2.0_f32 * 0.9, 3.0_f32 * 0.9]);
        assert_eq!(g.small, [1.0, 2.0, 3.0]);
        assert_eq!(0.85_f64.to_bits(), 0x3feb_3333_3333_3333);
        assert_eq!(0.25_f64.to_bits(), 0x3fd0_0000_0000_0000);
        let a = sub_5084d0_vertical_speed(10.0, 0);
        assert_eq!(a.cleared_a, 0);
        assert_eq!(a.cleared_b, 0);
        assert!((a.z - 8.5).abs() < 1e-6);
        assert!((sub_5084d0_vertical_speed(10.0, 1).z + 2.5).abs() < 1e-6);
        assert!((sub_5084d0_vertical_speed(10.0, 2).z + 8.5).abs() < 1e-6);
        assert_eq!(sub_5084d0_vertical_speed(10.0, 3).z, 0.0);
        assert_eq!(SUB_521A50_SCALE.to_bits(), 0x3b80_0000);
        let p = sub_521a50_scale_points(&[[256, 512, -256], [1, -1, 3]], [10.0, 20.0, 30.0]);
        assert_eq!(p[0], [11.0, 22.0, 29.0]);
        assert_eq!(p[1], [10.00390625, 19.99609375, 30.01171875]);
    }

    #[test]
    fn color_and_bucket_math_match_decompiled_formulas() {
        assert_eq!(
            sub_50dc00_average_colors(
                0x1122_3344,
                [Some(0x5566_7788), Some(0x99aa_bbcc), Some(0xddee_ff00)]
            ),
            0xff88_9966
        );
        assert_eq!(
            sub_50dc00_average_colors(0x0000_0000, [None, None, None]),
            0xff00_0000
        );
        assert_eq!(SUB_523340_INDEX_SCALE.to_bits(), 0x4100_0000);
        assert_eq!(sub_523340_bucket_index(0.0), 0);
        assert_eq!(sub_523340_bucket_index(1.0), 8);
        assert_eq!(sub_523340_bucket_index(199.9), 1599);
        assert_eq!(sub_523340_bucket_index(200.0), 1599);
        assert_eq!(sub_523340_bucket_index(-0.1), 0);
        let mut bucket = Vec::new();
        for (id, v) in [(1, 5.0), (2, 10.0), (3, 7.0), (4, 10.0)] {
            sub_523340_insert_sorted(&mut bucket, id, v);
        }
        assert_eq!(bucket, vec![(2, 10.0), (4, 10.0), (3, 7.0), (1, 5.0)]);
        assert_eq!(SUB_523090_SUM3_SCALE.to_bits(), 0x3fd5_54c9_85f0_6f69);
        assert_eq!(SUB_523090_SUM4_SCALE.to_bits(), 0x3fd0_0000_0000_0000);
        assert_eq!(SUB_523090_FLAG_ADD.to_bits(), 0x4120_0000);
        assert_eq!(SUB_523090_BUCKET_SCALE.to_bits(), 0x4100_0000);
        assert_eq!(SUB_523090_BIAS.to_bits(), 0x40c0_0000);
        assert_eq!(
            sub_523090_bucket_index(0, [4.0, 8.0, 12.0, 16.0], None, 10.0),
            48
        );
        assert_eq!(
            sub_523090_bucket_index(0, [4.0, 8.0, 12.0, 16.0], Some(0x20), 10.0),
            128
        );
        assert_eq!(
            sub_523090_bucket_index(0, [4.0, 8.0, 12.0, 16.0], Some(0x80), 10.0),
            208
        );
        assert_eq!(
            sub_523090_bucket_index(1, [3.0, 6.0, 9.0, 0.0], None, 10.0),
            15
        );
        assert_eq!(
            sub_523090_bucket_index(2, [3.0, 6.0, 9.0, 0.0], Some(0xff), 10.0),
            0
        );
        assert_eq!(sub_523090_bucket_index(0, [1000.0; 4], None, 10.0), 3999);
        assert_eq!(sub_523090_bucket_index(0, [0.0; 4], None, 100.0), 0);
        assert_eq!(sub_522dc0_bucket_index(25.5, 10.0, 8.0), 124);
        assert_eq!(sub_522dc0_bucket_index(9.9, 10.0, 8.0), 0);
        let mut b2 = Vec::new();
        for (id, v) in [(1, 5.0), (2, 10.0), (3, 7.0), (4, 10.0)] {
            sub_522dc0_insert_sorted(&mut b2, id, v);
        }
        assert_eq!(b2, bucket);
    }

    #[test]
    fn speed_formatting_and_draw_list_append_match_dump_constants() {
        assert_eq!(SUB_52C1F0_KMH_SCALE.to_bits(), 0x4066_6666);
        assert_eq!(SUB_52C1F0_MPH_SCALE.to_bits(), 0x400f_2ad8);
        assert_eq!(sub_52c1f0_format_speed(1.0, 0, false), "---");
        assert_eq!(sub_52c1f0_format_speed(0.5, 2, true), "---");
        assert_eq!(sub_52c1f0_format_speed(1.5, 2, false), " 5.40");
        assert_eq!(sub_52c1f0_format_speed(2.0, 4, true), " 7.20");
        assert_eq!(sub_52c1f0_format_speed(2.0, 4, false), " 4.47");
        assert_eq!(sub_52c1f0_format_speed(10.0, 0, false), "22.37");
        assert_eq!(0x4090_0000_u32, 4.5_f32.to_bits());
        assert_eq!(0x4780_0000_u32, 65536.0_f32.to_bits());
        assert_eq!(SUB_52F420_TIME_SCALED, 294_912);
        assert_eq!(SUB_52F420_COLOR, 0xffc0_c0c0);
        let mut count = 0usize;
        let mut entries = Vec::new();
        let r = sub_52f420_append(&mut count, &mut entries, 0x1234, || 77);
        assert_eq!(r, Sub52f420Append::Appended { index: 0 });
        assert_eq!(count, 1);
        assert_eq!(
            entries[0],
            Sub52f420Entry {
                time_scaled: 294_912,
                color: 0xffc0_c0c0,
                object: 77
            }
        );
        count = SUB_52F420_MAX;
        let mut called = false;
        let r = sub_52f420_append(&mut count, &mut entries, 0x1234, || {
            called = true;
            1
        });
        assert_eq!(
            r,
            Sub52f420Append::Full {
                previous_cursor: 0x1234
            }
        );
        assert!(!called);
        assert_eq!(count, SUB_52F420_MAX);
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn config_decode_matches_bitfield_and_rejection_branches() {
        let mut v = [0_u8; 40];
        v[0] = 4;
        v[1] = 0x57;
        v[2] = 4;
        v[3] = 0x12;
        v[4] = 77;
        v[5] = 8;
        v[6] = 9;
        v[8] = 11;
        v[16] = 2;
        let c = sub_516dc0_decode(&v, -3).unwrap();
        assert_eq!(c.dword_7c4d0c, 1);
        assert_eq!(c.dword_7c4cf4, 1);
        assert_eq!(c.dword_7c4cfc, 1);
        assert_eq!(c.dword_7c4cf8, 0);
        assert_eq!(c.dword_7c4cf0, 1);
        assert_eq!(c.dword_7c4bf4, 4);
        assert_eq!(c.dword_7c4ce4, 0x12);
        assert_eq!(c.dword_7c4d38, 77);
        assert_eq!(c.dword_7c4cec, 8);
        assert_eq!(c.dword_7c4ce8, -3);
        assert_eq!(c.dword_7c4d04, 9);
        assert_eq!(c.dword_7c4d00, 11);
        assert_eq!(c.dword_8527c4, 1);
        assert_eq!(c.dword_7c4c9c, 2);
        assert_eq!(c.dword_7c4d10, 2);
        v[16] = 0;
        assert_eq!(sub_516dc0_decode(&v, 0).unwrap().dword_7c4d10, 0);
        v[16] = 1;
        assert_eq!(sub_516dc0_decode(&v, 0).unwrap().dword_7c4d10, 1);
        let mut bad = v;
        bad[0] = 5;
        assert_eq!(sub_516dc0_decode(&bad, 0), Err(4));
        let mut bad = v;
        bad[5] = 9;
        assert_eq!(sub_516dc0_decode(&bad, 0), Err(4));
        let mut bad = v;
        bad[3] = 0x13;
        assert_eq!(sub_516dc0_decode(&bad, 0), Err(4));
        let mut bad = v;
        bad[2] = 5;
        assert_eq!(sub_516dc0_decode(&bad, 0), Err(5));
        // pairfinal block at 0x853260 is forty zero bytes -> rejection path.
        assert_eq!(sub_516dc0_decode(&[0_u8; 40], 0), Err(0));
    }

    #[test]
    fn slot_search_uses_pairfinal_table_and_full_presence() {
        let all = [1_u32; 21];
        assert_eq!(sub_512880_advance_slot(0, &all), 1);
        assert_eq!(sub_512880_advance_slot(20, &all), 0);
        let mut one = [0_u32; 21];
        one[14] = 1;
        assert_eq!(sub_512880_advance_slot(0, &one), 3);
        assert_eq!(SUB_512880_SLOT_TABLE[3], 14);
        assert_eq!(SUB_512880_SLOT_TABLE[0], 1);
    }

    #[test]
    fn clear_wrappers_zero_exact_byte_counts_and_touch_no_tail() {
        let mut b = vec![0xAA_u8; 52];
        assert_eq!(sub_5014c0_clear(&mut b), 48);
        assert!(b[..48].iter().all(|&x| x == 0));
        assert!(b[48..].iter().all(|&x| x == 0xAA));
        let mut b = vec![0xAA_u8; 10];
        assert_eq!(sub_505800_fill_flag_bytes(&mut b), 8);
        assert_eq!(&b[..8], &[1_u8; 8]);
        assert_eq!(b[8..], [0xAA, 0xAA]);
        let mut small = vec![0xAA_u8; 4];
        assert_eq!(sub_505800_fill_flag_bytes(&mut small), 4);
        assert_eq!(small, [1; 4]);
        let mut first = vec![0xAA_u8; 32004];
        let mut second = vec![0xAA_u8; 2052];
        assert_eq!(
            sub_5234e0_clear(false, true, &mut first, &mut second),
            [0, 0]
        );
        assert!(first.iter().all(|&x| x == 0xAA));
        assert!(second.iter().all(|&x| x == 0xAA));
        assert_eq!(
            sub_5234e0_clear(true, false, &mut first, &mut second),
            [0, 2048]
        );
        assert!(first.iter().all(|&x| x == 0xAA));
        assert!(second[..2048].iter().all(|&x| x == 0));
        assert!(second[2048..].iter().all(|&x| x == 0xAA));
        assert_eq!(
            sub_5234e0_clear(true, true, &mut first, &mut second),
            [32000, 2048]
        );
        assert!(first[..32000].iter().all(|&x| x == 0));
        assert!(first[32000..].iter().all(|&x| x == 0xAA));
        for f in [
            sub_526ab0_clear as fn(&mut [u8]) -> usize,
            sub_526ad0_clear,
            sub_526af0_clear,
        ] {
            let mut b = vec![0xAA_u8; 644];
            assert_eq!(f(&mut b), 640);
            assert!(b[..640].iter().all(|&x| x == 0));
            assert_eq!(b[640..], [0xAA; 4]);
        }
        let mut b = vec![0xAA_u8; 76804];
        assert_eq!(sub_528d20_clear(&mut b), 76800);
        assert!(b[..76800].iter().all(|&x| x == 0));
        assert_eq!(b[76800..], [0xAA; 4]);
        let mut b = vec![0xAA_u8; 3332];
        assert_eq!(sub_539cc0_clear(&mut b), 3328);
        assert!(b[..3328].iter().all(|&x| x == 0));
        assert_eq!(b[3328..], [0xAA; 4]);
        let mut b = vec![0xAA_u8; 3332];
        let mut after = 0u32;
        assert_eq!(sub_539ca0_clear_and_after(&mut b, || after += 1), 3328);
        assert_eq!(after, 1);
        assert!(b[..3328].iter().all(|&x| x == 0));
        assert_eq!(b[3328..], [0xAA; 4]);
    }

    #[test]
    fn size_converting_copy_wrappers_scale_lengths_for_all_backends() {
        let src: Vec<u8> = (0..64).collect();
        let checks: [(fn(&mut [u8], &[u8], i32) -> usize, usize); 16] = [
            (sub_5519c0_copy_half_bytes, 3),
            (sub_5519d0_copy_double_bytes, 14),
            (sub_5519e0_copy_triple_bytes, 21),
            (sub_551a00_copy_quad_bytes, 28),
            (sub_551a10_copy_half_x87, 3),
            (sub_551a20_copy_double_x87, 14),
            (sub_551a30_copy_triple_x87, 21),
            (sub_551a50_copy_quad_x87, 28),
            (sub_551a60_copy_half_qword, 3),
            (sub_551a70_copy_double_qword, 14),
            (sub_551a80_copy_triple_qword, 21),
            (sub_551aa0_copy_quad_qword, 28),
            (sub_551ab0_copy_half_sse2, 3),
            (sub_551ac0_copy_double_sse2, 14),
            (sub_551ad0_copy_triple_sse2, 21),
            (sub_551af0_copy_quad_sse2, 28),
        ];
        for (f, expected) in checks {
            let mut dst = vec![0xAA_u8; 40];
            let n = f(&mut dst, &src, 7);
            assert_eq!(n, expected);
            assert_eq!(&dst[..n], &src[..n]);
            assert!(dst[n..].iter().all(|&x| x == 0xAA));
        }
    }

    #[test]
    fn vtable_bridges_pass_expected_arguments_and_truncate_result() {
        let mut arg = 0;
        assert_eq!(
            sub_551070_vcall96(123, |this| {
                arg = this;
                77
            }),
            77
        );
        assert_eq!(arg, 123);
        let mut args = (0, 0);
        assert_eq!(
            sub_551110_vcall52(55, |this, mode| {
                args = (this, mode);
                0x1234_5678
            }),
            0x5678
        );
        assert_eq!(args, (55, 2));
        assert_eq!(sub_557160_vcall16(1, || 6), 6);
        assert_eq!(sub_557170_vcall20(1, 9, |arg| arg + 1), 10);
        assert_eq!(sub_557190_vcall28(1, || -4), -4);
    }
}
