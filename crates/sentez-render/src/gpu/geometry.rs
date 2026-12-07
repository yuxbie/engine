//! Unit meshes (extent -0.5..0.5) with normals for the four part shapes, packed into one buffer.

use super::settings::config;
use crate::scene::Shape;
use bytemuck::{Pod, Zeroable};
use sentez_types::glam::Vec3;
use std::f32::consts::{PI, TAU};
use std::ops::Range;
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
}

pub const SHAPES: [Shape; 4] = [Shape::Block, Shape::Ball, Shape::Cylinder, Shape::Wedge];

pub fn shape_index(shape: Shape) -> usize {
    SHAPES.iter().position(|s| *s == shape).unwrap()
}

#[derive(Default)]
pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl MeshData {
    /// Adds a convex polygon, fan-triangulated and wound counter-clockwise seen from outside.
    fn polygon(&mut self, points: &[Vec3], normals: &[Vec3]) {
        let base = self.vertices.len() as u32;
        for (p, n) in points.iter().zip(normals) {
            self.vertices.push(Vertex {
                position: p.to_array(),
                normal: n.to_array(),
            });
        }
        let outward: Vec3 = normals.iter().copied().sum::<Vec3>();
        for i in 1..points.len() as u32 - 1 {
            let (a, b, c) = (points[0], points[i as usize], points[i as usize + 1]);
            let flip = (b - a).cross(c - a).dot(outward) < 0.0;
            if flip {
                self.indices.extend([base, base + i + 1, base + i]);
            } else {
                self.indices.extend([base, base + i, base + i + 1]);
            }
        }
    }

    /// Flat polygon whose normal is flipped, if needed, to point away from `inside`.
    fn flat(&mut self, points: &[Vec3], inside: Vec3) {
        let mut n = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize();
        let center = points.iter().copied().sum::<Vec3>() / points.len() as f32;
        if n.dot(center - inside) < 0.0 {
            n = -n;
        }
        self.polygon(points, &vec![n; points.len()]);
    }
}

const WEDGE_CENTROID: Vec3 = Vec3::new(0.0, -1.0 / 6.0, 1.0 / 6.0);

pub fn block() -> MeshData {
    let mut m = MeshData::default();
    let h = 0.5;
    let faces: [(Vec3, Vec3, Vec3); 6] = [
        (Vec3::X, Vec3::Y, Vec3::Z),
        (Vec3::NEG_X, Vec3::Y, Vec3::Z),
        (Vec3::Y, Vec3::X, Vec3::Z),
        (Vec3::NEG_Y, Vec3::X, Vec3::Z),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (Vec3::NEG_Z, Vec3::X, Vec3::Y),
    ];
    for (n, u, v) in faces {
        let c = n * h;
        let (u, v) = (u * h, v * h);
        m.polygon(&[c - u - v, c + u - v, c + u + v, c - u + v], &[n; 4]);
    }
    m
}

/// Right-angled wedge: slope rises toward +Z, back face at +Z, like Studio's WedgePart.
pub fn wedge() -> MeshData {
    let mut m = MeshData::default();
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * 0.5;
    let (a, b, c, d, e, f) = (
        p(-1., -1., -1.),
        p(1., -1., -1.),
        p(1., -1., 1.),
        p(-1., -1., 1.),
        p(-1., 1., 1.),
        p(1., 1., 1.),
    );
    let inside = WEDGE_CENTROID;
    m.flat(&[a, b, c, d], inside);
    m.flat(&[d, c, f, e], inside);
    m.flat(&[a, b, f, e], inside);
    m.flat(&[a, d, e], inside);
    m.flat(&[b, c, f], inside);
    m
}

/// Roblox cylinders run along X.
pub fn cylinder(segments: usize) -> MeshData {
    let mut m = MeshData::default();
    let ring = |i: usize| {
        let a = i as f32 / segments as f32 * TAU;
        let (s, c) = a.sin_cos();
        Vec3::new(0.0, c, s)
    };
    for i in 0..segments {
        let (r0, r1) = (ring(i), ring(i + 1));
        let q = |r: Vec3, x: f32| Vec3::new(x, r.y * 0.5, r.z * 0.5);
        m.polygon(
            &[q(r0, -0.5), q(r0, 0.5), q(r1, 0.5), q(r1, -0.5)],
            &[r0, r0, r1, r1],
        );
        for (x, n) in [(0.5, Vec3::X), (-0.5, Vec3::NEG_X)] {
            m.polygon(&[Vec3::new(x, 0.0, 0.0), q(r0, x), q(r1, x)], &[n, n, n]);
        }
    }
    m
}

