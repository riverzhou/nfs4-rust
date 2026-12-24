//! Retail 4.50 fixed-function screen projection (`sub_453FB0`).
//!
//! Constants come from pairfinal dump:
//! * projection.h / projection.v = `0x44b4da6e` / `0xc4b4da6e`
//!   (+1446.825927734375 / -1446.825927734375)
//! * screen centre = (1920, 1020) at 4K
//! * clip rectangle = x 0..3840, y 120..2040, rhw limit 1.0
//!
//! The original compares IEEE bit patterns as signed ints. That matters for
//! negative projected coordinates and for `rhw >= 1.0`; this module preserves
//! the bit-level comparisons rather than replacing them with float predicates.

use glam::{Mat4, Vec3};

/// Offset from the Vulkan/glam principal point (`h / 2`) to retail's principal
/// point (`17h / 36`): `2 * (1020 / 2160 - 1 / 2) = -1 / 18` in NDC.
///
/// pairfinal: centre.y at `0x680F9C` is `0x447F0000` (1020) while the display is
/// 3840x2160. Applying this translation in clip space moves an optical-axis
/// point from y=1080 to y=1020 without changing the projection scale.
pub const RETAIL_NDC_Y_SHIFT: f32 = -1.0 / 18.0;

/// Retail's vertical clip window after the principal-point shift:
/// `120..2040` at 2160p is `ndc' = -8/9 .. +8/9`
/// (`0x680F80=120`, `0x680F84=2040`; `sub_453FB0` writes the 8/4 cull bits).
pub const RETAIL_CLIP_NDC_Y_LIMIT: f32 = 8.0 / 9.0;

