//! Sentez Engine Studio entry point.

mod actions;
mod app;
mod bench;
mod chrome;
mod cli;
mod command_bar;
mod config;
mod crash;
mod dialogs;
mod dock;
mod gizmo;
mod gpu_setup;
mod gpu_viewport;
mod panels;
mod parenting;
mod perf;
mod project_folder;
mod scene_texture;
mod scene_update;
mod script_editor;
mod script_links;
mod session;
mod session_flags;
mod settings;
mod settings_ui;
mod shortcuts;
mod snapshot;
mod studio_settings;
mod template_picker;
mod tree_ops;
mod ui;
mod ui_state;
mod viewport;

const WINDOW_TITLE: &str = "Sentez Engine Studio";

fn main() -> eframe::Result<()> {
    crash::install();
    // An exported game is this same executable with a place appended: run it as the player.
    let packed = std::env::current_exe()
        .ok()
        .and_then(|e| sentez_project::pack::read_payload(&e).ok().flatten())
        .is_some();
    if packed {
        return sentez_player::run();
    }
    if std::env::args().nth(1).as_deref() == Some("bench") {
        if let Err(e) = bench::run(std::env::args().skip(2)) {
            eprintln!("sentez-studio bench: {e}");
            std::process::exit(2);
        }
        return Ok(());
    }
    let args = match cli::parse(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("sentez-studio: {e}");
            std::process::exit(2);
        }
    };
    if args.screenshot.is_some() {
        if let Err(e) = snapshot::run(&args) {
            eprintln!("sentez-studio: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(config::theme().metrics.main_size)
            .with_min_inner_size(config::theme().metrics.main_min)
            .with_title(WINDOW_TITLE),
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: gpu_setup::configuration(&settings::RenderSettings::load()),
        depth_buffer: 0,
        multisampling: 0,
        ..Default::default()
    };
    let open = args.open.clone();
    eframe::run_native(
        WINDOW_TITLE,
        options,
        Box::new(move |cc| {
            ui::install(&cc.egui_ctx);
            let mut app = if std::env::var_os("SENTEZ_WINDOW_BENCH").is_some() {
                bench::window::app()
            } else {
                app::StudioApp::launch(open.clone()).with_persistent_layout()
            };
            if let Some(state) = cc.wgpu_render_state.clone() {
                app.attach_gpu(state);
            }
            Ok(Box::new(app))
        }),
    )
}
