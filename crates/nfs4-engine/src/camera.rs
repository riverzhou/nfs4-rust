//! Camera used by the viewer/engine (first person, WASD + mouse).

use glam::camera::rh::{proj::vulkan, view};
use glam::{Mat4, Vec3, Vec4};

/// Inverse of [`Camera::forward`]: the yaw/pitch whose forward vector is the
/// given unit direction. `NFS4GST1` frame 1435 stores the countdown camera's
/// basis equal to racer0's (right/up/forward); the forward row has y=-0.12616
/// (pitch -7.2477 deg), which the old pitch=0 camera ignored.
pub fn yaw_pitch_from_forward(forward: Vec3) -> (f32, f32) {
    let f = forward.normalize_or_zero();
    (f.x.atan2(-f.z), f.y.atan2(f.x.hypot(f.z)))
}

/// Retail `CameraPose.kind` values (`sub_43CBA0` initialises 32 pose slots;
/// the user-facing cameras are 1..=6).  The kind is the first dword of the
/// dumped pose (`tick451_camera` / `camera_pose_raw_190@+0`).
pub mod camera_kind {
    pub const NONE: u32 = 0;
    pub const IN_CAR: u32 = 1;
    pub const BUMPER: u32 = 2;
    pub const HELI: u32 = 3;
    pub const ROOF: u32 = 4;
    pub const HIGH: u32 = 5;
    pub const LOW: u32 = 6;
}

/// Does a retail `CameraPose.kind` sit inside/on the player's car, i.e. must
/// the countdown frame hide the own car?
///
/// Round 451/505/720: the countdown grid camera was Bumper (`kind == 2`) and
/// the engine skipped the player's car mesh for the whole countdown.  The
/// exterior chase kinds (Heli 3, Roof 4, High 5, Low 6) look at the car, so
/// the capture-state path must draw it.  `None` is the historical default
/// (the memory-dumped Bumper camera) and keeps the old hide behaviour, which
/// is what the R505/R720 canonical baselines rely on.
pub fn camera_kind_hides_own_car(kind: Option<u32>) -> bool {
    match kind {
        None => true,
        Some(k) => k <= camera_kind::BUMPER,
    }
}

/// A retail `CameraPose` captured from memory, as stored in the
/// `tick451_camera` object of an `NFS4_CAPTURED_STATE_OVERLAY` JSON.
///
/// Required fields are the four f32 triples `pos`, `right`, `up`, `forward`
/// (exactly the old overlay schema).  Newer overlays add the pose `kind`
/// (`CameraPose+0x00`: 1 In Car, 2 Bumper, 3 Heli, 4 Roof, 5 High, 6 Low),
/// or the raw 190-byte pose as hex (`raw_190`) whose first little-endian
/// dword is the kind.  Old overlays only stored `raw_190_sha256`, so `kind`
/// is `None` and the legacy Bumper hide rule applies.  `fov_y_deg` is
/// optional: the CameraPose itself has no FOV (it comes from the view
/// context), so a missing value keeps the camera's current FOV.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CapturedCameraPose {
    pub position: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub forward: Vec3,
    pub kind: Option<u32>,
    pub fov_y_deg: Option<f32>,
}

impl CapturedCameraPose {
    /// Parse the `tick451_camera` overlay object.  Returns `None` when any
    /// pose vector is missing, not 3 numbers, or not finite, so callers can
    /// leave the configured countdown camera untouched.
    pub fn from_overlay_json(camera: &serde_json::Value) -> Option<Self> {
        fn vec3(camera: &serde_json::Value, key: &str) -> Option<Vec3> {
            let a = camera.get(key)?.as_array()?;
            if a.len() != 3 {
                return None;
            }
            let mut out = [0.0f32; 3];
            for (i, x) in a.iter().enumerate() {
                let f = x.as_f64()? as f32;
                if !f.is_finite() {
                    return None;
                }
                out[i] = f;
            }
            Some(Vec3::from_array(out))
        }
        let position = vec3(camera, "pos")?;
        let right = vec3(camera, "right")?;
        let up = vec3(camera, "up")?;
        let forward = vec3(camera, "forward")?;
        let kind = camera
            .get("kind")
            .and_then(|k| k.as_u64())
            .map(|k| k as u32)
            .or_else(|| {
                ["raw_190", "raw_190_hex", "camera_pose_raw_190"]
                    .iter()
                    .find_map(|key| camera.get(*key).and_then(|s| s.as_str()).and_then(raw_kind))
            });
        let fov_y_deg = camera
            .get("fov_y_deg")
            .and_then(|x| x.as_f64())
            .map(|x| x as f32)
            .filter(|x| x.is_finite() && *x > 0.0);
        Some(Self {
            position,
            right,
            up,
            forward,
            kind,
            fov_y_deg,
        })
    }

    /// Fill `kind` from a raw 190-byte `CameraPose` hex string (the hook
    /// state's top-level `camera_pose_raw_190`), unless the camera object
    /// already carried it.  Lets an overlay builder pass either location.
    pub fn with_raw_kind(mut self, raw_hex: Option<&str>) -> Self {
        if self.kind.is_none() {
            self.kind = raw_hex.and_then(raw_kind);
        }
        self
    }
}

/// First little-endian dword of a raw `CameraPose` hex string (= its kind).
fn raw_kind(hex: &str) -> Option<u32> {
    let b = hex.as_bytes();
    if b.len() < 8 {
        return None;
    }
    let nib = |c: u8| -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            b'A'..=b'F' => Some(c - b'A' + 10),
            _ => None,
        }
    };
    let mut out = [0u8; 4];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = (nib(b[i * 2])? << 4) | nib(b[i * 2 + 1])?;
    }
    Some(u32::from_le_bytes(out))
}

