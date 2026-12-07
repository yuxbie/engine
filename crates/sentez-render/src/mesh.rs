//! Unit meshes (extent -0.5..0.5) as polygon lists. Normals are derived per draw, so winding
//! does not matter.

use crate::scene::Shape;
use crate::style::style;
use sentez_types::glam::Vec3;
use std::f32::consts::TAU;
use std::sync::OnceLock;

pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub faces: Vec<Vec<usize>>,
}

fn block() -> Mesh {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * 0.5;
    Mesh {
        verts: vec![
            v(-1., -1., -1.),
            v(1., -1., -1.),
            v(1., 1., -1.),
            v(-1., 1., -1.),
            v(-1., -1., 1.),
            v(1., -1., 1.),
            v(1., 1., 1.),
            v(-1., 1., 1.),
        ],
        faces: vec![
            vec![0, 1, 2, 3],
            vec![4, 5, 6, 7],
            vec![0, 1, 5, 4],
            vec![3, 2, 6, 7],
            vec![0, 3, 7, 4],
            vec![1, 2, 6, 5],
        ],
    }
}

fn wedge() -> Mesh {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * 0.5;
    Mesh {
        verts: vec![
            v(-1., -1., -1.),
            v(1., -1., -1.),
            v(1., -1., 1.),
            v(-1., -1., 1.),
            v(-1., 1., 1.),
            v(1., 1., 1.),
        ],
        faces: vec![
            vec![0, 1, 2, 3],
            vec![3, 2, 5, 4],
            vec![0, 1, 5, 4],
            vec![0, 3, 4],
            vec![1, 2, 5],
        ],
    }
}

/// Roblox cylinders run along the X axis.
fn cylinder(n: usize) -> Mesh {
    let mut verts = Vec::new();
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU;
        let (s, c) = a.sin_cos();
        verts.push(Vec3::new(-0.5, c * 0.5, s * 0.5));
        verts.push(Vec3::new(0.5, c * 0.5, s * 0.5));
    }
    let mut faces = vec![
        (0..n).map(|i| i * 2).collect(),
        (0..n).map(|i| i * 2 + 1).collect(),
    ];
    for i in 0..n {
        let j = (i + 1) % n;
        faces.push(vec![i * 2, i * 2 + 1, j * 2 + 1, j * 2]);
    }
    Mesh { verts, faces }
}

fn sphere(rings: usize, segs: usize) -> Mesh {
    let mut verts = vec![Vec3::new(0.0, 0.5, 0.0)];
    for r in 1..rings {
        let phi = r as f32 / rings as f32 * TAU / 2.0;
        for s in 0..segs {
            let th = s as f32 / segs as f32 * TAU;
            verts.push(Vec3::new(phi.sin() * th.cos(), phi.cos(), phi.sin() * th.sin()) * 0.5);
        }
    }
    verts.push(Vec3::new(0.0, -0.5, 0.0));
    let bottom = verts.len() - 1;
    let ring = |r: usize, s: usize| 1 + (r - 1) * segs + s % segs;
    let mut faces = Vec::new();
    for s in 0..segs {
        faces.push(vec![0, ring(1, s), ring(1, s + 1)]);
        faces.push(vec![bottom, ring(rings - 1, s + 1), ring(rings - 1, s)]);
    }
    for r in 1..rings - 1 {
        for s in 0..segs {
            faces.push(vec![
                ring(r, s),
                ring(r + 1, s),
                ring(r + 1, s + 1),
                ring(r, s + 1),
            ]);
        }
    }
    Mesh { verts, faces }
}

pub fn unit_mesh(shape: Shape) -> &'static Mesh {
    static MESHES: OnceLock<[Mesh; 4]> = OnceLock::new();
    let m = MESHES.get_or_init(|| {
        let s = &style().mesh;
        [
            block(),
            sphere(s.sphere_rings, s.sphere_segments),
            cylinder(s.cylinder_segments),
            wedge(),
        ]
    });
    match shape {
        Shape::Block => &m[0],
        Shape::Ball => &m[1],
        Shape::Cylinder => &m[2],
        Shape::Wedge => &m[3],
    }
}
