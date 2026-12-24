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

/// Default-on rollback switch for the Round 657 `sub_454100` view affine:
/// `NFS4_RETAIL_VIEW_AFFINE=0` (or `false`) restores the legacy f32
/// `view_projection` matrix-multiply path.
pub fn retail_view_affine_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| match std::env::var("NFS4_RETAIL_VIEW_AFFINE") {
        Ok(v) => !(v == "0" || v.eq_ignore_ascii_case("false")),
        Err(_) => true,
    })
}

/// Retail `sub_454100` world→camera affine, built once per frame from the
/// camera basis and the view-context cache (`sub_43C1C0`).
///
/// The original's view context at `0x828FE8` holds
/// * `+0x38` translation = `f32(-dot64(position, basis_i))` (x87 double dot,
///   stored f32 by `sub_43C1C0`/`sub_546FE0`), and
/// * `+0x44` the transposed basis rows (column-major rotation).
///
/// `sub_454100` then transforms a world point with a single double-precision
/// expression per component and one f32 store:
/// `out_i = f32(p.x*M[i] + p.y*M[3+i] + p.z*M[6+i] + t[i])`.
/// That is NOT the same rounding as an f32 4x4 matrix multiply: the whole dot
/// product is accumulated in double and the cached translation is already a
/// rounded f32 (Round 657). `sub_437770` calls this for the static track chunks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RetailView {
    pub right: [f32; 3],
    pub up: [f32; 3],
    pub forward: [f32; 3],
    /// View-context `+0x38`: f32(-dot64(position, basis_i)).
    pub translation: [f32; 3],
    pub h: f32,
    pub v: f32,
    pub center_x: f32,
    pub center_y: f32,
}

impl RetailView {
    /// Build the retail view affine from the screen-right basis.
    ///
    /// `translation[i]` is computed exactly like `sub_43C1C0`: negate the
    /// position first (f32), multiply in double, sum, then store f32.
    pub fn new(
        right: Vec3,
        up: Vec3,
        forward: Vec3,
        position: Vec3,
        h: f32,
        v: f32,
        center_x: f32,
        center_y: f32,
    ) -> Self {
        let basis = [right, up, forward];
        let mut translation = [0.0f32; 3];
        for (i, b) in basis.iter().enumerate() {
            let d = f64::from(-position.x) * f64::from(b.x)
                + f64::from(-position.y) * f64::from(b.y)
                + f64::from(-position.z) * f64::from(b.z);
            translation[i] = d as f32;
        }
        Self {
            right: right.to_array(),
            up: up.to_array(),
            forward: forward.to_array(),
            translation,
            h,
            v,
            center_x,
            center_y,
        }
    }

    /// Build from the engine camera at a given logical target size.
    ///
    /// `camera.retail_basis()` is the screen-right basis (the main view
    /// negates clip x, see `lib.rs`), so this is the flipped main-view basis.
    /// h/v come from the same projection the legacy Mat4 path used, which keeps
    /// the existing focal constants and principal point.
    pub fn from_camera(camera: &crate::camera::Camera, width: f32, height: f32) -> Self {
        let aspect = width / height.max(1.0);
        let proj = camera.projection(aspect);
        let h = proj.x_axis.x * width * 0.5;
        let v = proj.y_axis.y * height * 0.5;
        let [right, up, forward] = camera.retail_basis();
        // Retail center.y = 17h/36 (pairfinal 1020 at 2160); the x-flip path's
        // `with_retail_principal_point` produces the same shift in NDC.
        let center_y = height * 17.0 / 36.0;
        Self::new(
            right,
            up,
            forward,
            camera.position,
            h,
            v,
            width * 0.5,
            center_y,
        )
    }

    /// `sub_454100`: affine world→camera with a single f32 rounding at the end.
    #[inline]
    pub fn camera_space(&self, p: Vec3) -> [f32; 3] {
        let px = f64::from(p.x);
        let py = f64::from(p.y);
        let pz = f64::from(p.z);
        [
            (px * f64::from(self.right[0])
                + py * f64::from(self.right[1])
                + pz * f64::from(self.right[2])
                + f64::from(self.translation[0])) as f32,
            (px * f64::from(self.up[0])
                + py * f64::from(self.up[1])
                + pz * f64::from(self.up[2])
                + f64::from(self.translation[1])) as f32,
            (px * f64::from(self.forward[0])
                + py * f64::from(self.forward[1])
                + pz * f64::from(self.forward[2])
                + f64::from(self.translation[2])) as f32,
        ]
    }