/// Raw retail camera basis from a memory dump's `CameraPose`.
///
/// The dumped basis is not orthonormal (gstate frame1435: norms
/// 0.9999092/0.9999596/0.9999495, up·forward = -3.8206e-5), so it cannot be
/// reconstructed exactly from yaw/pitch. The pose fields are snapshotted so a
/// later normal camera update (direct field write, look, move, set_camera_pose)
/// automatically drops the override and restores the yaw/pitch camera.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ExactBasis {
    right: Vec3,
    up: Vec3,
    forward: Vec3,
    position: Vec3,
    yaw: f32,
    pitch: f32,
    fov_y: f32,
}

#[derive(Debug, Clone)]
pub struct Camera {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
    pub(crate) exact_basis: Option<ExactBasis>,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 2.0, 8.0),
            yaw: 0.0,
            pitch: -0.1,
            fov_y: 60f32.to_radians(),
            near: std::env::var("NFS4_NEAR")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.1),
            far: std::env::var("NFS4_FAR")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8000.0),
            exact_basis: None,
        }
    }
}

impl Camera {
    pub fn forward(&self) -> Vec3 {
        let cp = self.pitch.cos();
        Vec3::new(self.yaw.sin() * cp, self.pitch.sin(), -self.yaw.cos() * cp).normalize_or_zero()
    }

    pub fn right(&self) -> Vec3 {
        Vec3::new(self.yaw.cos(), 0.0, self.yaw.sin())
    }

    /// Retail screen basis `[right, up, forward]` in the `0x828FE8` view
    /// context convention (`sub_437770` reads the matrix from context+0x44,
    /// whose rows are these three vectors).  The memory-captured basis wins
    /// while it is valid; otherwise the yaw/pitch camera produces
    /// `right = -(cos yaw, 0, sin yaw)`, `up = right_engine x forward`,
    /// `forward = forward()`.  With the tick451 yaw/pitch
    /// (0.94432752, -0.12649675) this reproduces the captured
    /// right/up/forward to ~1e-4 (the capture itself is only orthonormal
    /// to ~1e-4).
    pub fn retail_basis(&self) -> [Vec3; 3] {
        if let Some(basis) = self.exact_basis() {
            return basis;
        }
        let forward = self.forward();
        let engine_right = self.right();
        [-engine_right, engine_right.cross(forward), forward]
    }

    /// Install a raw retail basis (right/up/forward, f32) for the current pose.
    ///
    /// This is the memory-verified `CameraPose` basis path: NFS4's fixed
    /// function projection uses these exact vectors (`sub_453FB0`:
    /// `x = h*dot(d,right)/dot(d,forward)+cx`,
    /// `y = v*dot(d,up)/dot(d,forward)+cy`). The yaw/pitch/fov fields remain
    /// untouched and are the fallback once any normal camera update happens.
    pub fn set_exact_basis(&mut self, right: Vec3, up: Vec3, forward: Vec3) {
        self.exact_basis = Some(ExactBasis {
            right,
            up,
            forward,
            position: self.position,
            yaw: self.yaw,
            pitch: self.pitch,
            fov_y: self.fov_y,
        });
    }

    /// Drop a stored retail basis and return to the yaw/pitch camera.
    pub fn clear_exact_basis(&mut self) {
        self.exact_basis = None;
    }

    /// The active raw basis, or `None` when absent/stale.
    pub fn exact_basis(&self) -> Option<[Vec3; 3]> {
        let b = self.exact_basis?;
        (b.position == self.position
            && b.yaw == self.yaw
            && b.pitch == self.pitch
            && b.fov_y == self.fov_y)
            .then_some([b.right, b.up, b.forward])
    }

    pub fn view(&self) -> Mat4 {
        if let Some([right, up, forward]) = self.exact_basis() {
            // Match `look_to_mat4`'s column layout with s=-right, u=up,
            // f=forward. The engine's main 3D path negates clip x (lib.rs), so
            // the resulting ndc.x uses +right·d exactly like the retail
            // formula; the Vulkan y-down projection gives v*up·d/z.
            let s = -right;
            return Mat4::from_cols(
                Vec4::new(s.x, up.x, -forward.x, 0.0),
                Vec4::new(s.y, up.y, -forward.y, 0.0),
                Vec4::new(s.z, up.z, -forward.z, 0.0),
                Vec4::new(
                    -self.position.dot(s),
                    -self.position.dot(up),
                    self.position.dot(forward),
                    1.0,
                ),
            );
        }
        view::look_at_mat4(self.position, self.position + self.forward(), Vec3::Y)
    }

    /// Vulkan-style projection (depth 0..1).
    pub fn projection(&self, aspect: f32) -> Mat4 {
        vulkan::perspective(self.fov_y, aspect, self.near, self.far)
    }

    pub fn view_projection(&self, aspect: f32) -> Mat4 {
        self.projection(aspect) * self.view()
    }

    pub fn look(&mut self, yaw_delta: f32, pitch_delta: f32) {
        self.clear_exact_basis();
        self.yaw += yaw_delta;
        self.pitch = (self.pitch + pitch_delta).clamp(-1.5, 1.5);
    }

    pub fn move_local(&mut self, forward: f32, right: f32, up: f32, speed: f32) {
        self.clear_exact_basis();
        let f = self.forward();
        let r = self.right();
        self.position += f * forward * speed + r * right * speed + Vec3::Y * up * speed;
    }
}

