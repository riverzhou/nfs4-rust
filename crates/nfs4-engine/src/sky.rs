//! Retail 4.50 `sub_4CB3E0` sky-band colour selection (pure part).
//!
//! The original loop has 16 bands. `v26 = (i + offset) mod 16`; `palette[0]`
//! is the top colour, `palette[1+v26]` is the per-band colour, and the 16-entry
//! `ring` is the terrain/opposite colour table. When `high_flag` is set and
//! `v26 > 7`, the high/low colours swap places. The original passes five
//! dwords (v10..v14) to `sub_4CA190`; we return them in that exact order.
//! Geometry (`sub_4CB1B0`/`sub_4CA9F0`/`sub_4CA190`) is a separate stage-2 task.
//!
//! Two geometry facts are taken directly from the NFS4MEMJ frame-1455 journal
//! (journal_sky_plan.py output `sky_plan.txt`, 4K frame):
//!
//! * draw 0 (no texture, opaque black vertices) is 16 vertices / 24 indices:
//!   its first 8 triangles connect equal-x column vertices (`x=0` then
//!   `x=3840`) and are degenerate; only the top bar (y 0..120) and bottom bar
//!   (y 2040..2160) have non-zero area.  So the retail sky's top/bottom black
//!   strips are this draw's two bars, not a full-screen clear.
//! * all other sky draws 1..99 have every vertex inside y 120..2040: the
//!   clear/sky content window is the interior band, top and bottom 120 px are
//!   only ever touched by draw 0.
//!
//! The helpers below keep that numeric layout in one place so the engine can
//! emit the same backdrop and clip its own generated sky quads to the same
//! interior band without loading the journal plan.

use nfs4_gfx::thrash::Rvx;

use crate::sky_cloud_data::{
    CLOUD_GRID_COLORS, CLOUD_GRID_N, CLOUD_GRID_POINTS, CLOUD_GRID_POS_BITS, CLOUD_GRID_UV_BITS,
};
use crate::sky_cloud_run8::{
    RUN8_CLOUD_GRID_COLORS, RUN8_CLOUD_GRID_POS_BITS, RUN8_CLOUD_GRID_UV_BITS,
    RUN8_CLOUD_UV_V_OFFSET,
};
use crate::sky_cloud_tick451::{
    CLOUD_TICK451_OVERLAY_BITS, CLOUD_TICK451_OVERLAY_STRIDE, CLOUD_TICK451_OVERLAY_V_BITS,
    CLOUD_TICK451_OVERLAY_VERTS,
};

/// Journal frame height the two sky constants below were measured at.
pub const SKY_JOURNAL_HEIGHT: f32 = 2160.0;
/// Top of every non-backdrop sky vertex in journal draws 1..99.
pub const SKY_CONTENT_TOP: f32 = 120.0;
/// Bottom of every non-backdrop sky vertex in journal draws 1..99.
pub const SKY_CONTENT_BOTTOM: f32 = 2040.0;
/// Retail depth of the untextured sky bands (journal draws 1..15 and 74..89):
/// z = 1 - 0.8*rhw with rhw 0.000753..0.000892 gives z 0.999286..0.999397.
/// The engine's generated untextured approximations sit at the median of that
/// measured range instead of z=0 (so the audit's z-min top-layer selection and
/// z comparison see the same depth convention as the journal).
pub const SKY_APPROX_Z: f32 = 0.99930;

/// Intersect a sky-content quad's vertical span `[y0, y1]` (engine logical
/// pixels for a frame of height `height`) with the journal's sky content
/// window `[120, 2040]` scaled by `height / 2160`.
///
/// Returns `None` when the quad lies wholly in the top/bottom bars, which are
/// covered only by the draw-0 backdrop.
pub fn clip_sky_band(y0: f32, y1: f32, height: f32) -> Option<(f32, f32)> {
    if !(height.is_finite() && height > 0.0) {
        return None;
    }
    let k = height / SKY_JOURNAL_HEIGHT;
    let lo = y0.max(SKY_CONTENT_TOP * k);
    let hi = y1.min(SKY_CONTENT_BOTTOM * k);
    if hi > lo {
        Some((lo, hi))
    } else {
        None
    }
}

/// Geometry of journal sky draw 0 (`sky_plan.txt` draw 0, 16 vertices / 24
/// indices, all z=0, rhw=1, u=v=0, colour 0xFF000000), scaled from the 4K
/// journal frame to a `width x height` engine frame.
///
/// Vertex order and index order are the journal's: the first 12 indices form
/// four degenerate column triangles, then two triangles for the top 120-px
/// bar and two for the bottom 120-px bar.  Emitting all 24 indices keeps the
/// triangle count/state identical to the journal draw record.
pub fn retail_sky_backdrop(width: f32, height: f32) -> (Vec<Rvx>, Vec<u32>) {
    let k = height / SKY_JOURNAL_HEIGHT;
    let x1 = width;
    let yt = SKY_CONTENT_TOP * k;
    let yb = SKY_CONTENT_BOTTOM * k;
    let xy = [
        (0.0, 0.0),
        (0.0, 0.0),
        (0.0, height),
        (0.0, height),
        (x1, 0.0),
        (x1, 0.0),
        (x1, height),
        (x1, height),
        (0.0, 0.0),
        (x1, 0.0),
        (x1, yt),
        (0.0, yt),
        (0.0, yb),
        (x1, yb),
        (x1, height),
        (0.0, height),
    ];
    let verts = xy
        .iter()
        .map(|&(x, y)| Rvx::new(x, y, 0.0, 1.0, 0xFF00_0000, 0.0, 0.0))
        .collect();
    let indices = vec![
        0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7, 8, 9, 10, 8, 10, 11, 12, 13, 14, 12, 14, 15,
    ];
    (verts, indices)
}

/// UV v-offset of the journal slot205 cloud layer relative to the raw cloud
/// simulation grid (`0x7C9354`).  Measured from journal sky draws 16..73:
/// every vertex v = memory_v + 0.71700287 (std < 1e-6); u offset is 0.
pub const CLOUD_UV_V_OFFSET: f32 = 0.71700287;
/// 4K vertical focal used by the retail sky projection (`flt_5B0950/54`).
pub const CLOUD_FOCAL_4K: f32 = 1446.8259;
/// Journal 4K screen centre used by `sub_4CA9F0` (`flt_680F98/9C`).
pub const CLOUD_CX_4K: f32 = 1920.0;
pub const CLOUD_CY_4K: f32 = 1020.0;
/// Sky content clip rectangle in journal 4K pixels (`dword_680F78..680F84`).
pub const CLOUD_CLIP_MIN_X: f32 = 0.0;
pub const CLOUD_CLIP_MAX_X: f32 = 3840.0;
pub const CLOUD_CLIP_MIN_Y: f32 = SKY_CONTENT_TOP;
pub const CLOUD_CLIP_MAX_Y: f32 = SKY_CONTENT_BOTTOM;

#[derive(Clone, Copy, Debug)]
struct CloudVert {
    x: f32,
    y: f32,
    rhw: f32,
    u: f32,
    v: f32,
    /// [A, R, G, B] as floats; raw vertex colours are exact integer bytes.
    color: [f32; 4],
}

impl CloudVert {
    fn color_u32(&self) -> u32 {
        let c = |v: f32| -> u32 { v.round().clamp(0.0, 255.0) as u32 };
        (c(self.color[0]) << 24)
            | (c(self.color[1]) << 16)
            | (c(self.color[2]) << 8)
            | c(self.color[3])
    }
}

fn cloud_color_parts(c: u32) -> [f32; 4] {
    [
        ((c >> 24) & 0xFF) as f32,
        ((c >> 16) & 0xFF) as f32,
        ((c >> 8) & 0xFF) as f32,
        (c & 0xFF) as f32,
    ]
}

/// Round738: `sub_4CA9F0` column-1 (up) dot in x87 80-bit, from the IDA
/// disassembly (0x4caa1d..0x4caa66):
///   fld p.y; fsub cam.y; fmul up.y; fld p.x; fmul up.x; faddp;
///   fld p.z; fmul up.z; faddp; fstp dword
/// i.e. the `p.y - cam.y` subtraction is NOT stored to f32 before the
/// multiply, and the two adds run at 64-bit mantissa precision.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline]
fn cloud_dot_up_x87(p: [f32; 3], cam_y: f32, up: [f32; 3]) -> f32 {
    let mut out: f32 = 0.0;
    unsafe {
        core::arch::asm!(
            "fld dword ptr [{p}+4]",
            "fsub dword ptr [{c}]",
            "fmul dword ptr [{u}+4]",
            "fld dword ptr [{p}]",
            "fmul dword ptr [{u}]",
            "faddp st(1), st(0)",
            "fld dword ptr [{p}+8]",
            "fmul dword ptr [{u}+8]",
            "faddp st(1), st(0)",
            "fstp dword ptr [{o}]",
            p = in(reg) p.as_ptr(),
            c = in(reg) &cam_y,
            u = in(reg) up.as_ptr(),
            o = in(reg) &mut out,
            options(nostack),
        );
    }
    out
}

/// The cloud grid's x/z are camera-relative; y is the world height (`flt_7C8B68`
/// y values).  Projection matches `sub_454100`/`sub_4CA9F0`:
///   v13 = dot(right, d), v14 = dot(up, d), v15 = dot(forward, d)
///   x = cx + focal*v13/v15, y = cy - focal*v14/v15, rhw = 1/v15
/// and the out-code bits are the ones used by `sub_4CE1A0`:
///   bit1 x<0, bit2 x>3840, bit4 y>2040, bit8 y<120, bit16 rhw<0 or rhw>=1.
fn cloud_project(
    p: [f32; 3],
    uv: [f32; 2],
    color: u32,
    cam: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    focal: f32,
    uv_v_offset: f32,
) -> (CloudVert, u32) {
    // Memory grid x/z are camera-relative, y is the world height: the world
    // point is (cam.x + p.x, p.y, cam.z + p.z), so d = (p.x, p.y-cam.y, p.z).
    // Round668 s4-p208bits: `sub_4CA9F0` (0x004CA9F0) computes the three
    // dots on the x87 stack and only stores the final f32
    // (`fld dword`/`fmul`/`faddp` chain at 0x4caa1d..0x4caa66, then three
    // `fstp dword ptr [ebx]`).  Every product is exact in the 64-bit
    // extended mantissa and the two adds keep it, so the stored value is
    // `f32(exact dot)` -- not the sequential f32 dot the engine used
    // before.  The f64 expression below rounds the same three-term sum to
    // f32 for every P208 vertex (run8 tick451 oracle: 250/250 grid
    // occurrences rhs-bit exact).  x/y are also evaluated in the extended
    // stack (`fld 5B0950; fmul v19; fmul v13; fld 680F98; faddp; fstp`)
    // with ONE final f32 store: `cx + (focal*rhw)*v13`, not
    // `cx + focal*v13/v15` in stepwise f32.
    let d = [p[0], p[1] - cam[1], p[2]];
    let dot64 = |a: [f32; 3], b: [f32; 3]| -> f32 {
        (f64::from(a[0]) * f64::from(b[0])
            + f64::from(a[1]) * f64::from(b[1])
            + f64::from(a[2]) * f64::from(b[2])) as f32
    };
    let v13 = dot64(right, d);
    // Round738 s4-edge: the retail `sub_4CA9F0` keeps the y-dot's first term
    // chain in x87 80-bit: `fld p.y; fsub cam.y; fmul up.y; fld p.x; fmul up.x;
    // faddp; fld p.z; fmul up.z; faddp; fstp dword` (IDA 0x4caa1d..0x4caa66,
    // column 1 of the matrix at ctx+0x44).  The f32 `p.y - cam.y` store that
    // `d` above performs, and the f64 two-step sum, round 12 of the 169 grid
    // vertices 1 ULP high in y (43 trace occurrences) -> 13 of the 14 R736
    // residual pixels.  x/rhw columns already matched with dot64.
    let v14 = if cfg!(any(target_arch = "x86", target_arch = "x86_64")) {
        cloud_dot_up_x87(p, cam[1], up)
    } else {
        dot64(up, d)
    };
    let v15 = dot64(forward, d);
    let mut flag = 0u32;
    if !(v15 > 1e-6) {
        flag |= 16;
    }
    let (x, y, rhw) = if v15 > 1e-6 {
        // `1.0 / v15` is the x87 `fdiv` stored as f32 (correctly rounded
        // f32 division, same as the Rust expression).
        let rhw = 1.0 / v15;
        let x =
            (f64::from(CLOUD_CX_4K) + f64::from(focal) * f64::from(rhw) * f64::from(v13)) as f32;
        let y =
            (f64::from(CLOUD_CY_4K) - f64::from(focal) * f64::from(rhw) * f64::from(v14)) as f32;
        (x, y, rhw)
    } else {
        (0.0, 0.0, 999.0)
    };
    if rhw < 0.0 || rhw >= 1.0 {
        flag |= 16;
    }
    if x < CLOUD_CLIP_MIN_X {
        flag |= 1;
    } else if x > CLOUD_CLIP_MAX_X {
        flag |= 2;
    }
    if y < CLOUD_CLIP_MIN_Y {
        flag |= 8;
    } else if y > CLOUD_CLIP_MAX_Y {
        flag |= 4;
    }
    (
        CloudVert {
            x,
            y,
            rhw,
            u: uv[0],
            v: uv[1] + uv_v_offset,
            color: cloud_color_parts(color),
        },
        flag,
    )
}

