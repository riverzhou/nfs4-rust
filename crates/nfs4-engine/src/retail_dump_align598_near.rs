//! Round 598 — near-branch dump alignment for `sub_509BE0` @ 0x00509BE0.
//!
//! Near branch (racer+0x908 < 30.0 * sub_43C150(view), view[0] != 1,
//! `(dword_8287C0 & 1) == 0`, racer+0x134 and racer+0x138 non-null):
//!   * `sub_509AB0(racer, v77)` builds the 9-float rotation matrix (copied out of
//!     the racer at +0x34..+0x48 and re-orthonormalised);
//!   * four `sub_5470C0` dot products + racer +0x90/+0x94/+0x98 extents select
//!     the shadow fade (colour alpha) and the `v77` extents passed on;
//!   * one `sub_5092F0` call for `a4 = racer+0xFC` and one for every non -1
//!     entry of `*(racer+0x134 + 1480 + 4*i)` (i = 0..8), with
//!     `a5..a13 = v77[0..8]`, `a14..a16 = racer+0x08..+0x10` (origin),
//!     `a17..a19 = racer+0x90..+0x98` (body extents), `a20 = colour`,
//!     `a21 = &unk_8AA360`; the view/context pointer is a1.
//!   * the near branch itself has NO `sub_510A70` call; the 12 type-128
//!     descriptors at return address 0x0050A373 belong to the far `LABEL_23`
//!     branch (call site 0x0050A36E; the near loop exits 0x00509E70 -> 0x0050A396).
//!
//! `sub_5092F0` (0x005092F0), per call, with material `M = dword_5E05B4[378*a4]`:
//!   nv = M[26] (vertex count), nt = M[353] (triangle-list count),
//!   V  = M[28] (nv * 3 f32 world-space vertices), T = M[360] (nt * 24-byte
//!   records; +10 u16 index into the 13-byte list at M[15], +12 dword whose
//!   high 16 bits are the depth gate), extra handles = M[370..378].
//!   Layout: `uv[8*nv]` scratch, align32 -> `flags[nv]`, align32 -> per
//!   visible triangle: 4 Rvx vertices (4*32), align32(v59+159) descriptor,
//!   align32(desc+95) next; see `r598_5092f0_layout`.
//!   UV (per vertex, before any quad):
//!       rowU = v77[0..3] / a17,  rowV = v77[6..9] / a19   (f64 divide, f32 store)
//!       d    = vertex - origin (f32)
//!       s    = f32(dot(rowU, d))             <-- the retail code rounds the sum
//!                                                to f32 (`fstp dword [ebx]`) BEFORE
//!                                                the +1 / *0.5!
//!       u    = f32((s + 1.0) * 0.5)          (same for v with rowV)
//!     This single intermediate f32 store is what makes 10236/10236 captured
//!     uv components bit-exact (without it only 78% match by 1..32 ulp).
//!   uv flags (per vertex, gating the triangle list):
//!       u<0 -> bit0, u>1 -> bit2, v<0 -> bit1, v>1 -> bit3
//!       visible(t) = (flags[in3] & flags[in2] & flags[in0] & flags[in1]) == 0
//!                    && (t.d12 >> 16) >= 0x2000
//!   Projection of each visible triangle's 4 corners (in triangle order):
//!       y = f32(vertex.y + 0.075f)            (flt_5BEE58 @ 0x5BEE58)
//!       cam = V * [right | up | forward] + T  (view ctx +0x44 / +0x38)
//!       if |cam.z| == 0: cam.z = 0x37800080
//!       rhw = 1/cam.z
//!       x = (h*rhw)*cam.x + cx ; y = (v*rhw)*cam.y + cy   (extended sum, f32 store)
//!       +8 = cam.z ; +12 = rhw ; +16 = a20 (0x6FFFFFFF here) ; +20 = guard byte ;
//!       +24/+28 = uv[idx].u/.v copied from the scratch array
//!     guard byte: rhw_bits < 0 || rhw_bits >= 0x3F800000 -> 16; else y<120 -> 8,
//!       y>2040 -> 4; x<0 -> 1, x>3840 -> 2 (integer compares on float bits).
//!   Descriptor (at align32(v59+159), 32 bytes): +0 next, +4 word4=0,
//!     +6 word6=0x82, +8/+12/+16/+20 = [v+0x20, v, v+0x60, v+0x40],
//!     +24 = a21 (=0x008AA360), +28 = never written by 5092F0 (arena garbage).
//!   Handler `sub_46AFA0` then post-processes each vertex (z linearised as
//!     `slope*(1-rhw)+bias`; at capture time slope=1.0, bias=0.0 => z == 1-rhw,
//!     so the captured z is NOT the raw cam.z).  pairfinal had 0.8/0.2; the
//!     constants are runtime state (`sub_511120`), so they are parameters here.
//!
//! Evidence: build/recon/agent_round596/capture_B/attempt2 (events + blobs),
//! build/rdc/pairfinal.full.bin (material table bytes, identical across all
//! five build/rdc full dumps), re/decompiled/all/00509BE0_sub_509BE0.c,
//! 005092F0_sub_5092F0.c, 0046AFA0_sub_46AFA0.c, 00509AB0_sub_509AB0.c.
//! No image/MAE/SSIM input is used anywhere.
//!
//! Numeric proofs (tests below, tick 146, both racers, all three materials):
//!   * 1864 uv pairs (u and v) bit-exact; 1864 uv-flag bytes exact.
//!   * 5 visible triangles are exactly the 5 type-130 descriptors emitted
//!     (racer1/M0x85: 3, racer0/M0x85: 2; M0x86/M0x84: 0).
//!   * 20 emitted Rvx vertices: x, y, rhw, post-handler z=1-rhw, colour,
//!     guard byte, u, v all bit-exact; descriptor word/pointer order/next chain.
//!   * layout arithmetic: delta sizes 4736/4544/2304/2016 follow from
//!     nv and the visible quad count, matching the capture's cursor chain
//!     (9056 = 4736+2304+2016, 8864 = 4544+2304+2016).
//!
//! NOT verified here: the raw racer fields consumed by `sub_509AB0` were not
//! captured (only its output v77); `a19` (racer+0x98, extent z) is missing from
//! the captured 16-dword stack window and was bit-exactly inferred from the
//! 458+253+221 captured v values (identical across all calls/ticks per racer:
//! 0x4017B53E for racer1, 0x40144A31 for racer0).  Colour-alpha fade inputs
//! (racer+0xDC etc.) were not captured either; all 60 captured vertices are
//! 0x6FFFFFFF, i.e. the captured alpha factor was exactly 1.

#![allow(dead_code)]

/// `flt_5B0950` = 0x44B4DA6E (projection h).
pub const R598_PROJ_H: f32 = f32::from_bits(0x44B4_DA6E);
/// `flt_5B0954` = 0xC4B4DA6E (projection v).
pub const R598_PROJ_V: f32 = f32::from_bits(0xC4B4_DA6E);
/// `flt_680F98` = 1920.0.
pub const R598_SCREEN_CX: f32 = 1920.0;
/// `flt_680F9C` = 1020.0.
pub const R598_SCREEN_CY: f32 = 1020.0;
/// `flt_5BEE58` = 0x3D99999A (0.075) added to the vertex y in 5092F0.
pub const R598_Y_SHIFT: f32 = f32::from_bits(0x3D99_999A);
/// `dword_5BEC68` = 0x6FFFFFFF (shadow vertex colour).
pub const R598_SHADOW_COLOR: u32 = 0x6FFF_FFFF;
/// `0x37800080` = 1.5259022e-05: replacement for a zero camera z.
pub const R598_ZERO_Z_BITS: u32 = 0x3780_0080;
/// `dword_680F78` (0.0), `680F7C` (3840.0), `680F80` (120.0), `680F84` (2040.0).
pub const R598_GUARD_X0_BITS: u32 = 0x0000_0000;
pub const R598_GUARD_X1_BITS: u32 = 0x4570_0000;
pub const R598_GUARD_Y0_BITS: u32 = 0x42F0_0000;
pub const R598_GUARD_Y1_BITS: u32 = 0x44FF_0000;
/// `dword_680F94` = 1.0f bits, compared as an integer against the rhw bits.
pub const R598_GUARD_RHW1_BITS: u32 = 0x3F80_0000;
/// Triangle list depth gate: `(*(u32*)(record+12) >> 16) >= 0x2000`.
pub const R598_TRI_DEPTH_MIN: u16 = 0x2000;
/// Type-130 descriptor word at +6.
pub const R598_DESCRIPTOR_WORD: u16 = 130;
/// a21 in every 5092F0 descriptor in this capture.
pub const R598_DESCRIPTOR_STATE_VA: u32 = 0x008A_A360;
/// `dword_8287C0` at capture: 8 (handler `sub_46AFA0` selected by `sub_46C820`).
pub const R598_DWORD_8287C0: u32 = 8;

/// View context (a1 of 5092F0 = &dword_828FE8, 0x120 bytes = 72 f32).
/// `T = ctx[14..17]`; `right = ctx[17],ctx[20],ctx[23]`;
/// `up = ctx[18],ctx[21],ctx[24]`; `forward = ctx[19],ctx[22],ctx[25]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R598View {
    pub t: [f32; 3],
    pub right: [f32; 3],
    pub up: [f32; 3],
    pub forward: [f32; 3],
}

pub fn r598_view_from_ctx(ctx: &[f32]) -> R598View {
    assert!(ctx.len() >= 26, "view ctx must have at least 26 floats");
    R598View {
        t: [ctx[14], ctx[15], ctx[16]],
        right: [ctx[17], ctx[20], ctx[23]],
        up: [ctx[18], ctx[21], ctx[24]],
        forward: [ctx[19], ctx[22], ctx[25]],
    }
}

#[derive(Clone, Copy, Debug)]
pub struct R598Tri {
    pub k: u16,
    pub list_index: u16,
    pub depth: u16,
    pub ins: [u16; 4],
}