/// Apply the retail principal-point shift to a homogeneous clip matrix.
///
/// Multiplying the emitted clip vector by `T(0, -1/18, 0)` computes
/// `(x, y - w/18, z, w)`, which is exactly the shift `sub_453FB0` bakes into
/// its `center.y=1020` add (`v*rhw*y + 1020` instead of `+1080`).
pub fn with_retail_principal_point(vp: Mat4) -> Mat4 {
    Mat4::from_translation(Vec3::new(0.0, RETAIL_NDC_Y_SHIFT, 0.0)) * vp
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectionConstants {
    pub h: f32,
    pub v: f32,
    pub center_x: f32,
    pub center_y: f32,
    pub x_min: f32,
    pub x_max: f32,
    pub y_min: f32,
    pub y_max: f32,
    pub w_limit: f32,
}

impl Default for ProjectionConstants {
    fn default() -> Self {
        Self {
            h: 1_446.825_927_734_375,
            v: -1_446.825_927_734_375,
            center_x: 1920.0,
            center_y: 1020.0,
            x_min: 0.0,
            x_max: 3840.0,
            y_min: 120.0,
            y_max: 2040.0,
            w_limit: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectedVertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rhw: f32,
    /// Original output byte at +20: 16 = rhw out of range, 8/4 = y below/above,
    /// 1/2 = x below/above. Multiple x/y bits combine; 16 short-circuits.
    pub cull_flags: u8,
}

fn cull_flags(x: f32, y: f32, rhw: f32, c: &ProjectionConstants) -> u8 {
    let rhw_bits = rhw.to_bits() as i32;
    if rhw_bits < 0 || rhw_bits >= c.w_limit.to_bits() as i32 {
        return 16;
    }
    let y_bits = y.to_bits() as i32;
    let mut flags = 0u8;
    if y_bits < 0 || y_bits < c.y_min.to_bits() as i32 {
        flags = 8;
    } else if y_bits > c.y_max.to_bits() as i32 {
        flags = 4;
    }
    let x_bits = x.to_bits() as i32;
    if x_bits < 0 || x_bits < c.x_min.to_bits() as i32 {
        flags |= 1;
    } else if x_bits > c.x_max.to_bits() as i32 {
        flags |= 2;
    }
    flags
}

/// `sub_453FB0`: project a 3-float vertex into the retail screen-space Rvx
/// position/rhw part and its cull byte.
///
/// The original uses `f32` temporaries but x87-promoted double arithmetic for
/// the arithmetic expression, then stores `f32`; this mirrors that order.
pub fn project_retail_point(p: [f32; 3], c: &ProjectionConstants) -> ProjectedVertex {
    let mut z = p[2];
    if z.to_bits() & 0x7FFF_FFFF == 0 {
        z = f32::from_bits(0x3780_0000); // 1/65536: original zero-depth guard
    }
    let inv_f64 = 1.0f64 / f64::from(z);
    let rhw = inv_f64 as f32;
    let v3 = f64::from(c.h) * f64::from(rhw);
    let v4 = f64::from(c.v) * f64::from(rhw) * f64::from(p[1]);
    let x = (v3 * f64::from(p[0]) + f64::from(c.center_x)) as f32;
    let y = (v4 + f64::from(c.center_y)) as f32;
    ProjectedVertex {
        x,
        y,
        z,
        rhw,
        cull_flags: cull_flags(x, y, rhw, c),
    }
}

/// Batch form used by `sub_453FB0` (vertices are 3 consecutive f32 values,
/// output stride 32 bytes). Each element in this safe API is one vertex.
pub fn project_retail_points(points: &[[f32; 3]], c: &ProjectionConstants) -> Vec<ProjectedVertex> {
    points.iter().map(|p| project_retail_point(*p, c)).collect()
}

/// Retail main-view depth remap recovered from `sub_456C00` and `sub_511120`:
/// `z = flt_5B0830 * (1 - rhw) + flt_5B0834`. With the mirror view active,
/// `sub_511120(view 0)` installs `0.8f` / `0.2f`; the original multiplies
/// `(1 - rhw)` by 0.8 and then adds 0.2 in f32 order. This matches the
/// 22,356 pairfinal journal scene vertices bit-for-bit (the algebraically
/// equivalent `1 - 0.8*rhw` matches only 17,821 of them, max 2 ULP). View-space
/// depth is w = 1/rhw (near=0.8 with an effectively infinite far plane),
/// unlike the engine's Vulkan default near=0.1/far=8000 mapping.
pub const RETAIL_DEPTH_RHW_SLOPE: f32 = 0.8;
pub const RETAIL_DEPTH_RHW_BIAS: f32 = 0.2;

pub fn retail_depth_from_rhw(rhw: f32) -> f32 {
    RETAIL_DEPTH_RHW_SLOPE * (1.0 - rhw) + RETAIL_DEPTH_RHW_BIAS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_constants_match_pairfinal_dump_bits() {
        let c = ProjectionConstants::default();
        assert_eq!(c.h.to_bits(), 0x44B4_DA6E);
        assert_eq!(c.v.to_bits(), 0xC4B4_DA6E);
        assert_eq!(c.center_x.to_bits(), 0x44F0_0000);
        assert_eq!(c.center_y.to_bits(), 0x447F_0000);
        assert_eq!(c.x_max.to_bits(), 0x4570_0000);
        assert_eq!(c.y_min.to_bits(), 0x42F0_0000);
        assert_eq!(c.y_max.to_bits(), 0x44FF_0000);
        assert_eq!(c.w_limit.to_bits(), 0x3F80_0000);
    }

    #[test]
    fn centre_and_edges_follow_the_dumped_projection() {
        let c = ProjectionConstants::default();
        let centre = project_retail_point([0.0, 0.0, 2.0], &c);
        assert_eq!(centre.x, 1920.0);
        assert_eq!(centre.y, 1020.0);
        assert_eq!(centre.z, 2.0);
        assert_eq!(centre.rhw, 0.5);
        assert_eq!(centre.cull_flags, 0);

        let w_one = project_retail_point([0.0, 0.0, 1.0], &c);
        assert_eq!(w_one.rhw, 1.0);
        assert_eq!(w_one.cull_flags, 16);

        let right = project_retail_point([4.0, 0.0, 2.0], &c);
        assert!(right.x > 3840.0);
        assert_eq!(right.cull_flags, 2);
        let left = project_retail_point([-4.0, 0.0, 2.0], &c);
        assert_eq!(left.cull_flags, 1);
        let below = project_retail_point([0.0, 2.0, 2.0], &c);
        assert!(below.y < 120.0);
        assert_eq!(below.cull_flags, 8);
        let above = project_retail_point([0.0, -2.0, 2.0], &c);
        assert!(above.y > 2040.0);
        assert_eq!(above.cull_flags, 4);
    }

    #[test]
    fn zero_depth_uses_the_original_secure_rhw_guard() {
        let c = ProjectionConstants::default();
        let p = project_retail_point([123.0, 456.0, 0.0], &c);
        assert_eq!(p.z.to_bits(), 0x3780_0000);
        assert_eq!(p.rhw, 65536.0);
        assert_eq!(p.cull_flags, 16);
        let neg_zero = project_retail_point([0.0, 0.0, -0.0], &c);
        assert_eq!(neg_zero.z.to_bits(), 0x3780_0000);
    }

    #[test]
    fn batch_matches_pointwise() {
        let c = ProjectionConstants::default();
        let pts = [[0.0, 0.0, 2.0], [4.0, 0.0, 2.0], [0.0, 2.0, 2.0]];
        let batch = project_retail_points(&pts, &c);
        for (i, p) in pts.iter().enumerate() {
            assert_eq!(batch[i], project_retail_point(*p, &c));
        }
    }

    #[test]
    fn retail_depth_law_matches_journal_scene_vertices() {
        // draw1177 / draw1192 vertices from stream.bin (rhw,z).
        let samples = [
            (0.6250382661819458f32, 0.4999694228172302f32),
            (0.17508694529533386, 0.8599303960800171),
            (0.6391093134880066, 0.4887125492095947),
            (0.16791915893554688, 0.8656646609306335),
        ];
        // Exact f32 bits from pairfinal journal draws 1177/1192; the
        // decompiled order 0.8f*(1-rhw)+0.2f must reproduce each z bit.
        for (rhw, z) in samples {
            assert_eq!(retail_depth_from_rhw(rhw).to_bits(), z.to_bits());
        }
        // Pin the order against the algebraically equal one-step form.
        let rhw = f32::from_bits(0x3F20_0282);
        let two_step = 0.8f32 * (1.0f32 - rhw) + 0.2f32;
        let one_step = 1.0f32 - 0.8f32 * rhw;
        assert_ne!(two_step.to_bits(), one_step.to_bits());
        assert_eq!(two_step.to_bits(), 0x3EFF_FBFE);
        assert_eq!(retail_depth_from_rhw(0.0), 1.0);
        assert!(retail_depth_from_rhw(0.625) < retail_depth_from_rhw(0.175));
    }

    #[test]
    fn retail_principal_point_puts_the_optical_axis_at_dump_centre_y() {
        use crate::camera::Camera;
        use nfs4_gfx::thrash::Rvx;

        let camera = Camera {
            position: glam::Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            fov_y: 60f32.to_radians(),
            near: 0.1,
            far: 8000.0,
            ..Camera::default()
        };
        let (w, h) = (3840.0f32, 2160.0f32);
        let shifted = with_retail_principal_point(camera.view_projection(w / h));
        let clip = shifted * glam::Vec4::new(0.0, 0.0, -2.0, 1.0);
        let rvx = Rvx::from_clip(clip, w, h, 0xFFFF_FFFF, 0.0, 0.0);
        assert!((rvx.x - 1920.0).abs() < 1e-4, "x {}", rvx.x);
        assert!((rvx.y - 1020.0).abs() < 1e-4, "y {}", rvx.y);
        assert_eq!(ProjectionConstants::default().center_y, rvx.y.round());

        // A x-flipped path must keep the same vertical principal point.
        let flipped = with_retail_principal_point(
            Mat4::from_scale(glam::Vec3::new(-1.0, 1.0, 1.0)) * camera.view_projection(w / h),
        );
        let clip = flipped * glam::Vec4::new(0.0, 0.0, -2.0, 1.0);
        let rvx = Rvx::from_clip(clip, w, h, 0xFFFF_FFFF, 0.0, 0.0);
        assert!((rvx.x - 1920.0).abs() < 1e-4, "x {}", rvx.x);
        assert!((rvx.y - 1020.0).abs() < 1e-4, "y {}", rvx.y);
    }
}