/// Round 731: roll parameter written by the `sub_43CBA0` camera-pose init to
/// `CameraPose+0x50`.  `sub_54C560` consumes it in *turns* (it multiplies by
/// the `2*pi` constant `dbl_5A9E68` = 6.283184714).  The exterior chase
/// kinds (3 Heli / 4 Roof / 5 High / 6 Low) also get `CameraPose+0xE4 = 1`,
/// which makes `sub_43BE50` call `sub_43BB50` on every view build.
pub fn camera_kind_roll_turns(kind: u32) -> f32 {
    match kind {
        camera_kind::HELI => f32::from_bits(0x3D23_D70A), // 0.04
        camera_kind::ROOF => f32::from_bits(0x3CF5_C28F), // 0.03
        camera_kind::HIGH => f32::from_bits(0x3D61_47AE), // 0.055
        _ => 0.0,
    }
}

/// Does this `CameraPose.kind` go through the `sub_43BB50` view-basis
/// rebuild?  `sub_43CBA0` sets `CameraPose+0xE4 = 1` exactly for the exterior
/// chase kinds 3..=6 (Heli/Roof/High/Low); In Car (1) and Bumper (2) keep the
/// basis the pose update stored.
pub fn camera_kind_rebuilds_view_basis(kind: u32) -> bool {
    matches!(kind, 3 | 4 | 5 | 6)
}

/// Round 731: the `sub_43BB50` view basis for an exterior chase `CameraPose`.
///
/// The `tick451_camera` / `tick640` poses captured at the tick breakpoint
/// hold the `right/up/forward` that the *previous* view build's `sub_43BB50`
/// last wrote: a look-at toward the racer target from the adjusted
/// view-context position, rolled by the kind's `+0x50` angle.  The frame's
/// world (`sub_511120(0)`) pass rebuilds that look-at from the *pose*
/// position instead; the two positions differ by ~1e-5 m (A) / ~5e-3 m (B)
/// and the resulting basis differs by ~1.7e-6 rad — exactly the per-frame
/// constant screen-space offset R730 measured (A +0.00236/-0.00067 px,
/// B -0.00180/+0.00003 px, while z/rhw were bit-identical).  Recompute the
/// look-at here with `sub_43BB50`'s own f32 arithmetic so the engine uses the
/// basis the world view actually had.
///
/// Arithmetic: `sub_43BB50` subtracts the target/position in f32
/// (`fld dword; fsub dword; fstp dword`), normalizes via the x87 double
/// length (`sub_547600`), builds `right = normalize(up x forward)` and
/// `up = forward x right` in f32 (`sub_547070` / `sub_547030`), then
/// `sub_54C560` rolls up/forward around right by `roll_turns * 2*pi`
/// (`sub_5471C0/E0` fsin/fcos, f32 stores).
pub fn retail_look_at_view_basis(
    position: Vec3,
    target: Vec3,
    roll_turns: f32,
) -> Option<[Vec3; 3]> {
    let fx32 = |x: f64| x as f32;
    // sub_43BB50: target - context_position (f32 difference).
    let d = target - position;
    let len = (f64::from(d.x) * f64::from(d.x)
        + f64::from(d.y) * f64::from(d.y)
        + f64::from(d.z) * f64::from(d.z))
    .sqrt();
    if !len.is_finite() || len <= 0.0 {
        return None;
    }
    let forward = Vec3::new(
        fx32(f64::from(d.x) / len),
        fx32(f64::from(d.y) / len),
        fx32(f64::from(d.z) / len),
    );
    // sub_547070: right = normalize((0,1,0) x forward).
    let cross_up_f = Vec3::Y.cross(forward);
    let rlen = (f64::from(cross_up_f.x) * f64::from(cross_up_f.x)
        + f64::from(cross_up_f.y) * f64::from(cross_up_f.y)
        + f64::from(cross_up_f.z) * f64::from(cross_up_f.z))
    .sqrt();
    if !rlen.is_finite() || rlen <= 0.0 {
        return None;
    }
    let right = Vec3::new(
        fx32(f64::from(cross_up_f.x) / rlen),
        fx32(f64::from(cross_up_f.y) / rlen),
        fx32(f64::from(cross_up_f.z) / rlen),
    );
    // sub_547030: up = forward x right.  x87 multiplies/subtracts in 80-bit
    // and only stores the result f32; do the same with f64 accumulators (the
    // stepwise-f32 cross leaves ~1 ULP on ~8% of the R725 tick451 y NDC).
    let up = Vec3::new(
        fx32(f64::from(forward.y) * f64::from(right.z) - f64::from(forward.z) * f64::from(right.y)),
        fx32(f64::from(forward.z) * f64::from(right.x) - f64::from(forward.x) * f64::from(right.z)),
        fx32(f64::from(forward.x) * f64::from(right.y) - f64::from(forward.y) * f64::from(right.x)),
    );
    // sub_54C560: roll up/forward around right by roll_turns * 2*pi.
    let angle = f64::from(roll_turns) * 6.283_184_714_f64;
    let sin = fx32(angle.sin());
    let cos = fx32(angle.cos());
    let new_forward = Vec3::new(
        fx32(f64::from(forward.x) * f64::from(cos) + f64::from(up.x) * f64::from(sin)),
        fx32(f64::from(forward.y) * f64::from(cos) + f64::from(up.y) * f64::from(sin)),
        fx32(f64::from(forward.z) * f64::from(cos) + f64::from(up.z) * f64::from(sin)),
    );
    let new_up = Vec3::new(
        fx32(f64::from(up.x) * f64::from(cos) - f64::from(forward.x) * f64::from(sin)),
        fx32(f64::from(up.y) * f64::from(cos) - f64::from(forward.y) * f64::from(sin)),
        fx32(f64::from(up.z) * f64::from(cos) - f64::from(forward.z) * f64::from(sin)),
    );
    Some([right, new_up, new_forward])
}

