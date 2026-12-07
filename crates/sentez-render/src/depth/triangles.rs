use crate::mesh::unit_mesh;
use crate::scene::{Scene, Shape};
use sentez_types::glam::Vec3;

pub struct Tri {
    pub p: [Vec3; 3],
    pub n: [Vec3; 3],
    pub color: Vec3,
}

/// World-space triangles with outward normals; balls get smooth per-vertex normals.
pub fn build(scene: &Scene) -> Vec<Tri> {
    let mut out = Vec::new();
    for part in &scene.parts {
        let mesh = unit_mesh(part.shape);
        let affine = part.cframe.to_affine();
        let size = part.size.to_glam();
        let center = part.cframe.position.to_glam();
        let world: Vec<Vec3> = mesh
            .verts
            .iter()
            .map(|v| affine.transform_point3(*v * size))
            .collect();
        let color = Vec3::new(part.color.r, part.color.g, part.color.b);
        for face in &mesh.faces {
            for i in 1..face.len() - 1 {
                let p = [world[face[0]], world[face[i]], world[face[i + 1]]];
                let flat = (p[1] - p[0]).cross(p[2] - p[0]);
                if flat.length_squared() < 1e-12 {
                    continue;
                }
                let mut flat = flat.normalize();
                if flat.dot((p[0] + p[1] + p[2]) / 3.0 - center) < 0.0 {
                    flat = -flat;
                }
                let n = if part.shape == Shape::Ball {
                    p.map(|q| (q - center).normalize_or_zero())
                } else {
                    [flat; 3]
                };
                out.push(Tri { p, n, color });
            }
        }
    }
    out
}