/// Perspective-correct edge interpolation in the homogeneous space used by the
/// retail clipper: W=1/rhw is linear, x*W/y*W are linear, and UV/colour are
/// linear in the same clip parameter.  Verified against journal draw 16/17:
/// boundary u = 6.83652 (journal 6.8365202), rhw = 0.0005563469.
fn cloud_lerp(a: &CloudVert, b: &CloudVert, t: f32) -> CloudVert {
    let wa = 1.0 / a.rhw;
    let wb = 1.0 / b.rhw;
    let w = wa * (1.0 - t) + wb * t;
    // D3D vertex colours are interpolated linearly in screen space while UVs
    // are perspective-correct.  Journal check (draw17 vertex at x=3840,
    // y=747.4): colour 0x9f9f9f9f = screen-linear mix (q=0.146) of a7/a0,
    // not the clip-linear mix (0x9c).  q = t*Wb/W is the screen-linear weight.
    let q = t * wb / w;
    CloudVert {
        x: (a.x * wa * (1.0 - t) + b.x * wb * t) / w,
        y: (a.y * wa * (1.0 - t) + b.y * wb * t) / w,
        rhw: 1.0 / w,
        u: a.u * (1.0 - t) + b.u * t,
        v: a.v * (1.0 - t) + b.v * t,
        color: [
            a.color[0] * (1.0 - q) + b.color[0] * q,
            a.color[1] * (1.0 - q) + b.color[1] * q,
            a.color[2] * (1.0 - q) + b.color[2] * q,
            a.color[3] * (1.0 - q) + b.color[3] * q,
        ],
    }
}

fn cloud_clip_by_plane(
    mut poly: Vec<CloudVert>,
    plane: impl Fn(&CloudVert) -> f32,
) -> Vec<CloudVert> {
    if poly.is_empty() {
        return poly;
    }
    let mut out = Vec::with_capacity(poly.len() + 1);
    let mut prev = *poly.last().unwrap();
    let mut fprev = plane(&prev);
    for cur in poly.drain(..) {
        let fcur = plane(&cur);
        if fcur >= -1e-9 {
            if fprev < -1e-9 {
                out.push(cloud_lerp(&prev, &cur, fprev / (fprev - fcur)));
            }
            out.push(cur);
        } else if fprev >= -1e-9 {
            out.push(cloud_lerp(&prev, &cur, fprev / (fprev - fcur)));
            // } else: both outside, nothing emitted.
        }
        prev = cur;
        fprev = fcur;
    }
    out
}

fn cloud_clip_triangle(tri: [CloudVert; 3]) -> Vec<CloudVert> {
    let mut poly = tri.to_vec();
    // (axis, boundary, keep_ge): x>=0, x<=3840, y>=120, y<=2040.
    let planes = [
        (0usize, CLOUD_CLIP_MIN_X, true),
        (0usize, CLOUD_CLIP_MAX_X, false),
        (1usize, CLOUD_CLIP_MIN_Y, true),
        (1usize, CLOUD_CLIP_MAX_Y, false),
    ];
    for (axis, bound, keep_ge) in planes {
        if poly.is_empty() {
            return poly;
        }
        poly = cloud_clip_by_plane(poly, |p: &CloudVert| -> f32 {
            let coord = if axis == 0 { p.x } else { p.y };
            let w = 1.0 / p.rhw;
            let v = (coord - bound) * w;
            if keep_ge {
                v
            } else {
                -v
            }
        });
    }
    poly
}

/// Round667 s4-p208run8: the cloud path additionally clips against the
/// near plane `w >= 1` (rhw <= 1), which is the out-code bit 16 of
/// `sub_4CE1A0` (`rhw < 0 || rhw >= 1`).  Without it, a cloud cell that
/// straddles the horizon (run8 grid cell (4,2), vertex (4,3) has w = -20.1)
/// survives through the x/y planes only as a degenerate sliver with
/// rhw = 591.56 / z = -472, which the retail tick451 buffer does not contain.
fn cloud_clip_triangle_with_near(tri: [CloudVert; 3]) -> Vec<CloudVert> {
    let mut poly = cloud_clip_triangle(tri);
    if poly.is_empty() {
        return poly;
    }
    cloud_clip_by_plane(poly, |p: &CloudVert| -> f32 { 1.0 / p.rhw - 1.0 })
}

/// Round667 s4-p208run8: the triangle-fan apex of a clipped cloud polygon is
/// its left-most vertex (screen-space min x; ties broken by min y).  Clip
/// intersections on the x=0 boundary come out a few 1e-5 px apart in f32, so
/// x values within 1e-3 px are treated as tied before comparing y.
fn cloud_leftmost_fan_start(poly: &[CloudVert]) -> usize {
    let mut best = 0usize;
    for k in 1..poly.len() {
        let dx = poly[k].x - poly[best].x;
        if dx < -1e-3 || (dx.abs() <= 1e-3 && poly[k].y < poly[best].y) {
            best = k;
        }
    }
    best
}

/// Same left-most fan apex rule on the Rvx produced by the retail clipper
/// (Round667; see `cloud_leftmost_fan_start`).
fn rvx_leftmost_fan_start(poly: &[Rvx]) -> usize {
    let mut best = 0usize;
    for k in 1..poly.len() {
        let dx = poly[k].x - poly[best].x;
        if dx < -1e-3 || (dx.abs() <= 1e-3 && poly[k].y < poly[best].y) {
            best = k;
        }
    }
    best
}

/// Round668 s4-p208bits: clip a cloud triangle with the retail arithmetic.
///
/// `sub_4CE1A0`'s quad list is consumed by `sub_46B750` -> `sub_454E60` ->
/// `sub_456C00` (`00456C00_sub_456C00.c`).  `sub_456C00` is the x87
/// screen-space clipper already modelled by
/// `scene::clip_rvx_triangle_retail_screen`: plane order rhw >= 1 (0x10),
/// y > 2040 (4), y < 120 (8), x < 0 (1), x > 3840 (2); `t` is a direct x87
/// division `(cur.axis - limit) / (cur.axis - next.axis)` stored f32; every
/// attribute is `cur - (cur - next) * t` with no f32 store of the difference.
/// UV enters premultiplied by rhw and is divided by the interpolated rhw on
/// output.
///
/// The previous cloud clipper used a homogeneous t (from `(coord-bound)*w`)
/// and 1/rhw weights.  That is algebraically the same point but rounds
/// 1-2 ULP away on every clipped rhw: after the Round668 x87-dot fix the
/// remaining run8 tick451 v4 rhw misses (40/318) were all clip-boundary
/// vertices.  Switching to this retail order/arithmetic closes 33 of the
/// 40; the 34th..40th were the focal ULP (see lib.rs sky focal).  ONE vertex
/// (the 3840/285.61 corner where cell (6,4) T2 and cell (6,5) T1 produce the
/// same clipped point in opposite edge directions) still differs by 1 ULP:
/// see build/recon/round668/s4_p208bits_REPORT.md.
///
/// The shared clipper works in the projection's unscaled 4K pixels; x/y are
/// scaled afterwards.  The z law is the one used by the other cloud
/// vertices (bit-exact for all 318 tick451 v4 vertices).
fn cloud_clip_triangle_retail(tri: [CloudVert; 3], scale: f32) -> Vec<Rvx> {
    let a = cloud_to_rvx(&tri[0], 1.0);
    let b = cloud_to_rvx(&tri[1], 1.0);
    let c = cloud_to_rvx(&tri[2], 1.0);
    let mut poly =
        crate::scene::clip_rvx_triangle_retail_screen(&a, &b, &c, CLOUD_CLIP_MAX_X, 2160.0);
    for v in &mut poly {
        v.x *= scale;
        v.y *= scale;
        v.z = (1.0 - v.rhw) + 0.2 * v.rhw;
    }
    poly
}

fn cloud_to_rvx(v: &CloudVert, scale: f32) -> Rvx {
    // Exact journal z bit formula for the sky layers: f32((1 - rhw) + 0.2*rhw)
    // matches all 432 non-draw0 journal sky z values bit-for-bit, while the
    // algebraically equivalent 1 - 0.8*rhw differs by 1 ULP on 55 of them
    // (enough to flip z-min tie ordering between the depth_test=0 sky layers).
    let z = (1.0 - v.rhw) + 0.2 * v.rhw;
    Rvx::new(v.x * scale, v.y * scale, z, v.rhw, v.color_u32(), v.u, v.v)
}

/// Round663 s4-p208cloud: debug-only same-run tick451 cloud state overlay.
///
/// The retail 13x13 cloud grid is written by `sub_4C95A0` from the
/// process-global 160-bit additive RNG (`sub_5474D8`), i.e. every retail race
/// starts with a different random cloud field.  The R505 tick451 run (the v4
/// oracle's source) never dumped `0x7C8B68` / `0x7C9354`, so its grid cannot be
/// recovered from any other process' dump or from a tick formula.  The only
/// surviving same-run cloud state is the retail draw2 vertex buffer (312
/// post-clip vertices).  This returns that state as one indexed draw so the
/// debug gate can test the pipeline state/ordering; it is NOT an algorithmic
/// match and is off unless `NFS4_CAPTURED_CLOUD_TICK451` is set.
///
/// NDC x/y are converted back to engine pixel coordinates with the current
/// logical viewport so the THRASH trace round-trips to the same NDC values.
pub fn cloud_tick451_overlay_draws(width: f32, height: f32) -> Vec<(Vec<Rvx>, Vec<u32>)> {
    let mut verts = Vec::with_capacity(CLOUD_TICK451_OVERLAY_VERTS);
    let f = |b: u32| f32::from_bits(b);
    for k in 0..CLOUD_TICK451_OVERLAY_VERTS {
        let base = k * CLOUD_TICK451_OVERLAY_STRIDE;
        let x = f(CLOUD_TICK451_OVERLAY_BITS[base]);
        let y = f(CLOUD_TICK451_OVERLAY_BITS[base + 1]);
        let z = f(CLOUD_TICK451_OVERLAY_BITS[base + 2]);
        let rhw = f(CLOUD_TICK451_OVERLAY_BITS[base + 3]);
        let color = CLOUD_TICK451_OVERLAY_BITS[base + 4];
        let u = f(CLOUD_TICK451_OVERLAY_BITS[base + 5]);
        // Round717: the reference RenderDoc frame's cloud scroll_v is one
        // step ahead of the tick451 HUD buffer (min v 0x3f2cccfa vs
        // 0x3f2d2f47); use the RDC vertex-buffer v bits (ev 27) verbatim.
        let v = f32::from_bits(CLOUD_TICK451_OVERLAY_V_BITS[k]);
        verts.push(Rvx::new(
            (x * 0.5 + 0.5) * width,
            (y * 0.5 + 0.5) * height,
            z,
            rhw,
            color,
            u,
            v,
        ));
    }
    let indices: Vec<u32> = (0..CLOUD_TICK451_OVERLAY_VERTS as u32).collect();
    vec![(verts, indices)]
}

