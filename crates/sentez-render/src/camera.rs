use crate::style::style;
use sentez_types::glam::{Mat4, Vec2, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Ray {
    pub origin: Vec3,
    pub dir: Vec3,
}

/// Studio-style free camera: right mouse look, WASD/QE move, wheel dolly.
#[derive(Clone, Debug)]
pub struct Camera {
    pub fov_degrees: f32,
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            fov_degrees: style().camera.fov_degrees,
            eye: Vec3::new(18.0, 14.0, 26.0),
            yaw: 0.6,
            pitch: -0.35,
        }
    }
}

impl Camera {
    /// Roblox convention: yaw 0 looks down -Z, positive yaw turns left.
    pub fn forward(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        Vec3::new(-sy * cp, sp, -cy * cp)
    }
    pub fn right(&self) -> Vec3 {
        Vec3::new(self.yaw.cos(), 0.0, -self.yaw.sin())
    }

    pub fn look(&mut self, dx: f32, dy: f32) {
        let limit = style().camera.pitch_limit;
        let s = style().camera.look_sensitivity;
        self.yaw -= dx * s;
        self.pitch = (self.pitch - dy * s).clamp(-limit, limit);
    }

    pub fn fly(&mut self, local: Vec3, dt: f32, fast: bool) {
        let c = &style().camera;
        let speed = c.move_speed * if fast { c.fast_multiplier } else { 1.0 };
        let dir = self.right() * local.x + Vec3::Y * local.y + self.forward() * local.z;
        self.eye += dir * speed * dt;
    }

    pub fn dolly(&mut self, scroll: f32) {
        self.eye +=
            self.forward() * scroll * style().camera.scroll_zoom * style().camera.zoom_scale;
    }

    pub fn focus_on(&mut self, center: Vec3, radius: f32) {
        self.eye = center - self.forward() * (radius * 2.5 + 6.0);
    }

    pub fn view(&self) -> Mat4 {
        Mat4::look_to_rh(self.eye, self.forward(), Vec3::Y)
    }

    /// `f` such that `x_ndc = f / aspect * x / -z`, `y_ndc = f * y / -z`.
    fn focal(&self) -> f32 {
        1.0 / (self.fov_degrees.to_radians() * 0.5).tan()
    }

    /// View-space point (camera looks down -Z) → pixels inside a viewport of `size`.
    pub fn to_screen(&self, v: Vec3, size: Vec2) -> Vec2 {
        let f = self.focal();
        let aspect = size.x / size.y;
        let ndc = Vec2::new(f / aspect * v.x / -v.z, f * v.y / -v.z);
        Vec2::new((ndc.x * 0.5 + 0.5) * size.x, (0.5 - ndc.y * 0.5) * size.y)
    }

    pub fn world_to_screen(&self, p: Vec3, size: Vec2) -> Option<Vec2> {
        let v = self.view().transform_point3(p);
        (v.z < -style().camera.near).then(|| self.to_screen(v, size))
    }

    pub fn ray(&self, px: Vec2, size: Vec2) -> Ray {
        let f = self.focal();
        let aspect = size.x / size.y;
        let ndc = Vec2::new(px.x / size.x * 2.0 - 1.0, 1.0 - px.y / size.y * 2.0);
        let dir_view = Vec3::new(ndc.x * aspect / f, ndc.y / f, -1.0).normalize();
        let dir = self
            .view()
            .inverse()
            .transform_vector3(dir_view)
            .normalize();
        Ray {
            origin: self.eye,
            dir,
        }
    }
}