#[derive(Clone, Copy, Debug)]
pub struct R598CapturedQuad {
    pub v59: u16,
    pub desc: u16,
    pub next: i32,
    pub ptrs_from_v59: [u16; 4],
    pub d24: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct R598Projected {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rhw: f32,
    pub flag: u8,
}

/// `sub_5092F0` uv row: `v77[i] / extent` in extended, stored as f32.
/// (Do NOT round `1/extent` to f32 first: the retail code multiplies by the
/// extended reciprocal and rounds once at the `fstp dword`.)
pub fn r598_uv_row(row: [f32; 3], extent: f32) -> [f32; 3] {
    [
        (row[0] as f64 / extent as f64) as f32,
        (row[1] as f64 / extent as f64) as f32,
        (row[2] as f64 / extent as f64) as f32,
    ]
}

/// One uv component from an already-scaled row and `d = vertex - origin`.
/// The intermediate dot product is rounded to f32 (`fstp dword [ebx]`) BEFORE
/// the `(s + 1.0) * 0.5` step; this order is required for bit-exactness.
pub fn r598_uv_component(d: [f32; 3], row: [f32; 3]) -> f32 {
    let s = (d[0] as f64 * row[0] as f64
        + d[1] as f64 * row[1] as f64
        + d[2] as f64 * row[2] as f64) as f32;
    ((s as f64 + 1.0) * 0.5) as f32
}

pub fn r598_sub_f32(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Per-vertex uv clip flags used to filter the material's triangle list.
pub fn r598_uv_flags(u: f32, v: f32) -> u8 {
    let mut f = 0u8;
    if u >= 0.0 {
        if u.to_bits() > 0x3F80_0000 {
            f |= 4;
        }
    } else {
        f |= 1;
    }
    if v >= 0.0 {
        if v.to_bits() > 0x3F80_0000 {
            f |= 8;
        }
    } else {
        f |= 2;
    }
    f
}

/// Screen guard byte (compare float bits as integers; see 5092F0 @ 0x509700).
pub fn r598_guard_flag(sx: f32, sy: f32, rhw: f32) -> u8 {
    let rb = rhw.to_bits() as i32;
    if rb < 0 || rb >= R598_GUARD_RHW1_BITS as i32 {
        return 16;
    }
    let mut f = 0u8;
    let yb = sy.to_bits() as i32;
    if yb < 0 || yb < R598_GUARD_Y0_BITS as i32 {
        f = 8;
    } else if yb > R598_GUARD_Y1_BITS as i32 {
        f = 4;
    }
    let xb = sx.to_bits() as i32;
    if xb < 0 || xb < R598_GUARD_X0_BITS as i32 {
        f |= 1;
    } else if xb > R598_GUARD_X1_BITS as i32 {
        f |= 2;
    }
    f
}

/// A triangle is emitted iff the AND of its four uv flags is zero and its
/// depth word (record +12 >> 16) is >= 0x2000.
pub fn r598_tri_visible(flags: &[u8], tri: &R598Tri) -> bool {
    let [i0, i1, i2, i3] = tri.ins;
    let f = flags[i3 as usize] & flags[i2 as usize] & flags[i0 as usize] & flags[i1 as usize];
    f == 0 && tri.depth >= R598_TRI_DEPTH_MIN
}

/// View transform + perspective projection of one 5092F0 vertex.
/// `vertex` is the material-space (world) vertex BEFORE the +0.075 y shift.
pub fn r598_project(vertex: [f32; 3], view: &R598View) -> R598Projected {
    let w1 = (vertex[1] as f64 + R598_Y_SHIFT as f64) as f32;
    let w0 = vertex[0];
    let w2 = vertex[2];
    // NOTE: the dot product and the +T addition are one extended-precision
    // expression; the f32 store (`fstp dword`) happens only after +T.
    let dot = |ax: f32, ay: f32, az: f32| -> f64 {
        w0 as f64 * ax as f64 + w1 as f64 * ay as f64 + w2 as f64 * az as f64
    };
    let x = (dot(view.right[0], view.right[1], view.right[2]) + view.t[0] as f64) as f32;
    let y = (dot(view.up[0], view.up[1], view.up[2]) + view.t[1] as f64) as f32;
    let mut z = (dot(view.forward[0], view.forward[1], view.forward[2]) + view.t[2] as f64) as f32;
    if z.to_bits() & 0x7FFF_FFFF == 0 {
        z = f32::from_bits(R598_ZERO_Z_BITS);
    }
    let rhw = 1.0f32 / z;
    let sx = ((R598_PROJ_H as f64 * rhw as f64) * x as f64 + R598_SCREEN_CX as f64) as f32;
    let sy = ((R598_PROJ_V as f64 * rhw as f64) * y as f64 + R598_SCREEN_CY as f64) as f32;
    let flag = r598_guard_flag(sx, sy, rhw);
    R598Projected {
        x: sx,
        y: sy,
        z,
        rhw,
        flag,
    }
}

/// Descriptor handler `sub_46AFA0` z linearisation: the retail code stores each
/// step back to f32 (`z = 1-rhw; z *= slope; z += bias`).
pub fn r598_linearise_z(rhw: f32, slope: f32, bias: f32) -> f32 {
    let t = 1.0f32 - rhw;
    let s = slope * t;
    bias + s
}

/// `sub_5092F0` pointer order written into descriptor +8/+12/+16/+20.
pub fn r598_descriptor_ptrs(v59: u32) -> [u32; 4] {
    [v59 + 0x20, v59, v59 + 0x60, v59 + 0x40]
}

#[inline]
pub fn r598_align32(x: usize) -> usize {
    x & !31
}

/// Arena layout of one 5092F0 call (offset relative to cursor_before):
/// uv scratch [0,8*nv), flags at align32(8*nv+31) (stored via `& 0xE0`),
/// first quad at align32(flags_at+nv+31); after each visible quad:
/// desc = align32(v59+159), next v59 = align32(desc+95).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R598ArenaLayout {
    pub uv_bytes: usize,
    pub flags_at: usize,
    pub first_quad_at: usize,
    pub end: usize,
}

pub fn r598_5092f0_layout(nv: usize, visible_quads: usize) -> R598ArenaLayout {
    let uv_bytes = 8 * nv;
    let flags_at = (uv_bytes + 31) & !31;
    let first_quad_at = (flags_at + nv + 31) & !31;
    let mut v59 = first_quad_at;
    for _ in 0..visible_quads {
        let desc = (v59 + 159) & !31;
        v59 = (desc + 95) & !31;
    }
    R598ArenaLayout {
        uv_bytes,
        flags_at,
        first_quad_at,
        end: v59,
    }
}

// ---------------------------------------------------------------------------
// Captured tick-146 data (events 146..174) and the pairfinal material table
// (dword_5E05B4[378*a4], identical bytes in all five build/rdc full dumps).
// ---------------------------------------------------------------------------

pub const R598_VIEW_CTX_BITS: [u32; 72] = [
    0x00000000, 0x00000000, 0xC2A75092, 0x412A2F06, 0x428F7EA4, 0xBF5120A8, 0x3DB9A4AC, 0xBF11C60C,
    0x3E64FF8C, 0x3F75B75C, 0xBE2BEE96, 0x3F0805A8, 0xBE877630, 0xBF4DF0B2, 0xC1E3981D, 0x41A45DA7,
    0x42D1F6AA, 0xBF5120A8, 0x3E64FF8C, 0x3F0805A8, 0x3DB9A4AC, 0x3F75B75C, 0xBE877630, 0xBF11C60C,
    0xBE2BEE96, 0xBF4DF0B2, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0000016D,
    0x000001CC, 0x00000000, 0x00000000, 0x00000010, 0x00000000, 0x00000009, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R598_MAT84_NV: usize = 221;
pub const R598_MAT84_VERTEX_BITS: [[u32; 3]; 221] = [
    [0xC2AFEECF, 0x4108D0AD, 0x42861AF1],
    [0xC2B543FF, 0x4108D0AD, 0x427D2473],
    [0xC2BAA04D, 0x410A10F3, 0x426E1A79],
    [0xC2BA19B3, 0x4132C9BB, 0x426D5842],
    [0xC2AA999F, 0x4108D0AD, 0x428DA3A8],
    [0xC2A54467, 0x4108C283, 0x42952CCF],
    [0xC29A9A3D, 0x4108C27E, 0x42A43DF0],
    [0xC29A137C, 0x41318979, 0x42A3DCB1],
    [0xC2ED31CF, 0x415850F6, 0x42AE119B],
    [0xC2CE1D4E, 0x412EC0B6, 0x429AD4FA],
    [0xC2D33062, 0x412EC0B6, 0x42931F20],
    [0xC2F1D53C, 0x4153D7BD, 0x42A61BAA],
    [0xC2D843DC, 0x412EB28E, 0x428B6917],
    [0xC2F6744D, 0x41511A25, 0x429E1F8B],
    [0xC2D8221A, 0x4138D4AA, 0x428B5026],
    [0xC2F6529A, 0x415B3DAE, 0x429E094C],
    [0xC2D92D56, 0x4138E2EE, 0x4289B9AF],
    [0xC2F74496, 0x415B305B, 0x429C6322],
    [0xC2EA69BA, 0x41593266, 0x42585718],
    [0xC30350CB, 0x41813B02, 0x4280EEF8],
    [0xC3012924, 0x4181D0AD, 0x420C17D2],
    [0xC30C454B, 0x41B74B38, 0x423A8130],
    [0xC2BCB747, 0x41124E53, 0x4283BE1F],
    [0xC2C1C452, 0x41129E8E, 0x427802EA],
    [0xC2C9801D, 0x411BC0CD, 0x4281611A],
    [0xC2C95ED2, 0x4125DFD0, 0x42814773],
    [0xC2C1C452, 0x41129E8E, 0x427802EA],
    [0xC2CA7407, 0x4125EE14, 0x427F6F72],
    [0xC2C1C452, 0x411C987D, 0x427802EA],
    [0xC2DE09F6, 0x41432E9C, 0x424371A5],
    [0xC2C1C453, 0x413C421C, 0x427802EB],
    [0xC2F849D6, 0x4157C0D1, 0x41EF70C6],
    [0xC2C2BAC2, 0x411C706D, 0x427502A0],
    [0xC2D6B356, 0x413C36CA, 0x423A3DC5],
    [0xC2F0CC0E, 0x413C36CA, 0x41DE1C90],
    [0xC2C90A3B, 0x412EC0B6, 0x42A28AD4],
    [0xC2E88E61, 0x415CCA30, 0x42B6078D],
    [0xC2C3F722, 0x412EB290, 0x42AA411E],
    [0xC2E3EFB2, 0x415F6B74, 0x42BE03E5],
    [0xC2B9D12E, 0x412EB28E, 0x42B9AC84],
    [0xC2DACBE0, 0x415CBC06, 0x42CE0F6B],
    [0xC2B9AD1E, 0x4138D4AA, 0x42B99713],
    [0xC2DAA818, 0x4166DFC4, 0x42CDFCCD],
    [0xC2B8A181, 0x4138E2EE, 0x42BB2D46],
    [0xC2D9B62C, 0x4166EE08, 0x42CFA2D2],
    [0xC2A2F1F6, 0x416B1404, 0x42D75234],
    [0xC2C701DE, 0x41B3BB5E, 0x42ED11C3],
    [0xC2893CFA, 0x41873736, 0x42FCCD94],
    [0xC2AF6B9C, 0x41BC9F4B, 0x430A759C],
    [0xC2B23045, 0x41124E53, 0x4292E858],
    [0xC2ACECB2, 0x41124328, 0x429A7DDE],
    [0xC2B471AA, 0x411BC0CE, 0x429FB62A],
    [0xC2A9EAE4, 0x411BBF50, 0x42AEE01C],
    [0xC2ACECB2, 0x41124328, 0x429A7DDE],
    [0xC2A9C72F, 0x4125DFD0, 0x42AEC9E2],
    [0xC2A22BBE, 0x41124028, 0x42A9A7D2],
    [0xC2A8B19A, 0x4125EE14, 0x42B05958],
    [0xC2A22BBE, 0x41124028, 0x42A9A7D2],
    [0xC292D326, 0x41438C20, 0x42CCE84D],
    [0xC2A22BBE, 0x411C622A, 0x42A99196],
    [0xC270A358, 0x414C1534, 0x42F0C044],
    [0xC2A22BBF, 0x413B0429, 0x42A94768],
    [0xC2A124AF, 0x411C706E, 0x42AB210C],
    [0xC28C9440, 0x413B03E0, 0x42C7EDAE],
    [0xC264F710, 0x413B03DF, 0x42ED856E],
    [0xC2DD820D, 0x4142EDEA, 0x42A4B452],
    [0xC2E26161, 0x414187FC, 0x429CDDDD],
    [0xC2E73F4D, 0x4140A30E, 0x429505C7],
    [0xC2E71D66, 0x414AC5A0, 0x4294EDE8],
    [0xC2E81D25, 0x414ACB48, 0x4293501B],
    [0xC2F8A03E, 0x416C28D6, 0x426F7AF7],
    [0xC307F313, 0x41A16488, 0x42276303],
    [0xC2BEF8BE, 0x411BCBFA, 0x42908B88],
    [0xC2C43C3F, 0x411BCBFA, 0x4288F66B],
    [0xC2D8A2B8, 0x414453D7, 0x42AC8AC6],
    [0xC2D3C52F, 0x41451C77, 0x42B4631B],
    [0xC2CA12CE, 0x414445AE, 0x42C4185F],
    [0xC2C9EEAF, 0x414E6851, 0x42C40412],
    [0xC2C8EEAE, 0x414E7696, 0x42C5A1AE],
    [0xC2B45E78, 0x419C593A, 0x42E30F2D],
    [0xC29BFAB6, 0x41AA8DDB, 0x43049E12],
    [0xC2B9B53D, 0x411BCBFA, 0x429820A5],
    [0xC2BD3EC8, 0x41A85B06, 0x42E818C9],
    [0xC2A69214, 0x41B874C6, 0x43080170],
    [0xC2D13FC0, 0x415A8AE0, 0x42CAAB13],
    [0xC2D23942, 0x415A7C9A, 0x42C90980],
    [0xC2D25D37, 0x41505956, 0x42C91CD3],
    [0xC2DBCDB6, 0x41520C5A, 0x42B93F10],
    [0xC2E08E5C, 0x41506780, 0x42B155A8],
    [0xC2E55256, 0x414D92A4, 0x42A96FFE],
    [0xC2EA1650, 0x414ABDC7, 0x42A18A54],
    [0xC2EED759, 0x4148FC9A, 0x4299A128],
    [0xC2EEB588, 0x41531FBC, 0x42998A3C],
    [0xC2EFAEED, 0x41531C90, 0x4297E884],
    [0xC3000E39, 0x41735021, 0x4278D896],
    [0xC309F698, 0x41AF95CC, 0x4231EDAF],
    [0xC2AB5F62, 0x41882CC6, 0x42DD592C],
    [0xC2928FD5, 0x419A789F, 0x4301C38C],
    [0xC2C0ACC1, 0x414315B6, 0x42C06B72],
    [0xC2C1B38D, 0x41430773, 0x42BED21C],
    [0xC2C1D7AA, 0x4138E52A, 0x42BEE722],
    [0xC2CBCDF6, 0x4139203B, 0x42AF5CC3],
    [0xC2D0CA67, 0x4138F353, 0x42A797C5],
    [0xC2D5C75C, 0x413890E7, 0x429FD394],
    [0xC2DAC451, 0x41382E7B, 0x42980F63],
    [0xC2DFC127, 0x4137E545, 0x42904AA5],
    [0xC2DF9F4D, 0x41420787, 0x42903216],
    [0xC2E0A5BC, 0x4142136C, 0x428E9884],
    [0xC2F1485E, 0x41638226, 0x42643866],
    [0xC3044E71, 0x418DDC3A, 0x42183687],
    [0xC29A1A25, 0x41520FBF, 0x42D2225B],
    [0xC27E9CA2, 0x41649BB9, 0x42F6A765],
    [0xC2B0895A, 0x412F6BBA, 0x42B5CA7D],
    [0xC2B19AE2, 0x412F5D78, 0x42B43840],
    [0xC2B1BE8E, 0x41253D76, 0x42B44E75],
    [0xC2BC1DFE, 0x41253E76, 0x42A5097E],
    [0xC2C14DE2, 0x412549A1, 0x429D6674],
    [0xC2C67DB5, 0x412549A1, 0x4295C3D3],
    [0xC2CBAD88, 0x412549A1, 0x428E2132],
    [0xC2D0DDB8, 0x41253E75, 0x42867E5E],
    [0xC2D0BC6A, 0x412F5D77, 0x428664B4],
    [0xC2D1CD90, 0x412F6BBA, 0x4284D232],
    [0xC2E48494, 0x414FDDD2, 0x424ED107],
    [0xC2FD1A95, 0x4169F6B3, 0x42012FDE],
    [0xC2B773C6, 0x41124E53, 0x428B533C],
    [0xC2ED9DCF, 0x4159475C, 0x42AE509B],
    [0xC2EE1BCF, 0x4158D75C, 0x42AD769B],
    [0xC2E4E656, 0x414D690A, 0x42A930FE],
    [0xC2E56856, 0x414CF90A, 0x42A858FE],
    [0xC2E8FA61, 0x415DC096, 0x42B6468D],
    [0xC2E97861, 0x415D5096, 0x42B56C8D],
    [0xC2E0225C, 0x41503DE6, 0x42B116A8],
    [0xC2E0A45C, 0x414FCDE6, 0x42B03EA8],
    [0xC2F2413C, 0x4154CE23, 0x42A65AAA],
    [0xC2F2BF3C, 0x41545E23, 0x42A580AA],
    [0xC2E9AA50, 0x414A942D, 0x42A14B54],
    [0xC2EA2C50, 0x414A242D, 0x42A07354],
    [0xC2E5BD56, 0x414E890A, 0x42A9B0FE],
    [0xC2E63F56, 0x414E490A, 0x42A8D8FE],
    [0xC2DD170D, 0x4142C450, 0x42A47352],
    [0xC2DD9D0D, 0x41428450, 0x42A39D52],
    [0xC2E0F95C, 0x41515DE6, 0x42B196A8],
    [0xC2E17B5C, 0x41511DE6, 0x42B0BEA8],
    [0xC2D837B8, 0x41442A3D, 0x42AC49C6],
    [0xC2D8BDB8, 0x4143EA3D, 0x42AB73C6],
    [0xC2EA8150, 0x414BB42D, 0x42A1CB54],
    [0xC2EB0350, 0x414B742D, 0x42A0F354],
    [0xC2E1F661, 0x41415E62, 0x429C9CDD],
    [0xC2E27C61, 0x41411E62, 0x429BC6DD],
    [0xC2DDEC0D, 0x4143DC50, 0x42A4F752],
    [0xC2DE720D, 0x4143BC50, 0x42A42152],
    [0xC2D55D5C, 0x41386F4D, 0x429F9094],
    [0xC2D5E55C, 0x41384F4D, 0x429EBC94],
    [0xC2D90CB8, 0x4145423D, 0x42ACCDC6],
    [0xC2D992B8, 0x4145223D, 0x42ABF7C6],
    [0xC2D06067, 0x4138D1B9, 0x42A754C5],
    [0xC2D0E867, 0x4138B1B9, 0x42A680C5],
    [0xC2E2CB61, 0x41427662, 0x429D20DD],
    [0xC2E35161, 0x41425662, 0x429C4ADD],
    [0xC2DA5A51, 0x41380CE1, 0x4297CC63],
    [0xC2DAE251, 0x4137ECE1, 0x4296F863],
    [0xC2D6305C, 0x4139774D, 0x42A01794],
    [0xC2D6B85C, 0x4139774D, 0x429F4394],
    [0xC2CDB44E, 0x412EA71C, 0x429A90FA],
    [0xC2CE3E4E, 0x412EA71C, 0x4299BCFA],
    [0xC2D13367, 0x4139D9B9, 0x42A7DBC5],
    [0xC2D1BB67, 0x4139D9B9, 0x42A707C5],
    [0xC2C8A13B, 0x412EA71C, 0x42A246D4],
    [0xC2C92B3B, 0x412EA71C, 0x42A172D4],
    [0xC2DB2D51, 0x413914E1, 0x42985363],
    [0xC2DBB551, 0x413914E1, 0x42977F63],
    [0xC2D2C762, 0x412EA71C, 0x4292DB20],
    [0xC2D35162, 0x412EA71C, 0x42920720],
    [0xC2CE854E, 0x412FA71C, 0x429B19FA],
    [0xC2CF0F4E, 0x412FA71C, 0x429A45FA],
    [0xC2C615B5, 0x41253007, 0x42957ED3],
    [0xC2C6A3B5, 0x41253007, 0x4294ACD3],
    [0xC2C9723B, 0x412FA71C, 0x42A2CFD4],
    [0xC2C9FC3B, 0x412FA71C, 0x42A1FBD4],
    [0xC2C0E5E2, 0x41253007, 0x429D2174],
    [0xC2C173E2, 0x41253007, 0x429C4F74],
    [0xC2D39862, 0x412FA71C, 0x42936420],
    [0xC2D42262, 0x412FA71C, 0x42929020],
    [0xC2CB4588, 0x41253007, 0x428DDC32],
    [0xC2CBD388, 0x41253007, 0x428D0A32],
    [0xC2C6E4B5, 0x41263007, 0x42960AD3],
    [0xC2C772B5, 0x41263007, 0x429538D3],
    [0xC2BE91BE, 0x411BB260, 0x42904488],
    [0xC2BF21BE, 0x411BB260, 0x428F7488],
    [0xC2C1B4E2, 0x41263007, 0x429DAD74],
    [0xC2C242E2, 0x41263007, 0x429CDB74],
    [0xC2B94E3D, 0x411BB260, 0x4297D9A5],
    [0xC2B9DE3D, 0x411BB260, 0x429709A5],
    [0xC2CC1488, 0x41263007, 0x428E6832],
    [0xC2CCA288, 0x41263007, 0x428D9632],
    [0xC2C3D53F, 0x411BB260, 0x4288AF6B],
    [0xC2C4653F, 0x411BB260, 0x4287DF6B],
    [0xC2BF5FBE, 0x411CB260, 0x4290D288],
    [0xC2BFEFBE, 0x411CB260, 0x42900288],
    [0xC2B70CC6, 0x411234B9, 0x428B0C3C],
    [0xC2B79CC6, 0x411234B9, 0x428A3C3C],
    [0xC2BA1C3D, 0x411CB260, 0x429867A5],
    [0xC2BAAC3D, 0x411CB260, 0x429797A5],
    [0xC2B1C945, 0x411234B9, 0x4292A158],
    [0xC2B25945, 0x411234B9, 0x4291D158],
    [0xC2C4A33F, 0x411CB260, 0x42893D6B],
    [0xC2C5333F, 0x411CB260, 0x42886D6B],
    [0xC2BC5047, 0x411234B9, 0x4283771F],
    [0xC2BCE047, 0x411234B9, 0x4282A71F],
    [0xC2B7DAC6, 0x411334B9, 0x428B9A3C],
    [0xC2B86AC6, 0x411334B9, 0x428ACA3C],
    [0xC2AF87CF, 0x4108B713, 0x4285D3F1],
    [0xC2B019CF, 0x4108B713, 0x428505F1],
    [0xC2B29745, 0x411334B9, 0x42932F58],
    [0xC2B32745, 0x411334B9, 0x42925F58],
    [0xC2AA329F, 0x4108B713, 0x428D5CA8],
    [0xC2AAC49F, 0x4108B713, 0x428C8EA8],
    [0xC2BD1E47, 0x411334B9, 0x4284051F],
    [0xC2BDAE47, 0x411334B9, 0x4283351F],
    [0xC2B4DCFF, 0x4108B713, 0x427C9673],
    [0xC2B56EFF, 0x4108B713, 0x427AFA73],
];
pub const R598_MAT84_TRIS: [R598Tri; 43] = [
    R598Tri {
        k: 0,
        list_index: 4,
        depth: 32361,
        ins: [87, 86, 40, 38],
    },
    R598Tri {
        k: 1,
        list_index: 5,
        depth: 32310,
        ins: [88, 87, 38, 36],
    },
    R598Tri {
        k: 2,
        list_index: 6,
        depth: 32393,
        ins: [89, 88, 36, 8],
    },
    R598Tri {
        k: 3,
        list_index: 7,
        depth: 32482,
        ins: [90, 89, 8, 11],
    },
    R598Tri {
        k: 4,
        list_index: 8,
        depth: 32543,
        ins: [91, 90, 11, 13],
    },
    R598Tri {
        k: 5,
        list_index: 17,
        depth: 32376,
        ins: [75, 76, 86, 87],
    },
    R598Tri {
        k: 6,
        list_index: 18,
        depth: 32337,
        ins: [74, 75, 87, 88],
    },
    R598Tri {
        k: 7,
        list_index: 19,
        depth: 32418,
        ins: [65, 74, 88, 89],
    },
    R598Tri {
        k: 8,
        list_index: 20,
        depth: 32496,
        ins: [66, 65, 89, 90],
    },
    R598Tri {
        k: 9,
        list_index: 21,
        depth: 32540,
        ins: [67, 66, 90, 91],
    },
    R598Tri {
        k: 10,
        list_index: 30,
        depth: 32422,
        ins: [101, 100, 76, 75],
    },
    R598Tri {
        k: 11,
        list_index: 31,
        depth: 32388,
        ins: [102, 101, 75, 74],
    },
    R598Tri {
        k: 12,
        list_index: 32,
        depth: 32442,
        ins: [103, 102, 74, 65],
    },
    R598Tri {
        k: 13,
        list_index: 33,
        depth: 32493,
        ins: [104, 103, 65, 66],
    },
    R598Tri {
        k: 14,
        list_index: 34,
        depth: 32520,
        ins: [105, 104, 66, 67],
    },
    R598Tri {
        k: 15,
        list_index: 43,
        depth: 32480,
        ins: [37, 39, 100, 101],
    },
    R598Tri {
        k: 16,
        list_index: 44,
        depth: 32460,
        ins: [35, 37, 101, 102],
    },
    R598Tri {
        k: 17,
        list_index: 45,
        depth: 32476,
        ins: [9, 35, 102, 103],
    },
    R598Tri {
        k: 18,
        list_index: 46,
        depth: 32492,
        ins: [10, 9, 103, 104],
    },
    R598Tri {
        k: 19,
        list_index: 47,
        depth: 32499,
        ins: [12, 10, 104, 105],
    },
    R598Tri {
        k: 20,
        list_index: 56,
        depth: 32526,
        ins: [115, 114, 39, 37],
    },
    R598Tri {
        k: 21,
        list_index: 57,
        depth: 32504,
        ins: [116, 115, 37, 35],
    },
    R598Tri {
        k: 22,
        list_index: 58,
        depth: 32496,
        ins: [117, 116, 35, 9],
    },
    R598Tri {
        k: 23,
        list_index: 59,
        depth: 32488,
        ins: [118, 117, 9, 10],
    },
    R598Tri {
        k: 24,
        list_index: 60,
        depth: 32480,
        ins: [119, 118, 10, 12],
    },
    R598Tri {
        k: 25,
        list_index: 69,
        depth: 32515,
        ins: [51, 52, 114, 115],
    },
    R598Tri {
        k: 26,
        list_index: 70,
        depth: 32500,
        ins: [81, 51, 115, 116],
    },
    R598Tri {
        k: 27,
        list_index: 71,
        depth: 32495,
        ins: [72, 81, 116, 117],
    },
    R598Tri {
        k: 28,
        list_index: 72,
        depth: 32489,
        ins: [73, 72, 117, 118],
    },
    R598Tri {
        k: 29,
        list_index: 73,
        depth: 32483,
        ins: [24, 73, 118, 119],
    },
    R598Tri {
        k: 30,
        list_index: 82,
        depth: 32505,
        ins: [50, 55, 52, 51],
    },
    R598Tri {
        k: 31,
        list_index: 83,
        depth: 32495,
        ins: [49, 50, 51, 81],
    },
    R598Tri {
        k: 32,
        list_index: 84,
        depth: 32495,
        ins: [124, 49, 81, 72],
    },
    R598Tri {
        k: 33,
        list_index: 85,
        depth: 32495,
        ins: [22, 124, 72, 73],
    },
    R598Tri {
        k: 34,
        list_index: 86,
        depth: 32527,
        ins: [23, 22, 73, 24],
    },
    R598Tri {
        k: 35,
        list_index: 87,
        depth: 0,
        ins: [28, 23, 24, 25],
    },
    R598Tri {
        k: 36,
        list_index: 88,
        depth: 32503,
        ins: [32, 28, 25, 27],
    },
    R598Tri {
        k: 37,
        list_index: 89,
        depth: 32415,
        ins: [33, 32, 27, 29],
    },
    R598Tri {
        k: 38,
        list_index: 92,
        depth: 32503,
        ins: [5, 6, 57, 53],
    },
    R598Tri {
        k: 39,
        list_index: 93,
        depth: 32500,
        ins: [4, 5, 53, 49],
    },
    R598Tri {
        k: 40,
        list_index: 94,
        depth: 32495,
        ins: [0, 4, 49, 124],
    },
    R598Tri {
        k: 41,
        list_index: 95,
        depth: 32490,
        ins: [1, 0, 124, 22],
    },
    R598Tri {
        k: 42,
        list_index: 96,
        depth: 32518,
        ins: [2, 1, 22, 26],
    },
];
pub const R598_MAT84_EXTRA_HANDLES: [i32; 8] = [133, 131, -1, -1, -1, -1, -1, -1];

pub const R598_MAT85_NV: usize = 458;
pub const R598_MAT85_VERTEX_BITS: [[u32; 3]; 458] = [
    [0xC2BA7674, 0x415B89A2, 0x426A1327],
    [0xC2C2BAC3, 0x413C3D62, 0x4275029F],
    [0xC2BA7674, 0x415B89A2, 0x426A1327],
    [0xC2B2A4E5, 0x417C321E, 0x425EC6A8],
    [0xC2BA19B3, 0x4132C9BB, 0x426D5842],
    [0xC2B992EF, 0x415B89EE, 0x426C9612],
    [0xC2B2CEE9, 0x412970A7, 0x4262D06E],
    [0xC2B2488A, 0x41523805, 0x42620D9B],
    [0xC2C1C453, 0x413C421C, 0x427802EB],
    [0xC2B992EF, 0x415B89EE, 0x426C9612],
    [0xC2B1BE38, 0x417C3268, 0x4261450F],
    [0xC2C2BAC2, 0x411C706D, 0x427502A0],
    [0xC2C1C452, 0x411C987D, 0x427802EA],
    [0xC298A52E, 0x415B7C1E, 0x42A4BA50],
    [0xC2A124AE, 0x413B03BF, 0x42AA8B21],
    [0xC298A52E, 0x415B7C1E, 0x42A4BA50],
    [0xC2905FCE, 0x417C2CAE, 0x429EC1FB],
    [0xC29A137C, 0x41318979, 0x42A3DCB1],
    [0xC29988E8, 0x415B7C8C, 0x42A3788E],
    [0xC2925B36, 0x412835D3, 0x429E4B46],
    [0xC291D0BD, 0x41523036, 0x429DE737],
    [0xC2A22BBF, 0x413B0429, 0x42A94768],
    [0xC29988E8, 0x415B7C8C, 0x42A3788E],
    [0xC2914643, 0x417C2A97, 0x429D8328],
    [0xC2A124AF, 0x411C706E, 0x42AB210C],
    [0xC2A22BBE, 0x411C622A, 0x42A99196],
    [0xC29DFE5E, 0x4172C6CD, 0x42788A93],
    [0xC297D379, 0x41730E9D, 0x4284C9A1],
    [0xC2A44E39, 0x4172D652, 0x42671C90],
    [0xC2A232C1, 0x41703A04, 0x42640E0C],
    [0xC2A0A273, 0x417023E2, 0x42686064],
    [0xC2A1EE30, 0x4182B334, 0x4263AA9E],
    [0xC2A05D9A, 0x4182B334, 0x4267FC8F],
    [0xC2A2BF6D, 0x4172CC5E, 0x426B707F],
    [0xC2A409B0, 0x418406B6, 0x4266B8C7],
    [0xC2A2795A, 0x418406B6, 0x426B0B15],
    [0xC29BE0EE, 0x41701EB0, 0x427579CB],
    [0xC29A500F, 0x4170357D, 0x4279CB52],
    [0xC29B9C5F, 0x4182A58A, 0x4275165F],
    [0xC29A0BC9, 0x4182A58A, 0x42796850],
    [0xC29C6E01, 0x4172DDF0, 0x427CDCD5],
    [0xC29DB8DA, 0x4183F90A, 0x427825F2],
    [0xC29C2883, 0x4183F90A, 0x427C7840],
    [0xC29646A9, 0x4173190E, 0x4286F1A2],
    [0xC295FE26, 0x418406B6, 0x4286C45F],
    [0xC2978E7C, 0x418406B6, 0x42849B39],
    [0xC29427BD, 0x41707098, 0x4285682C],
    [0xC293E06F, 0x4182B334, 0x42853BB0],
    [0xC2957105, 0x4182B334, 0x428312B7],
    [0xC295B8C5, 0x41704D0D, 0x42833F89],
    [0xC291ABCA, 0x41730E9D, 0x428D4AC2],
    [0xC2901EFA, 0x4173190E, 0x428F72C3],
    [0xC28FD678, 0x418406B6, 0x428F4580],
    [0xC29166CE, 0x418406B6, 0x428D1C59],
    [0xC28DFF17, 0x41707098, 0x428DE899],
    [0xC28DB7C9, 0x4182B334, 0x428DBC1D],
    [0xC28F485F, 0x4182B334, 0x428B9325],
    [0xC28F901E, 0x41704D0D, 0x428BBFF6],
    [0xC289D697, 0x4172C9F3, 0x4298208C],
    [0xC28944C5, 0x4170420F, 0x42946DE4],
    [0xC287B6F3, 0x41702306, 0x4296968F],
    [0xC2890031, 0x4182B7B2, 0x42943C2A],
    [0xC28771D1, 0x4182B334, 0x42966504],
    [0xC28B656A, 0x4172EA8A, 0x4295F899],
    [0xC28B1F9D, 0x41840B34, 0x4295C616],
    [0xC289917C, 0x418406B6, 0x4297EF1D],
    [0xC2AA6D9A, 0x4173D070, 0x42562150],
    [0xC2A8E0C8, 0x4173DAE2, 0x425A714F],
    [0xC2A89845, 0x4184679F, 0x425A16C8],
    [0xC2AA289C, 0x4184679F, 0x4255C47B],
    [0xC2A6C4CB, 0x4171326A, 0x425762A1],
    [0xC2A67D7D, 0x4183141D, 0x425709A9],
    [0xC2A80E13, 0x4183141D, 0x4252B7B8],
    [0xC2A855D2, 0x41710EE0, 0x42531159],
    [0xC2AAE0B7, 0x4148DF7D, 0x425756D2],
    [0xC2B2488A, 0x41523805, 0x42620D9B],
    [0xC2AB6711, 0x41201F96, 0x4258194A],
    [0xC2B2CEE9, 0x412970A7, 0x4262D06E],
    [0xC2A38D2F, 0x413FA8B9, 0x424CB9A0],
    [0xC2A40B75, 0x4116DBB1, 0x424D7194],
    [0xC29CB0A5, 0x410E2064, 0x4242BA0C],
    [0xC295489D, 0x41058CE0, 0x4237E822],
    [0xC29C35F1, 0x4136EA9F, 0x424206C8],
    [0xC294CDD9, 0x412E5E81, 0x423734C6],
    [0xC2AA5669, 0x4172D268, 0x42568E9E],
    [0xC2B1BE38, 0x417C3268, 0x4261450F],
    [0xC29BB7A1, 0x4160E843, 0x42414E42],
    [0xC2944F77, 0x4158638B, 0x42367C24],
    [0xC29BC609, 0x414B4A61, 0x42615CDC],
    [0xC2A320EE, 0x41548382, 0x426C0517],
    [0xC2A2BF6D, 0x4172CC5E, 0x426B707F],
    [0xC2945FC9, 0x41428E52, 0x42569400],
    [0xC294024E, 0x4161A316, 0x42560B6E],
    [0xC29E5FDE, 0x41547DF2, 0x42791F2B],
    [0xC29DFE5E, 0x4172C6CD, 0x42788A93],
    [0xC297034D, 0x414B44D0, 0x426E7481],
    [0xC28F9AAA, 0x414288C1, 0x4263A82C],
    [0xC28F3D2F, 0x41619D86, 0x42631F9A],
    [0xC29834F9, 0x4154C5C2, 0x428513EE],
    [0xC297D379, 0x41730E9D, 0x4284C9A1],
    [0xC290D6BB, 0x414B8CA0, 0x427F7AC3],
    [0xC2896BB5, 0x4142D091, 0x4274AAF2],
    [0xC2890E3A, 0x4161E556, 0x42742260],
    [0xC2920D4A, 0x4154C5C2, 0x428D950E],
    [0xC291ABCA, 0x41730E9D, 0x428D4AC2],
    [0xC28AAD60, 0x414B8CA0, 0x42883D4B],
    [0xC2833FF7, 0x4142D091, 0x4282D3A6],
    [0xC282E27C, 0x4161E556, 0x42828F5D],
    [0xC28D5814, 0x4154C5C2, 0x4294164D],
    [0xC28CF746, 0x41730B62, 0x4293CC75],
    [0xC285F746, 0x414B8CA0, 0x428EBDE4],
    [0xC27D1134, 0x4142D091, 0x42895354],
    [0xC27C563D, 0x4161E556, 0x42890F0B],
    [0xC282FABF, 0x413F9F03, 0x4293288C],
    [0xC28A60F4, 0x4148D709, 0x429884B1],
    [0xC289D697, 0x4172C9F3, 0x4298208C],
    [0xC2771151, 0x4136DF80, 0x428DBB91],
    [0xC27614B8, 0x4160DD28, 0x428D5F51],
    [0xC2AAE0B7, 0x4148DF7D, 0x425756D2],
    [0xC2AA53A3, 0x4173E255, 0x42568A36],
    [0xC2A38D2F, 0x413FA8B9, 0x424CB9A0],
    [0xC29C35F1, 0x4136EA9F, 0x424206C8],
    [0xC29BB335, 0x4161FB7F, 0x424147BE],
    [0xC2A7BF60, 0x4154C5BD, 0x425F35EE],
    [0xC2A759C2, 0x4173D06F, 0x425EA271],
    [0xC2A06CF3, 0x414B8C9B, 0x425499F7],
    [0xC29912BF, 0x4142D08D, 0x4249E2A4],
    [0xC298B544, 0x4161E54F, 0x42495A13],
    [0xC2A320EE, 0x41548382, 0x426C0517],
    [0xC2A2BF6D, 0x4172CC5E, 0x426B707F],
    [0xC29BC609, 0x414B4A61, 0x42615CDC],
    [0xC2945FC9, 0x41428E52, 0x42569400],
    [0xC294024E, 0x4161A316, 0x42560B6E],
    [0xC28A60F4, 0x4148D709, 0x429884B1],
    [0xC291D0BD, 0x41523036, 0x429DE737],
    [0xC28AEB44, 0x411EE421, 0x4298E8CA],
    [0xC2925B36, 0x412835D3, 0x429E4B46],
    [0xC282FABF, 0x413F9F03, 0x4293288C],
    [0xC2837CB2, 0x41159EA8, 0x42938735],
    [0xC2780DE8, 0x410CE1D7, 0x428E17D3],
    [0xC2693548, 0x41045260, 0x4288ABBA],
    [0xC2771151, 0x4136DF80, 0x428DBB91],
    [0xC2683888, 0x412E576B, 0x42884F69],
    [0xC289D697, 0x4172C9F3, 0x4298208C],
    [0xC2914643, 0x417C2A97, 0x429D8328],
    [0xC27614B8, 0x4160DD28, 0x428D5F51],
    [0xC2673BC0, 0x41585C75, 0x4287F317],
    [0xC28E5084, 0x4125D2B4, 0x4229EA93],
    [0xC288085C, 0x40E8F4B4, 0x421FFD35],
    [0xC28E5084, 0x4125D2B4, 0x4229EA93],
    [0xC2953814, 0x41586A11, 0x4233FEE1],
    [0xC28DE2FE, 0x40FA0B48, 0x422D19F9],
    [0xC28D6844, 0x4125D30F, 0x422C66AF],
    [0xC295489D, 0x41058CE0, 0x4237E822],
    [0xC294CDD9, 0x412E5E81, 0x423734C6],
    [0xC286F216, 0x40E8F481, 0x4222F6FB],
    [0xC28D6844, 0x4125D30F, 0x422C66AF],
    [0xC2944F77, 0x4158638B, 0x42367C24],
    [0xC287E34E, 0x40A612A0, 0x42205FFF],
    [0xC286F210, 0x40A91D44, 0x4222F70D],
    [0xC25799B6, 0x4125C9BB, 0x42842500],
    [0xC249F81E, 0x40E67FD0, 0x427EF1C6],
    [0xC25799B6, 0x4125C9BB, 0x42842500],
    [0xC2656A2E, 0x415862EE, 0x4289319B],
    [0xC25A6712, 0x40F7927F, 0x4283434A],
    [0xC2596A6A, 0x4125CA15, 0x4282E702],
    [0xC2693548, 0x41045260, 0x4288ABBA],
    [0xC2683888, 0x412E576B, 0x42884F69],
    [0xC24C20EE, 0x40E67F9D, 0x427C1B5E],
    [0xC2596A6A, 0x4125CA15, 0x4282E702],
    [0xC2673BC0, 0x41585C75, 0x4287F317],
    [0xC249F81E, 0x40A93BD0, 0x427EF1C6],
    [0xC24C20EE, 0x40A915A0, 0x427C1B5E],
    [0xC2B77A68, 0x40E8F319, 0x40E0E090],
    [0xC29C7C13, 0x40E8F319, 0x41CC0908],
    [0xC288085C, 0x40E8F4B4, 0x421FFD35],
    [0xC2BE68A1, 0x4125D2B7, 0x4118F054],
    [0xC2A36A4E, 0x4125D2B7, 0x41E04911],
    [0xC28E5084, 0x4125D2B4, 0x4229EA93],
    [0xC2C54FC2, 0x41586A2B, 0x414146DC],
    [0xC2AA518A, 0x415863A5, 0x41F474A2],
    [0xC2953814, 0x41586A11, 0x4233FEE1],
    [0xC2CCAA3A, 0x4161AA5A, 0x416C3F4C],
    [0xC2B1B236, 0x4161AA5A, 0x4205017E],
    [0xC29C9FA6, 0x4160FA14, 0x423ED130],
    [0xC2D3D828, 0x416A6206, 0x418B0E11],
    [0xC2B8F4E9, 0x416A6206, 0x420F96EE],
    [0xC2A3F2A3, 0x4169B1D0, 0x42497E52],
    [0xC2DB08A3, 0x4173943E, 0x419FE552],
    [0xC2C033F7, 0x4173943E, 0x421A17B2],
    [0xC2AB3D3C, 0x4172E431, 0x42540FCE],
    [0xC2E26611, 0x417C3221, 0x41B53797],
    [0xC2C7983D, 0x417C3482, 0x4224CABA],
    [0xC2B2A4E5, 0x417C321E, 0x425EC6A8],
    [0xC2E990D1, 0x415B89A7, 0x41C9EF7E],
    [0xC2CF20E9, 0x415B89A5, 0x422FAD02],
    [0xC2BA7674, 0x415B89A2, 0x426A1327],
    [0xC2F0CC0E, 0x413C36CA, 0x41DE1C90],
    [0xC2D6B356, 0x413C36CA, 0x423A3DC5],
    [0xC2C2BAC3, 0x413C3D62, 0x4275029F],
    [0xC29C7C13, 0x40E8F319, 0x41CC0908],
    [0xC287E34E, 0x40A612A0, 0x42205FFF],
    [0xC2D6B356, 0x413C36CA, 0x423A3DC5],
    [0xC2C2BAC2, 0x411C706D, 0x427502A0],
    [0xC1D32F2E, 0x40E67E41, 0x42C0F015],
    [0xC21F9440, 0x40E67E43, 0x429BFBDD],
    [0xC249F81E, 0x40E67FD0, 0x427EF1C6],
    [0xC1EED30C, 0x4125C9C5, 0x42C5FC3F],
    [0xC22D662D, 0x4125C9C5, 0x42A10805],
    [0xC25799B6, 0x4125C9BB, 0x42842500],
    [0xC2053B1F, 0x41586311, 0x42CB0849],
    [0xC23B37EB, 0x41585C8C, 0x42A6141C],
    [0xC2656A2E, 0x415862EE, 0x4289319B],
    [0xC2142607, 0x41619F3F, 0x42D07B0F],
    [0xC24A1644, 0x41619F3F, 0x42AB824C],
    [0xC27443D5, 0x4160EEF8, 0x428E9D87],
    [0xC2234E88, 0x416A5857, 0x42D60126],
    [0xC2591527, 0x416A5857, 0x42B0F941],
    [0xC2819126, 0x4169A822, 0x429408AF],
    [0xC2323ECF, 0x41738BC9, 0x42DB6AED],
    [0xC267E82E, 0x41738BC9, 0x42B6586C],
    [0xC288EF60, 0x4172DBBD, 0x42995FA9],
    [0xC2413BBC, 0x417C2A53, 0x42E0D765],
    [0xC276D7E1, 0x417C2CB4, 0x42BBC01A],
    [0xC2905FCE, 0x417C2CAE, 0x429EC1FB],
    [0xC2531452, 0x415B7C25, 0x42E7471A],
    [0xC283FA90, 0x415B7C25, 0x42C1ECD2],
    [0xC298A52E, 0x415B7C1E, 0x42A4BA50],
    [0xC264F710, 0x413B03DF, 0x42ED856E],
    [0xC28C9440, 0x413B03E0, 0x42C7EDAE],
    [0xC2A124AE, 0x413B03BF, 0x42AA8B21],
    [0xC21F9440, 0x40E67E43, 0x429BFBDD],
    [0xC249F81E, 0x40A93BD0, 0x427EF1C6],
    [0xC28C9440, 0x413B03E0, 0x42C7EDAE],
    [0xC2A124AF, 0x411C706E, 0x42AB210C],
    [0xC2E022CC, 0x40768500, 0xC1A91EE9],
    [0xC2B77A68, 0x40E8F319, 0x40E0E090],
    [0xC2E71107, 0x40DDF4D4, 0xC194DEE0],
    [0xC2BE68A1, 0x4125D2B7, 0x4118F054],
    [0xC2EDF843, 0x41218B59, 0xC180B34F],
    [0xC2C54FC2, 0x41586A2B, 0x414146DC],
    [0xC2F558EF, 0x412AD20D, 0xC15649EA],
    [0xC2CCAA3A, 0x4161AA5A, 0x416C3F4C],
    [0xC2FC9BA2, 0x413389BA, 0xC12BF42E],
    [0xC2D3D828, 0x416A6206, 0x418B0E11],
    [0xC301ED58, 0x413CBBF2, 0xC101F11B],
    [0xC2DB08A3, 0x4173943E, 0x419FE552],
    [0xC3059F7B, 0x41455C36, 0xC0AE49FC],
    [0xC2E26611, 0x417C3221, 0x41B53797],
    [0xC30963D1, 0x4124B159, 0xC02E6F70],
    [0xC2E990D1, 0x415B89A7, 0x41C9EF7E],
    [0xC30D2D07, 0x41055E75, 0xBDAC6C80],
    [0xC2F0CC0E, 0x413C36CA, 0x41DE1C90],
    [0xC264F710, 0x413B03DF, 0x42ED856E],
    [0xC1BE2369, 0x40F995BC, 0x431EB95F],
    [0xC2531452, 0x415B7C25, 0x42E7471A],
    [0xC19C514C, 0x411CF69E, 0x431C334B],
    [0xC2413BBC, 0x417C2A53, 0x42E0D765],
    [0xC174FCAF, 0x413D2A58, 0x4319AD3F],
    [0xC2323ECF, 0x41738BC9, 0x42DB6AED],
    [0xC1396771, 0x4134A200, 0x4316F627],
    [0xC2234E88, 0x416A5857, 0x42D60126],
    [0xC0FAFBF0, 0x412B7002, 0x43143AAD],
    [0xC2142607, 0x41619F3F, 0x42D07B0F],
    [0xC08430F8, 0x4122E650, 0x43118B17],
    [0xC2053B1F, 0x41586311, 0x42CB0849],
    [0xBECE05C0, 0x4119AEF5, 0x430ED740],
    [0xC1EED30C, 0x4125C9C5, 0x42C5FC3F],
    [0x4045E148, 0x40CCD086, 0x430BC0E4],
    [0xC1D32F2E, 0x40E67E41, 0x42C0F015],
    [0x40D38BE4, 0x404CF600, 0x4308C077],
    [0xC2694D85, 0x4083DEC8, 0x4235F712],
    [0xC2743126, 0x4083DEC8, 0x42270ECF],
    [0xC27F158D, 0x4083C269, 0x42182630],
    [0xC27EDAF7, 0x40980EB9, 0x4217F637],
    [0xC2808C3D, 0x40982B4A, 0x4214E45E],
    [0xC292E308, 0x40D3A1EB, 0x41C0A8C7],
    [0xC2AEFEF0, 0x40F58712, 0x40B41573],
    [0xC2AF32C8, 0x41552952, 0x40B4AF92],
    [0xC25E69E4, 0x4083DEC8, 0x4244DF55],
    [0xC2538626, 0x4083C269, 0x4253C872],
    [0xC23DBF52, 0x4083C267, 0x42719862],
    [0xC23D7FCA, 0x40980EB9, 0x42716F2F],
    [0xC23B4198, 0x40982B4A, 0x4274808B],
    [0xC210816A, 0x40E11851, 0x42967A7E],
    [0xC1B1F76C, 0x40EE99B4, 0x42BADF29],
    [0xC2AFEECF, 0x4108D0AD, 0x42861AF1],
    [0xC29243EB, 0x40C82AF3, 0x42613A8C],
    [0xC297B47B, 0x40C82AF3, 0x42525074],
    [0xC2B543FF, 0x4108D0AD, 0x427D2473],
    [0xC29D2E2B, 0x40C8CB4E, 0x4243716C],
    [0xC2BAA04D, 0x410A10F3, 0x426E1A79],
    [0xC29CB0A5, 0x410E2064, 0x4242BA0C],
    [0xC2BA19B3, 0x4132C9BB, 0x426D5842],
    [0xC2817FDD, 0x4094F1D2, 0x4231DFAE],
    [0xC286F211, 0x4094D573, 0x4222F710],
    [0xC28E5DB5, 0x40A87D23, 0x422DCCFB],
    [0xC28DE2FE, 0x40FA0B48, 0x422D19F9],
    [0xC286F211, 0x4094D573, 0x4222F710],
    [0xC286F216, 0x40E8F481, 0x4222F6FB],
    [0xC286F210, 0x40A91D44, 0x4222F70D],
    [0xC287E34E, 0x40A612A0, 0x42205FFF],
    [0xC29C7C13, 0x40E8F319, 0x41CC0908],
    [0xC2B77A68, 0x40E8F319, 0x40E0E090],
    [0xC2B75873, 0x41502B48, 0x40DCA1C8],
    [0xC28CD35A, 0x40C82AF3, 0x427024A4],
    [0xC2AA999F, 0x4108D0AD, 0x428DA3A8],
    [0xC28762BC, 0x40C80E95, 0x427F0F94],
    [0xC2A54467, 0x4108C283, 0x42952CCF],
    [0xC27903A8, 0x40C80E8E, 0x428E7194],
    [0xC29A9A3D, 0x4108C27E, 0x42A43DF0],
    [0xC2780DE8, 0x410CE1D7, 0x428E17D3],
    [0xC29A137C, 0x41318979, 0x42A3DCB1],
    [0xC26D3876, 0x4094F1D2, 0x424FB034],
    [0xC26254B7, 0x4094D576, 0x425E9950],
    [0xC271234C, 0x40A5E883, 0x42696A30],
    [0xC25B5C51, 0x40A5F6AC, 0x42839CFE],
    [0xC26254B7, 0x4094D576, 0x425E9950],
    [0xC25A6712, 0x40F7927F, 0x4283434A],
    [0xC24C20EF, 0x4094E3A0, 0x427C1B5E],
    [0xC24C20EF, 0x4094E3A0, 0x427C1B5E],
    [0xC24C20EE, 0x40E67F9D, 0x427C1B5E],
    [0xC24C20EE, 0x40A915A0, 0x427C1B5E],
    [0xC249F81E, 0x40A93BD0, 0x427EF1C6],
    [0xC21F9440, 0x40E67E43, 0x429BFBDD],
    [0xC1D32F2E, 0x40E67E41, 0x42C0F015],
    [0xC2A1172E, 0x40EC572E, 0x4276C1FF],
    [0xC2A68099, 0x40EC572E, 0x4267CD85],
    [0xC2ABF065, 0x40ECF1F2, 0x4258E00F],
    [0xC2AB6711, 0x41201F96, 0x4258194A],
    [0xC2837556, 0x40A604DE, 0x424B98D0],
    [0xC288E726, 0x40A604DE, 0x423CB08D],
    [0xC29BADC3, 0x40EC572E, 0x4282DB3D],
    [0xC296444F, 0x40EC3AD9, 0x428A55E8],
    [0xC28B71B2, 0x40EC3AD4, 0x42994A15],
    [0xC28AEB44, 0x411EE421, 0x4298E8CA],
    [0xC27C070B, 0x40A604DE, 0x425A8114],
    [0xC292E1E8, 0x40FEDCC3, 0x429EAC3D],
    [0xC2925B36, 0x412835D3, 0x429E4B46],
    [0xC29DB1DD, 0x40FEDCC8, 0x428FB625],
    [0xC2A319FD, 0x40FEF91E, 0x42883A83],
    [0xC2A88213, 0x40FEF91E, 0x4280BF50],
    [0xC2ADEA2A, 0x40FEF91E, 0x4272883A],
    [0xC2B35678, 0x41004033, 0x426395AE],
    [0xC2B2CEE9, 0x412970A7, 0x4262D06E],
    [0xC283FAFE, 0x40D998DC, 0x4293E336],
    [0xC2837CB2, 0x41159EA8, 0x42938735],
    [0xC28ED380, 0x40D998E1, 0x4284F350],
    [0xC2943FEB, 0x40D9B53F, 0x427AF591],
    [0xC299AC49, 0x40D9B53F, 0x426C055E],
    [0xC29F18A6, 0x40D9B53F, 0x425D152C],
    [0xC2A48C81, 0x40DA52D2, 0x424E2D94],
    [0xC2A40B75, 0x4116DBB1, 0x424D7194],
    [0xC26A2B12, 0x40B6FB84, 0x4289057E],
    [0xC2693548, 0x41045260, 0x4288ABBA],
    [0xC27FF1E2, 0x40B6FB8D, 0x42743B0E],
    [0xC2856AD0, 0x40B717E9, 0x426551F2],
    [0xC28ADCA0, 0x40B717E9, 0x425669AE],
    [0xC2904E71, 0x40B717E9, 0x4247816A],
    [0xC295C60F, 0x40B7AFF2, 0x42389F66],
    [0xC295489D, 0x41058CE0, 0x4237E822],
    [0xC2781C18, 0x4094F1D2, 0x4240C7F1],
    [0xC2B054CF, 0x4109B713, 0x428663F1],
    [0xC2B0E6CF, 0x4109B713, 0x428595F1],
    [0xC2A81C13, 0x40FEC5EB, 0x42807650],
    [0xC2A8B013, 0x40FEC5EB, 0x427F54A0],
    [0xC2AAFF9F, 0x4109B713, 0x428DECA8],
    [0xC2AB919F, 0x4109B713, 0x428D1EA8],
    [0xC2A2B3FD, 0x40FEC5EB, 0x4287F183],
    [0xC2A347FD, 0x40FEC5EB, 0x42872583],
    [0xC2B5A9FF, 0x4109B713, 0x427DB673],
    [0xC2B63BFF, 0x4109B713, 0x427C1A73],
    [0xC2AD842A, 0x40FEC5EB, 0x4271F63A],
    [0xC2AE182A, 0x40FEC5EB, 0x42705E3A],
    [0xC2A8E813, 0x410062F6, 0x42810850],
    [0xC2A97C13, 0x410062F6, 0x42803C50],
    [0xC2A0B12E, 0x40EC23FB, 0x42762FFF],
    [0xC2A1452E, 0x40EC23FB, 0x427497FF],
    [0xC2A37FFD, 0x410062F6, 0x42888383],
    [0xC2A413FD, 0x410062F6, 0x4287B783],
    [0xC29B47C3, 0x40EC23FB, 0x4282923D],
    [0xC29BDBC3, 0x40EC23FB, 0x4281C63D],
    [0xC2AE502A, 0x410062F6, 0x42731A3A],
    [0xC2AEE42A, 0x410062F6, 0x4271823A],
    [0xC2A61A99, 0x40EC23FB, 0x42673B85],
    [0xC2A6AE99, 0x40EC23FB, 0x4265A385],
    [0xC2A17D2E, 0x40EE23FB, 0x427753FF],
    [0xC2A2112E, 0x40EE23FB, 0x4275BBFF],
    [0xC2994649, 0x40D9820C, 0x426B735E],
    [0xC299DA49, 0x40D9820C, 0x4269DB5E],
    [0xC29C13C3, 0x40EE23FB, 0x4283243D],
    [0xC29CA7C3, 0x40EE23FB, 0x4282583D],
    [0xC293D9EB, 0x40D9820C, 0x427A6391],
    [0xC2946DEB, 0x40D9820C, 0x4278CB91],
    [0xC2A6E699, 0x40EE23FB, 0x42685F85],
    [0xC2A77A99, 0x40EE23FB, 0x4266C785],
    [0xC29EB2A6, 0x40D9820C, 0x425C832C],
    [0xC29F46A6, 0x40D9820C, 0x425AEB2C],
    [0xC29A1149, 0x40DB720C, 0x426C995E],
    [0xC29AA549, 0x40DB720C, 0x426B015E],
    [0xC291DEEB, 0x40C807C0, 0x4260A68C],
    [0xC29272EB, 0x40C807C0, 0x425F0E8C],
    [0xC294A4EB, 0x40DB720C, 0x427B8991],
    [0xC29538EB, 0x40DB720C, 0x4279F191],
    [0xC28C6E5A, 0x40C807C0, 0x426F90A4],
    [0xC28D025A, 0x40C807C0, 0x426DF8A4],
    [0xC29F7DA6, 0x40DB720C, 0x425DA92C],
    [0xC2A011A6, 0x40DB720C, 0x425C112C],
    [0xC2974F7B, 0x40C807C0, 0x4251BC74],
    [0xC297E37B, 0x40C807C0, 0x42502474],
    [0xC292A8EB, 0x40C9D7C0, 0x4261CE8C],
    [0xC2933CEB, 0x40C9D7C0, 0x4260368C],
    [0xC28A77A0, 0x40B704B6, 0x4255D5AE],
    [0xC28B0BA0, 0x40B704B6, 0x42543DAE],
    [0xC28D385A, 0x40C9D7C0, 0x4270B8A4],
    [0xC28DCC5A, 0x40C9D7C0, 0x426F20A4],
    [0xC28505D0, 0x40B704B6, 0x4264BDF2],
    [0xC28599D0, 0x40B704B6, 0x426325F2],
    [0xC298197B, 0x40C9D7C0, 0x4252E474],
    [0xC298AD7B, 0x40C9D7C0, 0x42514C74],
    [0xC28FE971, 0x40B704B6, 0x4246ED6A],
    [0xC2907D71, 0x40B704B6, 0x4245556A],
    [0xC28B41A0, 0x40B8C4B6, 0x4256FDAE],
    [0xC28BD5A0, 0x40B8C4B6, 0x425565AE],
    [0xC2831056, 0x40A5F1AB, 0x424B04D0],
    [0xC283A456, 0x40A5F1AB, 0x42496CD0],
    [0xC285CFD0, 0x40B8C4B6, 0x4265E5F2],
    [0xC28663D0, 0x40B8C4B6, 0x42644DF2],
    [0xC27B3D0B, 0x40A5F1AB, 0x4259ED14],
    [0xC27C650B, 0x40A5F1AB, 0x42585514],
    [0xC290B371, 0x40B8C4B6, 0x4248156A],
    [0xC2914771, 0x40B8C4B6, 0x42467D6A],
    [0xC2888226, 0x40A5F1AB, 0x423C1C8D],
    [0xC2891626, 0x40A5F1AB, 0x423A848D],
    [0xC283DA56, 0x40A7B1AB, 0x424C2CD0],
    [0xC2846E56, 0x40A7B1AB, 0x424A94D0],
    [0xC2775218, 0x4094DE9F, 0x424033F1],
    [0xC2787A18, 0x4094DE9F, 0x423E9BF1],
    [0xC27CD10B, 0x40A7B1AB, 0x425B1514],
    [0xC27DF90B, 0x40A7B1AB, 0x42597D14],
    [0xC26C6E76, 0x4094DE9F, 0x424F1C34],
    [0xC26D9676, 0x4094DE9F, 0x424D8434],
    [0xC2894C26, 0x40A7B1AB, 0x423D448D],
    [0xC289E026, 0x40A7B1AB, 0x423BAC8D],
    [0xC2811ADD, 0x4094DE9F, 0x42314BAE],
    [0xC281AEDD, 0x4094DE9F, 0x422FB3AE],
    [0xC278E618, 0x40969E9F, 0x42415BF1],
    [0xC27A0E18, 0x40969E9F, 0x423FC3F1],
    [0xC2688385, 0x4083CB95, 0x42356312],
    [0xC269AB85, 0x4083CB95, 0x4233CB12],
    [0xC26E0276, 0x40969E9F, 0x42504434],
    [0xC26F2A76, 0x40969E9F, 0x424EAC34],
    [0xC25D9FE4, 0x4083CB95, 0x42444B55],
    [0xC25EC7E4, 0x4083CB95, 0x4242B355],
    [0xC281E4DD, 0x40969E9F, 0x423273AE],
    [0xC28278DD, 0x40969E9F, 0x4230DBAE],
    [0xC2736726, 0x4083CB95, 0x42267ACF],
    [0xC2748F26, 0x4083CB95, 0x4224E2CF],
];
pub const R598_MAT85_TRIS: [R598Tri; 42] = [
    R598Tri {
        k: 0,
        list_index: 1,
        depth: 32523,
        ins: [339, 337, 310, 308],
    },
    R598Tri {
        k: 1,
        list_index: 2,
        depth: 32509,
        ins: [340, 339, 308, 306],
    },
    R598Tri {
        k: 2,
        list_index: 3,
        depth: 32504,
        ins: [341, 340, 306, 286],
    },
    R598Tri {
        k: 3,
        list_index: 4,
        depth: 32499,
        ins: [342, 341, 286, 289],
    },
    R598Tri {
        k: 4,
        list_index: 5,
        depth: 32464,
        ins: [343, 342, 289, 291],
    },
    R598Tri {
        k: 5,
        list_index: 8,
        depth: 32506,
        ins: [333, 334, 337, 339],
    },
    R598Tri {
        k: 6,
        list_index: 9,
        depth: 32505,
        ins: [332, 333, 339, 340],
    },
    R598Tri {
        k: 7,
        list_index: 10,
        depth: 32505,
        ins: [326, 332, 340, 341],
    },
    R598Tri {
        k: 8,
        list_index: 11,
        depth: 32504,
        ins: [327, 326, 341, 342],
    },
    R598Tri {
        k: 9,
        list_index: 12,
        depth: 32477,
        ins: [328, 327, 342, 343],
    },
    R598Tri {
        k: 10,
        list_index: 15,
        depth: 32508,
        ins: [347, 345, 334, 333],
    },
    R598Tri {
        k: 11,
        list_index: 16,
        depth: 32505,
        ins: [348, 347, 333, 332],
    },
    R598Tri {
        k: 12,
        list_index: 17,
        depth: 32505,
        ins: [349, 348, 332, 326],
    },
    R598Tri {
        k: 13,
        list_index: 18,
        depth: 32504,
        ins: [350, 349, 326, 327],
    },
    R598Tri {
        k: 14,
        list_index: 19,
        depth: 32503,
        ins: [351, 350, 327, 328],
    },
    R598Tri {
        k: 15,
        list_index: 22,
        depth: 32539,
        ins: [307, 309, 345, 347],
    },
    R598Tri {
        k: 16,
        list_index: 23,
        depth: 32536,
        ins: [305, 307, 347, 348],
    },
    R598Tri {
        k: 17,
        list_index: 24,
        depth: 32535,
        ins: [287, 305, 348, 349],
    },
    R598Tri {
        k: 18,
        list_index: 25,
        depth: 32534,
        ins: [288, 287, 349, 350],
    },
    R598Tri {
        k: 19,
        list_index: 26,
        depth: 32532,
        ins: [290, 288, 350, 351],
    },
    R598Tri {
        k: 20,
        list_index: 29,
        depth: 32548,
        ins: [355, 353, 309, 307],
    },
    R598Tri {
        k: 21,
        list_index: 30,
        depth: 32547,
        ins: [356, 355, 307, 305],
    },
    R598Tri {
        k: 22,
        list_index: 31,
        depth: 32547,
        ins: [357, 356, 305, 287],
    },
    R598Tri {
        k: 23,
        list_index: 32,
        depth: 32546,
        ins: [358, 357, 287, 288],
    },
    R598Tri {
        k: 24,
        list_index: 33,
        depth: 32546,
        ins: [359, 358, 288, 290],
    },
    R598Tri {
        k: 25,
        list_index: 36,
        depth: 32548,
        ins: [315, 316, 353, 355],
    },
    R598Tri {
        k: 26,
        list_index: 37,
        depth: 32547,
        ins: [336, 315, 355, 356],
    },
    R598Tri {
        k: 27,
        list_index: 38,
        depth: 32547,
        ins: [330, 336, 356, 357],
    },
    R598Tri {
        k: 28,
        list_index: 39,
        depth: 32547,
        ins: [331, 330, 357, 358],
    },
    R598Tri {
        k: 29,
        list_index: 40,
        depth: 32588,
        ins: [296, 331, 358, 359],
    },
    R598Tri {
        k: 30,
        list_index: 43,
        depth: 32559,
        ins: [314, 319, 316, 315],
    },
    R598Tri {
        k: 31,
        list_index: 44,
        depth: 32547,
        ins: [313, 314, 315, 336],
    },
    R598Tri {
        k: 32,
        list_index: 45,
        depth: 32547,
        ins: [361, 313, 336, 330],
    },
    R598Tri {
        k: 33,
        list_index: 46,
        depth: 32547,
        ins: [294, 361, 330, 331],
    },
    R598Tri {
        k: 34,
        list_index: 47,
        depth: 32477,
        ins: [295, 294, 331, 296],
    },
    R598Tri {
        k: 35,
        list_index: 53,
        depth: 32532,
        ins: [280, 281, 320, 317],
    },
    R598Tri {
        k: 36,
        list_index: 54,
        depth: 32547,
        ins: [279, 280, 317, 313],
    },
    R598Tri {
        k: 37,
        list_index: 55,
        depth: 32547,
        ins: [271, 279, 313, 361],
    },
    R598Tri {
        k: 38,
        list_index: 56,
        depth: 32547,
        ins: [272, 271, 361, 294],
    },
    R598Tri {
        k: 39,
        list_index: 57,
        depth: 32547,
        ins: [273, 272, 294, 298],
    },
    R598Tri {
        k: 40,
        list_index: 58,
        depth: 204,
        ins: [274, 273, 298, 300],
    },
    R598Tri {
        k: 41,
        list_index: 59,
        depth: 32624,
        ins: [275, 274, 300, 301],
    },
];
pub const R598_MAT85_EXTRA_HANDLES: [i32; 8] = [134, 132, -1, -1, -1, -1, -1, -1];

pub const R598_MAT86_NV: usize = 253;
pub const R598_MAT86_VERTEX_BITS: [[u32; 3]; 253] = [
    [0xC23D7FCA, 0x40980EB9, 0x42716F2F],
    [0xC24C20EE, 0x40A915A0, 0x427C1B5E],
    [0xC22EBD7C, 0x408700AA, 0x4266A75F],
    [0xC22004CE, 0x406E7975, 0x425BEC81],
    [0xC2112287, 0x40532659, 0x42511CDB],
    [0xC201F79A, 0x4039022E, 0x424609D3],
    [0xC1E5D544, 0x4023610D, 0x423AD60A],
    [0xC1C7AA04, 0x400DE200, 0x422F999A],
    [0xC24BA9B4, 0x40F2C47C, 0x427BB74E],
    [0xC23D088E, 0x40E1BD7A, 0x42710B1F],
    [0xC22E4643, 0x40D0AF78, 0x42664350],
    [0xC21F8D95, 0x40C0EB89, 0x425B8872],
    [0xC210AB4E, 0x40B341FC, 0x4250B8CC],
    [0xC2018061, 0x40A62FE5, 0x4245A5C4],
    [0xC1E4E6D2, 0x409B5F55, 0x423A71FB],
    [0xC1C6BB92, 0x40909FCF, 0x422F358C],
    [0xC1E63372, 0x3F8BDC3D, 0x41BCAB86],
    [0xC1FC9AF2, 0x3F8BDC3D, 0x419F52AA],
    [0xC20981D3, 0x3F8B6A2F, 0x4181F8D8],
    [0xC20968C4, 0x3FDD0A2E, 0x4181C80F],
    [0xC20BB6F5, 0x3FDD7D11, 0x41777A80],
    [0xC21F02AA, 0x40A1A926, 0x410BD1A0],
    [0xC248F432, 0x410DF60F, 0xC0B52BB2],
    [0xC248B049, 0x4192659D, 0xC0B96A92],
    [0xC1CFCBF3, 0x3F8BDC3D, 0x41DA0462],
    [0xC1B963D6, 0x3F8B6A2F, 0x41F75EA6],
    [0xC18C95B8, 0x3F8B6A1C, 0x4219079D],
    [0xC18C596D, 0x3FDD0A2E, 0x4218F5E2],
    [0xC187BC6E, 0x3FDD7D11, 0x421BFB0E],
    [0xC0BBD7F6, 0x41225CAE, 0x42532C60],
    [0x4101B10F, 0x4144E45C, 0x428DD272],
    [0xC2694D85, 0x4083DEC8, 0x4235F712],
    [0xC22DF0D5, 0x40107892, 0x420AB23B],
    [0xC238E4F6, 0x40107892, 0x41F7AC25],
    [0xC2743126, 0x4083DEC8, 0x42270ECF],
    [0xC243D9B3, 0x40104BA4, 0x41D9F2E0],
    [0xC27F158D, 0x4083C269, 0x42182630],
    [0xC243B5CF, 0x40390248, 0x41D9B305],
    [0xC27EDAF7, 0x40980EB9, 0x4217F637],
    [0xC245F6D8, 0x40393BA7, 0x41D3947B],
    [0xC2808C3D, 0x40982B4A, 0x4214E45E],
    [0xC25D7519, 0x40B5CDC8, 0x4195824B],
    [0xC292E308, 0x40D3A1EB, 0x41C0A8C7],
    [0xC2853AA7, 0x41117557, 0x4022149B],
    [0xC2AEFEF0, 0x40F58712, 0x40B41573],
    [0xC28530E7, 0x418919F9, 0x4022A58D],
    [0xC2AF32C8, 0x41552952, 0x40B4AF92],
    [0xC235392B, 0x3FF55497, 0x41C42BFE],
    [0xC22A3255, 0x3FF5AE73, 0x41E1CA73],
    [0xC21B8501, 0x3FCA9642, 0x41CBEEFC],
    [0xC226A2CD, 0x3FCA243B, 0x41AE72F2],
    [0xC235392B, 0x3FF55497, 0x41C42BFE],
    [0xC22689B8, 0x400DE21A, 0x41AE4220],
    [0xC2351572, 0x40236127, 0x41C3EC5D],
    [0xC228D347, 0x400E1B8F, 0x41A83048],
    [0xC2351572, 0x40236127, 0x41C3EC5D],
    [0xC23D67F9, 0x40AD441C, 0x415CEB7D],
    [0xC2375A34, 0x40239A89, 0x41BDD358],
    [0xC267C1E1, 0x411875AA, 0xBF58B8A8],
    [0xC2375A34, 0x40239A89, 0x41BDD358],
    [0xC2677DF7, 0x4190F741, 0xBF7AAFA4],
    [0xC24DD3FF, 0x40B3EA6E, 0x4182CBC0],
    [0xC24DD3FF, 0x40B3EA6E, 0x4182CBC0],
    [0xC278A253, 0x41157DC3, 0x3F7FE880],
    [0xC278A253, 0x41157DC3, 0x3F7FE880],
    [0xC2785E6A, 0x418CE538, 0x3F5DF17C],
    [0xC2785E6A, 0x418CE538, 0x3F5DF17C],
    [0xC222FCB4, 0x40107892, 0x42198E63],
    [0xC25E69E4, 0x4083DEC8, 0x4244DF55],
    [0xC218084D, 0x40104BA4, 0x42286B45],
    [0xC2538626, 0x4083C269, 0x4253C872],
    [0xC202207F, 0x4010459B, 0x42462304],
    [0xC23DBF52, 0x4083C267, 0x42719862],
    [0xC201F79A, 0x4039022E, 0x424609D3],
    [0xC23D7FCA, 0x40980EB9, 0x42716F2F],
    [0xC1FF6C4E, 0x40393BA7, 0x424918C9],
    [0xC23B4198, 0x40982B4A, 0x4274808B],
    [0xC1A8BA04, 0x41091474, 0x42808C44],
    [0xC210816A, 0x40E11851, 0x42967A7E],
    [0xC0E2AE46, 0x412F969A, 0x42A4BE6D],
    [0xC1B1F76C, 0x40EE99B4, 0x42BADF29],
    [0xC24BAA12, 0x40460091, 0x422056AB],
    [0xC2568696, 0x40460091, 0x42116938],
    [0xC26163C0, 0x4045D3B7, 0x42027B52],
    [0xC261354B, 0x406E798F, 0x42025469],
    [0xC2637169, 0x406EB2DA, 0x41FE8314],
    [0xC2817648, 0x40CBB4E2, 0x41AEBA7E],
    [0xC2965A34, 0x4109FC75, 0x408D4FCA],
    [0xC296904A, 0x41703896, 0x408C76AC],
    [0xC21067CE, 0x3FCA9642, 0x41E96A10],
    [0xC240CD8E, 0x40460091, 0x422F441E],
    [0xC235F0D0, 0x4045D3B7, 0x423E3253],
    [0xC220383B, 0x4045CDB1, 0x425C0CA8],
    [0xC22004CE, 0x406E7975, 0x425BEC81],
    [0xC21DC828, 0x406EB2DA, 0x425EFEFC],
    [0xC1E719CC, 0x40E624CC, 0x428BEA8D],
    [0xC16C6B34, 0x410B97A6, 0x42AFFA3C],
    [0xC2054A9B, 0x3FCA9642, 0x42037292],
    [0xC1F45A38, 0x3FCA243B, 0x421230D2],
    [0xC1C7E64C, 0x3FCA242F, 0x422FAB51],
    [0xC1C7AA04, 0x400DE200, 0x422F999A],
    [0xC1C31656, 0x400E1B8F, 0x4232A24D],
    [0xC1561E10, 0x4126D8F3, 0x426A1C2D],
    [0x3F119268, 0x41518924, 0x429953CC],
    [0xC20222B5, 0x40DECA2B, 0x42913B16],
    [0xC1940007, 0x40FF0281, 0x42B566DC],
    [0xC22C7FBC, 0x40871D4F, 0x4269B90A],
    [0xC22EBD7C, 0x408700AA, 0x4266A75F],
    [0xC22EF876, 0x406564AA, 0x4266CD27],
    [0xC244BB5F, 0x40656AAC, 0x4248FA59],
    [0xC24F9D40, 0x40659776, 0x423A0FE1],
    [0xC25A7EEF, 0x40659776, 0x422B2632],
    [0xC265609D, 0x40659776, 0x421C3C83],
    [0xC27042FC, 0x40656AAC, 0x420D5267],
    [0xC2700CFE, 0x408700B7, 0x420D25DF],
    [0xC2724A21, 0x40871D4F, 0x420A13C0],
    [0xC28A2A04, 0x40D1D1C2, 0x41B7DB73],
    [0xC2A1F2A2, 0x40FFD2E5, 0x409B9F1A],
    [0xC2A1DCAD, 0x415E6AB8, 0x409C2507],
    [0xC1C86EB4, 0x40F448A5, 0x42865865],
    [0xC12F1384, 0x411B2213, 0x42AA66BF],
    [0xC20EE5A1, 0x40535FC1, 0x42542F25],
    [0xC2112287, 0x40532659, 0x42511CDB],
    [0xC21153D3, 0x402A76E7, 0x42513BA1],
    [0xC2270EF5, 0x402A7CEE, 0x42336328],
    [0xC231ECFD, 0x402AA9CB, 0x422475E2],
    [0xC23CCAC8, 0x402AA9CB, 0x4215895E],
    [0xC247A894, 0x402AA9CB, 0x42069CD9],
    [0xC2528703, 0x402A7CEE, 0x41EF5FC1],
    [0xC2525AB0, 0x40532673, 0x41EF14AF],
    [0xC2549714, 0x40535FC1, 0x41E8EF5A],
    [0xC2700F34, 0x40BB644E, 0x41A34D73],
    [0xC28E99FE, 0x41120457, 0x40640CA6],
    [0xC28E7960, 0x4180F4C6, 0x40681F66],
    [0xC1892BEB, 0x411D7EA8, 0x42755A5D],
    [0xC04B97EE, 0x4144ACFD, 0x429EEF62],
    [0xC1E14AEC, 0x40239A89, 0x423DE23D],
    [0xC1E5D544, 0x4023610D, 0x423AD60A],
    [0xC1E626C6, 0x3FF54C8D, 0x423AEF25],
    [0xC2091F63, 0x3FF55497, 0x421D5234],
    [0xC21425E4, 0x3FF5AE73, 0x420E82BB],
    [0xC21F2C1D, 0x3FF5AE73, 0x41FF67F4],
    [0xC1186AFE, 0x4128FA7B, 0x425E5674],
    [0x408FB5D8, 0x414C21B8, 0x4293575D],
    [0xC1A50A86, 0x3FFCDA1D, 0x42272AB2],
    [0xC1A9A784, 0x3FFC6734, 0x42242584],
    [0xC1A9E3D0, 0x3FAAC728, 0x4224373E],
    [0xC1D6B1EC, 0x3FAAC735, 0x4206DEF5],
    [0xC1ED1A09, 0x3FAB3943, 0x41F063A7],
    [0xC201C0C4, 0x3FAB3943, 0x41D30ACB],
    [0xC20CF484, 0x3FAB3943, 0x41B5B1F0],
    [0xC21828DD, 0x3FAAC735, 0x4198581D],
    [0xC2180FCE, 0x3FFC6734, 0x41982753],
    [0xC21A5E00, 0x3FFCDA1D, 0x41921C87],
    [0xC22DCF41, 0x40AD1169, 0x413902D7],
    [0xC2599E15, 0x4114F394, 0xC062F2FC],
    [0xC2595A2C, 0x41925C04, 0xC06B70BC],
    [0xC26A1785, 0x40858B95, 0x42368B12],
    [0xC26B3F85, 0x40858B95, 0x4234F312],
    [0xC259B4EF, 0x40657110, 0x422A9232],
    [0xC25ADCEF, 0x40657110, 0x4228FA32],
    [0xC25F33E4, 0x40858B95, 0x42457355],
    [0xC2605BE4, 0x40858B95, 0x4243DB55],
    [0xC24ED340, 0x40657110, 0x42397BE1],
    [0xC24FFB40, 0x40657110, 0x4237E3E1],
    [0xC274FB26, 0x40858B95, 0x4227A2CF],
    [0xC2762326, 0x40858B95, 0x42260ACF],
    [0xC264969D, 0x40657110, 0x421BA883],
    [0xC265BE9D, 0x40657110, 0x421A1083],
    [0xC25B4AEF, 0x4068D110, 0x422BBA32],
    [0xC25C72EF, 0x4068D110, 0x422A2232],
    [0xC24ADE12, 0x4045FA2B, 0x421FC2AB],
    [0xC24C0612, 0x4045FA2B, 0x421E2AAB],
    [0xC2506940, 0x4068D110, 0x423AA3E1],
    [0xC2519140, 0x4068D110, 0x42390BE1],
    [0xC240018E, 0x4045FA2B, 0x422EB01E],
    [0xC241298E, 0x4045FA2B, 0x422D181E],
    [0xC2662C9D, 0x4068D110, 0x421CD083],
    [0xC267549D, 0x4068D110, 0x421B3883],
    [0xC255BA96, 0x4045FA2B, 0x4210D538],
    [0xC256E296, 0x4045FA2B, 0x420F3D38],
    [0xC24C7612, 0x4048FA2B, 0x4220EAAB],
    [0xC24D9E12, 0x4048FA2B, 0x421F52AB],
    [0xC23BFEC8, 0x402AE365, 0x4214F55E],
    [0xC23D26C8, 0x402AE365, 0x42135D5E],
    [0xC241998E, 0x4048FA2B, 0x422FD81E],
    [0xC242C18E, 0x4048FA2B, 0x422E401E],
    [0xC23120FD, 0x402AE365, 0x4223E1E2],
    [0xC23248FD, 0x402AE365, 0x422249E2],
    [0xC2575296, 0x4048FA2B, 0x4211FD38],
    [0xC2587A96, 0x4048FA2B, 0x42106538],
    [0xC246DC94, 0x402AE365, 0x420608D9],
    [0xC2480494, 0x402AE365, 0x420470D9],
    [0xC23D96C8, 0x402DA365, 0x42161D5E],
    [0xC23EBEC8, 0x402DA365, 0x4214855E],
    [0xC22D24D5, 0x4010B22C, 0x420A1E3B],
    [0xC22E50D5, 0x4010B22C, 0x4208863B],
    [0xC232B8FD, 0x402DA365, 0x422509E2],
    [0xC233E0FD, 0x402DA365, 0x422371E2],
    [0xC22230B4, 0x4010B22C, 0x4218FA63],
    [0xC2235CB4, 0x4010B22C, 0x42176263],
    [0xC2487494, 0x402DA365, 0x420730D9],
    [0xC2499C94, 0x402DA365, 0x420598D9],
    [0xC23818F6, 0x4010B22C, 0x41F68425],
    [0xC23944F6, 0x4010B22C, 0x41F35425],
    [0xC22EBAD5, 0x4013322C, 0x420B483B],
    [0xC22FE6D5, 0x4013322C, 0x4209B03B],
    [0xC21E621D, 0x3FF6A1A6, 0x41FE3BF4],
    [0xC21F8E1D, 0x3FF6A1A6, 0x41FB13F4],
    [0xC223C6B4, 0x4013322C, 0x421A2463],
    [0xC224F2B4, 0x4013322C, 0x42188C63],
    [0xC2135BE4, 0x3FF6A1A6, 0x420DECBB],
    [0xC21487E4, 0x3FF6A1A6, 0x420C58BB],
    [0xC239AEF6, 0x4013322C, 0x41F8D825],
    [0xC23ADAF6, 0x4013322C, 0x41F5A825],
    [0xC2296855, 0x3FF6A1A6, 0x41E09E73],
    [0xC22A9455, 0x3FF6A1A6, 0x41DD7673],
    [0xC21FF61D, 0x3FFB21A6, 0x420049FA],
    [0xC221221D, 0x3FFB21A6, 0x41FD6BF4],
    [0xC20F9DCE, 0x3FCB8975, 0x41E83E10],
    [0xC210CDCE, 0x3FCB8975, 0x41E51610],
    [0xC214EFE4, 0x3FFB21A6, 0x420F18BB],
    [0xC2161BE4, 0x3FFB21A6, 0x420D84BB],
    [0xC204809B, 0x3FCB8975, 0x4202DC92],
    [0xC205B09B, 0x3FCB8975, 0x42014892],
    [0xC22AFC55, 0x3FFB21A6, 0x41E2F673],
    [0xC22C2855, 0x3FFB21A6, 0x41DFCE73],
    [0xC21ABB01, 0x3FCB8975, 0x41CAC2FC],
    [0xC21BEB01, 0x3FCB8975, 0x41C79AFC],
    [0xC2112FCE, 0x3FCF4975, 0x41EA9A10],
    [0xC2125FCE, 0x3FCF4975, 0x41E77210],
    [0xC200F8C4, 0x3FACEC76, 0x41D1DACB],
    [0xC2022CC4, 0x3FACEC76, 0x41CEBACB],
    [0xC206129B, 0x3FCF4975, 0x42040A92],
    [0xC207429B, 0x3FCF4975, 0x42027692],
    [0xC1EB8A09, 0x3FACEC76, 0x41EF33A7],
    [0xC1EDF209, 0x3FACEC76, 0x41EC13A7],
    [0xC21C4D01, 0x3FCF4975, 0x41CD1EFC],
    [0xC21D7D01, 0x3FCF4975, 0x41C9F6FC],
    [0xC20C2C84, 0x3FACEC76, 0x41B481F0],
    [0xC20D6084, 0x3FACEC76, 0x41B161F0],
    [0xC20288C4, 0x3FAFEC76, 0x41D43ACB],
    [0xC203BCC4, 0x3FAFEC76, 0x41D11ACB],
    [0xC1E4A372, 0x3F8D8F70, 0x41BB7B86],
    [0xC1E70B72, 0x3F8D8F70, 0x41B85B86],
    [0xC1EEAA09, 0x3FAFEC76, 0x41F193A7],
    [0xC1F11209, 0x3FAFEC76, 0x41EE73A7],
    [0xC1CE3BF3, 0x3F8D8F70, 0x41D8D462],
    [0xC1D0A3F3, 0x3F8D8F70, 0x41D5B462],
    [0xC20DBC84, 0x3FAFEC76, 0x41B6E1F0],
    [0xC20EF084, 0x3FAFEC76, 0x41B3C1F0],
    [0xC1FB0AF2, 0x3F8D8F70, 0x419E22AA],
    [0xC1FD72F2, 0x3F8D8F70, 0x419B02AA],
];
pub const R598_MAT86_TRIS: [R598Tri; 40] = [
    R598Tri {
        k: 0,
        list_index: 4,
        depth: 32546,
        ins: [109, 108, 72, 70],
    },
    R598Tri {
        k: 1,
        list_index: 5,
        depth: 32547,
        ins: [110, 109, 70, 68],
    },
    R598Tri {
        k: 2,
        list_index: 6,
        depth: 32547,
        ins: [111, 110, 68, 31],
    },
    R598Tri {
        k: 3,
        list_index: 7,
        depth: 32547,
        ins: [112, 111, 31, 34],
    },
    R598Tri {
        k: 4,
        list_index: 8,
        depth: 32548,
        ins: [113, 112, 34, 36],
    },
    R598Tri {
        k: 5,
        list_index: 18,
        depth: 32576,
        ins: [91, 92, 108, 109],
    },
    R598Tri {
        k: 6,
        list_index: 19,
        depth: 32578,
        ins: [90, 91, 109, 110],
    },
    R598Tri {
        k: 7,
        list_index: 20,
        depth: 32579,
        ins: [81, 90, 110, 111],
    },
    R598Tri {
        k: 8,
        list_index: 21,
        depth: 32579,
        ins: [82, 81, 111, 112],
    },
    R598Tri {
        k: 9,
        list_index: 22,
        depth: 32580,
        ins: [83, 82, 112, 113],
    },
    R598Tri {
        k: 10,
        list_index: 32,
        depth: 32626,
        ins: [124, 123, 92, 91],
    },
    R598Tri {
        k: 11,
        list_index: 33,
        depth: 32626,
        ins: [125, 124, 91, 90],
    },
    R598Tri {
        k: 12,
        list_index: 34,
        depth: 32626,
        ins: [126, 125, 90, 81],
    },
    R598Tri {
        k: 13,
        list_index: 35,
        depth: 32626,
        ins: [127, 126, 81, 82],
    },
    R598Tri {
        k: 14,
        list_index: 36,
        depth: 32626,
        ins: [128, 127, 82, 83],
    },
    R598Tri {
        k: 15,
        list_index: 46,
        depth: 32643,
        ins: [69, 71, 123, 124],
    },
    R598Tri {
        k: 16,
        list_index: 47,
        depth: 32639,
        ins: [67, 69, 124, 125],
    },
    R598Tri {
        k: 17,
        list_index: 48,
        depth: 32637,
        ins: [32, 67, 125, 126],
    },
    R598Tri {
        k: 18,
        list_index: 49,
        depth: 32636,
        ins: [33, 32, 126, 127],
    },
    R598Tri {
        k: 19,
        list_index: 50,
        depth: 32634,
        ins: [35, 33, 127, 128],
    },
    R598Tri {
        k: 20,
        list_index: 60,
        depth: 32682,
        ins: [139, 138, 71, 69],
    },
    R598Tri {
        k: 21,
        list_index: 61,
        depth: 32679,
        ins: [140, 139, 69, 67],
    },
    R598Tri {
        k: 22,
        list_index: 62,
        depth: 32679,
        ins: [141, 140, 67, 32],
    },
    R598Tri {
        k: 23,
        list_index: 63,
        depth: 32678,
        ins: [48, 141, 32, 33],
    },
    R598Tri {
        k: 24,
        list_index: 64,
        depth: 32677,
        ins: [47, 48, 33, 35],
    },
    R598Tri {
        k: 25,
        list_index: 74,
        depth: 32683,
        ins: [98, 99, 138, 139],
    },
    R598Tri {
        k: 26,
        list_index: 75,
        depth: 32680,
        ins: [97, 98, 139, 140],
    },
    R598Tri {
        k: 27,
        list_index: 76,
        depth: 32679,
        ins: [89, 97, 140, 141],
    },
    R598Tri {
        k: 28,
        list_index: 77,
        depth: 32678,
        ins: [49, 89, 141, 48],
    },
    R598Tri {
        k: 29,
        list_index: 78,
        depth: 32677,
        ins: [50, 49, 48, 51],
    },
    R598Tri {
        k: 30,
        list_index: 88,
        depth: 32722,
        ins: [147, 146, 99, 98],
    },
    R598Tri {
        k: 31,
        list_index: 89,
        depth: 32721,
        ins: [148, 147, 98, 97],
    },
    R598Tri {
        k: 32,
        list_index: 90,
        depth: 32720,
        ins: [149, 148, 97, 89],
    },
    R598Tri {
        k: 33,
        list_index: 91,
        depth: 32720,
        ins: [150, 149, 89, 49],
    },
    R598Tri {
        k: 34,
        list_index: 92,
        depth: 32719,
        ins: [151, 150, 49, 50],
    },
    R598Tri {
        k: 35,
        list_index: 102,
        depth: 32720,
        ins: [25, 26, 146, 147],
    },
    R598Tri {
        k: 36,
        list_index: 103,
        depth: 32720,
        ins: [24, 25, 147, 148],
    },
    R598Tri {
        k: 37,
        list_index: 104,
        depth: 32720,
        ins: [16, 24, 148, 149],
    },
    R598Tri {
        k: 38,
        list_index: 105,
        depth: 32720,
        ins: [17, 16, 149, 150],
    },
    R598Tri {
        k: 39,
        list_index: 106,
        depth: 32720,
        ins: [18, 17, 150, 151],
    },
];
pub const R598_MAT86_EXTRA_HANDLES: [i32; 8] = [135, 133, -1, -1, -1, -1, -1, -1];

#[derive(Clone, Copy, Debug)]
pub struct R598CallCase {
    pub seq: u32,
    pub material: u16,
    pub nv: usize,
    pub v77: [u32; 9],
    pub origin: [u32; 3],
    pub a17: u32,
    pub a19: u32,
    pub uv_bits: &'static [u32],
    pub flags: &'static [u8],
    pub visible: &'static [[u16; 4]],
    pub quad_vertices: &'static [[u32; 8]],
    pub quads: &'static [R598CapturedQuad],
}

pub const R598_CALL146_UV_BITS: [u32; 916] = [
    0x408359D2, 0xC06C7C78, 0x4086DC9D, 0xC097A835, 0x408359D2, 0xC06C7C78, 0x4082F8F9, 0xC02B60CD,
    0x406F5307, 0xC0710546, 0x406F4282, 0xC06CA42A, 0x406E929F, 0xC0344FAE, 0x406E8991, 0xC02FEF73,
    0x40729A8F, 0xC098054A, 0x406F4282, 0xC06CA42A, 0x406E8039, 0xC02B6E4D, 0x4086DC96, 0xC097A834,
    0x40729A8D, 0xC0980546, 0xC11D0B2A, 0xC0720734, 0xC11BD6D3, 0xC09BC038, 0xC11D0B2A, 0xC0720734,
    0xC11D4351, 0xC02D2D76, 0xC1172A29, 0xC0766176, 0xC1172D7F, 0xC071DF74, 0xC11761DA, 0xC036228A,
    0xC1176530, 0xC031A16A, 0xC115A3B1, 0xC09C08BF, 0xC1172D7F, 0xC071DF74, 0xC1176889, 0xC02D2045,
    0xC11DA40D, 0xC09CEAAA, 0xC11687EC, 0xC09C9C66, 0xBFA46FBB, 0xBFDC37F0, 0xC072786E, 0xBFDCCD14,
    0x3FA388DB, 0xBFDBA24E, 0x3FA34459, 0xBFB87E02, 0x3F23F167, 0xBFB8A6D7, 0x3FA33B4C, 0xBFB406B1,
    0x3F23DF17, 0xBFB42ADB, 0x3F248980, 0xBFDBE1E8, 0x3FA384BE, 0xBFD729EA, 0x3F247206, 0xBFD75240,
    0xBFA4BBC0, 0xBFB8F528, 0xBFF60788, 0xBFB91490, 0xBFA4C4C2, 0xBFB47DF5, 0xBFF61082, 0xBFB4A21F,
    0xBFF5BB60, 0xBFDC5FCA, 0xBFA47B17, 0xBFD7B180, 0xBFF5C6E4, 0xBFD7D9CC, 0xC08D783F, 0xBFDD12AE,
    0xC08DA7A4, 0xBFD893D0, 0xC072A978, 0xBFD86B82, 0xC08D8B56, 0xBFB9B731, 0xC08DBA17, 0xBFB54BAC,
    0xC072CE48, 0xBFB5277E, 0xC07270E8, 0xBFB99A8A, 0xC0C93A4C, 0xBFDD6BA2, 0xC0DD7654, 0xBFDDB13C,
    0xC0DDA5B5, 0xBFD93268, 0xC0C952C6, 0xBFD90A12, 0xC0DD896E, 0xBFBA45A2, 0xC0DDB82F, 0xBFB5DA1D,
    0xC0C96542, 0xBFB5B5F6, 0xC0C93690, 0xBFBA28F0, 0xC1178D16, 0xBFDE4EDE, 0xC10D744D, 0xBFBAA771,
    0xC117969F, 0xBFBAE758, 0xC10D756C, 0xBFB62FE7, 0xC117998E, 0xBFB66B39, 0xC10D6AB8, 0xBFDE1FA2,
    0xC10D6C2C, 0xBFD99482, 0xC117904B, 0xBFD9D3EA, 0x40714AD2, 0xBFDAC51E, 0x4048D2C4, 0xBFDB0A96,
    0x404873FF, 0xBFD68BB4, 0x407119DF, 0xBFD6636E, 0x4048ACDA, 0xBFB7DFF9, 0x40484F58, 0xBFB37473,
    0x4070F538, 0xBFB35049, 0x407152A2, 0xBFB7C33F, 0x406DE51A, 0xBFE47C3C, 0x406E8991, 0xC02FEF73,
    0x406DF02B, 0xBFED3B12, 0x406E929F, 0xC0344FAE, 0x406D5997, 0xBF54B958, 0x406D5CC0, 0xBF65332A,
    0x406D31D6, 0x3D83E350, 0x406D3271, 0x3F840F22, 0x406D31EE, 0x3E020C42, 0x406D328D, 0x3F8C1384,
    0x406DD9C9, 0xBFDB7B7A, 0x406E8039, 0xC02B6E4D, 0x406D31EE, 0x3E440918, 0x406D3297, 0x3F945452,
    0x3F21CAD0, 0xBF4F794C, 0x3F23F201, 0xBFE2586A, 0x3F248980, 0xBFDBE1E8, 0x3F212E6B, 0x3E1EE67A,
    0x3F212EA6, 0x3E4FBCB6, 0xBFA4BB8D, 0xBFE2AE68, 0xBFA46FBB, 0xBFDC37F0, 0xBFA5CF41, 0xBF4FED74,
    0xBFA61DA0, 0x3E1E54A0, 0xBFA61D82, 0x3E4F2ADC, 0xC0729E64, 0xBFE34392, 0xC072786E, 0xBFDCCD14,
    0xC0732854, 0xBF50DFE0, 0xC0734F88, 0x3E1BCA0E, 0xC0734F78, 0x3E4CA04A, 0xC0C94D41, 0xBFE3E21A,
    0xC0C93A4C, 0xBFDD6BA2, 0xC0C99246, 0xBF51E528, 0xC0C9A5EB, 0x3E18F3AA, 0xC0C9A5E3, 0x3E49C9E6,
    0xC1033E48, 0xBFE45B62, 0xC10334A2, 0xBFDDF01C, 0xC10360CC, 0xBF52B9FC, 0xC1036AA1, 0x3E1648E0,
    0xC1036A9F, 0x3E471F46, 0xC117AD6D, 0xBF57F32C, 0xC1178A42, 0xBFE7509C, 0xC1178D16, 0xBFDE4EDE,
    0xC117B77E, 0x3E03280E, 0xC117B780, 0x3E4522F4, 0x406DE51A, 0xBFE47C3C, 0x406DDBF8, 0xBFDB4BB2,
    0x406D5997, 0xBF54B958, 0x406D31EE, 0x3E020C42, 0x406D3246, 0x3E465A40, 0x402152A0, 0xBFE1B352,
    0x40214CB9, 0xBFDB1460, 0x4020C97A, 0xBF4F496C, 0x4020A2C5, 0x3E195CE0, 0x4020A2CE, 0x3E4A32FC,
    0x3F23F201, 0xBFE2586A, 0x3F248980, 0xBFDBE1E8, 0x3F21CAD0, 0xBF4F794C, 0x3F212E6B, 0x3E1EE67A,
    0x3F212EA6, 0x3E4FBCB6, 0xC1178A42, 0xBFE7509C, 0xC1176530, 0xC031A16A, 0xC1178766, 0xBFF0516C,
    0xC11761DA, 0xC036228A, 0xC117AD6D, 0xBF57F32C, 0xC117ACA1, 0xBF68E7DE, 0xC117B785, 0x3D825A04,
    0xC117B754, 0x3F843E3B, 0xC117B77E, 0x3E03280E, 0xC117B74D, 0x3F8C7EF4, 0xC1178D16, 0xBFDE4EDE,
    0xC1176889, 0xC02D2045, 0xC117B780, 0x3E4522F4, 0xC117B74C, 0x3F94BFE0, 0x408251B4, 0x4003DD9C,
    0x4084A0B2, 0x4039DE05, 0x408251B4, 0x4003DD9C, 0x4082575A, 0x3F9455A8, 0x406D319D, 0x3FFFB6D7,
    0x406D31A3, 0x4003DD42, 0x406D3271, 0x3F840F22, 0x406D328D, 0x3F8C1384, 0x406D2CB1, 0x4039DE5F,
    0x406D31A3, 0x4003DD42, 0x406D3297, 0x3F945452, 0x4082CA38, 0x4039E357, 0x406D2C0C, 0x4039DE5C,
    0xC11D9326, 0x400420E0, 0xC11E8422, 0x403BE12E, 0xC11D9326, 0x400420E0, 0xC11D965C, 0x3F94C154,
    0xC117B6B2, 0x40000076, 0xC117B6AC, 0x4004206E, 0xC117B754, 0x3F843E3B, 0xC117B74D, 0x3F8C7EF4,
    0xC117B990, 0x403BA49A, 0xC117B6AC, 0x4004206E, 0xC117B74C, 0x3F94BFE0, 0xC11E8422, 0x403BE12E,
    0xC117B990, 0x403BA49A, 0x41BBE6E3, 0x403DC895, 0x41497383, 0x403DCA82, 0x4084A0B2, 0x4039DE05,
    0x41BBE6C8, 0x4003DA32, 0x4149734E, 0x4003DC10, 0x408251B4, 0x4003DD9C, 0x41BBE6AF, 0x3F944E42,
    0x4149731F, 0x3F94503F, 0x4082575A, 0x3F9455A8, 0x41BBE69A, 0x3E4B0038, 0x414972F3, 0x3E47D264,
    0x408253C4, 0x3E444176, 0x41BBEB02, 0xBF3D1CD0, 0x41497BF0, 0xBF409DC6, 0x4082660C, 0xBF43A1D2,
    0x41BBFB31, 0xBFD66A84, 0x41499C88, 0xBFD91E0A, 0x4082A7AE, 0xBFDB6076, 0x41BC0E92, 0xC02892C2,
    0x4149C372, 0xC02A2587, 0x4082F8F9, 0xC02B60CD, 0x41BC245E, 0xC0644262, 0x4149F377, 0xC068E07C,
    0x408359D2, 0xC06C7C78, 0x41BC8216, 0xC08FE0D8, 0x414AB6CF, 0xC093972A, 0x4086DC9D, 0xC097A835,
    0x41497383, 0x403DCA82, 0x4082CA38, 0x4039E357, 0x414AB6CF, 0xC093972A, 0x4086DC96, 0xC097A834,
    0xC1EA1BCE, 0x403DE6A3, 0xC192EEAE, 0x403DE4B5, 0xC11E8422, 0x403BE12E, 0xC1EA1BE8, 0x40042430,
    0xC192EEC7, 0x40042250, 0xC11D9326, 0x400420E0, 0xC1EA1C02, 0x3F94C650, 0xC192EEDF, 0x3F94C15E,
    0xC11D965C, 0x3F94C154, 0xC1EA1C1A, 0x3E40A73E, 0xC192EEF8, 0x3E43C770, 0xC11D94DB, 0x3E452432,
    0xC1EA174E, 0xBF4D0C1C, 0xC192EA46, 0xBF498D64, 0xC11D8B97, 0xBF4718D4, 0xC1EA068B, 0xBFE30D1A,
    0xC192D9A0, 0xBFE059D6, 0xC11D6A75, 0xBFDE634A, 0xC1E9F2D1, 0xC02FF743, 0xC192C5F6, 0xC02E6684,
    0xC11D4351, 0xC02D2D76, 0xC1E9D2D4, 0xC07A3A14, 0xC192A82C, 0xC075A012, 0xC11D0B2A, 0xC0720734,
    0xC1E9612B, 0xC0A1E9FC, 0xC1923A7B, 0xC09E33A9, 0xC11BD6D3, 0xC09BC038, 0xC192EEAE, 0x403DE4B5,
    0xC11E8422, 0x403BE12E, 0xC1923A7B, 0xC09E33A9, 0xC11DA40D, 0xC09CEAAA, 0x42201F65, 0x4040754B,
    0x41BBE6E3, 0x403DC895, 0x42201F58, 0x400686DA, 0x41BBE6C8, 0x4003DA32, 0x42201F4B, 0x3F99A5CE,
    0x41BBE6AF, 0x3F944E42, 0x42201F41, 0x3E727EF6, 0x41BBE69A, 0x3E4B0038, 0x42202180, 0xBF35F2A2,
    0x41BBEB02, 0xBF3D1CD0, 0x422029A6, 0xBFD3C878, 0x41BBFB31, 0xBFD66A84, 0x42203360, 0xC0277ABD,
    0x41BC0E92, 0xC02892C2, 0x42203F62, 0xC06635B2, 0x41BC245E, 0xC0644262, 0x42207038, 0xC09241C1,
    0x41BC8216, 0xC08FE0D8, 0xC1E9612B, 0xC0A1E9FC, 0xC257C6F2, 0xC08A90BB, 0xC1E9D2D4, 0xC07A3A14,
    0xC258A521, 0xC052F2FE, 0xC1E9F2D1, 0xC02FF743, 0xC259837A, 0xC010C39E, 0xC1EA068B, 0xBFE30D1A,
    0xC2598563, 0xBFA518D6, 0xC1EA174E, 0xBF4D0C1C, 0xC2598677, 0xBE9FC784, 0xC1EA1C1A, 0x3E40A73E,
    0xC2599091, 0x3F2787B3, 0xC1EA1C02, 0x3F94C650, 0xC25998D2, 0x3FD01868, 0xC1EA1BE8, 0x40042430,
    0xC258C61E, 0x4026B900, 0xC1EA1BCE, 0x403DE6A3, 0xC2581C42, 0x4064FC0D, 0xBF30BB10, 0x4077C2D1,
    0x3FC0F86C, 0x4077C271, 0x406D2CE0, 0x4077C0AD, 0x406D4CC0, 0x4078BFD6, 0x408520EA, 0x4078C12C,
    0x413CA1F4, 0x407D6D90, 0x41B6AD7F, 0x407729D2, 0x41B6D8EE, 0x4075E8E3, 0xC038D9BE, 0x4077C331,
    0xC0A2C53C, 0x4077C22E, 0xC117B6B9, 0x4077C2ED, 0xC117BEBB, 0x4078C214, 0xC11EFC04, 0x4078C394,
    0xC192EE90, 0x407CE459, 0xC1EA1BAD, 0x4081A87A, 0xBF27F8AE, 0xC0770B26, 0xBF30C88A, 0x3B65D200,
    0x3FC0F1B9, 0x3B871A00, 0x3FC551A4, 0xC0761D88, 0x406D31D0, 0x39BC7000, 0x406F61E7, 0xC075658E,
    0x406D31D6, 0x3D83E350, 0x406F5307, 0xC0710546, 0x3FC0F6B5, 0x4039E01A, 0x406D2C03, 0x4039DE50,
    0x406D3337, 0x3FF7B46A, 0x406D319D, 0x3FFFB6D7, 0x406D2C03, 0x4039DE50, 0x406D2CB1, 0x4039DE5F,
    0x406D2C0C, 0x4039DE5C, 0x4082CA38, 0x4039E357, 0x41497383, 0x403DCA82, 0x41BBE6E3, 0x403DC895,
    0x41BC2939, 0x403F9018, 0xC038DD2B, 0x3B3D8580, 0xC036A523, 0xC077F8C2, 0xC0A2C6EC, 0x3B0F9C80,
    0xC0A1A8E3, 0xC078E7F2, 0xC117B788, 0x3A7BB400, 0xC1172687, 0xC07AC31E, 0xC117B785, 0x3D825A04,
    0xC1172A29, 0xC0766176, 0xC038DAA3, 0x4039E0DF, 0xC0A2C5AE, 0x4039DFE1, 0xC0A2C61C, 0x3FF7FB09,
    0xC117B71D, 0x3FF7FDEA, 0xC0A2C5AE, 0x4039DFE1, 0xC117B6B2, 0x40000076, 0xC117B98F, 0x403BA497,
    0xC117B98F, 0x403BA497, 0xC117B990, 0x403BA49A, 0xC117B990, 0x403BA49A, 0xC11E8422, 0x403BE12E,
    0xC192EEAE, 0x403DE4B5, 0xC1EA1BCE, 0x403DE6A3, 0xBF2D9FDE, 0xBFF6E0D6, 0x3FC28564, 0xBFF6556C,
    0x406DFB87, 0xBFF62B7A, 0x406DF02B, 0xBFED3B12, 0xBF30C200, 0x3FF7FC4A, 0x3FC0F4EB, 0x3FF7FB8F,
    0xC03812A7, 0xBFF76C44, 0xC0A26176, 0xBFF7FAB6, 0xC11784A3, 0xBFF91192, 0xC1178766, 0xBFF0516C,
    0xC038DB80, 0x3FF7FD06, 0xC1175D7B, 0xC03A82C2, 0xC11761DA, 0xC036228A, 0xC0A2134A, 0xC039E137,
    0xC0377660, 0xC0398EE9, 0xBF2B2F72, 0xC0393E1E, 0x3FC3BD60, 0xC038ED58, 0x406E976D, 0xC038BB37,
    0x406E929F, 0xC0344FAE, 0xC117ABDF, 0xBF7962A0, 0xC117ACA1, 0xBF68E7DE, 0xC0A2AFC3, 0xBF77F98C,
    0xC038AEED, 0xBF773F58, 0xBF301048, 0xBF768AE0, 0x3FC14D72, 0xBF75D65A, 0x406D5FF0, 0xBF7609AC,
    0x406D5CC0, 0xBF65332A, 0xC117B754, 0x3F786F86, 0xC117B754, 0x3F843E3B, 0xC0A2C683, 0x3F786CA6,
    0xC038DC52, 0x3F7870AA, 0xBF30C558, 0x3F786F3E, 0x3FC0F35E, 0x3F786DBA, 0x406D3263, 0x3F77BBFB,
    0x406D3271, 0x3F840F22, 0xBF30BE92, 0x4039E07C, 0xBF27AEAE, 0xC07A59C0, 0xBED72178, 0xC07A4166,
    0xBF2B7974, 0xC035EF85, 0xBEDEEC16, 0xC035EA08, 0xC03692A3, 0xC07B475C, 0xC0278B27, 0xC07B2F02,
    0xC03788E1, 0xC0364050, 0xC0288806, 0xC0363AD3, 0x3FC576A4, 0xC0796C22, 0x3FE3859E, 0xC07953C8,
    0x3FC39860, 0xC0359EBF, 0x3FE19A14, 0xC0359943, 0xBF2AE572, 0xC03C8CB7, 0xBEDDC414, 0xC03C873A,
    0xBF2DE9DE, 0xBFF043A4, 0xBEE3CCEC, 0xBFF038AA, 0xC03763E0, 0xC03CDD82, 0xC0286306, 0xC03CD805,
    0xC0382527, 0xBFF0CF12, 0xC029244D, 0xBFF0C418, 0x3FC3E260, 0xC03C3BF1, 0x3FE1E414, 0xC03C3674,
    0x3FC26064, 0xBFEFB83A, 0x3FE06218, 0xBFEFAD40, 0xBF2D55DE, 0xBFFD7E08, 0xBEE2A4EA, 0xBFFD730E,
    0xBF305A48, 0xBF69507C, 0xBEE8ADC0, 0xBF693A8A, 0xC0380027, 0xBFFE0976, 0xC028FF4D, 0xBFFDFE7C,
    0xC038C16D, 0xBF6A04F4, 0xC029C093, 0xBF69EF00, 0x3FC2AA64, 0xBFFCF29E, 0x3FE0AC19, 0xBFFCE7A4,
    0x3FC12872, 0xBF689BF6, 0x3FDF2A26, 0xBF688604, 0xBF301B76, 0xBF81DFB1, 0xBEE8301C, 0xBF81D4B8,
    0xBF30BD5C, 0x3D61A550, 0xBEE973E8, 0x3D630478, 0xC038B1B8, 0xBF8239ED, 0xC029B0DE, 0xBF822EF4,
    0xC038DA5F, 0x3D5F2088, 0xC029D985, 0x3D607FB0, 0x3FC147DB, 0xBF81856F, 0x3FDF498F, 0xBF817A75,
    0x3FC0F750, 0x3D642B78, 0x3FDEF904, 0x3D658AA0, 0xBF30D3B8, 0xBD44EB10, 0xBEE9A0A0, 0xBD438BF0,
    0xBF30BA2A, 0x3F82D1E0, 0xBEE96D82, 0x3F82DCDA, 0xC038DFF6, 0xBD476FE0, 0xC029DF1C, 0xBD4610C0,
    0xC038D986, 0x3F82D297, 0xC029D8AC, 0x3F82DD90, 0x3FC0EC22, 0xBD4264F0, 0x3FDEEDD6, 0xBD4105D0,
    0x3FC0F8F5, 0x3F82D11F, 0x3FDEFAA9, 0x3F82DC18, 0xBF30D086, 0x3F6B3ABA, 0xBEE99A3A, 0x3F6B50AC,
    0xBF30B6D2, 0x3FFE968B, 0xBEE966D4, 0x3FFEA184, 0xC038DF1D, 0x3F6B3C27, 0xC029DE43, 0x3F6B521A,
    0xC038D8B5, 0x3FFE9747, 0xC029D7DB, 0x3FFEA240, 0x3FC0EDC7, 0x3F6B3938, 0x3FDEEF7B, 0x3F6B4F2A,
    0x3FC0FA82, 0x3FFE95D1, 0x3FDEFC36, 0x3FFEA0CA, 0xBF30CD2E, 0x3FF16208, 0xBEE9938C, 0x3FF16D01,
    0xBF30B364, 0x403D2D9D, 0xBEE95FF6, 0x403D331A, 0xC038DE4C, 0x3FF162C4, 0xC029DD72, 0x3FF16DBD,
    0xC038D7D7, 0x403D2E00, 0xC029D6FD, 0x403D337C, 0x3FC0EF54, 0x3FF1614E, 0x3FDEF108, 0x3FF16C47,
    0x3FC0FC4C, 0x403D2D3A, 0x3FDEFE00, 0x403D32B7, 0xBF30C9C0, 0x4036935B, 0xBEE98CAE, 0x403698D8,
    0xBF30AFE2, 0x407B0FF2, 0xBEE958F4, 0x407B156E, 0xC038DD6E, 0x403693BE, 0xC029DC94, 0x4036993B,
    0xC038D6F3, 0x407B1052, 0xC029D619, 0x407B15CE, 0x3FC0F11E, 0x403692F9, 0x3FDEF2D2, 0x40369875,
    0x3FC0FE03, 0x407B0F92, 0x3FDEFFB8, 0x407B150E,
];
pub const R598_CALL146_FLAGS: [u8; 458] = [
    6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 6, 6, 2, 6,
    2, 2, 6, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3,
    3, 3, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 4, 12, 4, 12, 6, 6, 4, 12, 2, 2, 2, 0, 0, 3, 3,
    3, 1, 1, 3, 3, 3, 1, 1, 3, 3, 3, 1, 1, 3, 3, 3, 1, 1, 3, 3, 3, 1, 1, 6, 6, 6, 4, 4, 6, 6, 6, 4,
    4, 2, 2, 2, 0, 0, 3, 3, 3, 3, 3, 3, 1, 9, 1, 9, 3, 3, 1, 9, 12, 12, 12, 12, 12, 12, 12, 12, 12,
    12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 12, 4,
    4, 4, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 12, 12, 6, 6, 9, 9, 9, 9, 9, 9, 9, 9, 9, 1,
    1, 1, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 9, 9, 3, 3, 12, 12, 12, 12, 12, 12, 4, 4, 6,
    6, 6, 6, 6, 6, 6, 6, 6, 6, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 1, 1, 9, 9, 9, 9, 9, 9, 9, 12, 12, 12,
    12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 3, 1, 4, 6, 4, 6, 4, 6, 12, 12, 12, 12, 12, 12, 12, 12,
    12, 12, 12, 1, 3, 1, 3, 1, 3, 1, 3, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 3, 6, 6, 6, 9, 12,
    3, 3, 3, 3, 9, 3, 3, 3, 3, 3, 6, 6, 6, 3, 3, 3, 3, 3, 6, 6, 6, 1, 9, 1, 1, 1, 4, 4, 12, 9, 3,
    3, 3, 3, 3, 3, 3, 3, 6, 6, 6, 6, 3, 3, 3, 3, 3, 3, 3, 3, 6, 6, 6, 6, 3, 3, 3, 3, 3, 3, 3, 3, 6,
    6, 6, 6, 3, 3, 1, 1, 3, 3, 1, 1, 6, 6, 4, 4, 3, 3, 9, 9, 3, 3, 9, 9, 6, 6, 12, 12, 1, 1, 9, 9,
    1, 1, 9, 9, 4, 4, 12, 12, 9, 9, 9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 9, 12,
    12, 12, 12,
];
pub const R598_CALL146_VISIBLE: [[u16; 4]; 3] = [
    [288, 287, 349, 350],
    [358, 357, 287, 288],
    [331, 330, 357, 358],
];
pub const R598_CALL146_QUAD_VERTICES: [[u32; 8]; 12] = [
    [
        0x450A1E7B, 0x44707D87, 0x3F73A30A, 0x3D45CF64, 0x6FFFFFFF, 0x409B3800, 0x3FC0F1B9,
        0x3B871A00,
    ],
    [
        0x44EE264B, 0x446FA621, 0x3F72A22E, 0x3D55DD1A, 0x6FFFFFFF, 0x409ACE00, 0xBF30C88A,
        0x3B65D200,
    ],
    [
        0x45002AFD, 0x447D9900, 0x3F6EC86A, 0x3D89BCB0, 0x6FFFFFFF, 0x409B4F00, 0xBF301048,
        0xBF768AE0,
    ],
    [
        0x45174876, 0x447D46E3, 0x3F706BC8, 0x3D79437F, 0x6FFFFFFF, 0x40A25A00, 0x3FC14D72,
        0xBF75D65A,
    ],
    [
        0x450178E6, 0x4467D8B4, 0x3F75C139, 0x3D23EC71, 0x6FFFFFFF, 0x40D94B00, 0x3FC0F35E,
        0x3F786DBA,
    ],
    [
        0x44E2A918, 0x44669341, 0x3F751394, 0x3D2EC6C7, 0x6FFFFFFF, 0x410E9F00, 0xBF30C558,
        0x3F786F3E,
    ],
    [
        0x44EE264B, 0x446FA621, 0x3F72A22E, 0x3D55DD1A, 0x6FFFFFFF, 0x410C0400, 0xBF30C88A,
        0x3B65D200,
    ],
    [
        0x450A1E7B, 0x44707D87, 0x3F73A30A, 0x3D45CF64, 0x6FFFFFFF, 0x412ED700, 0x3FC0F1B9,
        0x3B871A00,
    ],
    [
        0x44F6B3E5, 0x4461B92C, 0x3F774106, 0x3D0BEFA3, 0x6FFFFFFF, 0x409B3800, 0x3FC0F4EB,
        0x3FF7FB8F,
    ],
    [
        0x44DAB8E2, 0x44604E45, 0x3F76C3B1, 0x3D13C4E9, 0x6FFFFFFF, 0x410C2D00, 0xBF30C200,
        0x3FF7FC4A,
    ],
    [
        0x44E2A918, 0x44669341, 0x3F751394, 0x3D2EC6C7, 0x6FFFFFFF, 0x409C3E00, 0xBF30C558,
        0x3F786F3E,
    ],
    [
        0x450178E6, 0x4467D8B4, 0x3F75C139, 0x3D23EC71, 0x6FFFFFFF, 0x410CB000, 0x3FC0F35E,
        0x3F786DBA,
    ],
];
pub const R598_CALL146_QUADS: [R598CapturedQuad; 3] = [
    R598CapturedQuad {
        v59: 4160,
        desc: 4288,
        next: 4480,
        ptrs_from_v59: [32, 0, 96, 64],
        d24: 0x008AA360,
    },
    R598CapturedQuad {
        v59: 4352,
        desc: 4480,
        next: 4672,
        ptrs_from_v59: [32, 0, 96, 64],
        d24: 0x008AA360,
    },
    R598CapturedQuad {
        v59: 4544,
        desc: 4672,
        next: -1,
        ptrs_from_v59: [32, 0, 96, 64],
        d24: 0x008AA360,
    },
];

pub const R598_CALL148_UV_BITS: [u32; 506] = [
    0xC117BEBB, 0x4078C214, 0xC117B990, 0x403BA49A, 0xC117BEA9, 0x409B3878, 0xC117C7B0, 0x40B9F5E6,
    0xC117DF7D, 0x40D900B2, 0xC117E143, 0x40F8B18E, 0xC1178EFE, 0x410C2D19, 0xC1173923, 0x411C0B9F,
    0xC117A59A, 0x403DB0B8, 0xC117AAC7, 0x407ACE38, 0xC117AAB3, 0x409C3E85, 0xC117B3BA, 0x40BAFBF3,
    0xC117CB87, 0x40DA06BF, 0xC117CD4D, 0x40F9B79B, 0xC1177B08, 0x410CB01F, 0xC117252F, 0x411C8EA5,
    0xBF10ECF6, 0x413A15BA, 0x3FD0CF5B, 0x4139C145, 0x40751042, 0x41396CA4, 0x407535BD, 0x413989DA,
    0x4089149A, 0x413978A1, 0x41039FCB, 0x4139B80C, 0x4185AE0B, 0x4139CEAD, 0x4185F063, 0x413A408E,
    0xC030DE24, 0x413A6A2F, 0xC09EC363, 0x413ABE80, 0xC115B1C8, 0x413B6767, 0xC115B861, 0x413B84C4,
    0xC11CF53C, 0x413B9650, 0xC191DE10, 0x413E5CD1, 0xC1E903D2, 0x414062A8, 0xBF30BB10, 0x4077C2D1,
    0xBF32F5F2, 0x40F7D648, 0x3FBFDA59, 0x40F7B390, 0x3FC0F86C, 0x4077C271, 0x406C9D81, 0x40F7907D,
    0x406D2CE0, 0x4077C0AD, 0x406CC0A7, 0x40F7E12D, 0x406D4CC0, 0x4078BFD6, 0x4084DADA, 0x40F7DA7A,
    0x408520EA, 0x4078C12C, 0x410C9101, 0x40F6BB02, 0x413CA1F4, 0x407D6D90, 0x41914547, 0x40F9BB51,
    0x41B6AD7F, 0x407729D2, 0x4191335B, 0x40F9CCE0, 0x41B6D8EE, 0x4075E8E3, 0x406DDF96, 0x410B2AB3,
    0x3FC260D0, 0x410B4F3D, 0x3FC4F096, 0x411ABF88, 0x406F24C7, 0x411A82C9, 0x406DDF96, 0x410B2AB3,
    0x406F4A40, 0x411AA006, 0x406E02CB, 0x410B52DF, 0x40861F46, 0x411A93B5, 0x406E02CB, 0x410B52DF,
    0x41069679, 0x411AEB55, 0x40857BCC, 0x410B4B9C, 0x41882BEA, 0x411B3C2F, 0x40857BCC, 0x410B4B9C,
    0x41886E42, 0x411BAE11, 0x410965F6, 0x410AAB99, 0x410965F6, 0x410AAB99, 0x418BF912, 0x410C0FB4,
    0x418BF912, 0x410C0FB4, 0x418C3B6A, 0x410C8196, 0x418C3B6A, 0x410C8196, 0xC0396822, 0x40F7F900,
    0xC038D9BE, 0x4077C331, 0xC0A30C3E, 0x40F81B5F, 0xC0A2C53C, 0x4077C22E, 0xC117DA10, 0x40F860C2,
    0xC117B6B9, 0x4077C2ED, 0xC117E143, 0x40F8B18E, 0xC117BEBB, 0x4078C214, 0xC11F1E84, 0x40F8B920,
    0xC11EFC04, 0x4078C394, 0xC192FBFE, 0x40FC0E1A, 0xC192EE90, 0x407CE459, 0xC1EA242D, 0x41002CB9,
    0xC1EA1BAD, 0x4081A87A, 0xBF31464E, 0x40B9CAFE, 0x3FC0B2B4, 0x40B9D9A9, 0x406D09F5, 0x40B9E7E4,
    0x406D2894, 0x40BA4DED, 0x40850ED8, 0x40BA5183, 0x41234449, 0x40B72022, 0x419EB73B, 0x40C3911A,
    0x419F08E1, 0x40C318B7, 0xBF28BA32, 0x411AFC1D, 0xC038FC81, 0x40B9BC53, 0xC0A2D68E, 0x40B9AD35,
    0xC117BF5D, 0x40B98FD3, 0xC117C7B0, 0x40B9F5E6, 0xC11F04F6, 0x40B9F36D, 0xC192F37C, 0x40BAED77,
    0xC1EA22AD, 0x40C00F11, 0xC036D564, 0x411B38B1, 0xC0A1C0F9, 0x411B751E, 0xC1173285, 0x411BEE45,
    0xC1173923, 0x411C0B9F, 0xC11E762F, 0x411C183D, 0xC192A0A7, 0x411E7985, 0xC1E9C6A6, 0x4120649C,
    0xC192EEB8, 0x409C793B, 0xC1EA1C83, 0x40A0F6B6, 0xC11EFBEB, 0x409B384E, 0xC117BEA9, 0x409B3878,
    0xC117B683, 0x409AC280, 0xC0A2C4CC, 0x409ACA52, 0xC038D8E7, 0x409ACEB7, 0xBF30B7AC, 0x409AD298,
    0x3FC0FA18, 0x409AD67A, 0x406D2DBE, 0x409AD9D8, 0x406D4D16, 0x409B4FBD, 0x40852114, 0x409B5131,
    0x412FCD06, 0x409ADDD8, 0x41AA5E62, 0x40A22F6D, 0x41AA38D6, 0x40A25A9A, 0xC192FF06, 0x40DAE99A,
    0xC1EA2C60, 0x40E00E5E, 0xC11F1CBF, 0x40D8FEC1, 0xC117DF7D, 0x40D900B2, 0xC117D770, 0x40D89EE5,
    0xC0A306B0, 0x40D8B6F4, 0xC0395CB7, 0x40D8C361, 0xBF32C72C, 0x40D8CF61, 0x3FBFF258, 0x40D8DB61,
    0x406CA9C6, 0x40D8E6F5, 0x406CC986, 0x40D948B7, 0x4084DF4C, 0x40D94BBA, 0x4116DBC4, 0x40D68493,
    0x4198A15D, 0x40DC15CD, 0x41984A96, 0x40DC2DD3, 0xC192D0F6, 0x410E9F04, 0xC1E9F9CC, 0x41109797,
    0xC11ECC2E, 0x410C34CB, 0xC1178EFE, 0x410C2D19, 0xC11787D2, 0x410C04D6, 0xC0A268E1, 0x410BBC25,
    0xC0382292, 0x410B97F4, 0xBF2DE444, 0x410B7398, 0xC1923D17, 0x412ED7BC, 0xC1E961C5, 0x41310A64,
    0xC11DB3A6, 0x412C097F, 0xC11676C9, 0x412BF7F5, 0xC116702D, 0x412BDA98, 0xC0A04034, 0x412B31B2,
    0xC033D7CE, 0x412ADD60, 0xBF1CD38C, 0x412A88EB, 0x3FCADC0A, 0x412A3475, 0x40721695, 0x4129DFD5,
    0x40723C16, 0x4129FD0C, 0x408797C6, 0x4129EBD2, 0x4102DF78, 0x412A0363, 0x41888874, 0x412A3E23,
    0x4188CACC, 0x412AB004, 0xBF30C63E, 0x407475B0, 0xBEE985AC, 0x40747B2D, 0xBF30AC7E, 0x409C7928,
    0xBEE9522C, 0x409C7BE7, 0xC038DC8A, 0x40747610, 0xC029DBB0, 0x40747B8D, 0xC038D61B, 0x409C7547,
    0xC029D541, 0x409C7806, 0x3FC0F2D5, 0x40747550, 0x3FDEF489, 0x40747ACD, 0x3FC0FFAF, 0x409C7D0B,
    0x3FDF0164, 0x409C7FC9, 0xBF309EE6, 0x4099294E, 0xBEE936FA, 0x40992C0C, 0xBF315F14, 0x40BB7448,
    0xBEEAB758, 0x40BB7706, 0xC038D2B5, 0x4099256D, 0xC029D1DB, 0x4099282B, 0xC03902B2, 0x40BB659D,
    0xC02A01D8, 0x40BB685B, 0x3FC1067C, 0x40992D30, 0x3FDF0830, 0x40992FEE, 0x3FC0A650, 0x40BB82F3,
    0x3FDEA804, 0x40BB85B1, 0xBF312D86, 0x40B821B4, 0xBEEA543E, 0x40B82472, 0xBF32DFF2, 0x40DA78AB,
    0xBEEDB912, 0x40DA7B6A, 0xC038F64F, 0x40B81308, 0xC029F575, 0x40B815C7, 0xC03962E9, 0x40DA6CAC,
    0xC02A620F, 0x40DA6F6A, 0x3FC0BF17, 0x40B8305F, 0x3FDEC0CB, 0x40B8331D, 0x3FBFE5F5, 0x40DA84AB,
    0x3FDDE7A9, 0x40DA8769, 0xBF32AE64, 0x40D72617, 0xBEED55F8, 0x40D728D5, 0xBF330EB8, 0x40F97F92,
    0xBEED86CE, 0x40F97CDD, 0xC0395685, 0x40D71A17, 0xC02A55AB, 0x40D71CD6, 0xC0396E54, 0x40F9A24B,
    0xC02A5B80, 0x40F99F95, 0x3FBFFEBC, 0x40D73217, 0x3FDE0070, 0x40D734D5, 0x3FBFCDF6, 0x40F95CDA,
    0x3FDDF39E, 0x40F95A25, 0xBF33325A, 0x40F62DBA, 0xBEEDCE10, 0x40F62B05, 0xBF2DA7DC, 0x410C47DF,
    0xBEE37DFC, 0x410C4487, 0xC039773C, 0x40F65072, 0xC02A6468, 0x40F64DBD, 0xC0381378, 0x410C6C3B,
    0xC0291940, 0x410C68E2, 0x3FBFBC25, 0x40F60B02, 0x3FDDE1CE, 0x40F6084D, 0x3FC27F04, 0x410C2384,
    0x3FE07373, 0x410C202C, 0xBF2E20AC, 0x410A9F51, 0xBEE46F9C, 0x410A9BF9, 0xBF287DCA, 0x411BD064,
    0xBED89A06, 0x411BCA52, 0xC03831AC, 0x410AC3AD, 0xC0293774, 0x410AC054, 0xC036C64A, 0x411C0CF8,
    0xC027BA19, 0x411C06E6, 0x3FC2429C, 0x410A7AF6, 0x3FE0370B, 0x410A779E, 0x3FC50ECA, 0x411B93CF,
    0x3FE3272E, 0x411B8DBD, 0xBF294BC8, 0x411A2834, 0xBEDA3602, 0x411A2222, 0xBF1C41F6, 0x412B5CD4,
    0xBEC05772, 0x412B520B, 0xC036F9CA, 0x411A64C8, 0xC027ED98, 0x411A5EB6, 0xC033B369, 0x412BB149,
    0xC024ADD9, 0x412BA680, 0x3FC4A7CB, 0x4119EB9F, 0x3FE2C02F, 0x4119E58D, 0x3FCB24D6, 0x412B085E,
    0x3FE92FF4, 0x412AFD95, 0xBF1D6522, 0x4129B502, 0xBEC29DCA, 0x4129AA39, 0xBF105B60, 0x413AE9A3,
    0xBEA88A48, 0x413ADEDA, 0xC033FC34, 0x412A0977, 0xC024F6A4, 0x4129FEAE, 0xC030B9BF, 0x413B3E18,
    0xC021B430, 0x413B334F, 0x3FCA933F, 0x4129608C, 0x3FE89E5E, 0x412955C3, 0x3FD11826, 0x413A952E,
    0x3FEF2344, 0x413A8A65,
];
pub const R598_CALL148_FLAGS: [u8; 253] = [
    9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 9,
    9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12,
    12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9,
    9, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9,
    9, 9, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9,
    9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 9, 12,
    12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 9,
    9, 9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 9, 9, 9, 9, 9, 9,
    9, 9, 12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 9, 12, 12,
    12, 12,
];
pub const R598_CALL148_VISIBLE: [[u16; 4]; 0] = [];
pub const R598_CALL148_QUAD_VERTICES: [[u32; 8]; 0] = [];
pub const R598_CALL148_QUADS: [R598CapturedQuad; 0] = [];

pub const R598_CALL150_UV_BITS: [u32; 442] = [
    0xBF27F8AE, 0xC0770B26, 0x3FC551A4, 0xC0761D88, 0x406F61E7, 0xC075658E, 0x406F5307, 0xC0710546,
    0xC036A523, 0xC077F8C2, 0xC0A1A8E3, 0xC078E7F2, 0xC1172687, 0xC07AC31E, 0xC1172A29, 0xC0766176,
    0x3E87002C, 0xC1390420, 0xBECE1D8A, 0xC0F7091C, 0x3FE578FD, 0xC0F5844A, 0x401C894B, 0xC13769C7,
    0x407F4286, 0xC0F4002E, 0x40942BB7, 0xC135C357, 0x407F4604, 0xC0F37288, 0x40941D24, 0xC1357F47,
    0x408E1921, 0xC0F321B4, 0x40A28260, 0xC13524D5, 0x4148B615, 0xC0E7456D, 0x41483E49, 0xC12EC0E7,
    0x41B9DD5C, 0xC0DC89F8, 0x41AF2243, 0xC123A513, 0x3FCBF98C, 0xC099A81C, 0x40729A8D, 0xC0980546,
    0x4075FD79, 0xC0B7CB3F, 0x40760DE4, 0xC0B73D72, 0x40729A8D, 0xC0980546, 0x4089806D, 0xC0B71536,
    0x40729A8D, 0xC0980546, 0x414D0C74, 0xC0B0BFDB, 0x40729A8F, 0xC098054A, 0x41BE42DF, 0xC0ACEB20,
    0x4086DC96, 0xC097A834, 0x414AB6CF, 0xC093972A, 0x41BC8216, 0xC08FE0D8, 0xC02643D8, 0xC0F88DF2,
    0xBFF592AA, 0xC13A9E78, 0xC09964CC, 0xC0FA1396, 0xC0834B62, 0xC13C45A6, 0xC112F119, 0xC0FD1D30,
    0xC1078CF3, 0xC13FC992, 0xC113002C, 0xC0FC903A, 0xC107A415, 0xC13F8648, 0xC11A3B44, 0xC0FCDF7C,
    0xC10ED61D, 0xC13FE0AC, 0xC190C6B6, 0xC0F9CC30, 0xC189B636, 0xC143AF85, 0xC1E751AF, 0xC0FE59D6,
    0xC1E183B4, 0xC14B3523, 0xC033445C, 0xC09B2776, 0xC09FF551, 0xC09BE7C4, 0xC09E4825, 0xC0BAC9FF,
    0xC11572FA, 0xC0BC496F, 0xC09FF551, 0xC09BE7C4, 0xC1157ED6, 0xC0BBBBE0, 0xC116CC54, 0xC09CC8A9,
    0xC11CBB9A, 0xC0BBE28F, 0xC116CC54, 0xC09CC8A9, 0xC192DEB0, 0xC0B92279, 0xC11687EC, 0xC09C9C66,
    0xC1E7CA41, 0xC0B83FEC, 0xC115A3B1, 0xC09C08BF, 0xC11DA40D, 0xC09CEAAA, 0xC1923A7B, 0xC09E33A9,
    0xC1E9612B, 0xC0A1E9FC, 0xBE0E33EC, 0xC11A51F5, 0x40035D06, 0xC1192893, 0x4087D259, 0xC117FBA7,
    0x4087CCDC, 0xC117B5B2, 0x40963C7C, 0xC1177654, 0x41450DF4, 0xC11284D6, 0x41B420B1, 0xC10E5AA5,
    0xBF0D25E8, 0xC0B94A05, 0x3FD2AE3B, 0xC0B88A57, 0xC0152380, 0xC11B7B55, 0xC090B55D, 0xC11CA906,
    0xC10E78EC, 0xC11F14D5, 0xC10E8BA3, 0xC11ECF68, 0xC115C370, 0xC11F0E3B, 0xC18F4161, 0xC1205325,
    0xC1E562A1, 0xC1251641, 0xC02FEA11, 0xC0BA09B3, 0xC18D07FD, 0xC1316F1A, 0xC1E3E8A6, 0xC13A4388,
    0xC11291E5, 0xC12F66C9, 0xC10B5C7D, 0xC12F1B29, 0xC10B4724, 0xC12F5F64, 0xC08A80BA, 0xC12C7180,
    0xC008EBC4, 0xC12B0B73, 0x3D467248, 0xC129ADA9, 0x400F1F56, 0xC1284FDF, 0x408D9ACF, 0xC126EA95,
    0x408D8FDE, 0xC126A5B0, 0x409BFB0E, 0xC12659C4, 0x414777D4, 0xC121612A, 0x41B08B80, 0xC119169E,
    0xC1909427, 0xC10E61AA, 0xC1E72FFE, 0xC11292D7, 0xC11848FF, 0xC10E9DB0, 0xC1110F13, 0xC10E6C5E,
    0xC110FE9A, 0xC10EB281, 0xC0959769, 0xC10CCDF0, 0xC01EBFC9, 0xC10BDD9C, 0xBE92AFC6, 0xC10AEEC8,
    0x3FF427B0, 0xC109FFF4, 0x408341AC, 0xC1091069, 0x408340A5, 0xC108C9D7, 0x4091B44C, 0xC10897CB,
    0x4145DFB4, 0xC102E8AC, 0x41B79C9B, 0xC0F9BF8C, 0xC192BBBB, 0xC0D75F4E, 0xC1E90516, 0xC0D70AA9,
    0xC11BD9E3, 0xC0DC178E, 0xC1149DAE, 0xC0DBE04E, 0xC11491D7, 0xC0DC6DBA, 0xC09C9068, 0xC0DA4D4D,
    0xC02C8525, 0xC0D93C73, 0xBEFF78FC, 0xC0D82C3B, 0x3FD94DCC, 0xC0D71C03, 0x407942A3, 0xC0D60C64,
    0x40795319, 0xC0D57E89, 0x408B21E6, 0xC0D545B4, 0x414A1D29, 0xC0CDB9DE, 0x41BC63FB, 0xC0C376E2,
    0xBF1A8F44, 0xC09A67CA, 0x3E8D1C26, 0xC139D5FF, 0x3F022B9E, 0xC139A8B6, 0x3D159278, 0xC128DBCA,
    0x3E8A4822, 0xC128B5F2, 0xBFF40BAC, 0xC13B7057, 0xBFD63CE6, 0xC13B430F, 0xC009AF43, 0xC12A3994,
    0xBFF57912, 0xC12A13BC, 0x401D4CCA, 0xC1383BA6, 0x402C342D, 0xC1380E5E, 0x400E5BD7, 0xC1277E00,
    0x401D4E92, 0xC1275828, 0x3D6EEB98, 0xC12A8029, 0x3E957347, 0xC12A5A51, 0xBE185240, 0xC1197F75,
    0x3DAF1DC8, 0xC119610E, 0xC00849DF, 0xC12BDDF3, 0xBFF2AE48, 0xC12BB81C, 0xC015C565, 0xC11AA8D5,
    0xC006C753, 0xC11A8A6E, 0x400FC13C, 0xC129225F, 0x401EB3F6, 0xC128FC87, 0x4002BB20, 0xC1185613,
    0x4011B933, 0xC11837AC, 0xBE062F38, 0xC11B2516, 0x3DD363D8, 0xC11B06AF, 0xBE96B220, 0xC10A1BA7,
    0xBD77B510, 0xC10A01F7, 0xC014A335, 0xC11C4E75, 0xC005A523, 0xC11C300F, 0xC01F4015, 0xC10B0A7B,
    0xC01048A5, 0xC10AF0CC, 0x4003DD51, 0xC119FBB4, 0x4012DB64, 0xC119DD4D, 0x3FF32719, 0xC1092CD3,
    0x40088AFC, 0xC1091323, 0xBE8F57C8, 0xC10BC18B, 0xBD3CE260, 0xC10BA7DB, 0xBED17588, 0xC0F56396,
    0xBE325470, 0xC0F535AA, 0xC01E54CA, 0xC10CB05F, 0xC00F5D5A, 0xC10C96AF, 0xC026AED8, 0xC0F6E86C,
    0xC017A56E, 0xC0F6BA80, 0x3FF4FDAF, 0xC10AD2B7, 0x40097647, 0xC10AB907, 0x3FE4A2FE, 0xC0F3DEC4,
    0x40015AE9, 0xC0F3B0D8, 0xBECB6FEA, 0xC0F8ADE6, 0xBE264934, 0xC0F87FFA, 0xBF01134E, 0xC0D68772,
    0xBE898090, 0xC0D66868, 0xC025EE24, 0xC0FA32BC, 0xC016E4BA, 0xC0FA04D0, 0xC02CDAD9, 0xC0D797A9,
    0xC01DC617, 0xC0D7789F, 0x3FE62466, 0xC0F72912, 0x40021B9D, 0xC0F6FB26, 0x3FD8A263, 0xC0D5773A,
    0x3FF6CBE7, 0xC0D55830, 0xBEFDD82C, 0xC0D9D246, 0xBE85321E, 0xC0D9B33C, 0xBF0DF650, 0xC0B7A3FA,
    0xBEA37BA8, 0xC0B78E5E, 0xC02C510B, 0xC0DAE27E, 0xC01D3C49, 0xC0DAC374, 0xC0301E2C, 0xC0B863A8,
    0xC021100C, 0xC0B84E0C, 0x3FD9B600, 0xC0D8C20E, 0x3FF7DF83, 0xC0D8A304, 0x3FD24606, 0xC0B6E44C,
    0x3FF06245, 0xC0B6CEB0, 0xBF0C5580, 0xC0BAF010, 0xBEA03A06, 0xC0BADA74, 0xBF1B5FAE, 0xC098C1BF,
    0xBEBE4E60, 0xC098AC23, 0xC02FB5F7, 0xC0BBAFBE, 0xC020A7D8, 0xC0BB9A22, 0xC0337876, 0xC099816B,
    0xC0246A57, 0xC0996BCF, 0x3FD3166F, 0xC0BA3062, 0x3FF132AD, 0xC0BA1AC6, 0x3FCB9158, 0xC0980211,
    0x3FE9AD97, 0xC097EC75, 0xBF19BEDC, 0xC09C0DD5, 0xBEBB0CC0, 0xC09BF839, 0xBF28C916, 0xC073BF10,
    0xBED95648, 0xC073A6B6, 0xC0331042, 0xC09CCD81, 0xC0240223, 0xC09CB7E5, 0xC036D93D, 0xC074ACAE,
    0xC027D1C1, 0xC0749454, 0x3FCC61C1, 0xC09B4E27, 0x3FEA7DFF, 0xC09B388B, 0x3FC4E970, 0xC072D172,
    0x3FE2F869, 0xC072B918,
];
pub const R598_CALL150_FLAGS: [u8; 221] = [
    3, 6, 6, 6, 3, 3, 3, 3, 2, 3, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6,
    6, 6, 6, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3,
    3, 3, 6, 6, 6, 6, 6, 6, 3, 6, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 6, 6, 6, 6, 6, 6,
    3, 3, 3, 3, 3, 3, 3, 3, 6, 6, 6, 6, 6, 6, 3, 3, 3, 3, 3, 3, 3, 3, 6, 6, 6, 6, 6, 6, 3, 2, 2, 2,
    2, 3, 3, 3, 3, 6, 6, 6, 6, 2, 2, 3, 2, 3, 3, 3, 3, 6, 6, 6, 6, 3, 2, 3, 3, 3, 3, 3, 3, 6, 6, 6,
    6, 3, 3, 3, 3, 3, 3, 3, 3, 6, 6, 6, 6, 3, 3, 3, 3, 3, 3, 3, 3, 6, 6, 6, 6, 3, 3, 3, 3, 3, 3, 3,
    3, 6, 6, 6, 6, 3, 3, 3, 3, 3, 3, 3, 3, 6, 6, 6, 6, 3, 3, 3, 3, 3, 3, 3, 3, 6, 6, 6, 6,
];
pub const R598_CALL150_VISIBLE: [[u16; 4]; 0] = [];
pub const R598_CALL150_QUAD_VERTICES: [[u32; 8]; 0] = [];
pub const R598_CALL150_QUADS: [R598CapturedQuad; 0] = [];

pub const R598_CALL170_UV_BITS: [u32; 916] = [
    0x40C5E928, 0xBF5608C8, 0x40C8F237, 0xBFF3C7C8, 0x40C5E928, 0xBF5608C8, 0x40C5DB7C, 0x3E519E4A,
    0x40BABB75, 0xBF68676A, 0x40BAB8DF, 0xBF567B80, 0x40BAA915, 0x3D8046D0, 0x40BAAA0D, 0x3E07C460,
    0x40BBFFE2, 0xBFF52916, 0x40BAB8DF, 0xBF567B80, 0x40BAAB0B, 0x3E51802A, 0x40C8F230, 0xBFF3C7C2,
    0x40BBFFE1, 0xBFF52908, 0xC0E34B5F, 0xBF65A184, 0xC0E152CA, 0xC0007DDA, 0xC0E34B5F, 0xBF65A184,
    0xC0E36343, 0x3E507EAE, 0xC0D81787, 0xBF77A118, 0xC0D81871, 0xBF652E96, 0xC0D8341C, 0x3D748260,
    0xC0D83509, 0x3E06DC1C, 0xC0D57D95, 0xC0011EDB, 0xC0D81871, 0xBF652E96, 0xC0D835FA, 0x3E5097F8,
    0xC0E4C61C, 0xC002DCD2, 0xC0D732AD, 0xC0024B28, 0x3F87912B, 0x3F98EE6A, 0xBFAA5DAC, 0x3F98F8E6,
    0x40605044, 0x3F98E0A2, 0x40605A16, 0x3FBCD45A, 0x40398D57, 0x3FBCD3F0, 0x40605B2C, 0x3FC16608,
    0x40398E66, 0x3FC16A65, 0x40398703, 0x3F98C8EA, 0x406053B6, 0x3F9D7367, 0x403986EE, 0x3F9D7380,
    0x3F879DEE, 0x3FBD0154, 0x3EE81195, 0x3FBD0A8F, 0x3F87A023, 0x3FC192E4, 0x3EE81A5B, 0x3FC19740,
    0x3EE7DEC1, 0x3F98EF01, 0x3F879146, 0x3F9D8F91, 0x3EE7DE94, 0x3F9D8FB4, 0xBFF7A012, 0x3F98DADF,
    0xBFF84A28, 0x3F9D74A2, 0xBFAAB0AE, 0x3F9D7482, 0xBFF79368, 0x3FBD0710, 0xBFF83B38, 0x3FC18D06,
    0xBFAAA1A0, 0x3FC188AE, 0xBFA9FA22, 0x3FBCFB04, 0xC06DE502, 0x3F98F97A, 0xC08A431B, 0x3F98DB72,
    0xC08A6D9C, 0x3F9D752A, 0xC06E0E70, 0x3F9D7512, 0xC08A3FE9, 0x3FBD1820, 0xC08A69DD, 0x3FC19E17,
    0xC06E06FA, 0x3FC199B6, 0xC06DB338, 0x3FBD0C1F, 0xC0D830C4, 0x3F98E053, 0xC0C4D4C0, 0x3FBD30F4,
    0xC0D82D8F, 0x3FBD18D4, 0xC0C4D430, 0x3FC1C2DC, 0xC0D83072, 0x3FC1AF73, 0xC0C4D7E9, 0x3F98E766,
    0xC0C4D7F0, 0x3F9D8D58, 0xC0D8342E, 0x3F9D75C2, 0x40BC4B29, 0x3F99209A, 0x40A8FA90, 0x3F9902B6,
    0x40A8D00E, 0x3F9D9C7C, 0x40BC3673, 0x3F9D9C56, 0x40A8FDBE, 0x3FBCFCE8, 0x40A8D3CA, 0x3FC182DE,
    0x40BC3A2D, 0x3FC17E81, 0x40BC6411, 0x3FBCF0EE, 0x40BAA634, 0x3F8F33A4, 0x40BAAA0D, 0x3E07C460,
    0x40BAA632, 0x3F86412D, 0x40BAA915, 0x3D8046D0, 0x40BAAD7F, 0x4006120B, 0x40BAAA05, 0x4001DB4A,
    0x40BADFDA, 0x4040B18E, 0x40BB2B0B, 0x40800396, 0x40BAE4BF, 0x4044CADA, 0x40BB2FF2, 0x40821082,
    0x40BAA63F, 0x3F98698C, 0x40BAAB0B, 0x3E51802A, 0x40BAE9BC, 0x404902FB, 0x40BB34F5, 0x40842CE0,
    0x40396BDA, 0x4007CDF9, 0x40395B0A, 0x3F922C70, 0x40398703, 0x3F98C8EA, 0x4039DC13, 0x4047074C,
    0x4039E384, 0x404A26B1, 0x3F873928, 0x3F9251FA, 0x3F87912B, 0x3F98EE6A, 0x3F875AF2, 0x4007EF06,
    0x3F883B98, 0x40473CBB, 0x3F884A7A, 0x404A5C1F, 0xBFAAB5C6, 0x3F925C6E, 0xBFAA5DAC, 0x3F98F8E6,
    0xBFAA93E5, 0x4008028C, 0xBFA9B2E4, 0x404764A9, 0xBFA9A402, 0x404A840E, 0xC06E1104, 0x3F925D0A,
    0xC06DE502, 0x3F98F97A, 0xC06E000A, 0x4008111E, 0xC06D8F6E, 0x4047879C, 0xC06D87FE, 0x404AA701,
    0xC0B16FB7, 0x3F925D79, 0xC0B1596B, 0x3F98EE76, 0xC0B16734, 0x400818F0, 0xC0B12EDF, 0x40479A35,
    0xC0B12B29, 0x404AB99D, 0xC0D82957, 0x4006EC40, 0xC0D830D1, 0x3F8FA96A, 0xC0D830C4, 0x3F98E053,
    0xC0D7F154, 0x40468A6B, 0xC0D7EC59, 0x404AC26C, 0x40BAA634, 0x3F8F33A4, 0x40BAA767, 0x3F989A6A,
    0x40BAAD7F, 0x4006120B, 0x40BAE4BF, 0x4044CADA, 0x40BAEA13, 0x404928E8, 0x40961C6C, 0x3F925AE4,
    0x40961D9C, 0x3F9920EA, 0x409624CE, 0x40079CFE, 0x40965CA0, 0x40466F6F, 0x40966056, 0x40498ED2,
    0x40395B0A, 0x3F922C70, 0x40398703, 0x3F98C8EA, 0x40396BDA, 0x4007CDF9, 0x4039DC13, 0x4047074C,
    0x4039E384, 0x404A26B1, 0xC0D830D1, 0x3F8FA96A, 0xC0D83509, 0x3E06DC1C, 0xC0D830CE, 0x3F867373,
    0xC0D8341C, 0x3D748260, 0xC0D82957, 0x4006EC40, 0xC0D82CF4, 0x40029611, 0xC0D7F65E, 0x40425267,
    0xC0D7AAEE, 0x4080E658, 0xC0D7F154, 0x40468A6B, 0xC0D7A5E2, 0x408302B2, 0xC0D830C4, 0x3F98E053,
    0xC0D835FA, 0x3E5097F8, 0xC0D7EC59, 0x404AC26C, 0xC0D7A0E2, 0x40851F18, 0x40C6AAB6, 0x40A1AAD0,
    0x40C92029, 0x40BD491A, 0x40C6AAB6, 0x40A1AAD0, 0x40C66A4D, 0x4084273E, 0x40BB7574, 0x409FA3DC,
    0x40BB7A50, 0x40A1B098, 0x40BB2B0B, 0x40800396, 0x40BB2FF2, 0x40821082, 0x40BBB94A, 0x40BD506D,
    0x40BB7A50, 0x40A1B098, 0x40BB34F5, 0x40842CE0, 0x40C75F1C, 0x40BD4CC2, 0x40BBB8FC, 0x40BD506B,
    0xC0E28A47, 0x40A2AFDB, 0xC0E412E1, 0x40BF3562, 0xC0E28A47, 0x40A2AFDB, 0xC0E2D648, 0x40852571,
    0xC0D75EDA, 0x40A08D83, 0xC0D759D1, 0x40A2A9A9, 0xC0D7AAEE, 0x4080E658, 0xC0D7A5E2, 0x408302B2,
    0xC0D71C2A, 0x40BF0F7D, 0xC0D759D1, 0x40A2A9A9, 0xC0D7A0E2, 0x40851F18, 0xC0E412E1, 0x40BF3562,
    0xC0D71C2A, 0x40BF0F7D, 0x41C5FE36, 0x40BE0F06, 0x41659030, 0x40BEC16A, 0x40C92029, 0x40BD491A,
    0x41C5EC96, 0x40A06CFB, 0x41656CF3, 0x40A11F58, 0x40C6AAB6, 0x40A1AAD0, 0x41C5DB0B, 0x4082E948,
    0x416549DC, 0x40839B32, 0x40C66A4D, 0x4084273E, 0x41C5C85F, 0x4046F0E7, 0x41652464, 0x40481FAD,
    0x40C61BFB, 0x4048FAA6, 0x41C5BA71, 0x400997EC, 0x41650849, 0x400A1551, 0x40C5E36B, 0x400A6533,
    0x41C5B7C2, 0x3F989038, 0x416502DB, 0x3F989260, 0x40C5D888, 0x3F986D50, 0x41C5B7B1, 0x3E580572,
    0x416502BE, 0x3E5471AE, 0x40C5DB7C, 0x3E519E4A, 0x41C5BA73, 0xBF3E3EB2, 0x41650AA1, 0xBF4B98F8,
    0x40C5E928, 0xBF5608C8, 0x41C601E8, 0xBFD8DED4, 0x41659F66, 0xBFE54A44, 0x40C8F237, 0xBFF3C7C8,
    0x41659030, 0x40BEC16A, 0x40C75F1C, 0x40BD4CC2, 0x41659F66, 0xBFE54A44, 0x40C8F230, 0xBFF3C7C2,
    0xC1CCD2E3, 0x40C17933, 0xC173398E, 0x40C0C6CE, 0xC0E412E1, 0x40BF3562, 0xC1CCE475, 0x40A3EDA1,
    0xC1735CAE, 0x40A33B44, 0xC0E28A47, 0x40A2AFDB, 0xC1CCF605, 0x408662CA, 0xC1737FCE, 0x4085B01E,
    0xC0E2D648, 0x40852571, 0xC1CD08F8, 0x404CFD20, 0xC173A594, 0x404BCD7B, 0xC0E31E7E, 0x404ACE70,
    0xC1CD178A, 0x400C3A30, 0xC173C280, 0x400BBC36, 0xC0E357EF, 0x400B47A1, 0xC1CD1A60, 0x3F990E47,
    0xC173C819, 0x3F990BDC, 0xC0E362FD, 0x3F98E34D, 0xC1CD1A6E, 0x3E4A5D10, 0xC173C834, 0x3E4DCFDA,
    0xC0E36343, 0x3E507EAE, 0xC1CD125B, 0xBF7D4E1C, 0xC173BA6B, 0xBF70049A, 0xC0E34B5F, 0xBF65A184,
    0xC1CCBC21, 0xC00AA15E, 0xC17313D4, 0xC0046B9F, 0xC0E152CA, 0xC0007DDA, 0xC173398E, 0x40C0C6CE,
    0xC0E412E1, 0x40BF3562, 0xC17313D4, 0xC0046B9F, 0xC0E4C61C, 0xC002DCD2, 0x42222902, 0x40BE5FF1,
    0x41C5FE36, 0x40BE0F06, 0x42222033, 0x40A0BDDF, 0x41C5EC96, 0x40A06CFB, 0x4222176D, 0x408339BA,
    0x41C5DB0B, 0x4082E948, 0x42220E0F, 0x40475CBB, 0x41C5C85F, 0x4046F0E7, 0x42220709, 0x40095263,
    0x41C5BA71, 0x400997EC, 0x422205AD, 0x3F970C7C, 0x41C5B7C2, 0x3F989038, 0x422205A6, 0x3E4842D0,
    0x41C5B7B1, 0x3E580572, 0x4222079F, 0xBF4EA4AE, 0x41C5BA73, 0xBF3E3EB2, 0x42222CD0, 0xBFE6D012,
    0x41C601E8, 0xBFD8DED4, 0xC1CCBC21, 0xC00AA15E, 0xC244EBAC, 0xBFAF69AD, 0xC1CD125B, 0xBF7D4E1C,
    0xC245B5BD, 0xBE9FC77E, 0xC1CD1A6E, 0x3E4A5D10, 0xC2467FF7, 0x3F3F0F91, 0xC1CD1A60, 0x3F990E47,
    0xC2467861, 0x3FDED440, 0xC1CD178A, 0x400C3A30, 0xC2466FF2, 0x402F6EBD, 0xC1CD08F8, 0x404CFD20,
    0xC246703C, 0x406EB6CA, 0xC1CCF605, 0x408662CA, 0xC2466EB5, 0x409727FE, 0xC1CCE475, 0x40A3EDA1,
    0xC2459C1C, 0x40B733E2, 0xC1CCD2E3, 0x40C17933, 0xC244F08F, 0x40D70A54, 0x3FD6F196, 0x40DD40C1,
    0x4071BDF1, 0x40DD1CC7, 0x40BC0440, 0x40DCF816, 0x40BC14AB, 0x40DD7A93, 0x40C9E6A3, 0x40DD73E4,
    0x41597A5F, 0x40DF5BA9, 0x41C11300, 0x40DB7380, 0x41C13C14, 0x40DACEFE, 0xBED662D8, 0x40DD64BA,
    0xC0211701, 0x40DD87FF, 0xC0D6CE02, 0x40DDCFF0, 0xC0D6DC17, 0x40DE527D, 0xC0E4AE13, 0x40DE5A9F,
    0xC1731338, 0x40E1006C, 0xC1CCBDC5, 0x40E4FB14, 0x3FD1C527, 0xBF7ED088, 0x3FD23D30, 0x403D4414,
    0x406F63DC, 0x403D06D8, 0x406F262B, 0xBF7C2264, 0x40BADAE2, 0x403C802B, 0x40BABD43, 0xBF7A4FE2,
    0x40BADFDA, 0x4040B18E, 0x40BABB75, 0xBF68676A, 0x40712760, 0x40BD7519, 0x40BBB8F7, 0x40BD5066,
    0x40BB715F, 0x409D9770, 0x40BB7574, 0x409FA3DC, 0x40BBB8F7, 0x40BD5066, 0x40BBB94A, 0x40BD506D,
    0x40BBB8FC, 0x40BD506B, 0x40C75F1C, 0x40BD4CC2, 0x41659030, 0x40BEC16A, 0x41C5FE36, 0x40BE0F06,
    0x41C63E11, 0x40BEF780, 0xBEE935A2, 0x403D8157, 0xBEEB07F2, 0xBF80BF52, 0xC0237168, 0x403DBD2C,
    0xC023A9FC, 0xBF821992, 0xC0D7FB3D, 0x403E37A8, 0xC0D815E4, 0xBF84C79B, 0xC0D7F65E, 0x40425267,
    0xC0D81787, 0xBF77A118, 0xBEDB17A2, 0x40BDBD0F, 0xC021AD98, 0x40BDE057, 0xC022442B, 0x409E38A7,
    0xC0D76480, 0x409E80F3, 0xC021AD98, 0x40BDE057, 0xC0D75EDA, 0x40A08D83, 0xC0D71C28, 0x40BF0F7B,
    0xC0D71C28, 0x40BF0F7B, 0xC0D71C2A, 0x40BF0F7D, 0xC0D71C2A, 0x40BF0F7D, 0xC0E412E1, 0x40BF3562,
    0xC173398E, 0x40C0C6CE, 0xC1CCD2E3, 0x40C17933, 0x3FD168A9, 0x3F7B018E, 0x406EF9D7, 0x3F7B008C,
    0x40BAA635, 0x3F7A37FE, 0x40BAA632, 0x3F86412D, 0x3FD4974A, 0x409DF166, 0x407090C7, 0x409DCD6E,
    0xBEEC899E, 0x3F7B0288, 0xC023DC13, 0x3F7AFD5E, 0xC0D830D3, 0x3F7AFF46, 0xC0D830CE, 0x3F867373,
    0xBEDFCC34, 0x409E155F, 0xC0D83110, 0xBC2806C0, 0xC0D8341C, 0x3D748260, 0xC023DC9B, 0xBC11E100,
    0xBEEC8D84, 0xBC054080, 0x3FD16792, 0xBBF45300, 0x406EF94A, 0xBBDE3080, 0x40BAA606, 0xBC0366C0,
    0x40BAA915, 0x3D8046D0, 0xC0D8307E, 0x3FFCBE24, 0xC0D82CF4, 0x40029611, 0xC023DB8A, 0x3FFC589A,
    0xBEEC84AA, 0x3FFC28B2, 0x3FD169C1, 0x3FFBF5E1, 0x406EFA47, 0x3FFBC317, 0x40BAA673, 0x3FFB19A7,
    0x40BAAA05, 0x4001DB4A, 0xC0D7AFC9, 0x407DB1C9, 0xC0D7AAEE, 0x4080E658, 0xC022DAAD, 0x407D21EE,
    0xBEE48068, 0x407CDB62, 0x3FD36A35, 0x407C9373, 0x406FFA4A, 0x407C4B80, 0x40BB2610, 0x407BD672,
    0x40BB2B0B, 0x40800396, 0x3FD5C46C, 0x40BD9914, 0x3FD1D877, 0xBF862C8C, 0x3FEE89EC, 0xBF860A04,
    0x3FD15441, 0x3D39FE98, 0x3FEDF8B0, 0x3D397D58, 0xBEEABAB0, 0xBF87839A, 0xBE6FE9B8, 0xBF876112,
    0xBEECDAC4, 0x3D3738E0, 0xBE749210, 0x3D36B798, 0x406F2FD3, 0xBF84D57A, 0x407D888E, 0xBF84B2F2,
    0x406EEFA2, 0x3D3CC2F0, 0x407D41DA, 0x3D3C41B0, 0x3FD17AE2, 0xBD771360, 0x3FEE1F51, 0xBD7794A0,
    0x3FD15559, 0x3F84450F, 0x3FEDF9C8, 0x3F844104, 0xBEEC4042, 0xBD79D920, 0xBE735D0C, 0xBD7A5A60,
    0xBEECD6E0, 0x3F84458C, 0xBE748A48, 0x3F844182, 0x406F02F3, 0xBD744F00, 0x407D552A, 0xBD74D050,
    0x406EF02F, 0x3F84448E, 0x407D4266, 0x3F844084, 0x3FD17BF9, 0x3F6D78FE, 0x3FEE2068, 0x3F6D70EA,
    0x3FD15670, 0x40015D14, 0x3FEDFADF, 0x40015B10, 0xBEEC3C5E, 0x3F6D79F8, 0xBE735544, 0x3F6D71E4,
    0xBEECD1EC, 0x4001767D, 0xBE748060, 0x40017478, 0x406F037F, 0x3F6D77FC, 0x407D55B7, 0x3F6D6FE8,
    0x406EF09F, 0x400143B0, 0x407D42D7, 0x400141AA, 0x3FD15471, 0x3FF534B0, 0x3FEDF8E0, 0x3FF530A6,
    0x3FD25280, 0x4040A4AD, 0x3FEEF6EF, 0x4040A2A8, 0xBEECD9EA, 0x3FF56782, 0xBE74905C, 0x3FF56378,
    0xBEE8E062, 0x4040E1EF, 0xBE6C9D4C, 0x4040DFEA, 0x406EEF9F, 0x3FF501E6, 0x407D41D7, 0x3FF4FDDC,
    0x406F6E84, 0x40406770, 0x407DC0BB, 0x4040656B, 0x3FD227E0, 0x4039E37C, 0x3FEECC4F, 0x4039E177,
    0x3FD37F85, 0x407FF40C, 0x3FF023F4, 0x407FF207, 0xBEE98AE2, 0x403A20BE, 0xBE6DF24C, 0x403A1EB9,
    0xBEE42B28, 0x40801DFD, 0xBE6332D8, 0x40801CFA, 0x406F5934, 0x4039A63F, 0x407DAB6B, 0x4039A43A,
    0x407004F2, 0x407FAC18, 0x407E572A, 0x407FAA13, 0x3FD354E5, 0x407932DB, 0x3FEFF954, 0x407930D6,
    0x3FD4AC9A, 0x409FA1B3, 0x3FF15109, 0x409FA0B0, 0xBEE4D5A8, 0x40797AC9, 0xBE6487D8, 0x407978C4,
    0xBEDF76F4, 0x409FC5AB, 0xBE59CA70, 0x409FC4A8, 0x406FEFA2, 0x4078EAE7, 0x407E41DA, 0x4078E8E2,
    0x40709B6F, 0x409F7DBB, 0x407EEDA6, 0x409F7CB8, 0x3FD481FA, 0x409C411A, 0x3FF12669, 0x409C4018,
    0x3FD5D9BC, 0x40BF4960, 0x3FF27E2B, 0x40BF485E, 0xBEE02174, 0x409C6513, 0xBE5B1F70, 0x409C6410,
    0xBEDAC262, 0x40BF6D5B, 0xBE50614C, 0x40BF6C59, 0x4070861F, 0x409C1D22, 0x407ED856, 0x409C1C20,
    0x40713208, 0x40BF2565, 0x407F843F, 0x40BF2463, 0x3FD5AF1C, 0x40BBE8C8, 0x3FF2538B, 0x40BBE7C5,
    0x3FD706E6, 0x40DEF10D, 0x3FF3AB55, 0x40DEF00A, 0xBEDB6CE2, 0x40BC0CC3, 0xBE51B64C, 0x40BC0BC0,
    0xBED60D98, 0x40DF1506, 0xBE46F7B8, 0x40DF1404, 0x40711CB8, 0x40BBC4CD, 0x407F6EEF, 0x40BBC3CB,
    0x4071C899, 0x40DECD13, 0x40800D68, 0x40DECC11,
];
pub const R598_CALL170_FLAGS: [u8; 458] = [
    6, 6, 6, 4, 6, 6, 4, 4, 6, 6, 4, 6, 6, 3, 3, 3, 1, 3, 3, 1, 1, 3, 3, 1, 3, 3, 12, 9, 12, 12,
    12, 12, 12, 12, 12, 12, 12, 8, 12, 8, 8, 12, 8, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9,
    9, 9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 12, 4, 12, 4, 12, 12, 12, 12, 12, 12, 12,
    4, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9,
    9, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 9, 1, 9, 1, 9, 9, 9,
    9, 9, 9, 9, 1, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9,
    9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 4, 4,
    4, 6, 6, 6, 6, 6, 6, 12, 12, 6, 6, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 1, 1,
    1, 3, 3, 3, 3, 3, 3, 9, 9, 3, 3, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 4, 4, 6, 6, 6,
    6, 3, 3, 3, 3, 1, 1, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 9, 9,
    9, 9, 9, 9, 9, 6, 12, 12, 6, 12, 6, 12, 6, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 9, 3, 9,
    3, 9, 3, 9, 3, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 4, 4, 4, 12, 12, 12, 1, 1, 1, 9, 9, 3, 1,
    3, 3, 6, 6, 6, 4, 9, 9, 9, 9, 12, 12, 12, 12, 9, 9, 9, 9, 12, 12, 12, 12, 12, 6, 6, 4, 4, 3, 3,
    1, 1, 6, 6, 4, 4, 6, 6, 12, 12, 3, 3, 9, 9, 6, 6, 12, 12, 4, 4, 12, 12, 1, 1, 9, 9, 4, 4, 12,
    12, 12, 12, 12, 12, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 12, 12, 12, 12, 12,
    12, 12, 12, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12,
    12, 9, 9, 9, 9, 12, 12, 12, 12,
];
pub const R598_CALL170_VISIBLE: [[u16; 4]; 2] = [[326, 332, 340, 341], [349, 348, 332, 326]];
pub const R598_CALL170_QUAD_VERTICES: [[u32; 8]; 8] = [
    [
        0x4510BFEF, 0x448AD667, 0x3F67D08E, 0x3DC17B91, 0x6FFFFFFF, 0x411E4100, 0x3FD168A9,
        0x3F7B018E,
    ],
    [
        0x44D310B1, 0x448D4406, 0x3F639A5A, 0x3DE32D33, 0x6FFFFFFF, 0x4141BA00, 0xBEEC899E,
        0x3F7B0288,
    ],
    [
        0x44F45053, 0x44B55E0B, 0x3F49DB2A, 0x3E589357, 0x6FFFFFFF, 0x413EC800, 0xBEEC8D84,
        0xBC054080,
    ],
    [
        0x4537E11E, 0x44A73F0C, 0x3F575F05, 0x3E2283ED, 0x6FFFFFFF, 0x4162B000, 0x3FD16792,
        0xBBF45300,
    ],
    [
        0x45002AFD, 0x447D9900, 0x3F6EC86A, 0x3D89BCB0, 0x6FFFFFFF, 0x40FDDF00, 0x3FD169C1,
        0x3FFBF5E1,
    ],
    [
        0x44C73D9C, 0x447DFE67, 0x3F6CC27D, 0x3D99EC17, 0x6FFFFFFF, 0x413EF100, 0xBEEC84AA,
        0x3FFC28B2,
    ],
    [
        0x44D310B1, 0x448D4406, 0x3F639A5A, 0x3DE32D33, 0x6FFFFFFF, 0x40FEEB00, 0xBEEC899E,
        0x3F7B0288,
    ],
    [
        0x4510BFEF, 0x448AD667, 0x3F67D08E, 0x3DC17B91, 0x6FFFFFFF, 0x413F7700, 0x3FD168A9,
        0x3F7B018E,
    ],
];
pub const R598_CALL170_QUADS: [R598CapturedQuad; 2] = [
    R598CapturedQuad {
        v59: 4160,
        desc: 4288,
        next: 4480,
        ptrs_from_v59: [32, 0, 96, 64],
        d24: 0x008AA360,
    },
    R598CapturedQuad {
        v59: 4352,
        desc: 4480,
        next: -1,
        ptrs_from_v59: [32, 0, 96, 64],
        d24: 0x008AA360,
    },
];

pub const R598_CALL172_UV_BITS: [u32; 506] = [
    0xC0D6DC17, 0x40DE527D, 0xC0D71C2A, 0x40BF0F7D, 0xC0D69153, 0x40FDDFD5, 0xC0D6582D, 0x410EA94F,
    0xC0D63A7F, 0x411E8A4E, 0xC0D5F133, 0x412EC033, 0xC0D50789, 0x413EF1B9, 0xC0D416D6, 0x414F2DAE,
    0xC0D6F395, 0x40C01B81, 0xC0D6B385, 0x40DF5E84, 0xC0D668BE, 0x40FEEBD7, 0xC0D62F98, 0x410F2F50,
    0xC0D611EA, 0x411F104F, 0xC0D5C89E, 0x412F4634, 0xC0D4DEF4, 0x413F77BA, 0xC0D3EE44, 0x414FB3AE,
    0x3FEF82B0, 0x416DA0A4, 0x407DFB9C, 0x416D385A, 0x40C21DA3, 0x416CCFE2, 0x40C23011, 0x416CEDBF,
    0x40D000F1, 0x416CD872, 0x41243810, 0x416CF93B, 0x4192E416, 0x416CCB53, 0x419323F3, 0x416D3F91,
    0xBE678E7C, 0x416E08EE, 0xC014B8A1, 0x416E7115, 0xC0D093F6, 0x416F41A6, 0xC0D0A001, 0x416F5FB4,
    0xC0DE70D7, 0x416F7555, 0xC16FD75C, 0x417290C7, 0xC1CB1850, 0x4174FB39, 0x3FD6F196, 0x40DD40C1,
    0x3FDA90E9, 0x412E0875, 0x40738CA9, 0x412DE4CF, 0x4071BDF1, 0x40DD1CC7, 0x40BCEB20, 0x412DC0F9,
    0x40BC0440, 0x40DCF816, 0x40BCFCAB, 0x412DEA3A, 0x40BC14AB, 0x40DD7A93, 0x40CACE8A, 0x412DE31D,
    0x40C9E6A3, 0x40DD73E4, 0x412C2A45, 0x412D2A5A, 0x41597A5F, 0x40DF5BA9, 0x419DAAA2, 0x412E670F,
    0x41C11300, 0x40DB7380, 0x419D9992, 0x412E701C, 0x41C13C14, 0x40DACEFE, 0x40BDCF4B, 0x413D7E02,
    0x407556CB, 0x413DB548, 0x40772537, 0x414D807B, 0x40BEB4C1, 0x414D3071, 0x40BDCF4B, 0x413D7E02,
    0x40BEC730, 0x414D4E55, 0x40BDE0DC, 0x413DA717, 0x40CC988C, 0x414D3E0D, 0x40BDE0DC, 0x413DA717,
    0x4126C1B5, 0x414D7557, 0x40CBB28C, 0x413D9BFB, 0x41951FF5, 0x414D81F8, 0x40CBB28C, 0x413D9BFB,
    0x41955FD1, 0x414DF636, 0x41294928, 0x413CD455, 0x41294928, 0x413CD455, 0x4198AE7F, 0x413DF81F,
    0x4198AE7F, 0x413DF81F, 0x4198EE5C, 0x413E6C5D, 0x4198EE5C, 0x413E6C5D, 0xBEC7DDCE, 0x412E2C1C,
    0xBED662D8, 0x40DD64BA, 0xC01F455A, 0x412E4F95, 0xC0211701, 0x40DD87FF, 0xC0D5E439, 0x412E96DB,
    0xC0D6CE02, 0x40DDCFF0, 0xC0D5F133, 0x412EC033, 0xC0D6DC17, 0x40DE527D, 0xC0E3C30E, 0x412EC7C1,
    0xC0E4AE13, 0x40DE5A9F, 0xC17294E3, 0x4130C0AC, 0xC1731338, 0x40E1006C, 0xC1CC793E, 0x41334BB1,
    0xC1CCBDC5, 0x40E4FB14, 0x3FD90663, 0x410E4BC7, 0x4072C893, 0x410E4164, 0x40BC89AF, 0x410E36C6,
    0x40BC9943, 0x410E6AF4, 0x40CA6B45, 0x410E691B, 0x4141884C, 0x410C95C8, 0x41AA5F47, 0x4112A487,
    0x41AAACEC, 0x4112669E, 0x3FE1CC99, 0x414DD058, 0xBECE1180, 0x410E562A, 0xC0200D00, 0x410E6054,
    0xC0D64941, 0x410E7514, 0xC0D6582D, 0x410EA94F, 0xC0E42A2B, 0x410EABBA, 0xC172D371, 0x410F703F,
    0xC1CC9EB3, 0x411268E4, 0xBEAAC4EE, 0x414E2035, 0xC01B9CFC, 0x414E6FEC, 0xC0D40AC2, 0x414F0FA3,
    0xC0D416D6, 0x414F2DAE, 0xC0E1E822, 0x414F3E45, 0xC1719800, 0x4151F22A, 0xC1CBF8FD, 0x4154413F,
    0xC172EF31, 0x40FFB897, 0xC1CCABA1, 0x410280FC, 0xC0E46345, 0x40FDE708, 0xC0D69153, 0x40FDDFD5,
    0xC0D682E2, 0x40FD671D, 0xC0208093, 0x40FD278E, 0xBED1AF10, 0x40FD0843, 0x3FD81EB2, 0x40FCE872,
    0x4072548F, 0x40FCC8A3, 0x40BC4F9E, 0x40FCA84A, 0x40BC5FB0, 0x40FD20DF, 0x40CA31A9, 0x40FD1AFE,
    0x414D5CE8, 0x40FC35D6, 0x41B56A8F, 0x41018562, 0x41B546D2, 0x41019B9E, 0xC172C2C6, 0x411FCCB1,
    0xC1CC949A, 0x4122C6F2, 0xC0E40C75, 0x411E8CFE, 0xC0D63A7F, 0x411E8A4E, 0xC0D62C0D, 0x411E5842,
    0xC01FD2AC, 0x411E40C9, 0xBECC3EEA, 0x411E3540, 0x3FD97AEC, 0x411E297F, 0x407302D4, 0x411E1DBE,
    0x40BCA6CA, 0x411E11C5, 0x40BCB6DB, 0x411E43C2, 0x40CA88D9, 0x411E419E, 0x4135D63A, 0x411CAAE5,
    0x41A49F18, 0x411F3560, 0x41A44C52, 0x411F4203, 0xC1721A95, 0x4141BA58, 0xC1CC3CEE, 0x4144173B,
    0xC0E2D931, 0x413EFD47, 0xC0D50789, 0x413EF1B9, 0xC0D4FA9B, 0x413EC885, 0xC01D75B5, 0x413E5A60,
    0xBEB96F3A, 0x413E2374, 0x3FDE28EE, 0x413DEC5E, 0xC170B252, 0x4162B088, 0xC1CB848D, 0x416548D1,
    0xC0E0279B, 0x415F8D2D, 0xC0D256C0, 0x415F778C, 0xC0D24AB1, 0x415F597F, 0xC0182622, 0x415E88EF,
    0xBE8F3394, 0x415E20C8, 0x3FE8A7A3, 0x415DB87E, 0x407A8E16, 0x415D5033, 0x40C066E0, 0x415CE7BC,
    0x40C0794E, 0x415D059A, 0x40CE4A2B, 0x415CF04B, 0x41235A7B, 0x415CE851, 0x41958A72, 0x415CDC13,
    0x4195CA4F, 0x415D5051, 0x3FD6DC46, 0x40DB9074, 0x3FF380B5, 0x40DB8F72, 0x3FD83402, 0x40FE98BE,
    0x3FF4D871, 0x40FE97BC, 0xBED6B818, 0x40DBB46E, 0xBE484CB8, 0x40DBB36B, 0xBED159D0, 0x40FEB88F,
    0xBE3D9028, 0x40FEB78C, 0x4071B349, 0x40DB6C7B, 0x408002C0, 0x40DB6B78, 0x40725F37, 0x40FE78EF,
    0x408058B8, 0x40FE77EC, 0x3FD81A70, 0x40FB355A, 0x3FF4BEDF, 0x40FB3457, 0x3FD90AA4, 0x410F2553,
    0x3FF5AF13, 0x410F24D2, 0xBED1C016, 0x40FB552A, 0xBE3E5CB4, 0x40FB5428, 0xBECE007A, 0x410F2FB6,
    0xBE36DD7C, 0x410F2F35, 0x4072526F, 0x40FB158B, 0x40805253, 0x40FB1488, 0x4072CAB3, 0x410F1AF0,
    0x40808E76, 0x410F1A6E, 0x3FD90221, 0x410D723B, 0x3FF5A690, 0x410D71BA, 0x3FD97F2E, 0x411F030B,
    0x3FF6239D, 0x411F028A, 0xBECE2284, 0x410D7C9E, 0xBE372190, 0x410D7C1D, 0xBECC2DE6, 0x411F0ECC,
    0xBE333854, 0x411F0E4A, 0x4072C672, 0x410D67D8, 0x40808C55, 0x410D6756, 0x407304F5, 0x411EF74A,
    0x4080AB96, 0x411EF6C8, 0x3FD976AB, 0x411D4FF3, 0x3FF61B1A, 0x411D4F71, 0x3FDA952A, 0x412EE201,
    0x3FF75BB7, 0x412EDEB4, 0xBECC4FF0, 0x411D5BB4, 0xBE337C68, 0x411D5B32, 0xBEC7CCC8, 0x412F05A8,
    0xBE296530, 0x412F025A, 0x407300B3, 0x411D4431, 0x4080A976, 0x411D43B0, 0x40738EC9, 0x412EBE5B,
    0x4080F908, 0x412EBB0D, 0x3FDA6408, 0x412D2F4C, 0x3FF72A94, 0x412D2BFE, 0x3FDE55D0, 0x413EC587,
    0x3FFAED39, 0x413EC034, 0xBEC89154, 0x412D52F2, 0xBE2AEE48, 0x412D4FA5, 0xBEB8BBB4, 0x413EFC9D,
    0xBE0CBC20, 0x413EF74A, 0x40737638, 0x412D0BA5, 0x4080ECBF, 0x412D0858, 0x40756D3C, 0x413E8E72,
    0x4081DC78, 0x413E891E, 0x3FDDFC0D, 0x413D1335, 0x3FFA9376, 0x413D0DE2, 0x3FE1F97A, 0x414EA981,
    0x3FFEB301, 0x414EA161, 0xBEBA22C0, 0x413D4A4B, 0xBE0F8A38, 0x413D44F8, 0xBEAA1168, 0x414EF95E,
    0xBDDCAD38, 0x414EF13F, 0x4075405B, 0x413CDC1F, 0x4081C608, 0x413CD6CC, 0x40773BA7, 0x414E59A4,
    0x4082CC35, 0x414E5184, 0x3FE17717, 0x414CF792, 0x3FFE309D, 0x414CEF72, 0x3FE8FD25, 0x415E9144,
    0x4002D4D2, 0x415E8452, 0xBEAC1AF4, 0x414D476F, 0xBDE4D370, 0x414D3F4F, 0xBE8DDD8E, 0x415EF98F,
    0xBD595C60, 0x415EEC9D, 0x4076FA76, 0x414CA7B4, 0x4082AB9C, 0x414C9F95, 0x407AB8D6, 0x415E28F9,
    0x4084878C, 0x415E1C07, 0x3FE85221, 0x415CDFB7, 0x40027F51, 0x415CD2C5, 0x3FEFD832, 0x416E796B,
    0x40064259, 0x416E6C79, 0xBE90899C, 0x415D4802, 0xBD6EBCD0, 0x415D3B10, 0xBE64E26C, 0x416EE1B5,
    0x3A019600, 0x416ED4C3, 0x407A6355, 0x415C776D, 0x40845CCA, 0x415C6A7B, 0x407E265D, 0x416E1120,
    0x40863E4E, 0x416E042E,
];
pub const R598_CALL172_FLAGS: [u8; 253] = [
    9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 9,
    9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12,
    12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9,
    9, 12, 12, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9,
    9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 9,
    9, 9, 9, 9, 9, 9, 12, 9, 9, 9, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 9,
    9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9,
    9, 12, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 12,
    12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 12, 12, 12, 12, 12, 12, 12, 12, 9, 9, 9, 9, 12, 12, 12,
    12, 12, 12, 12, 12, 9, 9, 9, 8, 12, 12, 12, 12,
];
pub const R598_CALL172_VISIBLE: [[u16; 4]; 0] = [];
pub const R598_CALL172_QUAD_VERTICES: [[u32; 8]; 0] = [];
pub const R598_CALL172_QUADS: [R598CapturedQuad; 0] = [];

pub const R598_CALL174_UV_BITS: [u32; 442] = [
    0x3FD1C527, 0xBF7ED088, 0x406F262B, 0xBF7C2264, 0x40BABD43, 0xBF7A4FE2, 0x40BABB75, 0xBF68676A,
    0xBEEB07F2, 0xBF80BF52, 0xC023A9FC, 0xBF821992, 0xC0D815E4, 0xBF84C79B, 0xC0D81787, 0xBF77A118,
    0x401C6A5C, 0xC10E0CDE, 0x3FEC14B5, 0xC09E3A44, 0x407C2E03, 0xC09CD038, 0x4090E485, 0xC10C7AD4,
    0x40C12B9E, 0xC09B66EB, 0x40D3A5AF, 0xC10ADC70, 0x40C12E9F, 0xC09AD602, 0x40D3990F, 0xC10A96CB,
    0x40CEFD21, 0xC09A8AAE, 0x40E15865, 0xC10A3DED, 0x416350BF, 0xC08EEC60, 0x41624F59, 0xC103F0D7,
    0x41C34D95, 0xC0849FA1, 0x41B8CEDA, 0xC0F1BFA0, 0x4071BF4A, 0xBFFB4BE4, 0x40BBFFE1, 0xBFF52908,
    0x40BD50BE, 0xC03B9901, 0x40BD59EB, 0xC03A76E8, 0x40BBFFE1, 0xBFF52908, 0x40CB2B40, 0xC03A3350,
    0x40BBFFE1, 0xBFF52908, 0x4167B696, 0xC02E5341, 0x40BBFFE2, 0xBFF52916, 0x41C79CB7, 0xC027E1B1,
    0x40C8F230, 0xBFF3C7C2, 0x41659F66, 0xBFE54A44, 0x41C601E8, 0xBFD8DED4, 0xBE80CA2C, 0xC09FA452,
    0x3EB85CC9, 0xC10F9EE7, 0xC0164240, 0xC0A10F31, 0xBFDCEC2C, 0xC1113E0D, 0xC0D1421F, 0xC0A3E33B,
    0xC0BCBEC6, 0xC114B325, 0xC0D15D91, 0xC0A352F6, 0xC0BCE9A9, 0xC1146E42, 0xC0DF2C20, 0xC0A39CB2,
    0xC0CAA7E1, 0xC114C712, 0xC170BCED, 0xC09FED8F, 0xC163EBB7, 0xC11868EC, 0xC1CAFC8F, 0xC0A3E5F4,
    0xC1C5CE27, 0xC11FC193, 0xBED5F318, 0xC0002739, 0xC02102AE, 0xC0016923, 0xC01E64D8, 0xC0409BA2,
    0xC0D56EA0, 0xC0431D19, 0xC02102AE, 0xC0016923, 0xC0D583EE, 0xC041FB5E, 0xC0D7B5AF, 0xC002A52C,
    0xC0E3554B, 0xC0423BC9, 0xC0D7B5AF, 0xC002A52C, 0xC1746DE4, 0xC03B845B, 0xC0D732AD, 0xC0024B28,
    0xC1CB453D, 0xC0385B33, 0xC0D57D95, 0xC0011EDB, 0xC0E4C61C, 0xC002DCD2, 0xC17313D4, 0xC0046B9F,
    0xC1CCBC21, 0xC00AA15E, 0x4004FC2A, 0xC0DD44BB, 0x4085735A, 0xC0DB07F0, 0x40C86C39, 0xC0D8C3EA,
    0x40C8684E, 0xC0D834C4, 0x40D6310C, 0xC0D7BA73, 0x415F8877, 0xC0CE1939, 0x41BDACE5, 0xC0C639C4,
    0x3FDC3C89, 0xC03E1916, 0x40745D21, 0xC03CD871, 0xBC6E5D40, 0xC0DF8181, 0xC006DFB5, 0xC0E1C71B,
    0xC0C9573F, 0xC0E673F0, 0xC0C979AA, 0xC0E5E5D0, 0xC0D74260, 0xC0E65F05, 0xC16E2B67, 0xC0E86CAC,
    0xC1C951E3, 0xC0F17BCC, 0xBEC104C0, 0xC03F59BC, 0xC16A15D0, 0xC105B979, 0xC1C802B8, 0xC10E6997,
    0xC0D178C2, 0xC103EA1A, 0xC0C3B462, 0xC103A067, 0xC0C38CEA, 0xC103E63F, 0xBFF73F6A, 0xC1010AB4,
    0x3E2247B4, 0xC0FF5C72, 0x400FD8F5, 0xC0FCB45E, 0x408AC6B7, 0xC0FA0C4A, 0x40CDA914, 0xC0F754E0,
    0x40CD9FEF, 0xC0F6C7E4, 0x40DB64AE, 0xC0F633E2, 0x4161B248, 0xC0EC83A4, 0x41BA346E, 0xC0DC290D,
    0xC17086B7, 0xC0C3B359, 0xC1CAF3DE, 0xC0CB96E8, 0xC0DBC336, 0xC0C4B96D, 0xC0CDF6B6, 0xC0C45BDF,
    0xC0CDD896, 0xC0C4EB70, 0xC00F98A0, 0xC0C15368, 0xBE1839A8, 0xC0BF8B66, 0x3FF918C2, 0xC0BDC674,
    0x40814E2E, 0xC0BC0182, 0x40C458E7, 0xC0BA3B1C, 0x40C45940, 0xC0B9AAB6, 0x40D22596, 0xC0B94BAA,
    0x41607673, 0xC0AE2995, 0x41C11564, 0xC0A27CE9, 0xC1744FBE, 0xC079634A, 0xC1CC845F, 0xC07756E6,
    0xC0E1F454, 0xC08211C2, 0xC0D423DF, 0xC081E099, 0xC0D40E9B, 0xC0827153, 0xC01BB5DF, 0xC0808BDF,
    0xBEABD168, 0xC07F3100, 0x3FE1783D, 0xC07D4B8C, 0x4076F26A, 0xC07B6618, 0x40BE9714, 0xC07981DC,
    0x40BEA046, 0xC0785FA6, 0x40CC70AF, 0xC077FA18, 0x4164C667, 0xC0699722, 0x41C5C5F7, 0xC055FB91,
    0x3FD700DB, 0xBFFDCD2E, 0x401D1D08, 0xC10EE3AC, 0x402B5899, 0xC10EB73D, 0x400F2649, 0xC0FB06C2,
    0x401D6C66, 0xC0FABD20, 0x3EBDF227, 0xC11075B5, 0x3F17E75A, 0xC1104946, 0x3E171CFA, 0xC0FDAED6,
    0x3EBDBF68, 0xC0FD6536, 0x40913DDB, 0xC10D51A2, 0x40985BA4, 0xC10D2533, 0x408A6D62, 0xC0F85EAE,
    0x40919070, 0xC0F8150C, 0x40106B88, 0xC0FE633A, 0x401EB1A5, 0xC0FE199A, 0x40046996, 0xC0DB95DE,
    0x4012BA40, 0xC0DB5B7A, 0x3E2B70E2, 0xC10085A7, 0x3EC7E95C, 0xC10060D7, 0xBCC07800, 0xC0DDD2A4,
    0x3E4CFB90, 0xC0DD9840, 0x408B1000, 0xC0FBBB26, 0x4092330F, 0xC0FB7184, 0x40852A10, 0xC0D95913,
    0x408C5265, 0xC0D91EAF, 0x40056EA4, 0xC0DEF4D8, 0x4013BF4C, 0xC0DEBA73, 0x3FF833CE, 0xC0BC1657,
    0x400A640D, 0xC0BBE597, 0xBBF7C680, 0xC0E1319E, 0x3E5D4C5E, 0xC0E0F73A, 0xBE1F6148, 0xC0BDDB49,
    0x3D8A8230, 0xC0BDAA89, 0x4085AC97, 0xC0DCB80D, 0x408CD4EC, 0xC0DC7DA8, 0x408114F2, 0xC0BA5165,
    0x40883A04, 0xC0BA20A5, 0x3FF9D516, 0xC0BF75CB, 0x400B34B1, 0xC0BF450B, 0x3FEB5861, 0xC09C8AED,
    0x40040765, 0xC09C5FC5, 0xBE12570C, 0xC0C13ABD, 0x3DA496AC, 0xC0C109FD, 0xBE83BB7A, 0xC09DF4FA,
    0xBD070EB0, 0xC09DC9D3, 0x40817D43, 0xC0BDB0D9, 0x4088A256, 0xC0BD8019, 0x407BCFD9, 0xC09B20E1,
    0x40851587, 0xC09AF5BA, 0x3FECA869, 0xC09FE8D5, 0x4004AF69, 0xC09FBDAD, 0x3FE0E489, 0xC079EE6A,
    0x3FFDB00A, 0xC079B694, 0xBE7CF6BC, 0xC0A152E3, 0xBCBA1B80, 0xC0A127BB, 0xBEAE2036, 0xC07BD3DE,
    0xBDEBC8D0, 0xC07B9C08, 0x407C77DD, 0xC09E7ECA, 0x40856988, 0xC09E53A2, 0x4076A890, 0xC07808F4,
    0x40828728, 0xC077D11E, 0x3FE1CBBF, 0xC0805597, 0x3FFE973F, 0xC08039AC, 0x3FDBE907, 0xC03AB973,
    0x3FF8A782, 0xC03A94E6, 0xBEAA8360, 0xC0814852, 0xBDDD5578, 0xC0812C67, 0xBEC252C8, 0xC03BFA19,
    0xBE1EB1BC, 0xC03BD58C, 0x40771C2B, 0xC07EC5BA, 0x4082C0F6, 0xC07E8DE4, 0x40743360, 0xC03978CE,
    0x4081494E, 0xC0395441, 0x3FDC900B, 0xC04178BA, 0x3FF94E85, 0xC041542D, 0x3FD6AD59, 0xBFF70DE8,
    0x3FF36BD4, 0xBFF6C4CE, 0xBEBFB6BA, 0xC042B95F, 0xBE19799C, 0xC04294D2, 0xBED74120, 0xBFF98F2C,
    0xBE488E68, 0xBFF94612, 0x407486E2, 0xC0403814, 0x40817310, 0xC0401387, 0x40719589, 0xBFF48C9E,
    0x407FF4C7, 0xBFF44384, 0x3FD7545D, 0xC002463B, 0x3FF412D8, 0xC00221AE, 0x3FD171A5, 0xBF7151FC,
    0x3FEE231A, 0xBF710CEC, 0xBED4A510, 0xC00386DC, 0xBE43564C, 0xC003624F, 0xBEEC55F8, 0xBF740018,
    0xBE73204C, 0xBF73BB08, 0x4071E90B, 0xC0010595, 0x40802424, 0xC000E108, 0x406EFC6A, 0xBF6EA3D6,
    0x407D5525, 0xBF6E5EC6,
];
pub const R598_CALL174_FLAGS: [u8; 221] = [
    6, 6, 6, 6, 3, 3, 3, 3, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6,
    6, 6, 6, 3, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3,
    3, 6, 6, 6, 6, 6, 6, 6, 6, 6, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 6, 6, 6, 6, 6, 6, 6,
    3, 3, 3, 3, 3, 3, 3, 6, 6, 6, 6, 6, 6, 6, 3, 3, 3, 3, 3, 3, 3, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6,
    6, 2, 2, 2, 2, 6, 6, 6, 6, 6, 6, 6, 6, 2, 2, 3, 2, 6, 6, 6, 6, 6, 6, 6, 6, 3, 2, 3, 2, 6, 6, 6,
    6, 6, 6, 6, 6, 3, 2, 3, 3, 6, 6, 6, 6, 6, 6, 6, 6, 3, 3, 3, 3, 6, 6, 6, 6, 6, 6, 6, 6, 3, 3, 3,
    3, 6, 6, 6, 6, 6, 6, 6, 6, 3, 3, 3, 3, 6, 6, 6, 6, 6, 6, 6, 6, 3, 3, 3, 3, 6, 6, 6, 6,
];
pub const R598_CALL174_VISIBLE: [[u16; 4]; 0] = [];
pub const R598_CALL174_QUAD_VERTICES: [[u32; 8]; 0] = [];
pub const R598_CALL174_QUADS: [R598CapturedQuad; 0] = [];

pub const R598_TICK146_CALLS: [R598CallCase; 6] = [
    R598CallCase {
        seq: 146,
        material: 0x85,
        nv: 458,
        v77: [
            0xBF16FF70, 0x00000000, 0xBF4EB9E0, 0x00000000, 0x3F800000, 0x00000000, 0x3F4EB9E0,
            0x00000000, 0xBF16FF70,
        ],
        origin: [0xC29169B2, 0x40D4507C, 0x425399AB],
        a17: 0x3F8662ED,
        a19: 0x4017B53E,
        uv_bits: &R598_CALL146_UV_BITS,
        flags: &R598_CALL146_FLAGS,
        visible: &R598_CALL146_VISIBLE,
        quad_vertices: &R598_CALL146_QUAD_VERTICES,
        quads: &R598_CALL146_QUADS,
    },
    R598CallCase {
        seq: 148,
        material: 0x86,
        nv: 253,
        v77: [
            0xBF16FF70, 0x00000000, 0xBF4EB9E0, 0x00000000, 0x3F800000, 0x00000000, 0x3F4EB9E0,
            0x00000000, 0xBF16FF70,
        ],
        origin: [0xC29169B2, 0x40D4507C, 0x425399AB],
        a17: 0x3F8662ED,
        a19: 0x4017B53E,
        uv_bits: &R598_CALL148_UV_BITS,
        flags: &R598_CALL148_FLAGS,
        visible: &R598_CALL148_VISIBLE,
        quad_vertices: &R598_CALL148_QUAD_VERTICES,
        quads: &R598_CALL148_QUADS,
    },
    R598CallCase {
        seq: 150,
        material: 0x84,
        nv: 221,
        v77: [
            0xBF16FF70, 0x00000000, 0xBF4EB9E0, 0x00000000, 0x3F800000, 0x00000000, 0x3F4EB9E0,
            0x00000000, 0xBF16FF70,
        ],
        origin: [0xC29169B2, 0x40D4507C, 0x425399AB],
        a17: 0x3F8662ED,
        a19: 0x4017B53E,
        uv_bits: &R598_CALL150_UV_BITS,
        flags: &R598_CALL150_FLAGS,
        visible: &R598_CALL150_VISIBLE,
        quad_vertices: &R598_CALL150_QUAD_VERTICES,
        quads: &R598_CALL150_QUADS,
    },
    R598CallCase {
        seq: 170,
        material: 0x85,
        nv: 458,
        v77: [
            0xBF1616F5, 0x00000000, 0xBF4F62E8, 0x00000000, 0x3F800000, 0x00000000, 0x3F4F62E6,
            0x00000000, 0xBF1616F4,
        ],
        origin: [0xC2A1C493, 0x4104D4AA, 0x428209E8],
        a17: 0x3F8CC9D3,
        a19: 0x40144A31,
        uv_bits: &R598_CALL170_UV_BITS,
        flags: &R598_CALL170_FLAGS,
        visible: &R598_CALL170_VISIBLE,
        quad_vertices: &R598_CALL170_QUAD_VERTICES,
        quads: &R598_CALL170_QUADS,
    },
    R598CallCase {
        seq: 172,
        material: 0x86,
        nv: 253,
        v77: [
            0xBF1616F5, 0x00000000, 0xBF4F62E8, 0x00000000, 0x3F800000, 0x00000000, 0x3F4F62E6,
            0x00000000, 0xBF1616F4,
        ],
        origin: [0xC2A1C493, 0x4104D4AA, 0x428209E8],
        a17: 0x3F8CC9D3,
        a19: 0x40144A31,
        uv_bits: &R598_CALL172_UV_BITS,
        flags: &R598_CALL172_FLAGS,
        visible: &R598_CALL172_VISIBLE,
        quad_vertices: &R598_CALL172_QUAD_VERTICES,
        quads: &R598_CALL172_QUADS,
    },
    R598CallCase {
        seq: 174,
        material: 0x84,
        nv: 221,
        v77: [
            0xBF1616F5, 0x00000000, 0xBF4F62E8, 0x00000000, 0x3F800000, 0x00000000, 0x3F4F62E6,
            0x00000000, 0xBF1616F4,
        ],
        origin: [0xC2A1C493, 0x4104D4AA, 0x428209E8],
        a17: 0x3F8CC9D3,
        a19: 0x40144A31,
        uv_bits: &R598_CALL174_UV_BITS,
        flags: &R598_CALL174_FLAGS,
        visible: &R598_CALL174_VISIBLE,
        quad_vertices: &R598_CALL174_QUAD_VERTICES,
        quads: &R598_CALL174_QUADS,
    },
];

/// The extra-handle loop of 509BE0 reads `*(racer+0x134 + 1480 + 4*i)` where
/// racer+0x134 points at material 0x85's record; its dwords 370..377 are
/// [0x86, 0x84, -1, -1, -1, -1, -1, -1] => the three recorded calls are
/// material 0x85, then 0x86, then 0x84.  (Matches the captured a4 order.)
pub const R598_MATERIAL_ORDER_FOR_85: [i32; 2] = [0x86, 0x84];

#[inline]
pub fn r598_bits_to_f32(bits: u32) -> f32 {
    f32::from_bits(bits)
}

pub fn r598_material(mat: u16) -> Option<(&'static [[u32; 3]], &'static [R598Tri])> {
    match mat {
        0x84 => Some((&R598_MAT84_VERTEX_BITS, &R598_MAT84_TRIS)),
        0x85 => Some((&R598_MAT85_VERTEX_BITS, &R598_MAT85_TRIS)),
        0x86 => Some((&R598_MAT86_VERTEX_BITS, &R598_MAT86_TRIS)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view() -> R598View {
        let ctx: [f32; 72] = core::array::from_fn(|i| r598_bits_to_f32(R598_VIEW_CTX_BITS[i]));
        r598_view_from_ctx(&ctx)
    }

    /// Compute all uv pairs + uv flag bytes of one captured call and compare
    /// them bit-for-bit with the capture's [uv scratch + flags] arrays.
    #[test]
    fn round598_sub_5092f0_uv_and_flags_are_bit_exact_for_tick146() {
        let mut total_pairs = 0usize;
        let mut total_bytes = 0usize;
        for case in R598_TICK146_CALLS.iter() {
            let (verts, _) = r598_material(case.material).unwrap();
            assert_eq!(verts.len(), case.nv);
            let v77: [f32; 9] = core::array::from_fn(|i| r598_bits_to_f32(case.v77[i]));
            let origin: [f32; 3] = core::array::from_fn(|i| r598_bits_to_f32(case.origin[i]));
            let row_u = r598_uv_row([v77[0], v77[1], v77[2]], r598_bits_to_f32(case.a17));
            let row_v = r598_uv_row([v77[6], v77[7], v77[8]], r598_bits_to_f32(case.a19));
            for i in 0..case.nv {
                let vert = [
                    r598_bits_to_f32(verts[i][0]),
                    r598_bits_to_f32(verts[i][1]),
                    r598_bits_to_f32(verts[i][2]),
                ];
                let d = r598_sub_f32(vert, origin);
                let u = r598_uv_component(d, row_u);
                let v = r598_uv_component(d, row_v);
                assert_eq!(
                    u.to_bits(),
                    case.uv_bits[2 * i],
                    "seq {} u[{}]",
                    case.seq,
                    i
                );
                assert_eq!(
                    v.to_bits(),
                    case.uv_bits[2 * i + 1],
                    "seq {} v[{}]",
                    case.seq,
                    i
                );
                assert_eq!(
                    r598_uv_flags(u, v),
                    case.flags[i],
                    "seq {} flag[{}]",
                    case.seq,
                    i
                );
                total_pairs += 2;
                total_bytes += 1;
            }
        }
        assert_eq!(total_pairs, 3728, "6 calls: 1864 uv pairs");
        assert_eq!(total_bytes, 1864, "6 calls: 1864 uv-flag bytes");
    }

    /// The visible-triangle filter must select exactly the triangles whose
    /// descriptors were captured (3 for racer1/0x85, 2 for racer0/0x85, none
    /// for 0x86/0x84).
    #[test]
    fn round598_sub_5092f0_visible_triangles_match_captured_quad_count() {
        let mut quads = 0usize;
        for case in R598_TICK146_CALLS.iter() {
            let (_, tris) = r598_material(case.material).unwrap();
            let mut vis: Vec<[u16; 4]> = Vec::new();
            for t in tris.iter() {
                if r598_tri_visible(case.flags, t) {
                    vis.push(t.ins);
                }
            }
            assert_eq!(
                vis.len(),
                case.visible.len(),
                "seq {} visible count",
                case.seq
            );
            for (a, b) in vis.iter().zip(case.visible.iter()) {
                assert_eq!(a, b, "seq {} visible order", case.seq);
            }
            assert_eq!(
                case.quads.len(),
                case.visible.len(),
                "seq {} descriptors",
                case.seq
            );
            quads += vis.len();
        }
        assert_eq!(quads, 5, "tick146: 3 + 2 type-130 descriptors");
    }

    /// Full quad vertex recomputation: projection (with the +0.075 y shift),
    /// rhw, guard byte, u/v copy, colour, and the handler's z linearisation.
    #[test]
    fn round598_sub_5092f0_quad_vertices_are_bit_exact_for_tick146() {
        let view = view();
        let mut checked = 0usize;
        for case in R598_TICK146_CALLS.iter() {
            let (verts, _) = r598_material(case.material).unwrap();
            let v77: [f32; 9] = core::array::from_fn(|i| r598_bits_to_f32(case.v77[i]));
            let origin: [f32; 3] = core::array::from_fn(|i| r598_bits_to_f32(case.origin[i]));
            let row_u = r598_uv_row([v77[0], v77[1], v77[2]], r598_bits_to_f32(case.a17));
            let row_v = r598_uv_row([v77[6], v77[7], v77[8]], r598_bits_to_f32(case.a19));
            let mut vi = 0usize;
            for ins in case.visible.iter() {
                for &idx in ins.iter() {
                    let i = idx as usize;
                    let vert = [
                        r598_bits_to_f32(verts[i][0]),
                        r598_bits_to_f32(verts[i][1]),
                        r598_bits_to_f32(verts[i][2]),
                    ];
                    let d = r598_sub_f32(vert, origin);
                    let u = r598_uv_component(d, row_u);
                    let v = r598_uv_component(d, row_v);
                    let p = r598_project(vert, &view);
                    let cap = &case.quad_vertices[vi];
                    assert_eq!(p.x.to_bits(), cap[0], "seq {} v{} x", case.seq, vi);
                    assert_eq!(p.y.to_bits(), cap[1], "seq {} v{} y", case.seq, vi);
                    // +8 in the capture is the handler's z, not the raw cam.z.
                    assert_eq!(
                        r598_linearise_z(p.rhw, 1.0, 0.0).to_bits(),
                        cap[2],
                        "seq {} v{} post-handler z == 1-rhw",
                        case.seq,
                        vi
                    );
                    assert_eq!(p.rhw.to_bits(), cap[3], "seq {} v{} rhw", case.seq, vi);
                    assert_eq!(cap[4], R598_SHADOW_COLOR, "seq {} v{} colour", case.seq, vi);
                    assert_eq!(
                        p.flag,
                        (cap[5] & 0xFF) as u8,
                        "seq {} v{} guard byte",
                        case.seq,
                        vi
                    );
                    assert_eq!(u.to_bits(), cap[6], "seq {} v{} u", case.seq, vi);
                    assert_eq!(v.to_bits(), cap[7], "seq {} v{} v", case.seq, vi);
                    checked += 1;
                    vi += 1;
                }
            }
            assert_eq!(vi, case.quad_vertices.len());
        }
        assert_eq!(checked, 20, "tick146: 5 quads x 4 vertices");
    }

    /// Descriptor +8/+12/+16/+20 pointer order, +6 word, +24 state, next chain.
    #[test]
    fn round598_sub_5092f0_descriptor_pointers_and_next_chain_match_capture() {
        let mut n = 0usize;
        for case in R598_TICK146_CALLS.iter() {
            for (qi, q) in case.quads.iter().enumerate() {
                assert_eq!(
                    r598_descriptor_ptrs(q.v59 as u32),
                    [
                        q.v59 as u32 + q.ptrs_from_v59[0] as u32,
                        q.v59 as u32 + q.ptrs_from_v59[1] as u32,
                        q.v59 as u32 + q.ptrs_from_v59[2] as u32,
                        q.v59 as u32 + q.ptrs_from_v59[3] as u32,
                    ]
                );
                assert_eq!(q.ptrs_from_v59, [0x20, 0, 0x60, 0x40]);
                assert_eq!(q.d24, R598_DESCRIPTOR_STATE_VA);
                // next is the delta-relative offset of the following descriptor
                // (or -1 for the null terminator).
                if qi + 1 < case.quads.len() {
                    assert_eq!(q.next, case.quads[qi + 1].desc as i32);
                } else {
                    assert_eq!(q.next, -1);
                }
                // v59 must be the layout the emitter reaches from the previous one.
                if qi == 0 {
                    let layout = r598_5092f0_layout(case.nv, case.quads.len());
                    assert_eq!(layout.first_quad_at, q.v59 as usize, "seq {}", case.seq);
                } else {
                    let prev = &case.quads[qi - 1];
                    let desc = (prev.v59 as usize + 159) & !31;
                    assert_eq!(desc, prev.desc as usize);
                    assert_eq!((desc + 95) & !31, q.v59 as usize);
                }
                n += 1;
            }
        }
        assert_eq!(n, 5);
    }

    /// Layout / cursor arithmetic: the four captured delta lengths and the
    /// 9056 / 8864 509BE0 sums follow from nv + visible quad count.
    #[test]
    fn round598_sub_5092f0_layout_matches_captured_delta_lengths_and_sums() {
        assert_eq!(r598_5092f0_layout(221, 0).end, 2016);
        assert_eq!(r598_5092f0_layout(253, 0).end, 2304);
        assert_eq!(r598_5092f0_layout(458, 3).end, 4736);
        assert_eq!(r598_5092f0_layout(458, 2).end, 4544);
        assert_eq!(4736 + 2304 + 2016, 9056);
        assert_eq!(4544 + 2304 + 2016, 8864);
        assert_eq!(R598_MATERIAL_ORDER_FOR_85, [0x86, 0x84]);
        assert_eq!(
            R598_MAT85_EXTRA_HANDLES,
            [0x86, 0x84, -1, -1, -1, -1, -1, -1]
        );
        assert_eq!(R598_MAT85_NV, 458);
        assert_eq!(R598_MAT86_NV, 253);
        assert_eq!(R598_MAT84_NV, 221);
        assert_eq!(R598_MAT85_TRIS.len(), 42);
        assert_eq!(R598_MAT86_TRIS.len(), 40);
        assert_eq!(R598_MAT84_TRIS.len(), 43);
    }

    /// Guard-byte threshold tests with the captured globals (bits compared as
    /// signed ints for the rhw test; see 5092F0 @ 0x509700).
    #[test]
    fn round598_guard_byte_uses_captured_thresholds() {
        assert_eq!(r598_guard_flag(100.0, 500.0, 0.5), 0);
        assert_eq!(r598_guard_flag(-1.0, 500.0, 0.5), 1);
        assert_eq!(r598_guard_flag(4000.0, 500.0, 0.5), 2);
        assert_eq!(r598_guard_flag(100.0, 119.0, 0.5), 8);
        assert_eq!(r598_guard_flag(100.0, 2041.0, 0.5), 4);
        assert_eq!(r598_guard_flag(100.0, 500.0, 1.0), 16);
        assert_eq!(r598_guard_flag(100.0, 500.0, -0.5), 16);
        // all 20 captured tick146 vertices have guard byte 0
        let mut z = 0usize;
        for case in R598_TICK146_CALLS.iter() {
            for row in case.quad_vertices.iter() {
                if (row[5] & 0xFF) == 0 {
                    z += 1;
                }
            }
        }
        assert_eq!(z, 20);
    }

    /// Colour fade: all 60 captured vertices (15 quads, all ticks) are
    /// 0x6FFFFFFF, i.e. alpha factor exactly 1; descriptor +24 = 0x8AA360.
    #[test]
    fn round598_captured_quads_have_full_alpha_colour_and_state_ptr() {
        let mut n = 0usize;
        for case in R598_TICK146_CALLS.iter() {
            for row in case.quad_vertices.iter() {
                assert_eq!(row[4], 0x6FFF_FFFF);
                n += 1;
            }
            for q in case.quads.iter() {
                assert_eq!(q.d24, 0x008A_A360);
            }
        }
        assert_eq!(n, 20);
    }
}
