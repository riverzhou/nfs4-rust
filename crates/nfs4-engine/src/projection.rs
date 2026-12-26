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

/// Default-on rollback switch for the Round 661 `sub_453F10` projection scale:
/// `NFS4_RETAIL_PROJ_F64=0` (or `false`) restores the f32 `vulkan::perspective`
/// h/v (one ULP high at HILLS, which leaks into clipped rhw/z through `t`).
pub fn retail_projection_f64_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| match std::env::var("NFS4_RETAIL_PROJ_F64") {
        Ok(v) => !(v == "0" || v.eq_ignore_ascii_case("false")),
        Err(_) => true,
    })
}

/// Round 662 rollback for the kind-4 object camera-space split
/// (`sub_436A20` -> `sub_53A0A0`).  Default on; `NFS4_RETAIL_KIND4=0` restores
/// the old world `local + position` -> `sub_454100` rounding.
pub fn retail_kind4_separated_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| match std::env::var("NFS4_RETAIL_KIND4") {
        Ok(v) => !(v == "0" || v.eq_ignore_ascii_case("false")),
        Err(_) => true,
    })
}

/// Round 661 rollback for the alternate clipper arithmetic: `sub_456C00`
/// (called from `sub_454CD0`) computes `a - (a-b)*t` inline in x87 with no
/// f32 store of `a-b`.  Default on; `NFS4_RETAIL_CLIP_DIFF_F32=1` restores
/// the `sub_4584F0` f32-diff-store form for an A/B run.
pub fn retail_clip_nodiff_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        !matches!(
            std::env::var("NFS4_RETAIL_CLIP_DIFF_F32").as_deref(),
            Ok("1") | Ok("true")
        )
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
    /// Raw view-context position (`view+8`): `sub_436A20` subtracts it from the
    /// object origin in f32 before the kind-4 camera-space conversion.
    pub position: [f32; 3],
    pub h: f32,
    pub v: f32,
    pub center_x: f32,
    pub center_y: f32,
}

// ---------------------------------------------------------------------------
// Round 737 precision experiment (opt-in, `NFS4_R737_X87_VIEW`): the same
// view-affine / projection-tail arithmetic as below, but with x87 80-bit
// intermediates (the retail x86 code's register file) instead of f64.  The
// default f64 path is unchanged.
// ---------------------------------------------------------------------------

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn x87_view_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("NFS4_R737_X87_VIEW").is_ok())
}

/// p.x*row[0] + p.y*row[1] + p.z*row[2] with 80-bit products/sums, f32 store.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline]
unsafe fn x87_dot3(p: [f32; 3], row: [f32; 3]) -> f32 {
    let mut o = 0f32;
    core::arch::asm!(
        "fld dword ptr [{p}]",
        "fmul dword ptr [{r}]",
        "fld dword ptr [{p}+4]",
        "fmul dword ptr [{r}+4]",
        "faddp st(1), st(0)",
        "fld dword ptr [{p}+8]",
        "fmul dword ptr [{r}+8]",
        "faddp st(1), st(0)",
        "fstp dword ptr [{o}]",
        p = in(reg) p.as_ptr(),
        r = in(reg) row.as_ptr(),
        o = in(reg) &mut o as *mut f32,
    );
    o
}

/// (p.x*row[0] + p.y*row[1] + p.z*row[2]) + t, all 80-bit, f32 store.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline]
unsafe fn x87_dot4(p: [f32; 3], row: [f32; 3], t: f32) -> f32 {
    let mut o = 0f32;
    let tt = [t];
    core::arch::asm!(
        "fld dword ptr [{p}]",
        "fmul dword ptr [{r}]",
        "fld dword ptr [{p}+4]",
        "fmul dword ptr [{r}+4]",
        "faddp st(1), st(0)",
        "fld dword ptr [{p}+8]",
        "fmul dword ptr [{r}+8]",
        "faddp st(1), st(0)",
        "fld dword ptr [{t}]",
        "faddp st(1), st(0)",
        "fstp dword ptr [{o}]",
        p = in(reg) p.as_ptr(),
        r = in(reg) row.as_ptr(),
        t = in(reg) tt.as_ptr(),
        o = in(reg) &mut o as *mut f32,
    );
    o
}

