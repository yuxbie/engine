//! Headless screenshots of the whole editor window: run real egui frames, rasterise on the CPU, write a PNG.

mod raster;

pub use raster::Canvas;

use crate::config::{rgb, theme};
use crate::{appearance, frame, icons, state::StudioState};
use std::path::Path;

const SETTLE_FRAMES: usize = 6;
const FRAME_SECONDS: f64 = 1.0 / 60.0;

pub fn render(state: &mut StudioState, width: u32, height: u32, scale: f32) -> Canvas {
    let ctx = egui::Context::default();
    icons::install(&ctx);
    appearance::apply(&ctx);
    state.core.zoom = scale;
    let mut textures = raster::Textures::default();
    let mut last = None;
    for i in 0..SETTLE_FRAMES {
        let ppp = ctx.pixels_per_point();
        let screen = egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width as f32, height as f32) / ppp,
        );
        let input = egui::RawInput {
            screen_rect: Some(screen),
            time: Some(i as f64 * FRAME_SECONDS),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| frame::draw(state, ctx));
        textures.apply(&output.textures_delta);
        last = Some((output.shapes, output.pixels_per_point));
    }
    let (shapes, ppp) = last.expect("at least one frame");
    let prims = ctx.tessellate(shapes, ppp);
    let mut canvas = Canvas::new(width as usize, height as usize, rgb(theme().colors.bg));
    canvas.draw(&prims, ppp, &textures);
    canvas
}

pub fn write_png(canvas: &Canvas, path: &Path) -> Result<(), String> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let file = std::io::BufWriter::new(std::fs::File::create(path).map_err(|e| e.to_string())?);
    let mut encoder = png::Encoder::new(file, canvas.width as u32, canvas.height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer
        .write_image_data(&canvas.to_rgba8())
        .map_err(|e| e.to_string())
}
