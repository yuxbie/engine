use crate::camera::Camera;
use crate::mesh::unit_mesh;
use crate::scene::Scene;
use crate::style::style;
use sentez_types::glam::{Vec2, Vec3};
use sentez_types::InstanceId;

#[derive(Clone, Debug)]
pub struct ScreenPoly {
    pub points: Vec<Vec2>,
    pub rgba: [u8; 4],
    pub id: InstanceId,
    /// Distance of the farthest vertex; the list is sorted by this, far to near.
    pub depth: f32,
}

/// Clips a view-space polygon against the near plane (z = -near).
fn clip_near(poly: &[Vec3], near: f32) -> Vec<Vec3> {
    let inside = |v: Vec3| v.z <= -near;
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        match (inside(a), inside(b)) {
            (true, true) => out.push(b),
            (true, false) => out.push(a.lerp(b, (-near - a.z) / (b.z - a.z))),
            (false, true) => {
                out.push(a.lerp(b, (-near - a.z) / (b.z - a.z)));
                out.push(b);
            }
            _ => {}
        }
    }
    out
}

/// Reference renderer. Painter's algorithm is imperfect for interpenetrating geometry;
/// the GPU backend (depth buffer) supersedes it.
pub fn rasterize(scene: &Scene, camera: &Camera, size: Vec2) -> Vec<ScreenPoly> {
    let st = style();
    let view = camera.view();
    let mut out = Vec::new();
    let ambient = st.lighting.night_ambient
        + (st.lighting.ambient - st.lighting.night_ambient) * scene.daylight;
    let diffuse = st.lighting.diffuse * scene.daylight;

    for part in &scene.parts {
        let mesh = unit_mesh(part.shape);
        let size3 = part.size.to_glam();
        let world: Vec<Vec3> = mesh
            .verts
            .iter()
            .map(|v| part.cframe.to_affine().transform_point3(*v * size3))
            .collect();
        let center = part.cframe.position.to_glam();
        let [cr, cg, cb] = part.color.to_rgb8();
        let alpha = ((1.0 - part.transparency) * 255.0) as u8;

        for face in &mesh.faces {
            let pts: Vec<Vec3> = face.iter().map(|i| world[*i]).collect();
            let mut n = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or_zero();
            let centroid = pts.iter().copied().sum::<Vec3>() / pts.len() as f32;
            if n.dot(centroid - center) < 0.0 {
                n = -n;
            }
            if n.dot(camera.eye - centroid) <= 0.0 {
                continue; // back face
            }
            let view_pts: Vec<Vec3> = pts.iter().map(|p| view.transform_point3(*p)).collect();
            let clipped = clip_near(&view_pts, st.camera.near);
            if clipped.len() < 3 {
                continue;
            }
            let lit = (ambient + diffuse * (-scene.light_dir).dot(n).max(0.0)).clamp(0.0, 1.2);
            let shade = |c: u8| (c as f32 * lit).min(255.0) as u8;
            out.push(ScreenPoly {
                points: clipped.iter().map(|v| camera.to_screen(*v, size)).collect(),
                rgba: [shade(cr), shade(cg), shade(cb), alpha],
                id: part.id,
                depth: clipped.iter().map(|v| v.length()).fold(0.0, f32::max),
            });
        }
    }
    out.sort_by(|a, b| b.depth.total_cmp(&a.depth));
    out
}
