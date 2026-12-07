use super::textures::{Texture, Textures};
use egui::epaint::{Primitive, Vertex};
use egui::{ClippedPrimitive, Pos2};

pub struct Canvas {
    pub width: usize,
    pub height: usize,
    rgb: Vec<[f32; 3]>,
}

const BACKGROUND: [f32; 3] = [0.1, 0.1, 0.12];

fn edge(a: Pos2, b: Pos2, p: Pos2) -> f32 {
    (p.x - a.x) * (b.y - a.y) - (p.y - a.y) * (b.x - a.x)
}

fn sample(tex: &Texture, u: f32, v: f32) -> [f32; 4] {
    let (w, h) = (tex.size[0] as f32, tex.size[1] as f32);
    let (x, y) = (u * w - 0.5, v * h - 0.5);
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let at = |ix: f32, iy: f32| {
        let cx = (ix.max(0.0) as usize).min(tex.size[0] - 1);
        let cy = (iy.max(0.0) as usize).min(tex.size[1] - 1);
        let p = tex.pixels[cy * tex.size[0] + cx];
        [p.r() as f32, p.g() as f32, p.b() as f32, p.a() as f32].map(|c| c / 255.0)
    };
    let (a, b, c, d) = (
        at(x0, y0),
        at(x0 + 1.0, y0),
        at(x0, y0 + 1.0),
        at(x0 + 1.0, y0 + 1.0),
    );
    std::array::from_fn(|i| {
        let top = a[i] + (b[i] - a[i]) * fx;
        let bottom = c[i] + (d[i] - c[i]) * fx;
        top + (bottom - top) * fy
    })
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            rgb: vec![BACKGROUND; width * height],
        }
    }

    #[cfg(test)]
    pub fn pixel(&self, x: usize, y: usize) -> [u8; 3] {
        self.rgb[y * self.width + x].map(|c| (c * 255.0).round() as u8)
    }

    #[cfg(test)]
    pub fn pixels(&self) -> &[[f32; 3]] {
        &self.rgb
    }

    pub fn to_rgba8(&self) -> Vec<u8> {
        self.rgb
            .iter()
            .flat_map(|p| {
                [p[0], p[1], p[2], 1.0].map(|c| (c * 255.0).round().clamp(0.0, 255.0) as u8)
            })
            .collect()
    }

    pub fn draw(&mut self, primitives: &[ClippedPrimitive], textures: &Textures, ppp: f32) {
        for prim in primitives {
            let Primitive::Mesh(mesh) = &prim.primitive else {
                continue;
            };
            let Some(tex) = textures.get(mesh.texture_id) else {
                continue;
            };
            let clip = prim.clip_rect;
            let bounds = (
                (clip.min.x * ppp).floor().max(0.0) as usize,
                (clip.min.y * ppp).floor().max(0.0) as usize,
                ((clip.max.x * ppp).ceil().max(0.0) as usize).min(self.width),
                ((clip.max.y * ppp).ceil().max(0.0) as usize).min(self.height),
            );
            for tri in mesh.indices.as_chunks::<3>().0 {
                let v = [
                    mesh.vertices[tri[0] as usize],
                    mesh.vertices[tri[1] as usize],
                    mesh.vertices[tri[2] as usize],
                ];
                self.triangle(&v, tex, ppp, bounds);
            }
        }
    }

    fn triangle(
        &mut self,
        v: &[Vertex; 3],
        tex: &Texture,
        ppp: f32,
        bounds: (usize, usize, usize, usize),
    ) {
        let p = v.map(|v| Pos2::new(v.pos.x * ppp, v.pos.y * ppp));
        let area = edge(p[0], p[1], p[2]);
        if area.abs() < 1e-8 {
            return;
        }
        let min_x = p
            .iter()
            .map(|q| q.x)
            .fold(f32::MAX, f32::min)
            .floor()
            .max(bounds.0 as f32) as usize;
        let min_y = p
            .iter()
            .map(|q| q.y)
            .fold(f32::MAX, f32::min)
            .floor()
            .max(bounds.1 as f32) as usize;
        let max_x = (p
            .iter()
            .map(|q| q.x)
            .fold(f32::MIN, f32::max)
            .ceil()
            .max(0.0) as usize)
            .min(bounds.2);
        let max_y = (p
            .iter()
            .map(|q| q.y)
            .fold(f32::MIN, f32::max)
            .ceil()
            .max(0.0) as usize)
            .min(bounds.3);
        for y in min_y..max_y {
            for x in min_x..max_x {
                let q = Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
                let w0 = edge(p[1], p[2], q) / area;
                let w1 = edge(p[2], p[0], q) / area;
                let w2 = edge(p[0], p[1], q) / area;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let u = w0 * v[0].uv.x + w1 * v[1].uv.x + w2 * v[2].uv.x;
                let t = w0 * v[0].uv.y + w1 * v[1].uv.y + w2 * v[2].uv.y;
                let texel = sample(tex, u, t);
                let vertex = |i: usize, c: usize| v[i].color.to_array()[c] as f32 / 255.0;
                let src: [f32; 4] = std::array::from_fn(|c| {
                    (w0 * vertex(0, c) + w1 * vertex(1, c) + w2 * vertex(2, c)) * texel[c]
                });
                let dst = &mut self.rgb[y * self.width + x];
                for c in 0..3 {
                    dst[c] = src[c] + dst[c] * (1.0 - src[3]);
                }
            }
        }
    }
}