/// f32(1 / z) with the division done in x87 80-bit.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline]
unsafe fn x87_recip(z: f32) -> f32 {
    let mut o = 0f32;
    let zz = [z];
    core::arch::asm!(
        "fld dword ptr [{z}]",
        "fld1",
        "fdivrp st(1), st(0)",
        "fstp dword ptr [{o}]",
        z = in(reg) zz.as_ptr(),
        o = in(reg) &mut o as *mut f32,
    );
    o
}

/// ((a*b)*c) + d with all intermediates in x87 80-bit, f32 store.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline]
unsafe fn x87_mul3_add(a: f32, b: f32, c: f32, d: f32) -> f32 {
    let mut o = 0f32;
    let aa = [a];
    let bb = [b];
    let cc = [c];
    let dd = [d];
    core::arch::asm!(
        "fld dword ptr [{a}]",
        "fmul dword ptr [{b}]",
        "fmul dword ptr [{c}]",
        "fadd dword ptr [{d}]",
        "fstp dword ptr [{o}]",
        a = in(reg) aa.as_ptr(),
        b = in(reg) bb.as_ptr(),
        c = in(reg) cc.as_ptr(),
        d = in(reg) dd.as_ptr(),
        o = in(reg) &mut o as *mut f32,
    );
    o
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
            #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
            if x87_view_enabled() {
                translation[i] =
                    unsafe { x87_dot3([-position.x, -position.y, -position.z], b.to_array()) };
                continue;
            }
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
            position: position.to_array(),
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
    /// h/v follow `sub_453F10`: `h = f32(f32(height / tan(a5 * flt_5938D1)) *
    /// flt_5938CD)` with `a5` the half fov, `flt_5938D1 = 0x3c8efa2e`
    /// (degrees→radians) and `flt_5938CD = 0.5`.  The CRT `tan` and the
    /// division are double (x87) operations; `camera.fov_y` is already the
    /// f32 radian value, so `f64::from(fov_y) * 0.5` is the half-angle and the
    /// tan must NOT be taken in f32.
    ///
    /// Round 661: the old `vulkan::perspective` f32 path (f32 `tan` of
    /// `fov_y * 0.5`) rounds h/v one ULP high at HILLS: 960x540 gives
    /// `0x43b4da6f` where the runtime dump (`0x44b4da6e` at 4K, mirrored by the
    /// tick451 v4 NDC x) has `0x43b4da6e`. That 1-ULP scale difference moves
    /// the pre-clip screen x/y by 1–2 ULP, which is what the 84 clipped
    /// `rhw`/`z` misses were inheriting through the clip parameter `t`.
    /// `NFS4_RETAIL_PROJ_F64=0` restores the old f32 path.
    pub fn from_camera(camera: &crate::camera::Camera, width: f32, height: f32) -> Self {
        let (h, v) = if retail_projection_f64_enabled() {
            let half = f64::from(camera.fov_y) * 0.5;
            let h = ((f64::from(height) / half.tan()) * 0.5) as f32;
            (h, -h)
        } else {
            let aspect = width / height.max(1.0);
            let proj = camera.projection(aspect);
            (
                proj.x_axis.x * width * 0.5,
                proj.y_axis.y * height * 0.5,
            )
        };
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
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        if x87_view_enabled() {
            unsafe {
                return [
                    x87_dot4([p.x, p.y, p.z], self.right, self.translation[0]),
                    x87_dot4([p.x, p.y, p.z], self.up, self.translation[1]),
                    x87_dot4([p.x, p.y, p.z], self.forward, self.translation[2]),
                ];
            }
        }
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

    /// Round 671: `sub_509BE0`'s **inline** view transform for the slot-11
    /// shadow box.  Unlike `sub_454100` (which keeps the four-term sum in x87
    /// and stores f32 once, as `camera_space` does), the shadow routine first
    /// stores the 3x3 product to f32 (`fstp [ebx]`) and only then adds the
    /// view-context translation (`fadd [v95+0x38]`), rounding again.  Using
    /// the generic `camera_space` here leaves 3 of the 20 tick451 shadow
    /// vertices one f32 rhw ULP off; this staged path reproduces all four.
    pub fn retail_shadow_camera_space(&self, p: Vec3) -> [f32; 3] {
        let rows = [self.right, self.up, self.forward];
        let mut out = [0.0f32; 3];
        for (i, row) in rows.iter().enumerate() {
            let s = ((f64::from(p.x) * f64::from(row[0])
                + f64::from(p.y) * f64::from(row[1]))
                + f64::from(p.z) * f64::from(row[2])) as f32;
            out[i] = s + self.translation[i];
        }
        out
    }

    /// 3x3 matrix layout of view context `+0x44` as consumed by `sub_454100`:
    /// `out_i = x*M[i] + y*M[3+i] + z*M[6+i] + t[i]`.
    pub fn matrix9(&self) -> [f32; 9] {
        [
            self.right[0],
            self.up[0],
            self.forward[0],
            self.right[1],
            self.up[1],
            self.forward[1],
            self.right[2],
            self.up[2],
            self.forward[2],
        ]
    }

    /// Round 662: retail **kind-4 object** camera-space conversion
    /// (`sub_436A20` kind4 state -1 -> `sub_53A0A0`, objects with <= 20
    /// vertices).  `sub_436A20` first subtracts the view position from the
    /// object position in f32 and dots that difference with each basis row,
    /// storing `t_i = f32((obj.position - view.position) · row_i)` in its
    /// `v43[12..14]` f32 slots.  `sub_53A0A0` then dots the raw local FRD
    /// vertex with the same rows (`f32` store) and adds the two f32 values.
    /// It never rounds `local + obj.position` into a world-space f32 before
    /// the affine the way the static `sub_454100` path does.  The 5 remaining
    /// P327 rhw misses (SNGP/SSMX sign posts, 1–2 ULP low) are exactly this.
    #[inline]
    pub fn retail_object_camera_space(&self, origin: [f32; 3], local: [f32; 3]) -> [f32; 3] {
        let dx = f64::from(origin[0] - self.position[0]);
        let dy = f64::from(origin[1] - self.position[1]);
        let dz = f64::from(origin[2] - self.position[2]);
        let mut out = [0.0f32; 3];
        let rows = [self.right, self.up, self.forward];
        for (i, row) in rows.iter().enumerate() {
            let t = (dx * f64::from(row[0])
                + dy * f64::from(row[1])
                + dz * f64::from(row[2])) as f32;
            let s = (f64::from(local[0]) * f64::from(row[0])
                + f64::from(local[1]) * f64::from(row[1])
                + f64::from(local[2]) * f64::from(row[2])) as f32;
            out[i] = s + t;
        }
        out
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
        self.project_camera_rvx(self.camera_space(world), color, u, vtx_v)
    }

    /// Round 658: `sub_454100` tail applied to an already camera-space point.
    /// The rival path (`sub_4F0E00` / `sub_4F1120`) hands `sub_454100` a
    /// pre-transformed `src*C + q` point instead of going through
    /// `camera_space`, so the reciprocal / screen mapping tail is shared here.
    #[inline]
    pub fn project_camera_rvx(
        &self,
        p: [f32; 3],
        color: u32,
        u: f32,
        vtx_v: f32,
    ) -> nfs4_gfx::thrash::Rvx {
        let mut z = p[2];
        if z.to_bits() == 0x3F80_0000 {
            // sub_454100: `if (bits == 1.0f) z = 0x37800080` (1/65536 + 1 ULP),
            // the same secure-rhw guard as sub_453FB0 but keyed on ==1.0f.
            z = f32::from_bits(0x3780_0080);
        }
        let mut rhw = (1.0f64 / f64::from(z)) as f32;
        let v3 = f64::from(self.h) * f64::from(rhw);
        let v4 = f64::from(self.v) * f64::from(rhw) * f64::from(p[1]);
        let mut x = (v3 * f64::from(p[0]) + f64::from(self.center_x)) as f32;
        let mut y = (v4 + f64::from(self.center_y)) as f32;
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        if x87_view_enabled() {
            unsafe {
                rhw = x87_recip(z);
                x = x87_mul3_add(self.h, rhw, p[0], self.center_x);
                y = x87_mul3_add(self.v, rhw, p[1], self.center_y);
            }
        }
        let z_out = if nfs4_gfx::thrash::retail_depth_remap_enabled() {
            retail_depth_from_rhw(rhw)
        } else {
            z
        };
        nfs4_gfx::thrash::Rvx::new(x, y, z_out, rhw, color, u, vtx_v)
    }
}

/// Default-on rollback switch for the Round 658 rival `sub_4F0E00` /
/// `sub_4F1120` per-part path: `NFS4_RETAIL_RIVAL=0` (or `false`) keeps the
/// legacy f32 `vp * model * v` rival vertex transform.
pub fn retail_rival_affine_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| match std::env::var("NFS4_RETAIL_RIVAL") {
        Ok(v) => !(v == "0" || v.eq_ignore_ascii_case("false")),
        Err(_) => true,
    })
}