// ---------------------------------------------------------------------------
// Round 737 precision experiment: the exact same `sub_43BB50` + `sub_54C560`
// look-at as above, but executed with real x87 80-bit arithmetic (the retail
// x86 code's register file) instead of the f64 approximation.  Only enabled
// when the caller sets `NFS4_R737_X87_BASIS`; default rendering is untouched.
// ---------------------------------------------------------------------------

/// `sub_547600` + `sub_547090`: sqrt of the sum of squares in x87 80-bit,
/// then `1/len` (fdivrp) and three component products, each `fstp dword`.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline]
unsafe fn x87_normalize3(v: *const f32, o: *mut f32) {
    core::arch::asm!(
        "fld dword ptr [{p}+4]",
        "fmul dword ptr [{p}+4]",
        "fld dword ptr [{p}]",
        "fmul dword ptr [{p}]",
        "faddp st(1), st(0)",
        "fld dword ptr [{p}+8]",
        "fmul dword ptr [{p}+8]",
        "faddp st(1), st(0)",
        "fsqrt",
        "fld1",
        "fdivrp st(1), st(0)",
        "fld dword ptr [{p}]",
        "fmul st(0), st(1)",
        "fstp dword ptr [{o}]",
        "fld dword ptr [{p}+4]",
        "fmul st(0), st(1)",
        "fstp dword ptr [{o}+4]",
        "fld dword ptr [{p}+8]",
        "fmul st(0), st(1)",
        "fstp dword ptr [{o}+8]",
        "fstp st(0)",
        p = in(reg) v,
        o = in(reg) o,
    );
}

/// `sub_547030`: the three cross-product components as 80-bit products and
/// differences, stored f32 (`fstp dword`) just like the retail helper.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline]
unsafe fn x87_cross3(a: *const f32, b: *const f32, o: *mut f32) {
    core::arch::asm!(
        "fld dword ptr [{a}+4]",
        "fmul dword ptr [{b}+8]",
        "fld dword ptr [{a}+8]",
        "fmul dword ptr [{b}+4]",
        "fsubp st(1), st(0)",
        "fstp dword ptr [{o}]",
        "fld dword ptr [{a}+8]",
        "fmul dword ptr [{b}]",
        "fld dword ptr [{a}]",
        "fmul dword ptr [{b}+8]",
        "fsubp st(1), st(0)",
        "fstp dword ptr [{o}+4]",
        "fld dword ptr [{a}]",
        "fmul dword ptr [{b}+4]",
        "fld dword ptr [{a}+4]",
        "fmul dword ptr [{b}]",
        "fsubp st(1), st(0)",
        "fstp dword ptr [{o}+8]",
        a = in(reg) a,
        b = in(reg) b,
        o = in(reg) o,
    );
}

/// `sub_5471C0` / `sub_5471E0` via `sub_547200`: angle = (long double)roll *
/// 6.283184714 (double constant dbl_5A9E68/70), then x87 `fsin` / `fcos`,
/// storing the two f32 results (s[0] = sin, s[1] = cos).
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline]
unsafe fn x87_sincos(roll_turns: f32, s: *mut f32) {
    static TWO_PI: f64 = 6.283_184_714_f64;
    let r = [roll_turns];
    let c = &TWO_PI as *const f64;
    core::arch::asm!(
        "fld dword ptr [{r}]",
        "fmul qword ptr [{c}]",
        "fsin",
        "fstp dword ptr [{s}]",
        "fld dword ptr [{r}]",
        "fmul qword ptr [{c}]",
        "fcos",
        "fstp dword ptr [{s}+4]",
        r = in(reg) r.as_ptr(),
        c = in(reg) c,
        s = in(reg) s,
    );
}

/// `sub_54C560` roll in x87 80-bit:
///   new_up      = up * cos - forward * sin
///   new_forward = forward * cos + up * sin
/// with the f32 sin/cos values as reloaded operands and f32 stores.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline]
unsafe fn x87_roll3(
    up: *const f32,
    forward: *const f32,
    s: *const f32,
    new_up: *mut f32,
    new_forward: *mut f32,
) {
    core::arch::asm!(
        "fld dword ptr [{u}]",
        "fmul dword ptr [{s}+4]",
        "fld dword ptr [{f}]",
        "fmul dword ptr [{s}]",
        "fsubp st(1), st(0)",
        "fstp dword ptr [{nu}]",
        "fld dword ptr [{u}+4]",
        "fmul dword ptr [{s}+4]",
        "fld dword ptr [{f}+4]",
        "fmul dword ptr [{s}]",
        "fsubp st(1), st(0)",
        "fstp dword ptr [{nu}+4]",
        "fld dword ptr [{u}+8]",
        "fmul dword ptr [{s}+4]",
        "fld dword ptr [{f}+8]",
        "fmul dword ptr [{s}]",
        "fsubp st(1), st(0)",
        "fstp dword ptr [{nu}+8]",
        "fld dword ptr [{f}]",
        "fmul dword ptr [{s}+4]",
        "fld dword ptr [{u}]",
        "fmul dword ptr [{s}]",
        "faddp st(1), st(0)",
        "fstp dword ptr [{nf}]",
        "fld dword ptr [{f}+4]",
        "fmul dword ptr [{s}+4]",
        "fld dword ptr [{u}+4]",
        "fmul dword ptr [{s}]",
        "faddp st(1), st(0)",
        "fstp dword ptr [{nf}+4]",
        "fld dword ptr [{f}+8]",
        "fmul dword ptr [{s}+4]",
        "fld dword ptr [{u}+8]",
        "fmul dword ptr [{s}]",
        "faddp st(1), st(0)",
        "fstp dword ptr [{nf}+8]",
        u = in(reg) up,
        f = in(reg) forward,
        s = in(reg) s,
        nu = in(reg) new_up,
        nf = in(reg) new_forward,
    );
}

