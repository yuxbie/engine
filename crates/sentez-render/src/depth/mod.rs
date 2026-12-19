//! Reference backend with a depth buffer: z-tested triangles, sun shadow map, sky, supersampling.
//! Consumes the same `Scene` and `Camera` as the future GPU backend, so its images are the baseline
//! the GPU output is compared against.

mod clip;
mod color;
mod shade;
mod shadow;
mod sky;
mod triangles;

use crate::camera::Camera;
use crate::scene::Scene;
use crate::style::style;
use clip::{clip_near, Vtx};
use sentez_types::glam::{Vec2, Vec3};
use shadow::ShadowMap;

pub struct Image {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Copy)]
pub struct Quality {
    pub ssaa: usize,
    pub shadows: bool,
}

impl Quality {
    pub fn full() -> Self {
        Self {
            ssaa: style().render.ssaa.max(1),
            shadows: true,
        }
    }
    pub fn draft() -> Self {
        Self {
            ssaa: 1,
            shadows: true,
        }
    }
}

struct Target {
    w: usize,
    h: usize,
    color: Vec<Vec3>,
    inv_depth: Vec<f32>,
}

fn background(camera: &Camera, scene: &Scene, w: usize, h: usize) -> Vec<Vec3> {
    let inv = camera.view().inverse();
    let f = 1.0 / (camera.fov_degrees.to_radians() * 0.5).tan();
    let aspect = w as f32 / h as f32;
    let to_sun = -scene.light_dir.normalize();
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let nx = (x as f32 + 0.5) / w as f32 * 2.0 - 1.0;
            let ny = 1.0 - (y as f32 + 0.5) / h as f32 * 2.0;
            let dir = inv
                .transform_vector3(Vec3::new(nx * aspect / f, ny / f, -1.0))
                .normalize();
            out.push(sky::sky_color(dir, to_sun, scene.daylight));
        }
    }
    out
}

fn draw_triangle(
    t: &mut Target,
    camera: &Camera,
    scene: &Scene,
    shadow: Option<&ShadowMap>,
    tri: &triangles::Tri,
) {
    let view = camera.view();
    let poly: Vec<Vtx> = (0..3)
        .map(|i| Vtx {
            view: view.transform_point3(tri.p[i]),
            world: tri.p[i],
            normal: tri.n[i],
        })
        .collect();
    let poly = clip_near(&poly, style().camera.near);
    if poly.len() < 3 {
        return;
    }
    let size = Vec2::new(t.w as f32, t.h as f32);
    let to_sun = -scene.light_dir.normalize();
    let albedo = color::srgb_to_linear(tri.color);
    for i in 1..poly.len() - 1 {
        let v = [poly[0], poly[i], poly[i + 1]];
        let s = v.map(|v| camera.to_screen(v.view, size));
        let inv_z = v.map(|v| 1.0 / -v.view.z);
        let area = (s[2].x - s[0].x) * (s[1].y - s[0].y) - (s[2].y - s[0].y) * (s[1].x - s[0].x);
        if area.abs() < 1e-9 {
            continue;
        }
        let min_x = s
            .iter()
            .map(|p| p.x)
            .fold(f32::MAX, f32::min)
            .floor()
            .max(0.0) as usize;
        let min_y = s
            .iter()
            .map(|p| p.y)
            .fold(f32::MAX, f32::min)
            .floor()
            .max(0.0) as usize;
        let max_x = (s
            .iter()
            .map(|p| p.x)
            .fold(f32::MIN, f32::max)
            .ceil()
            .max(0.0) as usize)
            .min(t.w);
        let max_y = (s
            .iter()
            .map(|p| p.y)
            .fold(f32::MIN, f32::max)
            .ceil()
            .max(0.0) as usize)
            .min(t.h);
        for y in min_y..max_y {
            for x in min_x..max_x {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let edge = |a: Vec2, b: Vec2| (p.x - a.x) * (b.y - a.y) - (p.y - a.y) * (b.x - a.x);
                let b = [
                    edge(s[1], s[2]) / area,
                    edge(s[2], s[0]) / area,
                    edge(s[0], s[1]) / area,
                ];
                if b.iter().any(|w| *w < 0.0) {
                    continue;
                }
                let depth = b[0] * inv_z[0] + b[1] * inv_z[1] + b[2] * inv_z[2];
                let slot = y * t.w + x;
                if depth <= t.inv_depth[slot] {
                    continue;
                }
                t.inv_depth[slot] = depth;
                let w = [
                    b[0] * inv_z[0] / depth,
                    b[1] * inv_z[1] / depth,
                    b[2] * inv_z[2] / depth,
                ];
                let world = v[0].world * w[0] + v[1].world * w[1] + v[2].world * w[2];
                let normal = (v[0].normal * w[0] + v[1].normal * w[1] + v[2].normal * w[2])
                    .normalize_or_zero();
                let visibility = shadow.map_or(1.0, |m| m.visibility(world, normal));
                let to_eye = (camera.eye - world).normalize_or_zero();
                t.color[slot] =
                    shade::shade(albedo, normal, to_eye, to_sun, scene.daylight, visibility);
            }
        }
    }
}

fn resolve(t: &Target, ssaa: usize) -> Image {
    let (w, h) = (t.w / ssaa, t.h / ssaa);
    let mut rgba = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let mut sum = Vec3::ZERO;
            for sy in 0..ssaa {
                for sx in 0..ssaa {
                    sum += t.color[(y * ssaa + sy) * t.w + x * ssaa + sx];
                }
            }
            let [r, g, b] = color::linear_to_srgb8(sum / (ssaa * ssaa) as f32);
            rgba.extend([r, g, b, 255]);
        }
    }
    Image {
        width: w,
        height: h,
        rgba,
    }
}

pub fn render(
    scene: &Scene,
    camera: &Camera,
    width: usize,
    height: usize,
    quality: Quality,
) -> Image {
    let ssaa = quality.ssaa.max(1);
    let (w, h) = (width.max(1) * ssaa, height.max(1) * ssaa);
    let tris = triangles::build(scene);
    let focus = camera.eye + camera.forward() * style().render.shadow_range * 0.5;
    let shadow = (quality.shadows && scene.global_shadows)
        .then(|| ShadowMap::build(&tris, scene.light_dir, focus));
    let mut target = Target {
        w,
        h,
        color: background(camera, scene, w, h),
        inv_depth: vec![0.0; w * h],
    };
    for tri in &tris {
        draw_triangle(&mut target, camera, scene, shadow.as_ref(), tri);
    }
    resolve(&target, ssaa)
}

#[cfg(test)]
mod tests;
