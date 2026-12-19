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
) -> (CloudVert, u32) {
    // Memory grid x/z are camera-relative, y is the world height: the world
    // point is (cam.x + p.x, p.y, cam.z + p.z), so d = (p.x, p.y-cam.y, p.z).
    let d = [p[0], p[1] - cam[1], p[2]];
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let v13 = dot(right, d);
    let v14 = dot(up, d);
    let v15 = dot(forward, d);
    let mut flag = 0u32;
    if !(v15 > 1e-6) {
        flag |= 16;
    }
    let (x, y, rhw) = if v15 > 1e-6 {
        let x = CLOUD_CX_4K + focal * v13 / v15;
        let y = CLOUD_CY_4K - focal * v14 / v15;
        (x, y, 1.0 / v15)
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
            v: uv[1] + CLOUD_UV_V_OFFSET,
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
        let plane = |p: &CloudVert| -> f32 {
            let coord = if axis == 0 { p.x } else { p.y };
            let w = 1.0 / p.rhw;
            let v = (coord - bound) * w;
            if keep_ge {
                v
            } else {
                -v
            }
        };
        let mut out = Vec::with_capacity(poly.len() + 1);
        let mut prev = *poly.last().unwrap();
        let mut fprev = plane(&prev);
        for cur in poly {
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
        poly = out;
    }
    poly
}

fn cloud_to_rvx(v: &CloudVert, scale: f32) -> Rvx {
    Rvx::new(
        v.x * scale,
        v.y * scale,
        1.0 - 0.8 * v.rhw,
        v.rhw,
        v.color_u32(),
        v.u,
        v.v,
    )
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
    let n = CLOUD_GRID_N;
    assert_eq!(CLOUD_GRID_POINTS, n * n);
    let mut pts: Vec<(CloudVert, u32)> = Vec::with_capacity(CLOUD_GRID_POINTS);
    for k in 0..CLOUD_GRID_POINTS {
        let p = [
            f32::from_bits(CLOUD_GRID_POS_BITS[k * 3]),
            f32::from_bits(CLOUD_GRID_POS_BITS[k * 3 + 1]),
            f32::from_bits(CLOUD_GRID_POS_BITS[k * 3 + 2]),
        ];
        let uv = [
            f32::from_bits(CLOUD_GRID_UV_BITS[k * 2]),
            f32::from_bits(CLOUD_GRID_UV_BITS[k * 2 + 1]),
        ];
        pts.push(cloud_project(
            p,
            uv,
            CLOUD_GRID_COLORS[k],
            cam,
            right,
            up,
            forward,
            focal_4k,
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
            // (A,C,D) are clipped separately and emitted as triangle lists.
            for tri in [[a, b, c], [a, c, d]] {
                let poly = cloud_clip_triangle([tri[0].0, tri[1].0, tri[2].0]);
                if poly.len() < 3 {
                    continue;
                }
                let mut verts = Vec::with_capacity((poly.len() - 2) * 3);
                for k in 1..(poly.len() - 1) {
                    verts.push(cloud_to_rvx(&poly[0], scale));
                    verts.push(cloud_to_rvx(&poly[k], scale));
                    verts.push(cloud_to_rvx(&poly[k + 1], scale));
                }
                let indices: Vec<u32> = (0..verts.len() as u32).collect();
                draws.push((verts, indices));
            }
        }
    }
    draws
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
}
