use egui::{Pos2, Rect};
use sentez_render::camera::{Camera, Ray};
use sentez_render::style;
use sentez_types::glam::{Vec2, Vec3};

/// The camera plus the screen rectangle it renders into; the gizmo's only window onto the 3D view.
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub camera: &'a Camera,
    pub rect: Rect,
}

impl View<'_> {
    fn size(&self) -> Vec2 {
        Vec2::new(self.rect.width().max(1.0), self.rect.height().max(1.0))
    }

    pub fn project(&self, p: Vec3) -> Option<Pos2> {
        self.camera
            .world_to_screen(p, self.size())
            .map(|v| self.rect.min + egui::vec2(v.x, v.y))
    }

    pub fn ray(&self, p: Pos2) -> Ray {
        let local = p - self.rect.min;
        self.camera.ray(Vec2::new(local.x, local.y), self.size())
    }

    /// World units covered by one screen pixel at the depth of `p`.
    pub fn world_per_px(&self, p: Vec3) -> f32 {
        let depth = (p - self.camera.eye).dot(self.camera.forward()).max(0.05);
        let fov = style().camera.fov_degrees.to_radians();
        2.0 * depth * (fov * 0.5).tan() / self.size().y
    }
}
