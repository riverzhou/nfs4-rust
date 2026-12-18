//! Retail 4.50 `sub_4CB3E0` sky-band colour selection (pure part).
//!
//! The original loop has 16 bands. `v26 = (i + offset) mod 16`; `palette[0]`
//! is the top colour, `palette[1+v26]` is the per-band colour, and the 16-entry
//! `ring` is the terrain/opposite colour table. When `high_flag` is set and
//! `v26 > 7`, the high/low colours swap places. The original passes five
//! dwords (v10..v14) to `sub_4CA190`; we return them in that exact order.
//! Geometry (`sub_4CB1B0`/`sub_4CA9F0`/`sub_4CA190`) is a separate stage-2 task.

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
}
