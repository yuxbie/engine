//! Sentez Engine Studio entry point.

mod actions;
mod app;
mod config;
mod panels;
mod script_editor;
mod session;
mod viewport;

fn main() -> eframe::Result<()> {
    // An exported game is this same executable with a place appended: run it as the player.
    let packed = std::env::current_exe()
        .ok()
        .and_then(|e| sn_project::pack::read_payload(&e).ok().flatten())
        .is_some();
    if packed {
        return sn_player::run();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 820.0])
            .with_min_inner_size([900.0, 560.0])
            .with_title("Sentez Engine Studio"),
        ..Default::default()
    };
    // Optional first argument: a .snplace to open.
    let arg = std::env::args().nth(1).map(std::path::PathBuf::from);
    eframe::run_native(
        "Sentez Engine Studio",
        options,
        Box::new(move |cc| Ok(Box::new(app::StudioApp::new(cc, arg.clone())))),
    )
}