/// x87-precision twin of [`retail_look_at_view_basis`] (Round 737 experiment).
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub fn retail_look_at_view_basis_x87(
    position: Vec3,
    target: Vec3,
    roll_turns: f32,
) -> Option<[Vec3; 3]> {
    let d = target - position;
    let len = (f64::from(d.x) * f64::from(d.x)
        + f64::from(d.y) * f64::from(d.y)
        + f64::from(d.z) * f64::from(d.z))
    .sqrt();
    if !len.is_finite() || len <= 0.0 {
        return None;
    }
    let dv = [d.x, d.y, d.z];
    let mut forward = [0f32; 3];
    unsafe { x87_normalize3(dv.as_ptr(), forward.as_mut_ptr()) };
    let up_axis = [0f32, 1.0, 0.0];
    let mut right_raw = [0f32; 3];
    unsafe { x87_cross3(up_axis.as_ptr(), forward.as_ptr(), right_raw.as_mut_ptr()) };
    let mut right = [0f32; 3];
    unsafe { x87_normalize3(right_raw.as_ptr(), right.as_mut_ptr()) };
    let mut up = [0f32; 3];
    unsafe { x87_cross3(forward.as_ptr(), right.as_ptr(), up.as_mut_ptr()) };
    let mut sc = [0f32; 2];
    unsafe { x87_sincos(roll_turns, sc.as_mut_ptr()) };
    let mut new_up = [0f32; 3];
    let mut new_forward = [0f32; 3];
    unsafe {
        x87_roll3(
            up.as_ptr(),
            forward.as_ptr(),
            sc.as_ptr(),
            new_up.as_mut_ptr(),
            new_forward.as_mut_ptr(),
        )
    };
    Some([
        Vec3::from_array(right),
        Vec3::from_array(new_up),
        Vec3::from_array(new_forward),
    ])
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
pub fn retail_look_at_view_basis_x87(
    position: Vec3,
    target: Vec3,
    roll_turns: f32,
) -> Option<[Vec3; 3]> {
    retail_look_at_view_basis(position, target, roll_turns)
}

#[cfg(test)]
mod projection_dump_tests {
    use super::*;

    /// `sub_453F10` writes projection.h/v from the fov. pairfinal (3840x2160) has
    /// projection.h = +1446.825927734375, projection.v = -1446.825927734375.
    /// The engine's camera projection must reproduce those numbers for the fov
    /// derived from them (y-down Vulkan convention gives the minus sign).
    #[test]
    fn projection_scale_matches_the_dumped_hills_frame() {
        let half_h = 1080.0f32;
        let half_w = 1920.0f32;
        let dumped_v = 1446.8259f32;
        // tan(fov/2) = half_height / projection.v
        let fov_y = 2.0 * (half_h / dumped_v).atan();
        let cam = Camera {
            fov_y,
            ..Camera::default()
        };
        let p = cam.projection(3840.0 / 2160.0);
        let sx = p.x_axis.x * half_w;
        let sy = p.y_axis.y * half_h;
        assert!(
            (sx - dumped_v).abs() < 0.1,
            "projection.h: {sx} vs dump {dumped_v}"
        );
        assert!(
            (sy.abs() - dumped_v).abs() < 0.1,
            "projection.v: {sy} vs dump -{dumped_v}"
        );
        assert!(
            sy < 0.0,
            "Vulkan y-down projection must have negative y scale"
        );
        // And the round-trip fov: 73.47985 deg at 4K
        assert!((fov_y.to_degrees() - 73.47985).abs() < 0.001);
    }
}

#[cfg(test)]
mod orientation_dump_tests {
    use super::*;

    /// gstate frame1435: racer0 and camera_pose share the same basis.
    #[test]
    fn countdown_forward_round_trips_through_yaw_pitch() {
        let dumped = Vec3::new(0.8035888671875, -0.12615966796875, -0.581573486328125).normalize();
        let (yaw, pitch) = yaw_pitch_from_forward(dumped);
        let cam = Camera {
            position: Vec3::ZERO,
            yaw,
            pitch,
            fov_y: 60f32.to_radians(),
            near: 0.1,
            far: 8000.0,
            ..Camera::default()
        };
        let got = cam.forward();
        assert!(
            (got - dumped).length() < 1e-5,
            "round trip failed: {got:?} vs {dumped:?}"
        );
        assert!(
            (pitch.to_degrees() + 7.2477).abs() < 0.01,
            "dumped pitch is -7.2477 deg, got {}",
            pitch.to_degrees()
        );
        // The old camera hardcoded pitch=0, which was 7.25 deg too high.
        assert!((dumped.y - got.y).abs() < 1e-6);
        assert!(got.y < -0.12);
    }
}

#[cfg(test)]
mod exact_basis_dump_tests {
    use super::*;
    use crate::projection::with_retail_principal_point;

    const POSITION: [f32; 3] = [-79.84041595458984, 8.642099380493164, 64.26412963867188];
    const RIGHT: [f32; 3] = [
        -0.5862345099449158,
        3.725290298461914e-07,
        -0.8100292682647705,
    ];
    const UP: [f32; 3] = [0.1021728515625, 0.991973876953125, -0.073944091796875];
    const FORWARD: [f32; 3] = [0.8035888671875, -0.12615966796875, -0.581573486328125];

    fn state_camera() -> Camera {
        let mut camera = Camera {
            position: Vec3::from_array(POSITION),
            yaw: 0.94432752,
            pitch: -0.12649675,
            fov_y: 73.47985f32.to_radians(),
            near: 0.1,
            far: 8000.0,
            exact_basis: None,
        };
        camera.set_exact_basis(
            Vec3::from_array(RIGHT),
            Vec3::from_array(UP),
            Vec3::from_array(FORWARD),
        );
        camera
    }

    fn screen(camera: &Camera, world: [f32; 3]) -> (f32, f32) {
        let (w, h) = (3840.0f32, 2160.0f32);
        let vp = with_retail_principal_point(
            Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)) * camera.view_projection(w / h),
        );
        let clip = vp * Vec4::new(world[0], world[1], world[2], 1.0);
        let ndc = clip.truncate() / clip.w;
        ((ndc.x * 0.5 + 0.5) * w, (0.5 + ndc.y * 0.5) * h)
    }

    /// Memory-backed regression for the Round311 RN03 0.04px residual.
    /// World vertices are HILLS TR.FRD block135 chunk9 poly0 v=[47,46,42,43]
    /// (journal draw1374 order v1,v0,v3) and draw1147 block133 c7 p78
    /// v=(170,167,165); expected screen f32 values are the NFS4JSTR journal
    /// vertices of draw1374 / draw1147.
    #[test]
    fn exact_basis_restores_journal_vertices_without_yaw_pitch_roundtrip() {
        let camera = state_camera();
        assert_eq!(camera.exact_basis().map(|b| b[0].to_array()), Some(RIGHT));
        let cases: &[([f32; 3], (f32, f32), &str)] = &[
            (
                [34.745590210, 27.435531616, 59.901191711],
                (921.845215, 538.917114),
                "RN03/d1374/v0",
            ),
            (
                [35.688171387, 27.435531616, 58.346370697],
                (950.398010, 544.174683),
                "RN03/d1374/v1",
            ),
            (
                [35.688171387, 24.093750000, 58.346370697],
                (954.731567, 597.146057),
                "RN03/d1374/v2",
            ),
            (
                [-57.808349609, 13.522572517, 67.974784851],
                (377.173370, 359.329590),
                "d1147/v0",
            ),
            (
                [-58.055206299, 10.896342278, 68.155097961],
                (379.940125, 616.266724),
                "d1147/v3",
            ),
            (
                [-54.353919983, 10.361836433, 65.451187134],
                (744.507507, 707.903625),
                "d1147/v1",
            ),
        ];
        for &(world, expected, label) in cases {
            let (x, y) = screen(&camera, world);
            assert!(
                (x - expected.0).abs() < 0.005 && (y - expected.1).abs() < 0.005,
                "{label}: exact basis {x},{y} vs journal {expected:?}"
            );
        }
        // The yaw/pitch fallback is the old rounding path: RN03 v0 is ~0.04 px away.
        let mut fallback = camera.clone();
        fallback.clear_exact_basis();
        let (fx, fy) = screen(&fallback, cases[0].0);
        assert!(
            (fx - cases[0].1 .0).abs() > 0.02 || (fy - cases[0].1 .1).abs() > 0.02,
            "fallback should reproduce the old ~0.04px residual: {fx},{fy}"
        );
    }

    /// Any normal camera update must disable the exact-basis override.
    #[test]
    fn exact_basis_is_dropped_by_look_move_and_direct_pose_writes() {
        let mut look = state_camera();
        look.look(0.0, 0.0);
        assert!(look.exact_basis().is_none());

        let mut moved = state_camera();
        moved.move_local(1.0, 0.0, 0.0, 0.1);
        assert!(moved.exact_basis().is_none());

        let mut direct = state_camera();
        direct.yaw += 1e-3;
        assert!(direct.exact_basis().is_none());

        let mut direct_pos = state_camera();
        direct_pos.position.x += 1e-4;
        assert!(direct_pos.exact_basis().is_none());

        // Clearing returns to the ordinary yaw/pitch look_at view.
        let mut cleared = state_camera();
        cleared.clear_exact_basis();
        let ordinary = view::look_at_mat4(
            cleared.position,
            cleared.position + cleared.forward(),
            Vec3::Y,
        );
        assert_eq!(cleared.view(), ordinary);
    }

    /// Round 656: the sector rule's view descriptor needs the retail
    /// `[right, up, forward]` basis for general (non-fixture) camera states.
    /// The exact captured basis wins while valid; the yaw/pitch fallback
    /// reproduces the tick451 capture to the capture's own ~1e-4 orthonormality
    /// error.
    #[test]
    fn retail_basis_uses_exact_capture_or_yaw_pitch_fallback() {
        let camera = state_camera();
        let basis = camera.retail_basis();
        assert_eq!(basis[0].to_array(), RIGHT);
        assert_eq!(basis[1].to_array(), UP);
        assert_eq!(basis[2].to_array(), FORWARD);

        let mut fallback = camera.clone();
        fallback.clear_exact_basis();
        let [r, u, f] = fallback.retail_basis();
        let close = |a: Vec3, b: [f32; 3]| (a - Vec3::from_array(b)).length() < 1e-4;
        assert!(close(r, RIGHT), "retail right {r:?} vs {RIGHT:?}");
        assert!(close(u, UP), "retail up {u:?} vs {UP:?}");
        assert!(close(f, FORWARD), "retail forward {f:?} vs {FORWARD:?}");
        // Same handedness as the capture: right = -(cos yaw, 0, sin yaw),
        // up = right_engine x forward.
        assert!(r.to_array()[1].abs() < 1e-6);
        assert!((u - fallback.right().cross(fallback.forward())).length() < 1e-5);
    }
}

