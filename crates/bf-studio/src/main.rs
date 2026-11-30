//! BrickForge Studio entry point.

mod actions;
mod app;
mod config;
mod panels;
mod script_editor;
mod session;
mod viewport;

fn main() -> eframe::Result<()> {
    // An exported game is this same executable with a place appended: run it as the player.
    let packed = std::env::current_exe().ok().and_then(|e| bf_project::pack::read_payload(&e).ok().flatten()).is_some();
    if packed {
        return bf_player::run();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1360.0, 820.0]).with_min_inner_size([900.0, 560.0]).with_title("BrickForge Studio"),
        ..Default::default()
    };
    // Optional first argument: a .bfplace to open.
    let arg = std::env::args().nth(1).map(std::path::PathBuf::from);
    eframe::run_native("BrickForge Studio", options, Box::new(move |cc| Ok(Box::new(app::StudioApp::new(cc, arg.clone())))))
}
