//! Retail 4.50 `sub_4CA350` fog-colour / density selection.
//!
//! `byte_7C85F8` holds `dword_7C85F4` records of 36 bytes. Each record has
//! start/centre/end B,G,R bytes at 0..2/4..6/8..10, densities at dwords 3/4/5,
//! and road-node bounds at dwords 6/7/8. For the first record covering the
//! current road node it interpolates between start/centre or centre/end; if
//! none matches, it returns the initial `fog.color | 0xFF000000` and
//! `fog.density`. The arithmetic mirrors the x87 float/double casts of the
//! original before truncating to integer.

use crate::camera_lookup::{camera_road_node, CameraNodeFields};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FogRegion {
    pub start_b: u8,
    pub start_g: u8,
    pub start_r: u8,
    pub center_b: u8,
    pub center_g: u8,
    pub center_r: u8,
    pub end_b: u8,
    pub end_g: u8,
    pub end_r: u8,
    pub start_density: u32,
    pub center_density: u32,
    pub end_density: u32,
    pub start_node: u32,
    pub center_node: u32,
    pub end_node: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FogState {
    pub argb: u32,
    pub density: u32,
}

fn lerp_channel(a: u8, b: u8, wa: f32, wb: f32) -> u8 {
    ((f64::from(a) * f64::from(wa)) + (f64::from(b) * f64::from(wb))) as u8
}

fn lerp_u32(a: u32, b: u32, wa: f32, wb: f32) -> u32 {
    ((f64::from(a) * f64::from(wa)) + (f64::from(b) * f64::from(wb))) as u32
}

fn pack_argb(r: u8, g: u8, b: u8) -> u32 {
    (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b) | 0xFF00_0000
}

/// `sub_4CA350` body with the `sub_43ADC0` road-node lookup supplied by the
/// caller. `default_rgb` is the raw packed `fog.color` dword (0x009696C8).
pub fn retail_fog_state(
    default_rgb: u32,
    default_density: u32,
    road_node: u32,
    regions: &[FogRegion],
) -> FogState {
    for region in regions {
        let active_color = (region.center_density | region.start_density | region.end_density) != 0;
        if !active_color || road_node < region.start_node || road_node > region.end_node {
            continue;
        }
        if road_node < region.center_node && region.center_node != region.start_node {
            let v39 = (region.center_node - road_node) as f32;
            let wa = (f64::from(v39) / f64::from(region.center_node - region.start_node)) as f32;
            let wb = 1.0f32 - wa;
            let r = lerp_channel(region.center_r, region.start_r, wb, wa);
            let g = lerp_channel(region.center_g, region.start_g, wb, wa);
            let b = lerp_channel(region.center_b, region.start_b, wb, wa);
            let density = lerp_u32(region.center_density, region.start_density, wb, wa);
            return FogState {
                argb: pack_argb(r, g, b),
                density,
            };
        }
        if road_node > region.center_node && region.end_node != region.center_node {
            let v42 = (road_node - region.center_node) as f32;
            let wb = (f64::from(v42) / f64::from(region.end_node - region.center_node)) as f32;
            let wa = 1.0f32 - wb;
            let r = lerp_channel(region.center_r, region.end_r, wa, wb);
            let g = lerp_channel(region.center_g, region.end_g, wa, wb);
            let b = lerp_channel(region.center_b, region.end_b, wa, wb);
            let density = lerp_u32(region.center_density, region.end_density, wa, wb);
            return FogState {
                argb: pack_argb(r, g, b),
                density,
            };
        }
        return FogState {
            argb: pack_argb(region.center_r, region.center_g, region.center_b),
            density: region.center_density,
        };
    }
    FogState {
        argb: 0xFF00_0000 | (default_rgb & 0x00FF_FFFF),
        density: default_density,
    }
}

/// Full `sub_4CA350` call path for one camera slot: first resolve the road
/// node with `sub_43ADC0` (`camera_road_node`, including override and kind-19
/// fallback), then run the region interpolation above.
pub fn retail_fog_state_for_camera(
    default_rgb: u32,
    default_density: u32,
    primary: Option<CameraNodeFields>,
    override_slot: Option<CameraNodeFields>,
    kind19_resolved: Option<CameraNodeFields>,
    regions: &[FogRegion],
) -> FogState {
    let road_node = camera_road_node(primary, override_slot, kind19_resolved).unwrap_or(0);
    retail_fog_state(default_rgb, default_density, road_node, regions)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairfinal_regions() -> Vec<FogRegion> {
        vec![
            FogRegion {
                start_b: 200,
                start_g: 150,
                start_r: 150,
                center_b: 200,
                center_g: 150,
                center_r: 150,
                end_b: 200,
                end_g: 150,
                end_r: 150,
                start_density: 30,
                center_density: 90,
                end_density: 30,
                start_node: 850,
                center_node: 910,
                end_node: 1000,
            },
            FogRegion {
                start_b: 200,
                start_g: 150,
                start_r: 150,
                center_b: 200,
                center_g: 150,
                center_r: 150,
                end_b: 200,
                end_g: 150,
                end_r: 150,
                start_density: 30,
                center_density: 50,
                end_density: 30,
                start_node: 1000,
                center_node: 1066,
                end_node: 1086,
            },
            FogRegion {
                start_b: 200,
                start_g: 150,
                start_r: 150,
                center_b: 100,
                center_g: 180,
                center_r: 200,
                end_b: 100,
                end_g: 180,
                end_r: 200,
                start_density: 30,
                center_density: 80,
                end_density: 30,
                start_node: 140,
                center_node: 260,
                end_node: 380,
            },
            FogRegion {
                start_b: 100,
                start_g: 180,
                start_r: 200,
                center_b: 100,
                center_g: 180,
                center_r: 200,
                end_b: 200,
                end_g: 150,
                end_r: 150,
                start_density: 30,
                center_density: 80,
                end_density: 30,
                start_node: 380,
                center_node: 420,
                end_node: 460,
            },
        ]
    }

    #[test]
    fn pairfinal_start_grid_interpolates_region1_to_density_49() {
        let s = retail_fog_state(0x0096_96C8, 30, 1065, &pairfinal_regions());
        assert_eq!(s.argb, 0xFF96_96C8);
        assert_eq!(s.density, 49);
    }

    #[test]
    fn centre_points_return_the_dumped_region_colours_and_densities() {
        let regions = pairfinal_regions();
        assert_eq!(
            retail_fog_state(0x0096_96C8, 30, 910, &regions),
            FogState {
                argb: 0xFF96_96C8,
                density: 90
            }
        );
        assert_eq!(
            retail_fog_state(0x0096_96C8, 30, 260, &regions),
            FogState {
                argb: 0xFFC8_B464,
                density: 80
            }
        );
        assert_eq!(
            retail_fog_state(0x0096_96C8, 30, 420, &regions),
            FogState {
                argb: 0xFFC8_B464,
                density: 80
            }
        );
        assert_eq!(
            retail_fog_state(0x0096_96C8, 30, 1066, &regions),
            FogState {
                argb: 0xFF96_96C8,
                density: 50
            }
        );
    }

    #[test]
    fn region_edges_fall_back_to_hit_defaults() {
        let regions = pairfinal_regions();
        for node in [0, 139, 461, 1087] {
            assert_eq!(
                retail_fog_state(0x0096_96C8, 30, node, &regions),
                FogState {
                    argb: 0xFF96_96C8,
                    density: 30
                }
            );
        }
        // At an endpoint of the first covering region, the exact branch value
        // wins over the no-hit fallback (same colour, density 30 here).
        assert_eq!(
            retail_fog_state(0x0096_96C8, 30, 850, &regions),
            FogState {
                argb: 0xFF96_96C8,
                density: 30
            }
        );
    }

    #[test]
    fn disabled_or_zero_length_region_is_skipped() {
        let mut regions = pairfinal_regions();
        let mut disabled = regions[1];
        disabled.start_density = 0;
        disabled.center_density = 0;
        disabled.end_density = 0;
        // Put the disabled record first; the scan must skip it and find region 2.
        regions.insert(0, disabled);
        let s = retail_fog_state(0x0011_2233, 7, 1065, &regions);
        assert_eq!(
            s,
            FogState {
                argb: 0xFF96_96C8,
                density: 49
            }
        );
    }

    #[test]
    fn pairfinal_camera_slot0_resolves_road_node_1065_and_density_49() {
        let primary = CameraNodeFields {
            kind: 2,
            road_node: 1065,
            road_node_override: -1,
            kind19_index: 0,
        };
        let s = retail_fog_state_for_camera(
            0x0096_96C8,
            30,
            Some(primary),
            None,
            None,
            &pairfinal_regions(),
        );
        assert_eq!(
            s,
            FogState {
                argb: 0xFF96_96C8,
                density: 49
            }
        );
    }
}
