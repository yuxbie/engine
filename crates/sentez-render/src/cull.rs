//! View-frustum culling and small-distant-part rejection, shared by the GPU and CPU paths.
//!
//! A part is tested with its bounding sphere: a sphere is conservative for every shape we draw, it
//! costs one dot product per plane, and it survives rotation without rebuilding anything.

use crate::camera::Camera;
use crate::scene::{DrawPart, Shape};
use sentez_types::glam::{Mat4, Vec3, Vec4};

/// Screens smaller than this many pixels of the viewport height are skipped.
pub const CULL_MIN_SCREEN_HEIGHT: f32 = 0.0015;
/// Parts closer than this multiple of their radius are never skipped as small.
pub const CULL_NEAR_RADIUS: f32 = 12.0;
/// A part is skipped when its projected height is below the limit *and* it is farther than this.
pub const CULL_SMALL_DISTANCE: f32 = 60.0;

/// Six planes `(n, d)` with `dot(n, p) + d >= 0` for points inside.
#[derive(Clone, Copy, Debug)]
pub struct Frustum {
    pub planes: [Vec4; 6],
}

impl Frustum {
    pub fn from_view_proj(m: Mat4) -> Self {
        let r0 = m.row(0);
        let r1 = m.row(1);
        let r2 = m.row(2);
        let r3 = m.row(3);
        Frustum {
            planes: [
                r3 + r0, // left
                r3 - r0, // right
                r3 + r1, // bottom
                r3 - r1, // top
                r3 + r2, // near
                r3 - r2, // far
            ],
        }
    }

    /// Frustum of the editor camera; the same projection the GPU viewport uses.
    pub fn for_camera(camera: &Camera, aspect: f32) -> Self {
        let fov = camera.fov_degrees.to_radians();
        let near = crate::style::style().camera.near;
        let vp = Mat4::perspective_infinite_reverse_rh(fov, aspect, near) * camera.view();
        Self::from_view_proj(vp)
    }

    /// Conservative sphere test.
    pub fn contains(&self, center: Vec3, radius: f32) -> bool {
        self.planes
            .iter()
            .all(|p| p.x * center.x + p.y * center.y + p.z * center.z + p.w >= -radius)
    }
}

/// Half the length of the part's diagonal: the radius of a sphere that encloses it.
pub fn radius_of(part: &DrawPart) -> f32 {
    part.size.to_glam().length() * 0.5
}

/// World-space centre of a part.
pub fn center_of(part: &DrawPart) -> Vec3 {
    let p = &part.cframe.position;
    Vec3::new(p.x, p.y, p.z)
}

/// Projected height in pixels at the given distance for a part of the given radius.
pub fn screen_height(radius: f32, distance: f32, proj_scale: f32) -> f32 {
    if distance <= 0.0 {
        return f32::INFINITY;
    }
    2.0 * radius * proj_scale / distance
}

/// Whether the part is too small on screen and far enough away to be skipped.
pub fn too_small(radius: f32, distance: f32, screen_height_px: f32) -> bool {
    screen_height_px < CULL_MIN_SCREEN_HEIGHT * 1080.0
        && distance > CULL_SMALL_DISTANCE
        && distance > radius * CULL_NEAR_RADIUS
}

/// What a cull pass kept, and why the rest went.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CullStats {
    pub input: usize,
    pub kept: usize,
    pub offscreen: usize,
    pub small: usize,
}

impl CullStats {
    pub fn culled(&self) -> usize {
        self.offscreen + self.small
    }
}

/// Keeps the indices of the parts that survive the frustum and small-size tests.
pub fn visible(
    parts: &[DrawPart],
    frustum: &Frustum,
    eye: Vec3,
    proj_scale: f32,
) -> (Vec<usize>, CullStats) {
    let mut keep = Vec::with_capacity(parts.len());
    let stats = visible_into(parts, frustum, eye, proj_scale, &mut keep);
    (keep, stats)
}

pub fn visible_into(
    parts: &[DrawPart],
    frustum: &Frustum,
    eye: Vec3,
    proj_scale: f32,
    keep: &mut Vec<usize>,
) -> CullStats {
    keep.clear();
    let mut stats = CullStats {
        input: parts.len(),
        ..CullStats::default()
    };
    for (i, part) in parts.iter().enumerate() {
        let center = center_of(part);
        let radius = radius_of(part);
        if !frustum.contains(center, radius) {
            stats.offscreen += 1;
            continue;
        }
        let distance = (center - eye).length();
        if too_small(
            radius,
            distance,
            screen_height(radius, distance, proj_scale),
        ) {
            stats.small += 1;
            continue;
        }
        keep.push(i);
    }
    stats.kept = keep.len();
    stats
}

/// Which unit mesh a kept part draws.
pub fn shape_group(part: &DrawPart) -> usize {
    match part.shape {
        Shape::Block => 0,
        Shape::Ball => 1,
        Shape::Cylinder => 2,
        Shape::Wedge => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::DrawPart;
    use sentez_types::{CFrame, Color3, InstanceId, Vector3};

    fn part(x: f32, y: f32, z: f32, size: f32) -> DrawPart {
        DrawPart {
            id: InstanceId(1),
            cframe: CFrame::from_position(Vector3::new(x, y, z)),
            size: Vector3::new(size, size, size),
            color: Color3::new(0.5, 0.5, 0.5),
            transparency: 0.0,
            shape: Shape::Block,
            material: "Plastic".into(),
            reflectance: 0.0,
        }
    }

    fn eye_camera() -> Camera {
        Camera {
            eye: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            ..Camera::default()
        }
    }

    fn frustum() -> Frustum {
        // RH camera at the origin looking down -Z.
        Frustum::for_camera(&eye_camera(), 16.0 / 9.0)
    }

    #[test]
    fn a_part_in_front_is_visible_and_one_behind_is_culled() {
        let f = frustum();
        assert!(f.contains(Vec3::new(0.0, 0.0, -10.0), 1.0));
        assert!(!f.contains(Vec3::new(0.0, 0.0, 10.0), 1.0));
        assert!(!f.contains(Vec3::new(500.0, 0.0, -10.0), 1.0));
    }

    #[test]
    fn a_sphere_straddling_the_plane_is_kept() {
        let f = frustum();
        let eye = Vec3::new(0.0, 0.0, 1.0);
        assert!(f.contains(eye, 2.0));
    }

    #[test]
    fn cull_counts_explain_every_dropped_part() {
        let eye = Vec3::ZERO;
        let f = frustum();
        let parts = vec![
            part(0.0, 0.0, -20.0, 4.0),
            part(0.0, 0.0, 40.0, 4.0),
            part(0.0, 0.0, -500.0, 0.05),
        ];
        let (keep, stats) = visible(&parts, &f, eye, 800.0);
        assert_eq!(keep, vec![0]);
        assert_eq!(stats.input, 3);
        assert_eq!(stats.offscreen, 1);
        assert_eq!(stats.small, 1);
        assert_eq!(stats.kept + stats.culled(), stats.input);
    }

    #[test]
    fn near_parts_are_never_dropped_for_size() {
        assert!(!too_small(0.5, 4.0, 0.5));
        assert!(too_small(0.01, 300.0, 0.1));
        assert!(!too_small(4.0, 300.0, 30.0));
    }
}