/// Round 658: `sub_54B9E0` 3x3 multiply `out = A*B` (row-major 9 floats),
/// x87 80-bit accumulation per element, one f32 store. The original orders the
/// three products as `((A[i][0]*B[0][j] + A[i][1]*B[1][j]) + A[i][2]*B[2][j])`
/// (objdump 0x54b9e0..0x54baeb: faddp pair then the third product).
pub fn mat3_mul_54b9e0(a: &[f32; 9], b: &[f32; 9]) -> [f32; 9] {
    let mut out = [0.0f32; 9];
    for i in 0..3 {
        for j in 0..3 {
            let s = (f64::from(a[i * 3]) * f64::from(b[j])
                + f64::from(a[i * 3 + 1]) * f64::from(b[3 + j]))
                + f64::from(a[i * 3 + 2]) * f64::from(b[6 + j]);
            out[i * 3 + j] = s as f32;
        }
    }
    out
}

/// Round 658: `sub_4F0E00`'s per-part origin -> view translation `q`.
///
/// `a3` (`FCE partCoords[part]`, 3 f32 at header +0x120 + 12*part) is first
/// rotated by the racer basis (`a5`, rows = model x/y/z axes) and translated
/// by the racer origin (`a6`, `racer+8`); each component is rounded to f32.
/// That world point is then transformed by the view rotation (`a7`,
/// `view+0x44`) and view translation (`a8`, `view+0x38`), again rounding each
/// stage to f32. Disassembly 0x4f0f99..0x4f1050 keeps the x87 accumulators in
/// the order `((x*M[i] + y*M[3+i]) + z*M[6+i]) + t[i]`.
pub fn rival_part_view(
    part: [f32; 3],
    racer_pos: [f32; 3],
    racer_basis_rows: &[f32; 9],
    view: &RetailView,
) -> [f32; 3] {
    let mut p = [0.0f32; 3];
    for i in 0..3 {
        let s = ((f64::from(part[0]) * f64::from(racer_basis_rows[i])
            + f64::from(part[1]) * f64::from(racer_basis_rows[3 + i]))
            + f64::from(part[2]) * f64::from(racer_basis_rows[6 + i]))
            + f64::from(racer_pos[i]);
        p[i] = s as f32;
    }
    let m = view.matrix9();
    let t = view.translation;
    let mut q = [0.0f32; 3];
    for i in 0..3 {
        let s = ((f64::from(p[0]) * f64::from(m[i]) + f64::from(p[1]) * f64::from(m[3 + i]))
            + f64::from(p[2]) * f64::from(m[6 + i]))
            + f64::from(t[i]);
        q[i] = s as f32;
    }
    q
}

