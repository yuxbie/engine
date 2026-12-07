use super::triangles::Tri;
use crate::style::style;
use sentez_types::glam::{Vec2, Vec3};

/// Orthographic depth map from the sun, fitted around the camera's focus point.
pub struct ShadowMap {
    size: usize,
    depth: Vec<f32>,
    right: Vec3,
    up: Vec3,
    dir: Vec3,
    origin: Vec2,
    scale: f32,
}

impl ShadowMap {
    pub fn build(tris: &[Tri], light_dir: Vec3, focus: Vec3) -> Self {
        let r = &style().render;
        let dir = light_dir.normalize();
        let helper = if dir.y.abs() > 0.99 { Vec3::X } else { Vec3::Y };
        let right = dir.cross(helper).normalize();
        let up = right.cross(dir);
        let origin = Vec2::new(focus.dot(right), focus.dot(up)) - Vec2::splat(r.shadow_range);
        let mut map = Self {
            size: r.shadow_map,
            depth: vec![f32::MAX; r.shadow_map * r.shadow_map],
            right,
            up,
            dir,
            origin,
            scale: r.shadow_map as f32 / (2.0 * r.shadow_range),
        };
        for t in tris {
            map.splat(t);
        }
        map
    }

    fn project(&self, p: Vec3) -> (f32, f32, f32) {
        (
            (p.dot(self.right) - self.origin.x) * self.scale,
            (p.dot(self.up) - self.origin.y) * self.scale,
            p.dot(self.dir),
        )
    }

    fn splat(&mut self, t: &Tri) {
        let q = t.p.map(|p| self.project(p));
        let limit = self.size as f32;
        let min_x = q
            .iter()
            .map(|v| v.0)
            .fold(f32::MAX, f32::min)
            .floor()
            .max(0.0) as usize;
        let min_y = q
            .iter()
            .map(|v| v.1)
            .fold(f32::MAX, f32::min)
            .floor()
            .max(0.0) as usize;
        let max_x = q
            .iter()
            .map(|v| v.0)
            .fold(f32::MIN, f32::max)
            .ceil()
            .clamp(0.0, limit) as usize;
        let max_y = q
            .iter()
            .map(|v| v.1)
            .fold(f32::MIN, f32::max)
            .ceil()
            .clamp(0.0, limit) as usize;
        let area = (q[2].0 - q[0].0) * (q[1].1 - q[0].1) - (q[2].1 - q[0].1) * (q[1].0 - q[0].0);
        if area.abs() < 1e-9 {
            return;
        }
        for y in min_y..max_y {
            for x in min_x..max_x {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let edge = |a: (f32, f32, f32), b: (f32, f32, f32)| {
                    (px - a.0) * (b.1 - a.1) - (py - a.1) * (b.0 - a.0)
                };
                let (w0, w1, w2) = (
                    edge(q[1], q[2]) / area,
                    edge(q[2], q[0]) / area,
                    edge(q[0], q[1]) / area,
                );
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let d = w0 * q[0].2 + w1 * q[1].2 + w2 * q[2].2;
                let slot = &mut self.depth[y * self.size + x];
                *slot = slot.min(d);
            }
        }
    }

    /// Fraction of light reaching `p` (3x3 percentage-closer filter).
    pub fn visibility(&self, p: Vec3, normal: Vec3) -> f32 {
        let r = &style().render;
        let (x, y, d) = self.project(p + normal * r.normal_bias);
        let (cx, cy) = (x.floor() as i32, y.floor() as i32);
        let mut lit = 0.0;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (tx, ty) = (cx + dx, cy + dy);
                let inside =
                    tx >= 0 && ty >= 0 && (tx as usize) < self.size && (ty as usize) < self.size;
                if !inside || self.depth[ty as usize * self.size + tx as usize] >= d - r.shadow_bias
                {
                    lit += 1.0;
                }
            }
        }
        lit / 9.0
    }
}
