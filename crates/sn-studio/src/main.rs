//! Sentez Engine Studio entry point.
//!
//!   sn-studio [place.snplace]
//!   sn-studio [place.snplace] --screenshot out.png [--size 1280x891] [--scale 1] [--select Name]

use sn_studio::app::StudioApp;
use sn_studio::config::layout;
use sn_studio::shot;
use sn_studio::state::StudioState;
use std::path::PathBuf;

const TITLE: &str = "Sentez Engine Studio";

struct Cli {
    place: Option<PathBuf>,
    screenshot: Option<PathBuf>,
    size: (u32, u32),
    scale: f32,
    select: Option<String>,
}

fn parse_args() -> Result<Cli, String> {
    let window = &layout().window;
    let mut cli = Cli {
        place: None,
        screenshot: None,
        size: (window.width as u32, window.height as u32),
        scale: 1.0,
        select: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = |name: &str| args.next().ok_or_else(|| format!("{name} needs a value"));
        match a.as_str() {
            "--screenshot" => cli.screenshot = Some(value("--screenshot")?.into()),
            "--select" => cli.select = Some(value("--select")?),
            "--scale" => cli.scale = value("--scale")?.parse().map_err(|_| "bad --scale")?,
            "--size" => {
                let v = value("--size")?;
                let (w, h) = v.split_once('x').ok_or("--size is WIDTHxHEIGHT")?;
                cli.size = (
                    w.parse().map_err(|_| "bad width")?,
                    h.parse().map_err(|_| "bad height")?,
                );
            }
            other => cli.place = Some(other.into()),
        }
    }
    Ok(cli)
}

fn main() -> eframe::Result<()> {
    // An exported game is this same executable with a place appended: run it as the player.
    let packed = std::env::current_exe()
        .ok()
        .and_then(|e| sn_project::pack::read_payload(&e).ok().flatten())
        .is_some();
    if packed {
        return sn_player::run();
    }
    let cli = parse_args().unwrap_or_else(|e| {
        eprintln!("sn-studio: {e}");
        std::process::exit(2);
    });
    if let Some(out) = &cli.screenshot {
        let mut state = StudioState::new(cli.place.clone());
        if let Some(name) = &cli.select {
            if !state.select_by_name(name) {
                eprintln!("sn-studio: nothing named {name}");
                std::process::exit(1);
            }
        }
        let canvas = shot::render(&mut state, cli.size.0, cli.size.1, cli.scale);
        if let Err(e) = shot::write_png(&canvas, out) {
            eprintln!("sn-studio: {e}");
            std::process::exit(1);
        }
        println!(
            "wrote {} ({}x{})",
            out.display(),
            canvas.width,
            canvas.height
        );
        return Ok(());
    }
    let w = &layout().window;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([w.width, w.height])
            .with_min_inner_size([w.min_width, w.min_height])
            .with_title(TITLE),
        ..Default::default()
    };
    let open = cli.place;
    eframe::run_native(
        TITLE,
        options,
        Box::new(move |cc| Ok(Box::new(StudioApp::new(cc, open.clone())))),
    )
}