/// Round 658: `sub_454100` applied to one rival local vertex with the
/// combined matrix `C = a5*a7` (`sub_54B9E0`) and per-part translation `q`.
/// `out_i = (((src.x*C[i] + src.y*C[3+i]) + src.z*C[6+i]) + q[i])`, one f32
/// store per component.
pub fn rival_camera_space(src: [f32; 3], q: [f32; 3], combined: &[f32; 9]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        let s = ((f64::from(src[0]) * f64::from(combined[i])
            + f64::from(src[1]) * f64::from(combined[3 + i]))
            + f64::from(src[2]) * f64::from(combined[6 + i]))
            + f64::from(q[i]);
        out[i] = s as f32;
    }
    out
}

/// Round 658: `sub_546CB0` :OH extra Y rotation matrix (a4 of `sub_4F1120`)
/// from `racer+0x988` (turns). `sub_5471c0/5471e0` multiply the angle by the
/// double constant 0x401921fb2c756daf (6.283184714, not exact TAU) before
/// `fsin`/`fcos`; the matrix layout is `[c,0,-s; 0,1,0; s,0,c]` as written by
/// `sub_546CB0` (objdump 0x546cc7..0x546d02). `sub_4F04A0` applies it as a
/// left rotation on every vertex whose flag byte has bit 2 clear.
pub fn rival_oh_rotation(turns: f32) -> [f32; 9] {
    let angle = f64::from(turns) * f64::from_bits(0x4019_21fb_2c75_6daf);
    let s = angle.sin() as f32;
    let c = angle.cos() as f32;
    [c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c]
}

