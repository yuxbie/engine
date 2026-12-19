//! Headless screenshots: runs the real editor UI through egui without a window or GPU and
//! rasterizes the tessellated output on the CPU into a PNG.

mod png_out;
mod raster;
mod setup;
mod textures;

use crate::app::StudioApp;
use crate::cli::Args;
use egui::{Event, PointerButton, Pos2, RawInput, Rect};
pub use raster::Canvas;
use textures::Textures;

fn raw_input(args: &Args, time: f64, events: Vec<Event>) -> RawInput {
    let ppp = args.pixels_per_point;
    let (w, h) = args.size;
    RawInput {
        screen_rect: Some(Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(w as f32 / ppp, h as f32 / ppp),
        )),
        time: Some(time),
        events,
        ..Default::default()
    }
}

fn click_events(at: Pos2) -> [Vec<Event>; 3] {
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    [
        vec![Event::PointerMoved(at)],
        vec![button(true)],
        vec![button(false)],
    ]
}

/// Renders the editor as configured by `args` and returns the finished canvas.
pub fn render(args: &Args) -> Canvas {
    let ctx = egui::Context::default();
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("snapshot_assets"), true));
    ctx.set_pixels_per_point(args.pixels_per_point);
    crate::ui::install(&ctx);
    let mut app = if args.home {
        StudioApp::launch(None)
    } else {
        StudioApp::new(args.open.clone())
    };
    setup::prepare(&mut app, args);
    let mut textures = Textures::default();
    let mut frame = 0usize;
    let mut last = None;
    let mut run_frame = |app: &mut StudioApp, events: Vec<Event>, textures: &mut Textures| {
        let output = ctx.run(raw_input(args, frame as f64 / 60.0, events), |ctx| {
            if args.assets {
                egui::CentralPanel::default()
                    .show(ctx, |ui| app.panels.show("assets", ui, &mut app.session));
            } else {
                app.ui(ctx)
            }
        });
        textures.apply(&output.textures_delta);
        frame += 1;
        last = Some((output.shapes, output.pixels_per_point));
    };
    for _ in 0..4 {
        run_frame(&mut app, Vec::new(), &mut textures);
    }
    if let Some((x, y)) = args.click {
        for events in click_events(Pos2::new(x, y)) {
            run_frame(&mut app, events, &mut textures);
        }
        for _ in 0..3 {
            run_frame(&mut app, Vec::new(), &mut textures);
        }
    }
    let (shapes, ppp) = last.expect("at least one frame ran");
    let primitives = ctx.tessellate(shapes, ppp);
    let mut canvas = Canvas::new(args.size.0 as usize, args.size.1 as usize);
    canvas.draw(&primitives, &textures, ppp);
    canvas
}

pub fn run(args: &Args) -> Result<(), String> {
    let Some(path) = &args.screenshot else {
        return Err("--screenshot needs a path".into());
    };
    let canvas = render(args);
    png_out::write(path, &canvas)?;
    println!(
        "wrote {} ({}x{})",
        path.display(),
        canvas.width,
        canvas.height
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;
    use crate::ui::rgb;

    fn shot(args: Args) -> Canvas {
        render(&args)
    }

    #[test]
    fn editor_chrome_uses_palette_from_data() {
        let canvas = shot(Args {
            size: (1280, 891),
            ..Args::default()
        });
        let c = &config::theme().colors;
        assert_eq!(canvas.pixel(2, 2), rgb(c.menu_bar).to_array()[..3]);
        assert_eq!(canvas.pixel(2, 40), rgb(c.panel).to_array()[..3]);
    }

    #[test]
    fn opening_a_menu_draws_more_than_the_closed_editor() {
        let closed = shot(Args {
            size: (640, 400),
            ..Args::default()
        });
        let open = shot(Args {
            size: (640, 400),
            click: Some((14.0, 8.0)),
            ..Args::default()
        });
        assert_ne!(closed.pixels(), open.pixels());
    }

    #[test]
    fn writes_a_png_file() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../shots/tests/roundtrip.png");
        let args = Args {
            size: (320, 200),
            screenshot: Some(path.clone()),
            ..Args::default()
        };
        run(&args).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(&bytes[1..4], b"PNG");
    }
}
