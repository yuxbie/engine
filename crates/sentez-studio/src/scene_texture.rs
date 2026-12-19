//! Shows the depth-buffered reference render in the viewport. While the camera or scene is
//! changing it draws a cheap draft, then refines to full quality on the next idle frame.

use crate::scene_update::SceneView;
use egui::{Color32, ColorImage, Painter, Rect, TextureHandle, TextureOptions};
use sentez_render::depth::{render, Quality};
use sentez_render::{style, Camera, Scene};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Default)]
pub struct SceneTexture {
    handle: Option<TextureHandle>,
    view_key: Option<u64>,
    last_scene_key: Option<u64>,
    drawn_key: Option<(u64, u64, bool)>,
}

pub(crate) fn scene_key(scene: &Scene) -> u64 {
    let mut h = DefaultHasher::new();
    for p in &scene.parts {
        p.id.0.hash(&mut h);
        let c = &p.cframe;
        for v in [c.position.x, c.position.y, c.position.z]
            .into_iter()
            .chain(c.rotation.to_cols_array())
            .chain([
                p.size.x, p.size.y, p.size.z, p.color.r, p.color.g, p.color.b,
            ])
            .chain([p.transparency, p.reflectance])
        {
            v.to_bits().hash(&mut h);
        }
        (p.shape as u8).hash(&mut h);
        p.material.hash(&mut h);
    }
    scene.light_dir.to_array().map(f32::to_bits).hash(&mut h);
    scene.sky_settings.lighting.hash_into(&mut h);
    scene.sky_settings.images.hash(&mut h);
    scene.sky_settings.assets.hash(&mut h);
    scene.sky_settings.celestial.map(f32::to_bits).hash(&mut h);
    scene
        .sky
        .map(|v| [v.x, v.y, v.z].map(f32::to_bits))
        .hash(&mut h);
    scene.daylight.to_bits().hash(&mut h);
    h.finish()
}

pub(crate) fn view_key(camera: &Camera, size: [usize; 2]) -> u64 {
    let mut h = DefaultHasher::new();
    size.hash(&mut h);
    for v in [
        camera.eye.x,
        camera.eye.y,
        camera.eye.z,
        camera.yaw,
        camera.pitch,
        camera.fov_degrees,
    ] {
        v.to_bits().hash(&mut h);
    }
    h.finish()
}

impl SceneTexture {
    pub fn paint(&mut self, painter: &Painter, rect: Rect, scene: &SceneView, camera: &Camera) {
        let ctx = painter.ctx();
        let draft_scale = style().render.draft_scale;
        let pixels = |scale: f32| {
            let ppp = ctx.pixels_per_point();
            [
                ((rect.width() * ppp * scale).round() as usize).max(1),
                ((rect.height() * ppp * scale).round() as usize).max(1),
            ]
        };
        let view = view_key(camera, pixels(1.0));
        let scene_now = scene.key;
        let changing = self.view_key.is_some_and(|k| k != view)
            || self.last_scene_key.is_some_and(|k| k != scene_now);
        self.view_key = Some(view);
        self.last_scene_key = Some(scene_now);
        let (size, quality) = if changing {
            (pixels(draft_scale), Quality::draft())
        } else {
            (pixels(1.0), Quality::full())
        };
        let key = (scene_now, view_key(camera, size), changing);
        if self.drawn_key != Some(key) || self.handle.is_none() {
            let image = render(scene.scene, camera, size[0], size[1], quality);
            let color =
                ColorImage::from_rgba_unmultiplied([image.width, image.height], &image.rgba);
            match &mut self.handle {
                Some(handle) => handle.set(color, TextureOptions::LINEAR),
                None => {
                    self.handle =
                        Some(ctx.load_texture("viewport-scene", color, TextureOptions::LINEAR))
                }
            }
            self.drawn_key = Some(key);
        }
        if changing {
            ctx.request_repaint();
        }
        if let Some(handle) = &self.handle {
            let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            painter.image(handle.id(), rect, uv, Color32::WHITE);
        }
    }
}
