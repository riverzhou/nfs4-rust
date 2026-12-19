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

/// Journal frame height the two sky constants below were measured at.
pub const SKY_JOURNAL_HEIGHT: f32 = 2160.0;
/// Top of every non-backdrop sky vertex in journal draws 1..99.
pub const SKY_CONTENT_TOP: f32 = 120.0;
/// Bottom of every non-backdrop sky vertex in journal draws 1..99.
pub const SKY_CONTENT_BOTTOM: f32 = 2040.0;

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
}