#[cfg(test)]
mod captured_camera_pose_tests {
    use super::*;

    /// `tick451_camera` as written by the R447/R505/R663 overlays: only pos
    /// and basis, no kind (the pose was Bumper kind 2, verified from the
    /// separate hook state's `camera_pose_raw_190`).
    #[test]
    fn legacy_bumper_overlay_parses_with_unknown_kind_and_keeps_hide_rule() {
        let cam = serde_json::json!({
            "ptr": "0x65b030",
            "pos": [-79.84041595458984, 8.642099380493164, 64.26412963867188],
            "right": [-0.5862345099449158, 3.725290298461914e-07, -0.8100292682647705],
            "up": [0.1021728515625, 0.991973876953125, -0.073944091796875],
            "forward": [0.8035888671875, -0.12615966796875, -0.581573486328125],
            "lens": 0.0,
            "raw_190_sha256": "0372ef6853dcada878172efc4b81587b66255316bffb0e40fe24bdc1038ea78b"
        });
        let p = CapturedCameraPose::from_overlay_json(&cam).expect("legacy camera parses");
        assert_eq!(p.kind, None);
        assert_eq!(p.fov_y_deg, None);
        assert_eq!(
            p.position,
            Vec3::new(-79.84041595458984, 8.642099380493164, 64.26412963867188)
        );
        assert_eq!(
            p.forward,
            Vec3::new(0.8035888671875, -0.12615966796875, -0.581573486328125)
        );
        // Canonical R505/R720: the dumped countdown camera is Bumper -> hide own car.
        assert!(camera_kind_hides_own_car(p.kind));
    }