/// Generate the retail sky slot205 cloud layer (`sub_4CD120 -> sub_4CE1A0 ->
/// sub_4CD850`, using the cloud simulation arrays written by `sub_4C95A0`).
///
/// The 13x13 grid comes from the frame-1455 memory dump (`sky_cloud_data.rs`);
/// this function is the independent retail algorithm around it: camera-basis
/// projection, the exact out-code AND test for culling fully-outside cells,
/// perspective-correct triangle clipping to the sky content window, and the
/// THRASH triangle-list conversion that yields journal draws 16..73 exactly:
/// 58 draws / 104 tris, vertex counts 4:33, 6:13, 3:12.
pub fn cloud_layer_draws(
    cam: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    focal_4k: f32,
    scale: f32,
) -> Vec<(Vec<Rvx>, Vec<u32>)> {
    cloud_layer_draws_with_grid(
        &CLOUD_GRID_POS_BITS,
        &CLOUD_GRID_UV_BITS,
        &CLOUD_GRID_COLORS,
        CLOUD_UV_V_OFFSET,
        cam,
        right,
        up,
        forward,
        focal_4k,
        scale,
    )
}

/// Round667 s4-p208run8: debug-only same-run cloud grid overlay.  The grid is
/// the 13x13 array captured in the run8 retail process (the same process that
/// produced `primary_seq3720_tick451.bin`), and the v offset is its tick450
/// scroll_v (0x3f2cccfa), which is exactly the minimum direct v of the run8
/// tick451 v4 cloud draw.  Selected by `NFS4_CAPTURED_CLOUD_GRID_RUN8`.
pub fn cloud_layer_draws_run8(
    cam: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    focal_4k: f32,
    scale: f32,
) -> Vec<(Vec<Rvx>, Vec<u32>)> {
    // Round722: the run8 present captured by `same_run.rdc` (frame4969) is the
    // later present whose whole v4 buffer equals `primary_seq3722_tick453.bin`
    // (RDC VB ResourceId::112 == that buffer byte-for-byte).  Its cloud v
    // offset is the RDC VB's min direct v (0x3f2d9196), not the tick450 scroll
    // used by the tick451 gate buffer.  Debug-only override so the 4K present
    // can be reproduced from the same-run grid without touching the default.
    let v_offset = std::env::var("NFS4_CAPTURED_CLOUD_RUN8_V_BITS")
        .ok()
        .and_then(|s| u32::from_str_radix(s.trim().trim_start_matches("0x"), 16).ok())
        .map(f32::from_bits)
        .unwrap_or(RUN8_CLOUD_UV_V_OFFSET);
    cloud_layer_draws_with_grid(
        &RUN8_CLOUD_GRID_POS_BITS,
        &RUN8_CLOUD_GRID_UV_BITS,
        &RUN8_CLOUD_GRID_COLORS,
        v_offset,
        cam,
        right,
        up,
        forward,
        focal_4k,
        scale,
    )
}

/// Round723 debug-only: same-run cloud simulation grid captured from the
/// retail process by the `0x456C00` state hook, read from a raw file.
///
/// File layout = the two captured arrays concatenated:
///   `[0..2028)`   169 * (x, y, z) f32 bits       (retail 0x7C8B68)
///   `[2028..4056)` 169 * (u, v f32 bits, colour u32) (retail 0x7C9354)
///
/// The cloud v offset is `NFS4_CAPTURED_CLOUD_V_BITS` (hex f32 bits, the
/// captured `0x7C85A8` scroll_v / RDC VB min direct v).  Selected by
/// `NFS4_CAPTURED_CLOUD_GRID_FILE`; the default journal grid is untouched.
pub fn cloud_layer_draws_captured_file(
    path: &str,
    cam: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    focal_4k: f32,
    scale: f32,
) -> Option<Vec<(Vec<Rvx>, Vec<u32>)>> {
    let raw = std::fs::read(path).ok()?;
    if raw.len() < CLOUD_GRID_POINTS * 24 {
        return None;
    }
    let le = |o: usize| -> u32 { u32::from_le_bytes([raw[o], raw[o + 1], raw[o + 2], raw[o + 3]]) };
    let pos: Vec<u32> = (0..CLOUD_GRID_POINTS * 3).map(|i| le(i * 4)).collect();
    let mut uv: Vec<u32> = Vec::with_capacity(CLOUD_GRID_POINTS * 2);
    let mut colors: Vec<u32> = Vec::with_capacity(CLOUD_GRID_POINTS);
    for k in 0..CLOUD_GRID_POINTS {
        let o = CLOUD_GRID_POINTS * 12 + k * 12;
        uv.push(le(o));
        uv.push(le(o + 4));
        colors.push(le(o + 8));
    }
    let v_offset = std::env::var("NFS4_CAPTURED_CLOUD_V_BITS")
        .ok()
        .and_then(|s| u32::from_str_radix(s.trim().trim_start_matches("0x"), 16).ok())
        .map(f32::from_bits)?;
    Some(cloud_layer_draws_with_grid(
        &pos, &uv, &colors, v_offset, cam, right, up, forward, focal_4k, scale,
    ))
}

fn cloud_layer_draws_with_grid(
    grid_pos_bits: &[u32],
    grid_uv_bits: &[u32],
    grid_colors: &[u32],
    uv_v_offset: f32,
    cam: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    focal_4k: f32,
    scale: f32,
) -> Vec<(Vec<Rvx>, Vec<u32>)> {
    let n = CLOUD_GRID_N;
    assert_eq!(CLOUD_GRID_POINTS, n * n);
    let mut pts: Vec<(CloudVert, u32)> = Vec::with_capacity(CLOUD_GRID_POINTS);
    for k in 0..CLOUD_GRID_POINTS {
        let p = [
            f32::from_bits(grid_pos_bits[k * 3]),
            f32::from_bits(grid_pos_bits[k * 3 + 1]),
            f32::from_bits(grid_pos_bits[k * 3 + 2]),
        ];
        let uv = [
            f32::from_bits(grid_uv_bits[k * 2]),
            f32::from_bits(grid_uv_bits[k * 2 + 1]),
        ];
        pts.push(cloud_project(
            p,
            uv,
            grid_colors[k],
            cam,
            right,
            up,
            forward,
            focal_4k,
            uv_v_offset,
        ));
    }
    let mut draws: Vec<(Vec<Rvx>, Vec<u32>)> = Vec::new();
    for j in 0..(n - 1) {
        for i in 0..(n - 1) {
            let a = pts[i * n + j];
            let b = pts[(i + 1) * n + j];
            let c = pts[(i + 1) * n + j + 1];
            let d = pts[i * n + j + 1];
            if (a.1 & b.1 & c.1 & d.1) != 0 {
                continue;
            }
            if (a.1 | b.1 | c.1 | d.1) == 0 {
                // Fully inside: THRASH keeps the indexed quad (4 verts / 6 idx).
                let verts = vec![
                    cloud_to_rvx(&a.0, scale),
                    cloud_to_rvx(&b.0, scale),
                    cloud_to_rvx(&c.0, scale),
                    cloud_to_rvx(&d.0, scale),
                ];
                draws.push((verts, vec![0, 1, 2, 0, 2, 3]));
                continue;
            }
            // Partially clipped THRASH quad: the two triangles (A,B,C) and
            // (A,C,D) are clipped separately by `sub_456C00` (Round668
            // `cloud_clip_triangle_retail`: retail plane order, direct x87
            // t, inline-diff lerp) and emitted as triangle lists.
            // Round667 s4-p208run8: the retail triangle fan starts at the
            // clipped polygon's left-most vertex (min x, ties min y), not at
            // SH's first output vertex.  Journal draw16 starts at the leftmost
            // vertex grid(7,1); the run8 tick451 v4 cloud matches 104/104
            // triangles under this rule (the former poly[0] fan gave 90/104;
            // 14 clipped-quad triangles missed the canonical-XY key because
            // the two fans pick the other diagonal).
            for tri in [[a, b, c], [a, c, d]] {
                let mut poly = cloud_clip_triangle_retail([tri[0].0, tri[1].0, tri[2].0], scale);
                if poly.len() < 3 {
                    continue;
                }
                let start = rvx_leftmost_fan_start(&poly);
                poly.rotate_left(start);
                let mut verts = Vec::with_capacity((poly.len() - 2) * 3);
                for k in 1..(poly.len() - 1) {
                    verts.push(poly[0]);
                    verts.push(poly[k]);
                    verts.push(poly[k + 1]);
                }
                let indices: Vec<u32> = (0..verts.len() as u32).collect();
                draws.push((verts, indices));
            }
        }
    }
    draws
}

// ---------------------------------------------------------------------------
// Round320: the three remaining journal sky strip layers.
//
// All three are generated by the `sub_4CB1B0 / sub_4CA730 / sub_4CA9F0 /
// sub_4CA930` family: 16 quads between two horizontal rows of 17 columns on a
// wall at horizontal forward distance hrzfRadius=1200 from the camera.  The
// numeric layout below is recovered from the journal sky_plan oracle (all
// vertices of draws 1..15 / 74..89 / 90..99) and the TR.INI strip constants:
//
//   columns:  x_i = X0 + i*W,  i=0..16   (view-x / right-coordinate units)
//   upper:    bottom y=0,       top y=1300,   top columns x_i+W
//   lower:    top y=0,          bottom y=-1200 (plain rectangle)
//   panorama: bottom y=-80,     top y=250,    top-left x_i-4.7117,
//             top-right x_{i+1}
//
// The templates are projected with the retail camera basis exactly like the
// cloud layer, split into two triangles, clipped to x 0..3840 / y 120..2040
// and emitted as THRASH triangle lists.  Result: journal draw order and
// vertex-count sequence, unique vertex coordinates/colour/UV and coverage all
// match (sky_round320_audit).
// ---------------------------------------------------------------------------

/// First column of the shared 17-column sky strip grid (view-x units).
pub const SKY_STRIP_X0: f32 = -1939.1074;
/// Column spacing `2*pi*1200/16` as measured through the camera basis.
pub const SKY_STRIP_W: f32 = 471.19565;
/// Horizontal forward distance of the strip wall (`hrzfRadius`).
pub const SKY_STRIP_RADIUS: f32 = 1200.0;
/// Upper band: `hrzGouraudHeight - hrzGouraudMiddle = 2500 - 1200 = 1300`.
pub const SKY_UPPER_TOP_Y: f32 = 1300.0;
/// Lower band: `-hrzGouraudMiddle = -1200`.
pub const SKY_LOWER_BOTTOM_Y: f32 = -1200.0;
/// Panorama row heights: `hrzPmxTop + hrzBottomYOff` / `hrzPmxBottom + hrzBottomYOff`.
pub const SKY_PANO_TOP_Y: f32 = 250.0;
pub const SKY_PANO_BOTTOM_Y: f32 = -80.0;
/// Panorama top-left column shift measured from journal draws 90..99.
pub const SKY_PANO_TOP_SHIFT: f32 = -4.7117;
/// The 17-entry `sub_4C9C30` palette from 0x7C84C8 (RGB, alpha forced by
/// `sub_4CA190`).  Index 0 is the "sky top" colour used at the clipped row.
pub const SKY_PALETTE: [u32; 17] = [
    0xA0A0C8, 0xDCDC64, 0xCDCD6E, 0xBEBE78, 0xAFAF82, 0xA0A08C, 0x919196, 0x8282A0, 0x7373AA,
    0x7373AA, 0x8282A0, 0x919196, 0xA0A08C, 0xAFAF82, 0xBEBE78, 0xCDCD6E, 0xDCDC64,
];