/// `sub_4F04A0` pre-rotation of a rival vertex by the per-part matrix `a4`.
/// Same layout/order as `sub_454100`'s affine without the translation:
/// `out_i = ((x*m[i] + y*m[3+i]) + z*m[6+i])`.
pub fn rival_rotate_src(src: [f32; 3], m: &[f32; 9]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        let s = (f64::from(src[0]) * f64::from(m[i]) + f64::from(src[1]) * f64::from(m[3 + i]))
            + f64::from(src[2]) * f64::from(m[6 + i]);
        out[i] = s as f32;
    }
    out
}

/// Round 660: default-on rollback for the retail XObjChunk-2 kind-2 billboard
/// transform (`sub_436A20` type 2 -> `sub_546CB0`/`sub_54B9E0`/`sub_53A0A0`).
/// `NFS4_RETAIL_BILLBOARD=0` restores the `Billboard::position` card.
pub fn retail_billboard_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| match std::env::var("NFS4_RETAIL_BILLBOARD") {
        Ok(v) => !(v == "0" || v.eq_ignore_ascii_case("false")),
        Err(_) => true,
    })
}

impl RetailView {
    /// Round 660: `sub_436A20` type-2 billboard -> camera-space vertex.
    ///
    /// * `dx = origin.x - camera.x`, `dz = origin.z - camera.z` (f32 subtract)
    /// * angle in turns = `atan2(dx, dz) * 0.159154958` (`sub_547250`; stored
    ///   f32), then `sin`/`cos` of `turns * 6.283184714` (`sub_546CB0` /
    ///   `sub_5471C0/5471E0`, the same slightly-off TAU as the rival :OH turn)
    /// * per-object Y rotation `[[c,0,-s],[0,1,0],[s,0,c]]` multiplied by the
    ///   view rotation with `sub_54B9E0` (`mat3_mul_54b9e0`)
    /// * object-relative view translation `view_rot * f32(origin - camera)`
    ///   (no view-context translation: retail subtracts the camera first)
    /// * local vertex `out_i = ((l0*C[i] + l1*C[3+i]) + l2*C[6+i]) + t[i]`,
    ///   one f32 store (`sub_53A0A0` with count <= 20).
    pub fn retail_billboard_camera_space(
        &self,
        origin: [f32; 3],
        local: [f32; 3],
        camera: Vec3,
    ) -> [f32; 3] {
        let dx = origin[0] - camera.x;
        let dz = origin[2] - camera.z;
        let turns = (f64::from(dx).atan2(f64::from(dz))
            * f64::from_bits(0x3fc4_5f30_8dcd_99b8)) as f32;
        let angle = f64::from(turns) * f64::from_bits(0x4019_21fb_2c75_6daf);
        let s = angle.sin() as f32;
        let c = angle.cos() as f32;
        let m = [c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c];
        let combined = mat3_mul_54b9e0(&m, &self.matrix9());
        let rel = [
            origin[0] - camera.x,
            origin[1] - camera.y,
            origin[2] - camera.z,
        ];
        let vm = self.matrix9();
        let mut rel_view = [0.0f32; 3];
        for i in 0..3 {
            let t = f64::from(rel[0]) * f64::from(vm[i])
                + f64::from(rel[1]) * f64::from(vm[3 + i])
                + f64::from(rel[2]) * f64::from(vm[6 + i]);
            rel_view[i] = t as f32;
        }
        let mut out = [0.0f32; 3];
        for i in 0..3 {
            let t = ((f64::from(local[0]) * f64::from(combined[i])
                + f64::from(local[1]) * f64::from(combined[3 + i]))
                + f64::from(local[2]) * f64::from(combined[6 + i]))
                + f64::from(rel_view[i]);
            out[i] = t as f32;
        }
        out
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
        // Round 661: sub_453F10's double-tan h/v. The f32 `vulkan::perspective`
        // path gives 0x43b4da6f / 0xc3b4da6f (one ULP high) and shifts the
        // pre-clip screen x/y that the clip parameter t consumes.
        assert_eq!(view.h.to_bits(), 0x43b4_da6e, "retail h 960x540");
        assert_eq!(view.v.to_bits(), 0xc3b4_da6e, "retail v 960x540");
        let view4k = RetailView::from_camera(&camera, 3840.0, 2160.0);
        assert_eq!(view4k.h.to_bits(), 0x44b4_da6e, "pairfinal dump h");
        assert_eq!(view4k.v.to_bits(), 0xc4b4_da6e, "pairfinal dump v");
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
            Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)) * camera.view_projection(960.0 / 540.0),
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

    /// Round 662: kind-4 object quads (`sub_436A20` kind4 state -1 ->
    /// `sub_53A0A0`) transform the object origin and the raw local FRD vertex
    /// separately and add the two f32 results.  The data are HILLS block 1
    /// objects 0/1 (the SNGP sign posts / SSMX boards); the expected bits are
    /// the tick451 v4 oracle rhw for those exact vertices, 1–2 ULP above the
    /// old `local + position` -> `sub_454100` world path.
    #[test]
    fn retail_kind4_53a0a0_separated_origin_matches_v4_sign_post_rhw() {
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
        // (object origin, raw local vertex, v4 rhw bits, old world-path rhw bits)
        let samples: [([f32; 3], [f32; 3], u32, u32); 4] = [
            (
                [34.60740661621094, 0.082183837890625, -31.145401000976562],
                [0.0699915885925293, 1.5767422914505005, 0.09805083274841309],
                0x3BDC_E712,
                0x3BDC_E711,
            ),
            (
                [34.60740661621094, 0.082183837890625, -31.145401000976562],
                [-0.05623674392700195, 0.0, -0.07519936561584473],
                0x3BDC_9B99,
                0x3BDC_9B97,
            ),
            (
                [52.76069641113281, 0.3458251953125, -30.09326171875],
                [-0.07150411605834961, 0.00019153952598571777, -0.09446954727172852],
                0x3BC9_ADA0,
                0x3BC9_AD9F,
            ),
            (
                [52.76069641113281, 0.3458251953125, -30.09326171875],
                [0.39014673233032227, 1.5478118658065796, 0.5362048149108887],
                0x3BC9_EA68,
                0x3BC9_EA67,
            ),
        ];
        for (origin, local, want_rhw, legacy_rhw) in samples {
            let cam = view.retail_object_camera_space(origin, local);
            let rvx = view.project_camera_rvx(cam, 0xFFFF_FFFF, 0.0, 0.0);
            assert_eq!(rvx.rhw.to_bits(), want_rhw, "retail kind4 rhw");
            // The old path rounds `local + origin` to world f32 first; it is
            // what P327's five remaining rhw misses came from.
            let world = Vec3::new(
                local[0] + origin[0],
                local[1] + origin[1],
                local[2] + origin[2],
            );
            let old = view.project_rvx(world, 0xFFFF_FFFF, 0.0, 0.0);
            assert_eq!(old.rhw.to_bits(), legacy_rhw, "legacy world path rhw");
            assert_ne!(want_rhw, legacy_rhw);
        }
    }

    /// Round 658: `sub_54B9E0` matrix multiply for rival `a5*a7`.
    ///
    /// `a5` is the captured racer basis rows of racer[1] (tick451 overlay
    /// raw_ad4 +0x34/+0x40/+0x4c); `a7` is the gstate view rotation
    /// `[right.x,up.x,fwd.x, right.y,up.y,fwd.y, right.z,up.z,fwd.z]`.
    /// The pinned bits exercise the original add order
    /// `((A[i][0]*B[0][j] + A[i][1]*B[1][j]) + A[i][2]*B[2][j])`.
    #[test]
    fn rival_54b9e0_combined_matrix_matches_captured_capsule() {
        let a = [
            f32::from_bits(0xbf16fb1f),
            f32::from_bits(0xb68dc000),
            f32::from_bits(0xbf4eb3f7),
            f32::from_bits(0x3dbf5000),
            f32::from_bits(0x3f7e4400),
            f32::from_bits(0xbd8bc000),
            f32::from_bits(0x3f4d5400),
            f32::from_bits(0xbdece000),
            f32::from_bits(0xbf15fa00),
        ];
        let b = [
            f32::from_bits(0xbf161377),
            f32::from_bits(0x3dd14000),
            f32::from_bits(0x3f4db800),
            f32::from_bits(0x34c80000),
            f32::from_bits(0x3f7df200),
            f32::from_bits(0xbe013000),
            f32::from_bits(0xbf4f5e14),
            f32::from_bits(0xbd977000),
            f32::from_bits(0xbf14e200),
        ];
        let c = mat3_mul_54b9e0(&a, &b);
        let want = [
            0x3f7ff21a, 0xba12300e, 0xbb8e86da, 0x3a06309b, 0x3f7ff5be, 0xbc2ce784, 0x3b8eb70e,
            0x3c2c9d85, 0x3f7ff511,
        ];
        assert_eq!(c.map(f32::to_bits), want);
    }

    /// Round 658: `sub_546CB0` :OH extra Y rotation from `racer+0x988` turns.
    /// The retail sin/cos constant is the double 0x401921fb2c756daf
    /// (6.283184714, not exact TAU), so e.g. turns=0.05f32 gives sin bits
    /// 0x3e9e3779 and cos bits 0x3f737871 (1 ULP from exact sin(18 deg)).
    #[test]
    fn rival_oh_rotation_matches_546cb0_turn_scale() {
        let m = rival_oh_rotation(f32::from_bits(0x3d4ccccd)); // +0.05 turns
        assert_eq!(m[0].to_bits(), 0x3f737871);
        assert_eq!(m[2].to_bits(), 0xbe9e3779);
        assert_eq!(m[4], 1.0);
        assert_eq!(m[6].to_bits(), 0x3e9e3779);
        assert_eq!(m[8].to_bits(), 0x3f737871);
        let n = rival_oh_rotation(f32::from_bits(0xbd75c28f)); // -0.06 turns
        assert_eq!(n[0].to_bits(), 0x3f6e05d5);
        assert_eq!(n[2].to_bits(), 0x3ebc7ad1);
        assert_eq!(n[6].to_bits(), 0xbebc7ad1);
        // out = L(a4) * src: [c,0,-s; 0,1,0; s,0,c]^T, i.e. x'=c*x+s*z.
        let r = rival_rotate_src([1.0, 2.0, 0.0], &m);
        assert_eq!(r[0].to_bits(), m[0].to_bits());
        assert_eq!(r[2].to_bits(), m[2].to_bits());
        assert_eq!(r[1], 2.0);
    }

    /// Round 660: sub_436A20 type-2 billboard -> sub_53A0A0 camera-space
    /// vertex.  Identity view, object on +X, camera at the origin: the
    /// billboard angle is atan2(dx, dz) = 90 deg so the raw local +X maps to
    /// -Z (the `sub_546CB0` matrix transposed by `sub_53A0A0`), Y is kept and
    /// the object-relative translation stays the f32 origin - camera.
    #[test]
    fn retail_billboard_camera_space_matches_sub_53a0a0() {
        let view = RetailView::new(Vec3::X, Vec3::Y, Vec3::Z, Vec3::ZERO, 1.0, 1.0, 0.0, 0.0);
        let origin = [10.0f32, 0.0, 0.0];
        let out = view.retail_billboard_camera_space(origin, [1.0, 2.0, 0.0], Vec3::ZERO);
        assert!((out[0] - 10.0).abs() < 1e-5, "{out:?}");
        assert!((out[1] - 2.0).abs() < 1e-6, "{out:?}");
        assert!((out[2] + 1.0).abs() < 1e-5, "{out:?}");
        // |local_xz| = 1 is preserved by the rotation, only about Y.
        let q = view.retail_billboard_camera_space(origin, [0.6, -3.0, 0.8], Vec3::ZERO);
        assert!((q[1] + 3.0).abs() < 1e-6);
        let dx = q[0] - 10.0;
        let dz = q[2];
        assert!(((dx * dx + dz * dz) - 1.0).abs() < 1e-5, "{q:?}");
        // Opposite object direction: atan2(-10, 0) = -90 deg, local +X -> +Z.
        let other = view.retail_billboard_camera_space([-10.0, 0.0, 0.0], [1.0, 0.0, 0.0], Vec3::ZERO);
        assert!((other[0] + 10.0).abs() < 1e-5 && (other[2] - 1.0).abs() < 1e-5, "{other:?}");
    }

    /// Round 671: sub_509BE0's inline shadow view transform stores the 3x3
    /// product as f32 before adding the view translation (two rounded
    /// stages), unlike sub_454100's single four-term f64 expression.  For
    /// tick451 racer[3] corner 2 (uv 1,1) the single-stage path is one rhw
    /// ULP off; the staged path reproduces the v4 0x3cd74de8.
    #[test]
    fn shadow_view_stages_the_basis_product_before_translation() {
        let b = f32::from_bits;
        let view = RetailView::new(
            Vec3::from_array([b(0xbf161377), b(0x34c80000), b(0xbf4f5e14)]),
            Vec3::from_array([b(0x3dd14000), b(0x3f7df200), b(0xbd977000)]),
            Vec3::from_array([b(0x3f4db800), b(0xbe013000), b(0xbf14e200)]),
            Vec3::from_array([b(0xc29fae4b), b(0x410a460a), b(0x4280873c)]),
            1.0,
            -1.0,
            0.0,
            0.0,
        );
        let world = Vec3::from_array([b(0xc253b2f4), b(0x404a6dfa), b(0x4214e15b)]);
        let staged = view.retail_shadow_camera_space(world);
        let single = view.camera_space(world);
        assert_eq!(staged[2].to_bits(), 0x421831a2);
        assert_ne!(single[2].to_bits(), staged[2].to_bits());
        let rhw = (1.0f64 / f64::from(staged[2])) as f32;
        assert_eq!(rhw.to_bits(), 0x3cd74de8);
    }
}