    #[test]
    fn third_person_overlay_reads_kind_from_field_or_raw_190() {
        // `kind` field: High Cam (CameraPose.kind 5) — exterior chase.
        let cam = serde_json::json!({
            "kind": 5,
            "pos": [1.5, 2.25, 3.0],
            "right": [1.0, 0.0, 0.0],
            "up": [0.0, 1.0, 0.0],
            "forward": [0.0, 0.0, 1.0],
            "fov_y_deg": 61.5
        });
        let p = CapturedCameraPose::from_overlay_json(&cam).unwrap();
        assert_eq!(p.kind, Some(camera_kind::HIGH));
        assert_eq!(p.fov_y_deg, Some(61.5));
        assert!(
            !camera_kind_hides_own_car(p.kind),
            "High Cam must draw the own car"
        );

        // Raw 190-byte pose hex: first LE dword = kind (Heli = 3).
        let mut raw = String::from("03000000");
        raw.push_str(&"00".repeat(186));
        let cam = serde_json::json!({
            "pos": [1.5, 2.25, 3.0],
            "right": [1.0, 0.0, 0.0],
            "up": [0.0, 1.0, 0.0],
            "forward": [0.0, 0.0, 1.0],
            "raw_190": raw
        });
        let p = CapturedCameraPose::from_overlay_json(&cam).unwrap();
        assert_eq!(p.kind, Some(camera_kind::HELI));
        assert_eq!(p.fov_y_deg, None);
        assert!(!camera_kind_hides_own_car(p.kind));

        // Hook state puts `camera_pose_raw_190` at top level (not inside the
        // camera object): fill the kind from it when the object has none.
        let cam = serde_json::json!({
            "pos": [0.0, 0.0, 0.0],
            "right": [1.0, 0.0, 0.0],
            "up": [0.0, 1.0, 0.0],
            "forward": [0.0, 0.0, 1.0]
        });
        let raw = format!("05000000{}", "00".repeat(186));
        let p = CapturedCameraPose::from_overlay_json(&cam)
            .unwrap()
            .with_raw_kind(Some(&raw));
        assert_eq!(p.kind, Some(camera_kind::HIGH));
        assert!(!camera_kind_hides_own_car(p.kind));
        // A kind already present on the camera object wins.
        let taken = CapturedCameraPose::from_overlay_json(&serde_json::json!({
            "kind": 6,
            "pos": [0.0, 0.0, 0.0],
            "right": [1.0, 0.0, 0.0],
            "up": [0.0, 1.0, 0.0],
            "forward": [0.0, 0.0, 1.0]
        }))
        .unwrap()
        .with_raw_kind(Some(&raw));
        assert_eq!(taken.kind, Some(camera_kind::LOW));
    }

    #[test]
    fn all_retail_camera_kinds_map_to_the_expected_visibility() {
        // sub_43CBA0 / config camera value -> CameraPose.kind:
        // 0 None, 1 In Car, 2 Bumper, 3 Heli, 4 Roof, 5 High, 6 Low.
        let shown: Vec<u32> = (0..=6)
            .filter(|&k| !camera_kind_hides_own_car(Some(k)))
            .collect();
        assert_eq!(
            shown,
            vec![
                camera_kind::HELI,
                camera_kind::ROOF,
                camera_kind::HIGH,
                camera_kind::LOW
            ]
        );
        assert!(camera_kind_hides_own_car(Some(camera_kind::NONE)));
        assert!(camera_kind_hides_own_car(Some(camera_kind::IN_CAR)));
        assert!(camera_kind_hides_own_car(Some(camera_kind::BUMPER)));
        // Absent kind = historical Bumper capture: keep old behaviour.
        assert!(camera_kind_hides_own_car(None));
    }

