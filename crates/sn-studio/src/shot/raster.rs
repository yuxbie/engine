//! A small CPU rasteriser for egui meshes, so the editor can be rendered to a PNG without a GPU.

use egui::epaint::{ClippedPrimitive, ImageData, Primitive, TextureId, Vertex};
use egui::Color32;
use egui::TexturesDelta;
use std::collections::HashMap;

struct Texture {
    size: [usize; 2],
    pixels: Vec<Color32>,
}

#[derive(Default)]
pub struct Textures(HashMap<TextureId, Texture>);

impl Textures {
    pub fn apply(&mut self, delta: &TexturesDelta) {
        for (id, d) in &delta.set {
            let [w, h] = d.image.size();
            let pixels: Vec<Color32> = match &d.image {
                ImageData::Color(img) => img.pixels.clone(),
                ImageData::Font(font) => font.srgba_pixels(None).collect(),
            };
            match d.pos {
                None => {
                    self.0.insert(
                        *id,
                        Texture {
                            size: [w, h],
                            pixels,
                        },
                    );
                }
                Some([x, y]) => {
                    if let Some(t) = self.0.get_mut(id) {
                        for row in 0..h {
                            let dst = (y + row) * t.size[0] + x;
                            t.pixels[dst..dst + w].copy_from_slice(&pixels[row * w..row * w + w]);
                        }
                    }
                }
            }
        }
        for id in &delta.free {
            self.0.remove(id);
        }
    }

    fn sample(&self, id: TextureId, u: f32, v: f32) -> [f32; 4] {
        let Some(t) = self.0.get(&id) else {
            return [255.0; 4];
        };
        let (w, h) = (t.size[0], t.size[1]);
        let x = (u * w as f32 - 0.5).clamp(0.0, (w - 1) as f32);
        let y = (v * h as f32 - 0.5).clamp(0.0, (h - 1) as f32);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let at = |px: usize, py: usize| {
            let c = t.pixels[py * w + px];
            [c.r() as f32, c.g() as f32, c.b() as f32, c.a() as f32]
        };
        let (a, b, c, d) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
        std::array::from_fn(|i| {
            (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + d[i] * fx) * fy
        })
    }
}

pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pixels: Vec<[f32; 4]>,
}

impl Canvas {
    pub fn new(width: usize, height: usize, background: Color32) -> Self {
        let bg = [
            background.r() as f32,
            background.g() as f32,
            background.b() as f32,
            255.0,
        ];
        Canvas {
            width,
            height,
            pixels: vec![bg; width * height],
        }
    }

    pub fn to_rgba8(&self) -> Vec<u8> {
        self.pixels
            .iter()
            .flat_map(|p| [p[0] as u8, p[1] as u8, p[2] as u8, 255])
            .collect()
    }

    pub fn pixel(&self, x: usize, y: usize) -> [u8; 3] {
        let p = self.pixels[y * self.width + x];
        [p[0] as u8, p[1] as u8, p[2] as u8]
    }

    pub fn draw(&mut self, prims: &[ClippedPrimitive], ppp: f32, textures: &Textures) {
        for prim in prims {
            let Primitive::Mesh(mesh) = &prim.primitive else {
                continue;
            };
            let clip = prim.clip_rect;
            let bounds = [
                (clip.min.x * ppp).max(0.0).floor() as usize,
                (clip.min.y * ppp).max(0.0).floor() as usize,
                ((clip.max.x * ppp).ceil().max(0.0) as usize).min(self.width),
                ((clip.max.y * ppp).ceil().max(0.0) as usize).min(self.height),
            ];
            for tri in mesh.indices.chunks_exact(3) {
                let v = [
                    &mesh.vertices[tri[0] as usize],
                    &mesh.vertices[tri[1] as usize],
                    &mesh.vertices[tri[2] as usize],
                ];
                self.triangle(v, ppp, bounds, mesh.texture_id, textures);
            }
        }
    }

    fn triangle(
        &mut self,
        v: [&Vertex; 3],
        ppp: f32,
        bounds: [usize; 4],
        texture: TextureId,
        textures: &Textures,
    ) {
        let p: [(f32, f32); 3] = std::array::from_fn(|i| (v[i].pos.x * ppp, v[i].pos.y * ppp));
        let edge = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| {
            (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
        };
        let area = edge(p[0], p[1], p[2]);
        if area.abs() < 1e-6 {
            return;
        }
        let min_x = (p
            .iter()
            .map(|q| q.0)
            .fold(f32::MAX, f32::min)
            .floor()
            .max(bounds[0] as f32)) as usize;
        let min_y = (p
            .iter()
            .map(|q| q.1)
            .fold(f32::MAX, f32::min)
            .floor()
            .max(bounds[1] as f32)) as usize;
        let max_x = (p
            .iter()
            .map(|q| q.0)
            .fold(f32::MIN, f32::max)
            .ceil()
            .min(bounds[2] as f32))
        .max(0.0) as usize;
        let max_y = (p
            .iter()
            .map(|q| q.1)
            .fold(f32::MIN, f32::max)
            .ceil()
            .min(bounds[3] as f32))
        .max(0.0) as usize;
        const EPS: f32 = -1e-4;
        for y in min_y..max_y {
            for x in min_x..max_x {
                let pt = (x as f32 + 0.5, y as f32 + 0.5);
                let w0 = edge(p[1], p[2], pt) / area;
                let w1 = edge(p[2], p[0], pt) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 < EPS || w1 < EPS || w2 < EPS {
                    continue;
                }
                let u = v[0].uv.x * w0 + v[1].uv.x * w1 + v[2].uv.x * w2;
                let t = v[0].uv.y * w0 + v[1].uv.y * w1 + v[2].uv.y * w2;
                let tex = textures.sample(texture, u, t);
                let mix = |i: usize| {
                    let ch = |c: Color32| [c.r(), c.g(), c.b(), c.a()][i] as f32;
                    ch(v[0].color) * w0 + ch(v[1].color) * w1 + ch(v[2].color) * w2
                };
                let src: [f32; 4] = std::array::from_fn(|i| tex[i] * mix(i) / 255.0);
                let dst = &mut self.pixels[y * self.width + x];
                let keep = 1.0 - src[3] / 255.0;
                for i in 0..4 {
                    dst[i] = src[i] + dst[i] * keep;
                }
            }
        }
    }
}
