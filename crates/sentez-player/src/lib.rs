//! Plays the game embedded in this executable (or a `.snplace` given as the first argument).

use sentez_render::Camera;
use sentez_runtime::Game;
use sentez_types::glam::Vec3;

struct Player {
    game: Game,
    camera: Camera,
    console: bool,
}

impl eframe::App for Player {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let dt = ctx.input(|i| i.stable_dt);
        self.game.tick(dt as f64);
        ctx.request_repaint();

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let (resp, painter) =
                    ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
                if resp.dragged_by(egui::PointerButton::Secondary) {
                    let d = resp.drag_delta();
                    self.camera.look(d.x, d.y);
                }
                let (fwd, right, up, fast) = ctx.input(|i| {
                    let ax = |p: egui::Key, n: egui::Key| {
                        (i.key_down(p) as i32 - i.key_down(n) as i32) as f32
                    };
                    (
                        ax(
                            sentez_render::ui_data::PLAYER_FORWARD,
                            sentez_render::ui_data::PLAYER_BACK,
                        ),
                        ax(
                            sentez_render::ui_data::PLAYER_RIGHT,
                            sentez_render::ui_data::PLAYER_LEFT,
                        ),
                        ax(
                            sentez_render::ui_data::PLAYER_ASCEND,
                            sentez_render::ui_data::PLAYER_DESCEND,
                        ),
                        i.modifiers.shift,
                    )
                });
                self.camera.fly(Vec3::new(right, up, fwd), dt, fast);
                if ctx.input(|i| i.key_pressed(sentez_render::ui_data::PLAYER_STATS)) {
                    self.console = !self.console;
                }
                let scene = sentez_render::extract(&self.game.dm.borrow());
                sentez_render::egui_paint::paint(&painter, resp.rect, &scene, &self.camera);
                if self.console {
                    let text = self.game.log.with_lines(|lines| {
                        lines
                            .iter()
                            .rev()
                            .take(14)
                            .rev()
                            .map(|l| l.text.as_str())
                            .collect::<Vec<_>>()
                            .join("\n")
                    });
                    painter.text(
                        resp.rect.left_top()
                            + egui::vec2(
                                sentez_render::ui_data::PLAYER_STATS_OFFSET_X,
                                sentez_render::ui_data::PLAYER_STATS_OFFSET_Y,
                            ),
                        egui::Align2::LEFT_TOP,
                        text,
                        egui::FontId::monospace(12.0),
                        egui::Color32::WHITE,
                    );
                }
            });
    }
}

/// Runs the game embedded in this executable (or a `.snplace` given as the first argument).
pub fn run() -> eframe::Result<()> {
    let json = match sentez_runtime::locate_place_json() {
        Ok(j) => j,
        Err(e) => {
            eprintln!("sentez-player: {e}");
            std::process::exit(2);
        }
    };
    let game = match Game::from_json(&json) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("sentez-player: {e}");
            std::process::exit(2);
        }
    };
    game.start();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 720.0])
            .with_title("Sentez Engine Game"),
        ..Default::default()
    };
    eframe::run_native(
        "Sentez Engine Game",
        options,
        Box::new(move |_| {
            Ok(Box::new(Player {
                game,
                camera: Camera::default(),
                console: false,
            }))
        }),
    )
}