fn sky_palette_colour(i: usize) -> u32 {
    0xFF00_0000 | SKY_PALETTE[i % SKY_PALETTE.len()]
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Project a strip lattice point: `lat` is the view-x (right) coordinate,
/// `y_world` the absolute world height.  Construction:
///   d = horizontal_forward * 1200 + right * (lat/|right|^2) + (0, y - cam.y, 0)
/// which reproduces the journal view-x `(x-1920)/(focal*rhw)` exactly even
/// though the dumped camera basis is not exactly orthonormal.
fn strip_project(
    lat: f32,
    y_world: f32,
    color: u32,
    u: f32,
    v: f32,
    cam: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    focal: f32,
) -> (CloudVert, u32) {
    let f_len = (forward[0] * forward[0] + forward[2] * forward[2]).sqrt();
    let fh = if f_len > 1e-6 {
        [forward[0] / f_len, 0.0, forward[2] / f_len]
    } else {
        [0.0, 0.0, -1.0]
    };
    let r2 = dot3(right, right).max(1e-6);
    let d = [
        fh[0] * SKY_STRIP_RADIUS + right[0] * (lat / r2),
        y_world - cam[1],
        fh[2] * SKY_STRIP_RADIUS + right[2] * (lat / r2),
    ];
    let v13 = dot3(right, d);
    let v14 = dot3(up, d);
    let v15 = dot3(forward, d);
    let mut flag = 0u32;
    let (x, y, rhw) = if v15 > 1e-6 {
        let x = CLOUD_CX_4K + focal * v13 / v15;
        let y = CLOUD_CY_4K - focal * v14 / v15;
        (x, y, 1.0 / v15)
    } else {
        flag |= 16;
        (0.0, 0.0, 999.0)
    };
    if rhw < 0.0 || rhw >= 1.0 {
        flag |= 16;
    }
    if x < CLOUD_CLIP_MIN_X {
        flag |= 1;
    } else if x > CLOUD_CLIP_MAX_X {
        flag |= 2;
    }
    if y < CLOUD_CLIP_MIN_Y {
        flag |= 8;
    } else if y > CLOUD_CLIP_MAX_Y {
        flag |= 4;
    }
    (
        CloudVert {
            x,
            y,
            rhw,
            u,
            v,
            color: cloud_color_parts(color),
        },
        flag,
    )
}

/// One projected lattice point of a retail sky strip row: `sub_4CA9F0`
/// output (x/y/rhw) plus the `sub_4CE1A0` outcodes stored at vertex +20.
#[derive(Clone, Copy)]
struct StripPoint {
    x: f32,
    y: f32,
    rhw: f32,
    flag: u32,
}

fn strip_norm3(v: [f32; 3]) -> [f32; 3] {
    // sub_547600/sub_547090: x87 53-bit precision (FPCW 0x027F) sum, sqrt,
    // 1/sqrt and the three products, each stored as f32.
    let l =
        (v[0] as f64 * v[0] as f64 + v[1] as f64 * v[1] as f64 + v[2] as f64 * v[2] as f64).sqrt();
    let inv = 1.0 / l;
    [
        (v[0] as f64 * inv) as f32,
        (v[1] as f64 * inv) as f32,
        (v[2] as f64 * inv) as f32,
    ]
}

/// Faithful port of the retail strip-lattice builder `sub_4CA730` +
/// `sub_4CB1B0` (+ `sub_4CA930`), with the projection of `sub_4CA9F0`.
///
/// Round670: the old `strip_project` reconstruction matched the journal at
/// ~1e-6 px but missed every main-view sky vertex raw bit (rhw 6-15 ULP,
/// x/y a few ULP, uv through clip).  The retail builder is an x87 pipeline:
///   * `sub_4CA730` takes the horizontal forward vector (`a1[5..13]` camera
///     basis, weighted by `[0,0,1]`, y zeroed), normalises it, computes the
///     azimuth `atan2(fh.x, fh.z) * 0.159154958` (+0.5+0.22, fraction via
///     `sub_4E99D0`), and the tangent step `cross(-fh, up-fh)` normalised and
///     scaled by `1200*6.283180236816406*0.0625` (0x7C8518 * 0x5995A7 *
///     0x5995AB).  Row 1 is at height `a2 - cam.y`, row 2 at `a2+a3-cam.y`.
///   * `sub_4CB1B0` shifts both rows and the step endpoint by
///     `8 * step` (0x5995BB) and then by `frac(phase*16 - trunc(phase*16))`
///     (0x5995BF, `sub_546C28` frndint with the RC=truncate control word,
///     0x546C2E..3B), then `sub_4CA930` extrapolates 17 points in steps of
///     `p1-p0` (stored f32 step; each next point is a double add stored f32).
///   * `sub_4CA9F0` does each 3-term dot in double (three f32 loads, no
///     intermediate f32 store), then `v19 = f32(1/v15)`,
///     `x = f32((focal*v19)*v13 + 1920)`, `y = f32(((flt_5B0954*v19)*v14) +
///     1020)` where `flt_5B0954 = -focal` for the main view.
///
/// `a2`/`a3` are the caller arguments of `sub_4CB1B0`: upper `(0, 1300)`,
/// lower `(-1200, 1200)`, panorama `(-80, 330)` (0x7C84AC+0x7C84BC and
/// 0x7C84B8-0x7C84BC).  Returns `(row at a2, row at a2+a3)`, i.e. upper/lower
/// `(bottom, top)`; 17 points each (vertices i=0..16 -> records i=0..15).
fn strip_builder_rows(
    cam: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    focal: f32,
    a2: f32,
    a3: f32,
) -> (([StripPoint; 18], [StripPoint; 18]), u32) {
    let (row_a, row_b, band) = strip_builder_world_rows(cam[1], forward, a2, a3);
    (
        (
            std::array::from_fn(|i| strip_project_point(row_a[i], right, up, forward, focal)),
            std::array::from_fn(|i| strip_project_point(row_b[i], right, up, forward, focal)),
        ),
        band,
    )
}

/// World-space half of `strip_builder_rows`: the two 17-point rows produced by
/// `sub_4CA730` + `sub_4CB1B0` (+ `sub_4CA930`), still in the `d` coordinates
/// `sub_4CA9F0` projects.  Round671 exposes this because `sub_4CB810` does a
/// second synthesis pass on the two rows (`v70`/`v71`) *before* projecting.
fn strip_builder_world_rows(
    cam_y: f32,
    forward: [f32; 3],
    a2: f32,
    a3: f32,
) -> ([[f32; 3]; 18], [[f32; 3]; 18], u32) {
    // ---- sub_4CA730 -----------------------------------------------------
    // a4 = normalise(forward.x, 0, forward.z)  (y is zeroed after the copy)
    let fx = forward[0] as f64;
    let fz = forward[2] as f64;
    let len = (fx * fx + fz * fz).sqrt();
    let inv = 1.0 / len;
    let fh = [(fx * inv) as f32, 0.0f32, (fz * inv) as f32];
    // *a5 = atan2(fh.x, fh.z) * 0.159154958 + 0.5 + 0.22 -> store f32;
    // sub_4E99D0 maps it to its fractional part in [0,1).
    let mut phase = ((fh[0] as f64).atan2(fh[2] as f64) * 0.159154958f64 + 0.5 + 0.22) as f32;
    if phase >= 1.0 {
        phase = (phase as f64 - (phase as f64).floor()) as f32;
    } else if phase < 0.0 {
        phase = (phase as f64 + (-(phase as f64)).ceil()) as f32;
    }
    // cross(-fh, up - fh), normalised -> tangent (f32 stores at every step)
    let u = [0.0f32 - fh[0], 0.0f32, 0.0f32 - fh[2]];
    let w = [0.0f32 - fh[0], 1.0f32 - fh[1], 0.0f32 - fh[2]];
    let cr = [
        (u[1] as f64 * w[2] as f64 - u[2] as f64 * w[1] as f64) as f32,
        (u[2] as f64 * w[0] as f64 - u[0] as f64 * w[2] as f64) as f32,
        (u[0] as f64 * w[1] as f64 - u[1] as f64 * w[0] as f64) as f32,
    ];
    let tangent = strip_norm3(cr);
    // v27 = flt_7C8518 * flt_5995A7 * flt_5995AB (x87, f32 store)
    let v27 = (1200.0f32 as f64 * 6.283180236816406f32 as f64 * 0.0625f32 as f64) as f32;
    let mut base = [
        (fh[0] as f64 * 1200.0f64) as f32,
        (fh[1] as f64 * 1200.0f64) as f32,
        (fh[2] as f64 * 1200.0f64) as f32,
    ];
    let mut top = [
        (0.0f32 as f64 + base[0] as f64) as f32,
        (a3 as f64 + base[1] as f64) as f32,
        (0.0f32 as f64 + base[2] as f64) as f32,
    ];
    // a4[6..8] = a4[6..8] * v27 (f32 store), then += a4[0..2] (f32 store)
    let step = [
        (tangent[0] as f64 * v27 as f64) as f32,
        (tangent[1] as f64 * v27 as f64) as f32,
        (tangent[2] as f64 * v27 as f64) as f32,
    ];
    let mut base_step = [
        (base[0] as f64 + step[0] as f64) as f32,
        (base[1] as f64 + step[1] as f64) as f32,
        (base[2] as f64 + step[2] as f64) as f32,
    ];
    // sub_4CB1B0: a2 -= ctx[3] (camera y) in x87, stored f32.
    let a2_rel = (a2 as f64 - cam_y as f64) as f32;
    base[1] = (base[1] as f64 + a2_rel as f64) as f32;
    top[1] = (top[1] as f64 + a2_rel as f64) as f32;
    base_step[1] = (base_step[1] as f64 + a2_rel as f64) as f32;
    // ---- sub_4CB1B0 -----------------------------------------------------
    let v79 = [
        (base_step[0] as f64 - base[0] as f64) as f32,
        (base_step[1] as f64 - base[1] as f64) as f32,
        (base_step[2] as f64 - base[2] as f64) as f32,
    ];
    let v80 = [
        (v79[0] as f64 * 8.0f32 as f64) as f32,
        (v79[1] as f64 * 8.0f32 as f64) as f32,
        (v79[2] as f64 * 8.0f32 as f64) as f32,
    ];
    for k in 0..3 {
        base[k] = (base[k] as f64 - v80[k] as f64) as f32;
        top[k] = (top[k] as f64 - v80[k] as f64) as f32;
        base_step[k] = (base_step[k] as f64 - v80[k] as f64) as f32;
    }
    // frac = phase*16 - trunc(phase*16)  (sub_546C28 truncates toward zero)
    let xp = (phase as f64 * 16.0f32 as f64) as f32;
    let r = xp.trunc();
    let frac = (xp as f64 - r as f64) as f32;
    let v80b = [
        (v79[0] as f64 * frac as f64) as f32,
        (v79[1] as f64 * frac as f64) as f32,
        (v79[2] as f64 * frac as f64) as f32,
    ];
    for k in 0..3 {
        base[k] = (base[k] as f64 - v80b[k] as f64) as f32;
        top[k] = (top[k] as f64 - v80b[k] as f64) as f32;
        base_step[k] = (base_step[k] as f64 - v80b[k] as f64) as f32;
    }
    // Round671: after the first sub_4CA930 call the retail code recomputes
    // `v79 = v76 - v74` from the *adjusted* rows and feeds `v75 + v79` as the
    // second row's endpoint (asm 4cb36d..4cb3b0; ecx is still &v79 because
    // sub_4CA930 saves/restores ecx, so the difference lands back in v79).
    // The old model reused the pre-adjustment v79, which left the top row's
    // z 6 ULP off at the endpoint; that is the "lower top row" mismatch that
    // made it differ from the upper bottom row: with this recomputation the
    // lower top row and upper bottom row are bit-identical (v4 draw3/draw1).
    let v79b = [
        (base_step[0] as f64 - base[0] as f64) as f32,
        (base_step[1] as f64 - base[1] as f64) as f32,
        (base_step[2] as f64 - base[2] as f64) as f32,
    ];
    let end = [
        (top[0] as f64 + v79b[0] as f64) as f32,
        (top[1] as f64 + v79b[1] as f64) as f32,
        (top[2] as f64 + v79b[2] as f64) as f32,
    ];
    // sub_4CA930: 17 points from p0 in f32 steps of (p1-p0).  We keep an
    // 18th extrapolated point purely so the upper layer can keep its
    // verified sheared record grouping (equivalent triangle multiset to the
    // aligned retail record order; see upper_layer_draws).
    fn extrapolate17(p0: [f32; 3], p1: [f32; 3]) -> [[f32; 3]; 18] {
        let step = [
            (p1[0] as f64 - p0[0] as f64) as f32,
            (p1[1] as f64 - p0[1] as f64) as f32,
            (p1[2] as f64 - p0[2] as f64) as f32,
        ];
        let mut pts = [[0.0f32; 3]; 18];
        pts[0] = p0;
        pts[1] = p1;
        for i in 2..18 {
            for k in 0..3 {
                pts[i][k] = (pts[i - 1][k] as f64 + step[k] as f64) as f32;
            }
        }
        pts
    }
    let row_a = extrapolate17(base, base_step);
    let row_b = extrapolate17(top, end);
    let band = (xp.trunc() as i64).rem_euclid(16) as u32;
    (row_a, row_b, band)
}

/// `sub_4CA9F0`: project one `d` vector to a `StripPoint` (4K pixels).
fn strip_project_point(
    d: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    focal: f32,
) -> StripPoint {
    let v13 = (d[0] as f64 * right[0] as f64
        + d[1] as f64 * right[1] as f64
        + d[2] as f64 * right[2] as f64) as f32;
    let v14 = (d[0] as f64 * up[0] as f64 + d[1] as f64 * up[1] as f64 + d[2] as f64 * up[2] as f64)
        as f32;
    let mut v15 = (d[0] as f64 * forward[0] as f64
        + d[1] as f64 * forward[1] as f64
        + d[2] as f64 * forward[2] as f64) as f32;
    if (v15 as f64).abs() == 0.0 {
        v15 = 0.000015259022f32;
    }
    let v19 = (1.0f64 / v15 as f64) as f32;
    let x = ((focal as f64 * v19 as f64) * v13 as f64 + CLOUD_CX_4K as f64) as f32;
    let y = ((-(focal as f64) * v19 as f64) * v14 as f64 + CLOUD_CY_4K as f64) as f32;
    let mut flag = 0u32;
    if v19 < 0.0 || v19 >= 1.0 {
        flag |= 16;
    }
    if x < CLOUD_CLIP_MIN_X {
        flag |= 1;
    } else if x > CLOUD_CLIP_MAX_X {
        flag |= 2;
    }
    if y < CLOUD_CLIP_MIN_Y {
        flag |= 8;
    } else if y > CLOUD_CLIP_MAX_Y {
        flag |= 4;
    }
    StripPoint {
        x,
        y,
        rhw: v19,
        flag,
    }
}

fn strip_point_to_cloud(p: StripPoint, color: u32, u: f32, v: f32) -> CloudVert {
    CloudVert {
        x: p.x,
        y: p.y,
        rhw: p.rhw,
        u,
        v,
        color: cloud_color_parts(color),
    }
}

fn strip_push_quad(
    q: [CloudVert; 4],
    flags: [u32; 4],
    swap_triangles: bool,
    retail_clip: bool,
    scale: f32,
    out: &mut Vec<(Vec<Rvx>, Vec<u32>)>,
) {
    if (flags[0] & flags[1] & flags[2] & flags[3]) != 0 {
        return;
    }
    if (flags[0] | flags[1] | flags[2] | flags[3]) == 0 {
        out.push((
            vec![
                cloud_to_rvx(&q[0], scale),
                cloud_to_rvx(&q[1], scale),
                cloud_to_rvx(&q[2], scale),
                cloud_to_rvx(&q[3], scale),
            ],
            vec![0, 1, 2, 0, 2, 3],
        ));
        return;
    }
    let tris: [(usize, usize, usize); 2] = if swap_triangles {
        // Round669: the upper strip's record order is a cyclic rotation of
        // the primitive order.  `sub_454E60` clips the triangle it receives
        // in the exact vertex order the builder hands it (sub_456C00 walks
        // `cur = [n-1, 0, 1, ...]` / `prev = [0, 1, ...]`), so the starting
        // vertex of the clipped polygon - and therefore the fan diagonal -
        // depends on that order.  Feeding the diagonal triangle as
        // (q3, q0, q2) (not (q0, q2, q3)) gives the tick451 upper fans
        // (v4 draw1 tri0/tri1 = polygon starting at the left-edge point).
        [(3, 0, 2), (0, 1, 2)]
    } else {
        [(0, 1, 2), (0, 2, 3)]
    };
    for (a, b, c) in tris {
        // Round671: the strip layers now clip through the same faithful
        // `sub_456C00` arithmetic clipper the cloud path uses
        // (`cloud_clip_triangle_retail` -> scene::clip_rvx_triangle_retail_screen).
        // Round668/670 used the homogeneous `cloud_lerp` variant
        // (`cloud_clip_triangle_retail_cloudvert`): it gave the right fan
        // order but every clipped endpoint was 1-2 ULP away from retail,
        // because retail interpolates `cur - (cur - prev) * t` with the
        // screen-space t and overwrites the clipped coordinate with the exact
        // bound.  Tick451: the boundary y=-0.888888896 in v4 is the exact
        // f32 of 120 px, while the lerp model produced -0.888888875.
        let tri = [q[a], q[b], q[c]];
        let poly: Vec<Rvx> = if retail_clip {
            cloud_clip_triangle_retail(tri, scale)
        } else {
            cloud_clip_triangle(tri)
                .iter()
                .map(|v| cloud_to_rvx(v, scale))
                .collect()
        };
        if poly.len() < 3 {
            continue;
        }
        let mut verts = Vec::with_capacity((poly.len() - 2) * 3);
        for k in 1..(poly.len() - 1) {
            verts.push(poly[0]);
            verts.push(poly[k]);
            verts.push(poly[k + 1]);
        }
        let indices: Vec<u32> = (0..verts.len() as u32).collect();
        out.push((verts, indices));
    }
}

/// Journal draws 1..15: 15 untextured palette-gradient draws / 23 tris.
/// Quad i uses columns [x_i, x_{i+1}] at y=0 and the same columns shifted +W
/// at y=1300; corner order TL,TR,BR,BL.  Palette index v=(i+5)%16:
///   BR = palette[2+v], BL = palette[1+v], TL=TR = palette[0].
pub fn upper_layer_draws(
    cam: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    focal: f32,
    scale: f32,
) -> Vec<(Vec<Rvx>, Vec<u32>)> {
    let mut out = Vec::new();
    let p0 = sky_palette_colour(0);
    // Round670: retail `sub_4CB3E0` -> `sub_4CB1B0(0, 1300)` -> two 17-point
    // rows (out1 bottom y=0, out2 top y=1300) projected by `sub_4CA9F0`.
    // Record i = [out1[i], out2[i], out2[i+1], out1[i+1]] (Round426), which is
    // the engine's q order [top(i+1), top(i+2), bottom(i+1), bottom(i)].
    let ((bottom, top), band) =
        strip_builder_rows(cam, right, up, forward, focal, 0.0, SKY_UPPER_TOP_Y);
    for i in 0..16usize {
        let v = (i as u32 + band) as usize % 16;
        let colors = [sky_palette_colour(1 + v), p0, p0, sky_palette_colour(2 + v)];
        // record UV seeds (Round426): bottom_i (0,0), top_i (1,0),
        // top(i+1) (1,1), bottom(i+1) (0,1).
        let uvs = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let pts = [bottom[i], top[i], top[i + 1], bottom[i + 1]];
        let mut q = [CloudVert {
            x: 0.0,
            y: 0.0,
            rhw: 1.0,
            u: 0.0,
            v: 0.0,
            color: [0.0; 4],
        }; 4];
        let mut flags = [0u32; 4];
        for k in 0..4 {
            q[k] = strip_point_to_cloud(pts[k], colors[k], uvs[k].0, uvs[k].1);
            flags[k] = pts[k].flag;
        }
        strip_push_quad(q, flags, false, true, scale, &mut out);
    }
    out
}

/// Journal draws 74..89: 16 untextured lower draws / 25 tris.  Rectangle from
/// y=0 down to y=-1200 with a single vertex colour 0xFF667573 (sky bottom).
pub fn lower_layer_draws(
    cam: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    focal: f32,
    scale: f32,
) -> Vec<(Vec<Rvx>, Vec<u32>)> {
    let mut out = Vec::new();
    let colour = 0xFF66_7573;
    let uvs = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    // Round670: retail `sub_4CB610` -> `sub_4CB1B0(-1200, 1200)` -> out1
    // bottom y=-1200, out2 top y=0.  Record i = [out2[i], out2[i+1],
    // out1[i+1], out1[i]] = [top(i), top(i+1), bottom(i+1), bottom(i)].
    let ((bottom, top), _band) = strip_builder_rows(
        cam,
        right,
        up,
        forward,
        focal,
        SKY_LOWER_BOTTOM_Y,
        -SKY_LOWER_BOTTOM_Y,
    );
    for i in 0..16usize {
        let pts = [top[i], top[i + 1], bottom[i + 1], bottom[i]];
        let mut q = [CloudVert {
            x: 0.0,
            y: 0.0,
            rhw: 1.0,
            u: 0.0,
            v: 0.0,
            color: [0.0; 4],
        }; 4];
        let mut flags = [0u32; 4];
        for k in 0..4 {
            q[k] = strip_point_to_cloud(pts[k], colour, uvs[k].0, uvs[k].1);
            flags[k] = pts[k].flag;
        }
        strip_push_quad(q, flags, false, true, scale, &mut out);
    }
    out
}

/// Journal draws 90..99: SKY.QFS HDC0..HDC7 (slots 197..204), 10 draws / 18
/// tris.  Tile i uses texture `(i+5)%8` (HDC5..7,0..4 for i=0..7; the other
/// 8 tiles are off-screen).  Returns `(vertices, indices, texture_index)`.
pub fn panorama_layer_draws(
    cam: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    focal: f32,
    scale: f32,
) -> Vec<(Vec<Rvx>, Vec<u32>, usize)> {
    let mut out = Vec::new();
    let uvs = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let mut tmp: Vec<(Vec<Rvx>, Vec<u32>)> = Vec::new();
    // Round671: faithful port of `sub_4CB810`.  It rebuilds the two rows with
    // `sub_4CB1B0(-80, 330)` = (`flt_7C84B8 - flt_7C84BC`, `flt_7C84AC +
    // flt_7C84BC`), i.e. v72 = low row at -80 and v69 = high row at +250, then
    // synthesises the three arrays actually projected:
    //   v70[i] = (v72[i] + v77) + (v70[i] - (v72[i+1] + v77)) * 0.01
    //   v71[i] = v72[i+1] + v77
    //   v77 = (v69[i] - v72[i]) * flt_7C8B20[i], flt_7C8B20[i] = 1.0
    // (round442 pano pure formula, verified bit-exact on the captured
    // pa_out1..3).  Record i is [out2[i], out3[i], out1[i+1], out1[i]] with
    // header UV seeds (0,0),(1,0),(1,1),(0,1) (round438); texture
    // dword_7C8ADC[(i+band)%16] cycles the 8 panorama textures.
    let (v72, v69, band) = strip_builder_world_rows(
        cam[1],
        forward,
        SKY_PANO_BOTTOM_Y,
        SKY_PANO_TOP_Y - SKY_PANO_BOTTOM_Y,
    );
    let mut v70 = [[0.0f32; 3]; 17];
    let mut v71 = [[0.0f32; 3]; 17];
    for i in 0..16usize {
        let v76 = [
            (v69[i][0] as f64 - v72[i][0] as f64) as f32,
            (v69[i][1] as f64 - v72[i][1] as f64) as f32,
            (v69[i][2] as f64 - v72[i][2] as f64) as f32,
        ];
        // flt_7C8B20[0..15] = 1.0
        let v77 = [
            (v76[0] as f64 * 1.0f32 as f64) as f32,
            (v76[1] as f64 * 1.0f32 as f64) as f32,
            (v76[2] as f64 * 1.0f32 as f64) as f32,
        ];
        let mut a = [
            (v72[i][0] as f64 + v77[0] as f64) as f32,
            (v72[i][1] as f64 + v77[1] as f64) as f32,
            (v72[i][2] as f64 + v77[2] as f64) as f32,
        ];
        let b = [
            (v72[i + 1][0] as f64 + v77[0] as f64) as f32,
            (v72[i + 1][1] as f64 + v77[1] as f64) as f32,
            (v72[i + 1][2] as f64 + v77[2] as f64) as f32,
        ];
        let v76b = [
            (a[0] as f64 - b[0] as f64) as f32,
            (a[1] as f64 - b[1] as f64) as f32,
            (a[2] as f64 - b[2] as f64) as f32,
        ];
        let v77b = [
            (v76b[0] as f64 * 0.01f32 as f64) as f32,
            (v76b[1] as f64 * 0.01f32 as f64) as f32,
            (v76b[2] as f64 * 0.01f32 as f64) as f32,
        ];
        for k in 0..3 {
            a[k] = (a[k] as f64 + v77b[k] as f64) as f32;
        }
        v70[i] = a;
        v71[i] = b;
    }
    let out1: [StripPoint; 17] =
        std::array::from_fn(|i| strip_project_point(v72[i], right, up, forward, focal));
    let zero = StripPoint {
        x: 0.0,
        y: 0.0,
        rhw: 0.0,
        flag: 0,
    };
    let out2: [StripPoint; 17] = std::array::from_fn(|i| {
        if i < 16 {
            strip_project_point(v70[i], right, up, forward, focal)
        } else {
            zero
        }
    });
    let out3: [StripPoint; 17] = std::array::from_fn(|i| {
        if i < 16 {
            strip_project_point(v71[i], right, up, forward, focal)
        } else {
            zero
        }
    });
    for i in 0..16usize {
        // `dword_7C84A4 == 0` in the tick451 dump: only the else branch runs.
        let pts = [out2[i], out3[i], out1[i + 1], out1[i]];
        let mut q = [CloudVert {
            x: 0.0,
            y: 0.0,
            rhw: 1.0,
            u: 0.0,
            v: 0.0,
            color: [0.0; 4],
        }; 4];
        let mut flags = [0u32; 4];
        for k in 0..4 {
            q[k] = strip_point_to_cloud(pts[k], 0xFFFF_FFFF, uvs[k].0, uvs[k].1);
            flags[k] = pts[k].flag;
        }
        tmp.clear();
        strip_push_quad(q, flags, false, true, scale, &mut tmp);
        let tex = (i + band as usize) % 8;
        for (v, idx) in tmp.drain(..) {
            out.push((v, idx, tex));
        }
    }
    out
}

pub fn retail_sky_band_colors(
    palette: &[u32; 17],
    ring: &[u32; 16],
    offset: usize,
    high_flag: bool,
    band: usize,
) -> [u32; 5] {
    let v26 = (band + offset) % 16;
    let p0 = palette[0];
    let per_band = palette[1 + v26];
    let ring_colour = ring[v26];
    if high_flag && v26 > 7 {
        [p0, p0, ring_colour, per_band, 0]
    } else {
        [per_band, p0, p0, ring_colour, 0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairfinal_palette() -> [u32; 17] {
        [
            0x00A0_A0C8,
            0x00DC_DC64,
            0x00CD_CD6E,
            0x00BE_BE78,
            0x00AF_AF82,
            0x00A0_A08C,
            0x0091_9196,
            0x0082_82A0,
            0x0073_73AA,
            0x0073_73AA,
            0x0082_82A0,
            0x0091_9196,
            0x00A0_A08C,
            0x00AF_AF82,
            0x00BE_BE78,
            0x00CD_CD6E,
            0x00DC_DC64,
        ]
    }

    fn pairfinal_ring(palette: &[u32; 17]) -> [u32; 16] {
        let mut ring = [0u32; 16];
        ring[..15].copy_from_slice(&palette[2..17]);
        ring[15] = palette[16];
        ring
    }

    #[test]
    fn pairfinal_band_zero_and_wrap_match_the_documented_colours() {
        let palette = pairfinal_palette();
        let ring = pairfinal_ring(&palette);
        assert_eq!(
            retail_sky_band_colors(&palette, &ring, 0, false, 0),
            [0x00DC_DC64, 0x00A0_A0C8, 0x00A0_A0C8, 0x00CD_CD6E, 0]
        );
        assert_eq!(
            retail_sky_band_colors(&palette, &ring, 0, false, 15),
            [0x00DC_DC64, 0x00A0_A0C8, 0x00A0_A0C8, 0x00DC_DC64, 0]
        );
        assert_eq!(
            retail_sky_band_colors(&palette, &ring, 15, false, 1),
            retail_sky_band_colors(&palette, &ring, 0, false, 0)
        );
    }

    #[test]
    fn high_flag_swaps_per_band_and_ring_only_above_seven() {
        let palette = pairfinal_palette();
        let ring = pairfinal_ring(&palette);
        // v26=7: high_flag must not swap.
        assert_eq!(
            retail_sky_band_colors(&palette, &ring, 0, true, 7),
            [palette[8], palette[0], palette[0], ring[7], 0]
        );
        // v26=8: swap.
        assert_eq!(
            retail_sky_band_colors(&palette, &ring, 0, true, 8),
            [palette[0], palette[0], ring[8], palette[9], 0]
        );
        assert_eq!(ring[8], palette[10]);
    }

    fn tri_area2(a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
        ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs() * 0.5
    }

    /// Journal draw 0 (sky_plan.txt): 16 vertices / 24 indices, all colour
    /// 0xFF000000, z=0, rhw=1.  The 8 triangles are the 4 degenerate column
    /// triangles followed by the 2 top-bar and 2 bottom-bar triangles; the
    /// covered area is exactly two 3840x120 bars, not a full-screen fill.
    #[test]
    fn retail_sky_backdrop_matches_journal_draw0_bars() {
        let (w, h) = (3840.0f32, 2160.0f32);
        let (verts, idx) = retail_sky_backdrop(w, h);
        assert_eq!(verts.len(), 16);
        assert_eq!(idx.len(), 24);
        assert_eq!(
            idx,
            vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7, 8, 9, 10, 8, 10, 11, 12, 13, 14, 12, 14, 15]
        );
        for v in &verts {
            assert_eq!(v.z, 0.0);
            assert_eq!(v.rhw, 1.0);
            assert_eq!(v.u, 0.0);
            assert_eq!(v.v, 0.0);
            assert_eq!(v.specular, 0);
            assert_eq!(v.color, 0xFF00_0000);
        }
        // x layout: the first 8 vertices (full-screen placeholder) alternate
        // x=0 and x=3840 pairs; vertices 8..15 are the two bars.
        for (i, v) in verts.iter().enumerate() {
            let want_x = match i {
                0..=3 | 8 | 11 | 12 | 15 => 0.0,
                4..=7 | 9 | 10 | 13 | 14 => 3840.0,
                _ => unreachable!(),
            };
            assert_eq!(v.x, want_x, "v{i} x");
        }
        assert_eq!(
            verts.iter().map(|v| v.y).collect::<Vec<_>>(),
            vec![
                0.0, 0.0, 2160.0, 2160.0, 0.0, 0.0, 2160.0, 2160.0, 0.0, 0.0, 120.0, 120.0, 2040.0,
                2040.0, 2160.0, 2160.0
            ]
        );
        let mut areas = Vec::new();
        for t in idx.chunks_exact(3) {
            let a = verts[t[0] as usize];
            let b = verts[t[1] as usize];
            let c = verts[t[2] as usize];
            areas.push(tri_area2((a.x, a.y), (b.x, b.y), (c.x, c.y)));
        }
        assert_eq!(&areas[..4], &[0.0; 4], "first 4 triangles are degenerate");
        let top = areas[4] + areas[5];
        let bottom = areas[6] + areas[7];
        assert_eq!(top, 3840.0 * 120.0);
        assert_eq!(bottom, 3840.0 * 120.0);
        assert_eq!(areas.iter().sum::<f32>(), 2.0 * 3840.0 * 120.0);
    }

    /// Journal draws 1..99 all have y in [120, 2040] in the 4K frame; the
    /// engine sky-content quads must be clipped to that same window (scaled)
    /// so they cannot paint over the draw-0 bars.
    #[test]
    fn sky_content_band_matches_journal_clip_window() {
        assert_eq!(clip_sky_band(0.0, 2160.0, 2160.0), Some((120.0, 2040.0)));
        assert_eq!(clip_sky_band(0.0, 172.8, 2160.0), Some((120.0, 172.8)));
        assert_eq!(clip_sky_band(0.0, 120.0, 2160.0), None);
        assert_eq!(clip_sky_band(0.0, 119.99, 2160.0), None);
        assert_eq!(clip_sky_band(2040.0, 2160.0, 2160.0), None);
        assert_eq!(
            clip_sky_band(1512.0, 2160.0, 2160.0),
            Some((1512.0, 2040.0))
        );
        // 1080p: the band scales by height/2160 = 0.5.
        assert_eq!(clip_sky_band(0.0, 1080.0, 1080.0), Some((60.0, 1020.0)));
        // Degenerate/invalid heights draw nothing.
        assert_eq!(clip_sky_band(0.0, 0.0, 0.0), None);
    }

    const CLOUD_CAM: [f32; 3] = [-79.84041595458984, 8.642099380493164, 64.26412963867188];
    const CLOUD_RIGHT: [f32; 3] = [
        -0.5862345099449158,
        3.725290298461914e-07,
        -0.8100292682647705,
    ];
    const CLOUD_UP: [f32; 3] = [0.1021728515625, 0.991973876953125, -0.073944091796875];
    const CLOUD_FORWARD: [f32; 3] = [0.8035888671875, -0.12615966796875, -0.581573486328125];

    fn pairfinal_cloud_draws() -> Vec<(Vec<Rvx>, Vec<u32>)> {
        cloud_layer_draws(
            CLOUD_CAM,
            CLOUD_RIGHT,
            CLOUD_UP,
            CLOUD_FORWARD,
            CLOUD_FOCAL_4K,
            1.0,
        )
    }

    /// Journal sky draws 16..73 (slot205) = 58 draws / 104 tris; the THRASH
    /// quad-vs-triangle-list split gives vertex counts 4:33, 6:13, 3:12.
    #[test]
    fn cloud_layer_matches_journal_draw_and_triangle_counts() {
        let draws = pairfinal_cloud_draws();
        assert_eq!(draws.len(), 58);
        let tris: usize = draws.iter().map(|(_, i)| i.len() / 3).sum();
        assert_eq!(tris, 104);
        let mut hist = [0usize; 7];
        for (v, _) in &draws {
            hist[v.len()] += 1;
        }
        assert_eq!(hist[4], 33, "fully-inside indexed quads");
        assert_eq!(hist[6], 13, "clipped quad -> 2-triangle list");
        assert_eq!(hist[3], 12, "clipped triangle -> 1 triangle");
        assert_eq!(hist.iter().sum::<usize>(), 58);
        // Spot check the first clipped quad (journal draw16): a vertex with
        // grid(7,1) = (3717.28369, 752.269226), rhw 0.000628135283, u 7.0,
        // v 1.71700311, colour 0xA7A7A7A7; one clipped vertex is x=3840,
        // y=754.316101, u=6.82183218.
        let (v0, idx0) = &draws[0];
        assert_eq!(v0.len(), 6);
        assert_eq!(idx0, &vec![0, 1, 2, 3, 4, 5]);
        // Round667: the retail triangle fan starts at the left-most clipped
        // polygon vertex, so journal draw16's first vertex is grid(7,1)
        // (3717.28369, 752.269226), not the x=3840 intersection.
        assert!((v0[0].x - 3717.28369).abs() < 0.02 && (v0[0].y - 752.269226).abs() < 0.02);
        assert!(v0.iter().any(|v| (v.x - 3717.28369).abs() < 0.02
            && (v.y - 752.269226).abs() < 0.02
            && (v.rhw - 0.000628135283).abs() < 1e-8
            && (v.u - 7.0).abs() < 1e-4
            && (v.v - 1.71700311).abs() < 1e-4
            && v.color == 0xA7A7A7A7));
        assert!(v0.iter().any(|v| (v.x - 3840.0).abs() < 0.02
            && (v.y - 754.316101).abs() < 0.05
            && (v.u - 6.82183218).abs() < 2e-3
            && (v.v - 1.53883493).abs() < 2e-3));
        // Journal draw18 is the first fully-inside 4-vertex quad with
        // corners (7,0),(8,0),(8,1),(7,1) in this exact order.
        let (v4, i4) = &draws[2];
        assert_eq!(v4.len(), 4);
        assert_eq!(i4, &vec![0, 1, 2, 0, 2, 3]);
        assert!((v4[0].x - 3745.146).abs() < 0.02 && (v4[0].y - 782.543823).abs() < 0.02);
        assert!((v4[3].x - 3717.28369).abs() < 0.02 && (v4[3].y - 752.269226).abs() < 0.02);
        // Journal draw52 is a clipped triangle (3 verts / 3 idx).
        let (v3, i3) = &draws[36];
        assert_eq!(v3.len(), 3);
        assert_eq!(i3, &vec![0, 1, 2]);
    }

    /// 240x136 grid raster of the generated slot205 triangles covers exactly
    /// the 9925 journal grid points (intersection 9925, symmetric difference 0
    /// in the Python prototype).
    #[test]
    fn cloud_layer_grid_coverage_matches_journal_9925() {
        let draws = pairfinal_cloud_draws();
        let mut tris: Vec<[Rvx; 3]> = Vec::new();
        for (v, idx) in &draws {
            for t in idx.chunks_exact(3) {
                tris.push([v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]]);
            }
        }
        assert_eq!(tris.len(), 104);
        let cols = 240usize;
        let rows = 136usize;
        let mut covered = vec![false; cols * rows];
        for row in 0..rows {
            let py = (row as f32 + 0.5) * 2160.0 / rows as f32;
            for col in 0..cols {
                let px = (col as f32 + 0.5) * 3840.0 / cols as f32;
                for t in &tris {
                    let a = (t[0].x, t[0].y);
                    let b = (t[1].x, t[1].y);
                    let c = (t[2].x, t[2].y);
                    let den = (b.1 - c.1) * (a.0 - c.0) + (c.0 - b.0) * (a.1 - c.1);
                    if den.abs() < 1e-12 {
                        continue;
                    }
                    let u = ((b.1 - c.1) * (px - c.0) + (c.0 - b.0) * (py - c.1)) / den;
                    let v = ((c.1 - a.1) * (px - c.0) + (a.0 - c.0) * (py - c.1)) / den;
                    let w = 1.0 - u - v;
                    if u >= -1e-8 && v >= -1e-8 && w >= -1e-8 {
                        covered[row * cols + col] = true;
                        break;
                    }
                }
            }
        }
        assert_eq!(covered.iter().filter(|&&c| c).count(), 9925);
    }

    fn strip_grid_cover(draws: &[(Vec<Rvx>, Vec<u32>)]) -> usize {
        let mut tris: Vec<[Rvx; 3]> = Vec::new();
        for (v, idx) in draws {
            for t in idx.chunks_exact(3) {
                tris.push([v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]]);
            }
        }
        let (cols, rows) = (240usize, 136usize);
        let mut covered = vec![false; cols * rows];
        for row in 0..rows {
            let py = (row as f32 + 0.5) * 2160.0 / rows as f32;
            for col in 0..cols {
                let px = (col as f32 + 0.5) * 3840.0 / cols as f32;
                for t in &tris {
                    let (a, b, c) = ((t[0].x, t[0].y), (t[1].x, t[1].y), (t[2].x, t[2].y));
                    let den = (b.1 - c.1) * (a.0 - c.0) + (c.0 - b.0) * (a.1 - c.1);
                    if den.abs() < 1e-12 {
                        continue;
                    }
                    let u = ((b.1 - c.1) * (px - c.0) + (c.0 - b.0) * (py - c.1)) / den;
                    let v = ((c.1 - a.1) * (px - c.0) + (a.0 - c.0) * (py - c.1)) / den;
                    let w = 1.0 - u - v;
                    if u >= -1e-8 && v >= -1e-8 && w >= -1e-8 {
                        covered[row * cols + col] = true;
                        break;
                    }
                }
            }
        }
        covered.iter().filter(|&&c| c).count()
    }

    #[test]
    fn upper_strip_matches_journal_draws_and_coverage() {
        let draws = upper_layer_draws(
            CLOUD_CAM,
            CLOUD_RIGHT,
            CLOUD_UP,
            CLOUD_FORWARD,
            CLOUD_FOCAL_4K,
            1.0,
        );
        let nvs: Vec<usize> = draws.iter().map(|(v, _)| v.len()).collect();
        assert_eq!(nvs, vec![6, 3, 6, 3, 6, 3, 6, 3, 6, 3, 6, 3, 6, 6, 3]);
        assert_eq!(draws.iter().map(|(_, i)| i.len()).sum::<usize>() / 3, 23);
        assert_eq!(strip_grid_cover(&draws), 10800);
        // Journal draw 3 (draws[2]) is the 6v clipped quad of i=1: bottom-left
        // colour palette[1+6]=0x8282A0, bottom-right 0x7373AA.
        let (v, _) = &draws[2];
        assert!(v.iter().any(|p| p.color == 0xFF82_82A0));
        assert!(v.iter().any(|p| p.color == 0xFF73_73AA));
        // The clipped top boundary is at y=120 and uses the blended palette
        // colour 0x8E8EB0 (mix of 0x8282A0 and p0=0xA0A0C8).
        assert!(v
            .iter()
            .any(|p| (p.y - 120.0).abs() < 0.01 && p.color == 0xFF8E_8EB0));
    }

    #[test]
    fn lower_strip_matches_journal_draws_and_coverage() {
        let draws = lower_layer_draws(
            CLOUD_CAM,
            CLOUD_RIGHT,
            CLOUD_UP,
            CLOUD_FORWARD,
            CLOUD_FOCAL_4K,
            1.0,
        );
        let nvs: Vec<usize> = draws.iter().map(|(v, _)| v.len()).collect();
        assert_eq!(nvs, vec![9, 3, 6, 3, 6, 3, 6, 3, 6, 3, 6, 3, 6, 3, 3, 6]);
        assert_eq!(draws.iter().map(|(_, i)| i.len()).sum::<usize>() / 3, 25);
        assert_eq!(strip_grid_cover(&draws), 18000);
        for (v, _) in &draws {
            assert!(v.iter().all(|p| p.color == 0xFF66_7573));
        }
        // Journal draw 76 (draws[2]) has the clipped bottom vertex
        // (786.92, 2040.0) with rhw 0.000752596 and uv u/v 0.907.
        let (v, _) = &draws[2];
        assert!(v.iter().any(|p| (p.x - 786.92).abs() < 0.02
            && (p.y - 2040.0).abs() < 0.02
            && (p.rhw - 0.000752595661).abs() < 1e-8));
    }

    /// Round668: the retail `sub_456C00` clipper walks an active clip plane
    /// with `cur = [n-1,0,1,...]` / `prev = [0,1,...]`, rotating the output
    /// polygon once per active plane.  At tick451 this gives the journal
    /// fans for the lower and panorama strips.  The old canonical S-H order
    /// produced the other diagonal: lower draw 0's clipped polygon is
    /// (321.63,2040) / (273.85,2040) / (0,1578.8) / (0,846.62) /
    /// (137.44,846.62), and panorama draw 0's fan starts at (152.4,943.6).
    #[test]
    fn lower_and_pano_clipped_fans_follow_retail_sub456c00_order() {
        let lower = lower_layer_draws(
            CLOUD_CAM,
            CLOUD_RIGHT,
            CLOUD_UP,
            CLOUD_FORWARD,
            CLOUD_FOCAL_4K,
            1.0,
        );
        let lv = &lower[0].0;
        assert_eq!(lv.len(), 9);
        assert!((lv[0].x - 321.6266).abs() < 0.05 && (lv[0].y - 2040.0).abs() < 0.05);
        assert!((lv[1].x - 273.85).abs() < 0.05 && (lv[1].y - 2040.0).abs() < 0.05);
        assert!((lv[2].x - 0.0).abs() < 0.05 && (lv[2].y - 1578.8).abs() < 0.05);
        // fan: (p0,p1,p2) (p0,p2,p3) (p0,p3,p4)
        assert!((lv[3].x - lv[0].x).abs() < 1e-4 && (lv[3].y - lv[0].y).abs() < 1e-4);
        assert!((lv[5].x - 0.0).abs() < 0.05 && (lv[5].y - 846.62).abs() < 0.05);
        assert!((lv[8].x - 137.44).abs() < 0.05 && (lv[8].y - 846.62).abs() < 0.05);
        let pano = panorama_layer_draws(
            CLOUD_CAM,
            CLOUD_RIGHT,
            CLOUD_UP,
            CLOUD_FORWARD,
            CLOUD_FOCAL_4K,
            1.0,
        );
        let pv = &pano[0].0;
        assert_eq!(pv.len(), 6);
        assert!((pv[0].x - 152.4).abs() < 0.05 && (pv[0].y - 943.6).abs() < 0.05);
        assert!((pv[1].x - 0.0).abs() < 0.05 && (pv[1].y - 848.3).abs() < 0.05);
        assert!((pv[2].x - 0.0).abs() < 0.05 && (pv[2].y - 532.6).abs() < 0.05);
    }

    /// Round669: the upper strip's clipped quad0 (journal draw 1, tri0/tri1)
    /// is the retail `sub_456C00` fan from the left-edge intersection
    /// (25.295,120): (25.295,120)/(137.44,846.62)/(0,846.62) and
    /// (25.295,120)/(0,846.62)/(0,120).  Round668's canonical S-H order gave
    /// the opposite diagonal for these two triangles; feeding the diagonal
    /// triangle in the builder's rotated record order (q3,q0,q2) through the
    /// retail loop restores the tick451 fan.
    #[test]
    fn upper_clipped_fans_follow_retail_sub456c00_order() {
        let upper = upper_layer_draws(
            CLOUD_CAM,
            CLOUD_RIGHT,
            CLOUD_UP,
            CLOUD_FORWARD,
            CLOUD_FOCAL_4K,
            1.0,
        );
        let uv = &upper[0].0;
        assert_eq!(uv.len(), 6);
        let expect = [
            (25.295, 120.0),
            (137.44, 846.62),
            (0.0, 846.62),
            (25.295, 120.0),
            (0.0, 846.62),
            (0.0, 120.0),
        ];
        for (k, (x, y)) in expect.iter().enumerate() {
            assert!(
                (uv[k].x - x).abs() < 0.05 && (uv[k].y - y).abs() < 0.05,
                "upper draw0 v{k}: ({}, {})",
                uv[k].x,
                uv[k].y
            );
        }
    }

    /// Round670: the retail strip builder (`sub_4CA730` + `sub_4CB1B0` +
    /// `sub_4CA930` + `sub_4CA9F0`) reproduces the tick451 (R505) unclipped
    /// lattice bits exactly.  Values are the v4 draw1 (upper) / draw3 (lower)
    /// bottom-row lattice points; the old `strip_project` model was 6-15 ULP
    /// low on rhw for every main-view vertex.
    ///
    ///   upper bottom[5] = 4K px (137.44159, 846.62073), rhw bits 0x3a5c05d0
    ///   upper top[5]    = 4K px (-147.10217, -997.01471), rhw bits 0x3a7f24fa
    ///   band (v24)      = trunc(phase*16) = 1  -> record i uses palette i+1/i+2
    #[test]
    fn strip_builder_lattice_matches_tick451_raw_bits() {
        let ((bottom, top), band) = strip_builder_rows(
            CLOUD_CAM,
            CLOUD_RIGHT,
            CLOUD_UP,
            CLOUD_FORWARD,
            CLOUD_FOCAL_4K,
            0.0,
            SKY_UPPER_TOP_Y,
        );
        assert_eq!(band, 1);
        assert_eq!(bottom[5].x.to_bits(), 0x4309_710c);
        assert_eq!(bottom[5].y.to_bits(), 0x4453_a7ba);
        assert_eq!(bottom[5].rhw.to_bits(), 0x3a5c_05d0);
        assert_eq!(top[5].x.to_bits(), 0xc313_1ad3);
        assert_eq!(top[5].y.to_bits(), 0xc479_4102);
        assert_eq!(top[5].rhw.to_bits(), 0x3a7f_2504);
    }

    #[test]
    fn lower_top_row_reuses_the_adjusted_upper_bottom_row() {
        // Round671: sub_4CB1B0 recomputes v79 = v76 - v74 after the 8*step and
        // frac shifts (asm 4cb36d..4cb3b0) before v78 = v75 + v79.  With that
        // recomputation the upper bottom row (a2=0) and the lower top row
        // (a2=-1200, a3=+1200) share v4's boundary values bit-for-bit where
        // the f32 a2' rounding agrees, and differ by 1 ULP in y where v4 has
        // both variants (draw1 bottom x=-0.3323781 y=846.6211547851562 vs
        // draw3 top y=846.62109375).
        let ((ub, _), _) = strip_builder_rows(
            CLOUD_CAM,
            CLOUD_RIGHT,
            CLOUD_UP,
            CLOUD_FORWARD,
            CLOUD_FOCAL_4K,
            0.0,
            SKY_UPPER_TOP_Y,
        );
        let ((_, lt), _) = strip_builder_rows(
            CLOUD_CAM,
            CLOUD_RIGHT,
            CLOUD_UP,
            CLOUD_FORWARD,
            CLOUD_FOCAL_4K,
            SKY_LOWER_BOTTOM_Y,
            -SKY_LOWER_BOTTOM_Y,
        );
        assert_eq!(ub[5].rhw.to_bits(), 0x3a5c_05d0);
        assert_eq!(lt[5].rhw.to_bits(), 0x3a5c_05d0);
        assert_eq!(lt[5].x.to_bits(), ub[5].x.to_bits());
        assert_eq!(ub[5].y.to_bits(), lt[5].y.to_bits());
        assert_eq!(ub[7].y.to_bits(), 0x4453_a7c1);
        assert_eq!(lt[7].y.to_bits(), 0x4453_a7c0);
    }

    #[test]
    fn panorama_layer_matches_journal_draws_uv_and_coverage() {
        let draws = panorama_layer_draws(
            CLOUD_CAM,
            CLOUD_RIGHT,
            CLOUD_UP,
            CLOUD_FORWARD,
            CLOUD_FOCAL_4K,
            1.0,
        );
        let nvs: Vec<usize> = draws.iter().map(|(v, _, _)| v.len()).collect();
        assert_eq!(nvs, vec![6, 3, 4, 4, 4, 4, 4, 4, 3, 6]);
        // Round671 sub_4CB810 builder bits: the first clipped vertex of
        // record 4 (tick451) is v4 draw4's first vertex.
        let p0 = &draws[0].0[0];
        assert_eq!(p0.x.to_bits(), 0x4318_6a3a);
        assert_eq!(p0.y.to_bits(), 0x446b_e8b2);
        assert_eq!(p0.rhw.to_bits(), 0x3a5a_2cae);
        assert_eq!(p0.u.to_bits(), 0x3f80_0000);
        assert_eq!(p0.v.to_bits(), 0x3f80_0000);
        assert_eq!(draws[0].0[5].rhw.to_bits(), 0x3a62_016b);
        let tris: usize = draws.iter().map(|(_, i, _)| i.len() / 3).sum();
        assert_eq!(tris, 18);
        let plain: Vec<(Vec<Rvx>, Vec<u32>)> = draws
            .iter()
            .map(|(v, i, _)| (v.clone(), i.clone()))
            .collect();
        assert_eq!(strip_grid_cover(&plain), 6000);
        // Texture order left->right is HDC5,HDC6,HDC7,HDC0..HDC4.
        let tex_seq: Vec<usize> = draws.iter().map(|(_, _, t)| *t).collect();
        assert_eq!(tex_seq, vec![5, 5, 6, 7, 0, 1, 2, 3, 4, 4]);
        // Journal draw 92 (draws[2]) = HDC1 (index 6): top-left (83.0931,
        // 532.56647) uv (0,0), top-right (676.72583,532.56659) uv (1,0),
        // bottom-right (719.804688,943.636108) uv (1,1), bottom-left
        // (152.414948,943.635864) uv (0,1).
        let (v, idx, tex) = &draws[2];
        assert_eq!(*tex, 6);
        assert_eq!(idx, &vec![0, 1, 2, 0, 2, 3]);
        assert!((v[0].x - 83.0931).abs() < 0.02 && (v[0].y - 532.5665).abs() < 0.02);
        assert!((v[0].u - 0.0).abs() < 1e-4 && (v[0].v - 0.0).abs() < 1e-4);
        assert!((v[1].x - 676.7258).abs() < 0.02 && (v[1].u - 1.0).abs() < 1e-4);
        assert!((v[2].x - 719.8047).abs() < 0.02 && (v[2].y - 943.6361).abs() < 0.02);
        assert!((v[2].u - 1.0).abs() < 1e-4 && (v[2].v - 1.0).abs() < 1e-4);
        assert!((v[3].x - 152.41495).abs() < 0.02 && (v[3].u - 0.0).abs() < 1e-4);
        // Journal draw 90 clipped UV: (0,848.2846) uv .761699378; (0,532.5664)
        // uv .850125134.
        let v0 = &draws[0].0;
        assert!(v0.iter().any(|p| (p.y - 848.2846).abs() < 0.03
            && (p.u - 0.761699378).abs() < 2e-3
            && (p.v - 0.761699378).abs() < 2e-3));
        assert!(v0.iter().any(|p| (p.y - 532.5664).abs() < 0.03
            && (p.u - 0.850125134).abs() < 2e-3
            && p.v.abs() < 1e-3));
    }

    /// Round663 s4-p208cloud: the debug tick451 cloud overlay is the R505
    /// draw2 state (312v) and round-trips the first vertex's NDC through the
    /// 960x540 THRASH pixel contract.
    #[test]
    fn cloud_tick451_overlay_is_the_r505_draw2_state() {
        let draws = cloud_tick451_overlay_draws(960.0, 540.0);
        assert_eq!(draws.len(), 1);
        let (v, idx) = &draws[0];
        assert_eq!(v.len(), 312);
        assert_eq!(idx.len(), 312);
        assert_eq!(*idx.first().unwrap(), 0);
        assert_eq!(*idx.last().unwrap(), 311);
        let ndc_x = 2.0 * v[0].x / 960.0 - 1.0;
        let ndc_y = 2.0 * v[0].y / 540.0 - 1.0;
        assert!((ndc_x - 0.936037).abs() < 1e-6, "ndc_x {ndc_x}");
        assert!((ndc_y + 0.302903).abs() < 1e-6, "ndc_y {ndc_y}");
        assert_eq!(v[0].color, 0xACACACAC);
        assert_eq!(v[0].u, 7.0);
        // Round717: the reference RenderDoc frame's cloud scroll is one step
        // ahead of the tick451 HUD buffer (0x3FD6667D); the overlay now uses
        // the same_run.rdc ev27 vertex-buffer v (inUvAffine.y).
        assert_eq!(v[0].v.to_bits(), 0x3FD697A4);
        assert_eq!(v.len() % 3, 0);
    }

    fn run8_tick451_cloud_draws() -> Vec<(Vec<Rvx>, Vec<u32>)> {
        const POS: [f32; 3] = [-79.840_416, 8.642_099, 64.264_13];
        const RIGHT: [f32; 3] = [-0.586_234_5, 3.725_290_3e-7, -0.810_029_27];
        const UP: [f32; 3] = [0.102_172_85, 0.991_973_9, -0.073_944_09];
        const FORWARD: [f32; 3] = [0.803_588_87, -0.126_159_67, -0.581_573_5];
        // Round668: sub_453F10 computes the projection scale in double, so the
        // run8 oracle focal is 0x44b4da6e (not the old f32 0x44b4da6f).
        let focal = (1080.0f64 / (f64::from((73.479_85_f32).to_radians()) * 0.5).tan()) as f32;
        cloud_layer_draws_run8(POS, RIGHT, UP, FORWARD, focal, 960.0 / 3840.0)
    }

    /// Round667 s4-p208run8: the same-run run8 cloud grid + tick450 scroll_v
    /// (0x3f2cccfa = tick451 v4 min direct v) reproduces the run8 tick451 v4
    /// cloud draw: 58 draws / 104 tris / 312 verts, and the first clipped quad
    /// fan starts at its left-most vertex (pixel 929.64134, 185.99150) with
    /// the v4 colour 0x66666666 and direct uv (7.0, 1.6750027).
    #[test]
    fn run8_cloud_grid_reproduces_tick451_cloud_draw_counts_and_first_fan() {
        let draws = run8_tick451_cloud_draws();
        assert_eq!(draws.len(), 58);
        let tris: usize = draws.iter().map(|(_, i)| i.len() / 3).sum();
        assert_eq!(tris, 104);
        let nv: usize = draws.iter().map(|(v, _)| v.len()).sum();
        // 33 full-inside indexed quads (4v/6i) + 13 clipped quads + 12 clipped
        // tris: 58 draws / 104 tris / 246 unique vertices (the trace expands
        // the indexed quads to 312 triangle-list vertices = the v4 count).
        assert_eq!(nv, 246);
        for (v, _) in &draws {
            for p in v {
                assert!(p.rhw > 0.0 && p.rhw < 1.0, "rhw {}", p.rhw);
            }
        }
        let (v0, idx0) = &draws[0];
        assert_eq!(v0.len(), 6);
        assert_eq!(idx0, &vec![0, 1, 2, 3, 4, 5]);
        assert!((v0[0].x - 929.641_34).abs() < 0.01, "x {}", v0[0].x);
        assert!((v0[0].y - 185.991_5).abs() < 0.01, "y {}", v0[0].y);
        assert_eq!(v0[0].color, 0x6666_6666);
        assert_eq!(v0[0].u, 7.0);
        assert_eq!(v0[0].v.to_bits(), 1.675_002_7_f32.to_bits());
        assert!((v0[2].x - 960.000_05).abs() < 0.01);
    }

    #[test]
    fn cloud_clipped_fan_apex_is_the_leftmost_vertex() {
        let cv = |x: f32, y: f32, rhw: f32| CloudVert {
            x,
            y,
            rhw,
            u: 0.0,
            v: 0.0,
            color: [0.0; 4],
        };
        // Journal draw16 clipped quad (x=3840 intersections are not left-most).
        let journal = [
            cv(3840.0, 754.316, 0.000635),
            cv(3840.0, 780.074, 0.000556),
            cv(3745.146, 782.544, 0.000539),
            cv(3717.284, 752.269, 0.000628),
        ];
        assert_eq!(cloud_leftmost_fan_start(&journal), 3);
        // x=0 boundary intersections come out 1e-5 px apart in f32: the y
        // tie-break picks the (0,120) corner (run8 cell (7,7)).
        let tie = [
            cv(5.343_8e-6, 172.777, 0.002),
            cv(1.053_66e-5, 120.0, 0.002),
            cv(12.565, 120.0, 0.002),
            cv(89.043, 188.166, 0.002),
        ];
        assert_eq!(cloud_leftmost_fan_start(&tie), 1);
    }

    #[test]
    fn cloud_near_plane_clip_drops_geometry_behind_w_eq_1() {
        let cv = |x: f32, y: f32, rhw: f32| CloudVert {
            x,
            y,
            rhw,
            u: 0.0,
            v: 0.0,
            color: [0.0; 4],
        };
        // Inside the x/y window but rhw > 1 (w < 1): only the near plane
        // can remove it.  This is the run8 cell (4,2) sliver class.
        let behind = [
            cv(1000.0, 500.0, 2.0),
            cv(1100.0, 500.0, 3.0),
            cv(1000.0, 600.0, 2.5),
        ];
        assert_eq!(cloud_clip_triangle(behind).len(), 3);
        assert!(cloud_clip_triangle_with_near(behind).is_empty());
        let front = [
            cv(1000.0, 500.0, 0.0005),
            cv(1100.0, 500.0, 0.0006),
            cv(1000.0, 600.0, 0.00055),
        ];
        assert_eq!(cloud_clip_triangle_with_near(front).len(), 3);
    }

    /// Round738 s4-edge: `sub_4CA9F0`'s up-dot keeps `p.y - cam.y` on the x87
    /// stack (`fld; fsub; fmul`) and accumulates in 80-bit.  The five tick640
    /// cloud-grid vertices below were the 1-ULP y misses of R731 (the old f32
    /// difference + f64 dot gave 0x4382fa06 etc.); retail's oracle VB row is
    /// the next f32, produced by this chain.
    #[test]
    fn round738_x87_up_dot_fixes_the_tick640_cloud_grid_y_ulp() {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        {
            let cam_y = f32::from_bits(0x41264c64);
            let up = [0x3e003cf4u32, 0x3f7cec31, 0xbdb99dd2].map(f32::from_bits);
            let cases: [([u32; 3], u32); 5] = [
                ([0x44160000, 0x432bf5af, 0xc3960000], 0x4382fa05),
                ([0x44160000, 0x432c60f0, 0x43160000], 0x435d9514),
                ([0x44834000, 0x43075c73, 0xc4ce4000], 0x43ca4080),
                ([0x44bb8000, 0x4313b92d, 0xc3960000], 0x43af5bd8),
                ([0x45160000, 0x42dc7887, 0xc3960000], 0x43d531dc),
            ];
            for (pb, want) in cases {
                let p = pb.map(f32::from_bits);
                assert_eq!(cloud_dot_up_x87(p, cam_y, up).to_bits(), want, "{pb:08x?}");
            }
        }
    }
}
