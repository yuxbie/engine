use egui::epaint::{ImageData, ImageDelta, TextureId};
use egui::{Color32, TexturesDelta};
use std::collections::HashMap;

pub struct Texture {
    pub size: [usize; 2],
    pub pixels: Vec<Color32>,
}

#[derive(Default)]
pub struct Textures {
    map: HashMap<TextureId, Texture>,
}

fn pixels_of(image: &ImageData) -> Vec<Color32> {
    match image {
        ImageData::Color(c) => c.pixels.clone(),
        ImageData::Font(f) => f.srgba_pixels(None).collect(),
    }
}

impl Textures {
    pub fn get(&self, id: TextureId) -> Option<&Texture> {
        self.map.get(&id)
    }

    pub fn apply(&mut self, delta: &TexturesDelta) {
        for (id, d) in &delta.set {
            self.set(*id, d);
        }
        for id in &delta.free {
            self.map.remove(id);
        }
    }

    fn set(&mut self, id: TextureId, delta: &ImageDelta) {
        let size = delta.image.size();
        let pixels = pixels_of(&delta.image);
        match (delta.pos, self.map.get_mut(&id)) {
            (Some([x0, y0]), Some(tex)) => {
                for row in 0..size[1] {
                    let dst = (y0 + row) * tex.size[0] + x0;
                    tex.pixels[dst..dst + size[0]]
                        .copy_from_slice(&pixels[row * size[0]..(row + 1) * size[0]]);
                }
            }
            _ => {
                self.map.insert(id, Texture { size, pixels });
            }
        }
    }
}