    #[test]
    fn malformed_camera_object_is_rejected() {
        assert!(CapturedCameraPose::from_overlay_json(&serde_json::json!({})).is_none());
        // missing forward
        assert!(CapturedCameraPose::from_overlay_json(&serde_json::json!({
            "pos": [0.0, 0.0, 0.0],
            "right": [1.0, 0.0, 0.0],
            "up": [0.0, 1.0, 0.0]
        }))
        .is_none());
        // wrong vector length / non-finite value
        assert!(CapturedCameraPose::from_overlay_json(&serde_json::json!({
            "pos": [0.0, 0.0],
            "right": [1.0, 0.0, 0.0],
            "up": [0.0, 1.0, 0.0],
            "forward": [0.0, 0.0, 1.0]
        }))
        .is_none());
        // non-zero malformed raw_190 hex leaves kind unknown (= legacy hide)
        let cam = serde_json::json!({
            "pos": [0.0, 0.0, 0.0],
            "right": [1.0, 0.0, 0.0],
            "up": [0.0, 1.0, 0.0],
            "forward": [0.0, 0.0, 1.0],
            "raw_190": "zz000000"
        });
        let p = CapturedCameraPose::from_overlay_json(&cam).unwrap();
        assert_eq!(p.kind, None);
    }

    /// The parsed forward yaw/pitch reproduces the R505 tick451 config
    /// fallback (`0.94432752`, `-0.12649675`), so applying the overlay pose
    /// via `set_camera_pose` + `set_camera_exact_basis` is pixel-identical for
    /// the legacy bumper overlays.
    #[test]
    fn legacy_overlay_yaw_pitch_matches_the_canonical_config() {
        let f = Vec3::new(0.8035888671875, -0.12615966796875, -0.581573486328125);
        let (yaw, pitch) = yaw_pitch_from_forward(f);
        assert!((yaw - 0.94432752).abs() < 1e-6, "yaw {yaw}");
        // f32 asin/atan2: 6e-6 rad from the f64-computed config literal; the
        // exact basis below overrides this fallback for the actual view.
        assert!((pitch - -0.12649675).abs() < 1e-5, "pitch {pitch}");
    }
    /// Round 731: the R725 tick451 Heli CameraPose basis is the stale result
    /// of the previous view build's `sub_43BB50` look-at (from the adjusted
    /// view-context position).  Recomputing the look-at from the pose
    /// position / racer target / kind-3 roll (0.04 turns) must reproduce the
    /// basis retail actually projected the world with bit-for-bit.  These
    /// f32 bits are the R730 offset's zero point: using them drops the
    /// screen-space offset from +0.002359/-0.000666 px to the quantisation
    /// floor (~4e-6 px).
    #[test]
    fn round731_heli_look_at_basis_matches_the_r725_world_view() {
        let pos = Vec3::new(-84.88423919677734, 10.43089485168457, 67.91438293457031);
        let target = Vec3::new(-80.8839340209961, 8.301919937133789, 65.01934814453125);
        assert_eq!(
            camera_kind_roll_turns(camera_kind::HELI).to_bits(),
            0x3D23_D70A
        );
        assert_eq!(
            camera_kind_roll_turns(camera_kind::ROOF).to_bits(),
            0x3CF5_C28F
        );
        assert_eq!(
            camera_kind_roll_turns(camera_kind::HIGH).to_bits(),
            0x3D61_47AE
        );
        assert!(!camera_kind_rebuilds_view_basis(camera_kind::BUMPER));
        assert!(camera_kind_rebuilds_view_basis(camera_kind::HELI));
        let b = retail_look_at_view_basis(pos, target, camera_kind_roll_turns(3)).unwrap();
        let bits = |v: Vec3| [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()];
        assert_eq!(bits(b[0]), [0xbf16_1660, 0x0000_0000, 0xbf4f_6352]);
        assert_eq!(bits(b[1]), [0x3e00_ab1d, 0x3f7c_e6df, 0xbdba_3c4d]);
        assert_eq!(bits(b[2]), [0x3f4c_e0cd, 0xbe1e_d416, 0xbf14_4562]);
    }
}

#[cfg(test)]
mod r737_x87_probe {
    use super::*;

    fn bits(v: Vec3) -> [u32; 3] {
        [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]
    }

    /// Round 737: the x87 80-bit look-at and the f64 approximation must round
    /// to the same nine f32 basis values for both gold frames (so the surviving
    /// 14 px AA-edge residuals cannot come from an f64-vs-x87 basis change).
    #[test]
    fn r737_x87_basis_bits_equal_f64_for_gold_frames() {
        let cases = [
            ("A", Vec3::new(-84.88423919677734, 10.43089485168457, 67.91438293457031),
             Vec3::new(-80.8839340209961, 8.301919937133789, 65.01934814453125)),
            ("B", Vec3::new(-84.639892578125, 10.39365005493164, 67.7378158569336),
             Vec3::new(-80.63130950927734, 8.263328552246094, 64.83673095703125)),
        ];
        for (name, pos, target) in cases {
            let roll = camera_kind_roll_turns(camera_kind::HELI);
            let a = retail_look_at_view_basis(pos, target, roll).unwrap();
            let b = retail_look_at_view_basis_x87(pos, target, roll).unwrap();
            for i in 0..3 {
                assert_eq!(bits(a[i]), bits(b[i]), "r737 {name} vec{i}");
            }
        }
    }
}