    /// `sub_454100` tail: z==1.0 guard, double reciprocal, screen x/y with
    /// `h*rhw` evaluated in double, and the f32 depth sample for `Rvx.z`.
    #[inline]
    pub fn project_rvx(
        &self,
        world: Vec3,
        color: u32,
        u: f32,
        vtx_v: f32,
    ) -> nfs4_gfx::thrash::Rvx {
        let p = self.camera_space(world);
        let mut z = p[2];
        if z.to_bits() == 0x3F80_0000 {
            // sub_454100: `if (bits == 1.0f) z = 0x37800080` (1/65536 + 1 ULP),
            // the same secure-rhw guard as sub_453FB0 but keyed on ==1.0f.
            z = f32::from_bits(0x3780_0080);
        }
        let rhw = (1.0f64 / f64::from(z)) as f32;
        let v3 = f64::from(self.h) * f64::from(rhw);
        let v4 = f64::from(self.v) * f64::from(rhw) * f64::from(p[1]);
        let x = (v3 * f64::from(p[0]) + f64::from(self.center_x)) as f32;
        let y = (v4 + f64::from(self.center_y)) as f32;
        let z_out = if nfs4_gfx::thrash::retail_depth_remap_enabled() {
            retail_depth_from_rhw(rhw)
        } else {
            z
        };
        nfs4_gfx::thrash::Rvx::new(x, y, z_out, rhw, color, u, vtx_v)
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

    /// Round 657: `sub_454100` world→camera affine, pinned to v4 rhw bits.
    ///
    /// `sub_437770` calls `sub_454100(count, src, view+0x38, view+0x44, out)`:
    /// translation = f32(-dot64(position, basis)) from the view cache
    /// (`sub_43C1C0`) and rotation = transposed basis rows. The double-precision
    /// dot product is rounded once; the f32 `view_projection` matrix multiply
    /// (engine legacy path) gives the previous one-ULP-off values pinned below.
    #[test]
    fn retail_454100_view_affine_reproduces_v4_rhw_samples() {
        use crate::camera::Camera;
        const POS: [f32; 3] = [-79.84041595458984, 8.642099380493164, 64.26412963867188];
        const RIGHT: [f32; 3] = [
            -0.5862345099449158,
            3.725290298461914e-07,
            -0.8100292682647705,
        ];
        const UP: [f32; 3] = [0.1021728515625, 0.991973876953125, -0.073944091796875];
        const FWD: [f32; 3] = [0.8035888671875, -0.12615966796875, -0.581573486328125];
        let mut camera = Camera {
            position: Vec3::from_array(POS),
            yaw: 0.94432752,
            pitch: -0.12649675,
            fov_y: 73.47985f32.to_radians(),
            near: 0.1,
            far: 8000.0,
            ..Camera::default()
        };
        camera.set_exact_basis(
            Vec3::from_array(RIGHT),
            Vec3::from_array(UP),
            Vec3::from_array(FWD),
        );
        let view = RetailView::from_camera(&camera, 960.0, 540.0);
        // sub_43C1C0 view-cache translation bits for this camera state.
        assert_eq!(
            view.translation.map(f32::to_bits),
            [0x40A8_050B, 0x408A_C691, 0x42CD_3F37]
        );
        // (world vertex, v4 rhw bits, legacy f32 view_projection rhw bits)
        let samples: [([f32; 3], u32, u32); 3] = [
            (
                [24.92717933654785, 4.531692981719971, 9.659671783447266],
                0x3C0C_AD63,
                0x3C0C_AD62,
            ),
            (
                [23.421539306640625, 5.955174922943115, 30.035717010498047],
                0x3C1E_B874,
                0x3C1E_B873,
            ),
            (
                [19.99797821044922, 6.043261528015137, 32.639347076416016],
                0x3C25_9488,
                0x3C25_9489,
            ),
        ];
        let vp = with_retail_principal_point(
            Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0))
                * camera.view_projection(960.0 / 540.0),
        );
        for (world, want_rhw, legacy_rhw) in samples {
            let p = view.camera_space(Vec3::from_array(world));
            let rhw = (1.0f64 / f64::from(p[2])) as f32;
            assert_eq!(rhw.to_bits(), want_rhw, "retail rhw {rhw:?}");
            let clip = vp * glam::Vec4::new(world[0], world[1], world[2], 1.0);
            let legacy = (1.0f32 / clip.w).to_bits();
            assert_eq!(legacy, legacy_rhw, "legacy rhw must stay the old path");
            assert_ne!(want_rhw, legacy_rhw);
        }
        // The Rvx z field is the retail depth law applied to the final rhw.
        let rvx = view.project_rvx(Vec3::from_array(samples[0].0), 0xFFFF_FFFF, 0.0, 0.0);
        assert_eq!(rvx.rhw.to_bits(), samples[0].1);
        assert_eq!(rvx.z.to_bits(), retail_depth_from_rhw(rvx.rhw).to_bits());
    }
}
