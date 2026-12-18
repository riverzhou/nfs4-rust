//! Camera used by the viewer/engine (first person, WASD + mouse).

use glam::camera::rh::{proj::vulkan, view};
use glam::{Mat4, Vec3};

/// Inverse of [`Camera::forward`]: the yaw/pitch whose forward vector is the
/// given unit direction. `NFS4GST1` frame 1435 stores the countdown camera's
/// basis equal to racer0's (right/up/forward); the forward row has y=-0.12616
/// (pitch -7.2477 deg), which the old pitch=0 camera ignored.
pub fn yaw_pitch_from_forward(forward: Vec3) -> (f32, f32) {
    let f = forward.normalize_or_zero();
    (
        f.x.atan2(-f.z),
        f.y.atan2(f.x.hypot(f.z)),
    )
}

#[derive(Debug, Clone)]
pub struct Camera {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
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

    pub fn view(&self) -> Mat4 {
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
        self.yaw += yaw_delta;
        self.pitch = (self.pitch + pitch_delta).clamp(-1.5, 1.5);
    }

    pub fn move_local(&mut self, forward: f32, right: f32, up: f32, speed: f32) {
        let f = self.forward();
        let r = self.right();
        self.position += f * forward * speed + r * right * speed + Vec3::Y * up * speed;
    }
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
        assert!(sy < 0.0, "Vulkan y-down projection must have negative y scale");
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
        let dumped =
            Vec3::new(0.8035888671875, -0.12615966796875, -0.581573486328125).normalize();
        let (yaw, pitch) = yaw_pitch_from_forward(dumped);
        let cam = Camera {
            position: Vec3::ZERO,
            yaw,
            pitch,
            fov_y: 60f32.to_radians(),
            near: 0.1,
            far: 8000.0,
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