pub fn sphere(rings: usize, segments: usize) -> MeshData {
    let mut m = MeshData::default();
    let at = |r: usize, s: usize| {
        let phi = r as f32 / rings as f32 * PI;
        let th = s as f32 / segments as f32 * TAU;
        Vec3::new(phi.sin() * th.cos(), phi.cos(), phi.sin() * th.sin())
    };
    for r in 0..rings {
        for s in 0..segments {
            let (a, b, c, d) = (at(r, s), at(r + 1, s), at(r + 1, s + 1), at(r, s + 1));
            if r == 0 {
                m.polygon(&[a * 0.5, b * 0.5, c * 0.5], &[a, b, c]);
            } else if r == rings - 1 {
                m.polygon(&[a * 0.5, b * 0.5, d * 0.5], &[a, b, d]);
            } else {
                m.polygon(&[a * 0.5, b * 0.5, c * 0.5, d * 0.5], &[a, b, c, d]);
            }
        }
    }
    m
}

pub fn mesh_for(shape: Shape) -> MeshData {
    let d = &config().mesh;
    match shape {
        Shape::Block => block(),
        Shape::Wedge => wedge(),
        Shape::Cylinder => cylinder(d.cylinder_segments),
        Shape::Ball => sphere(d.sphere_rings, d.sphere_segments),
    }
}

pub struct Geometry {
    pub vertices: wgpu::Buffer,
    pub indices: wgpu::Buffer,
    pub ranges: [Range<u32>; 4],
}

impl Geometry {
    pub fn new(device: &wgpu::Device) -> Self {
        let mut all = MeshData::default();
        let mut ranges = Vec::new();
        for shape in SHAPES {
            let m = mesh_for(shape);
            let base = all.vertices.len() as u32;
            let start = all.indices.len() as u32;
            all.vertices.extend(m.vertices);
            all.indices.extend(m.indices.iter().map(|i| i + base));
            ranges.push(start..all.indices.len() as u32);
        }
        let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("part-vertices"),
            contents: bytemuck::cast_slice(&all.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let indices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("part-indices"),
            contents: bytemuck::cast_slice(&all.indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        Self {
            vertices,
            indices,
            ranges: ranges.try_into().unwrap(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_outward(m: &MeshData, centroid: Vec3) {
        for tri in m.indices.chunks_exact(3) {
            let v = |i: u32| Vec3::from(m.vertices[i as usize].position);
            let (a, b, c) = (v(tri[0]), v(tri[1]), v(tri[2]));
            let n = (b - a).cross(c - a);
            if n.length() < 1e-9 {
                continue;
            }
            let mid = (a + b + c) / 3.0;
            assert!(n.dot(mid - centroid) > 0.0, "triangle faces inward");
        }
    }

    #[test]
    fn every_shape_is_wound_outward() {
        for shape in SHAPES {
            let m = mesh_for(shape);
            let centroid = match shape {
                Shape::Wedge => WEDGE_CENTROID,
                _ => Vec3::ZERO,
            };
            check_outward(&m, centroid);
        }
    }

    #[test]
    fn block_has_flat_unit_normals_and_unit_extent() {
        let m = block();
        assert_eq!(m.vertices.len(), 24);
        assert_eq!(m.indices.len(), 36);
        for v in &m.vertices {
            assert!((Vec3::from(v.normal).length() - 1.0).abs() < 1e-5);
            assert!(v.position.iter().all(|c| c.abs() <= 0.5 + 1e-6));
        }
    }

    #[test]
    fn sphere_normals_point_away_from_centre() {
        for v in &sphere(8, 12).vertices {
            let p = Vec3::from(v.position).normalize();
            assert!(p.dot(Vec3::from(v.normal)) > 0.999);
        }
    }

    #[test]
    fn cylinder_runs_along_x() {
        let m = cylinder(16);
        let xs: Vec<f32> = m.vertices.iter().map(|v| v.position[0]).collect();
        assert!(xs.iter().any(|x| *x == 0.5) && xs.iter().any(|x| *x == -0.5));
        assert!(m.vertices.iter().all(|v| v.position[1].abs() <= 0.5 + 1e-6));
    }
}
