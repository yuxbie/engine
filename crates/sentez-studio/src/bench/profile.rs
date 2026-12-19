use crate::{panels::Panels, session::EditorSession};
use std::time::Instant;
#[test]
#[ignore = "manual panel and simulation timing"]
fn studio_profile() {
    let t = Instant::now();
    let a = crate::app::StudioApp::launch(None);
    assert!(a.picker.home);
    println!("Home init ms {:.4}", super::ms(t));
    let dm = super::scene::build(1200);
    let ws = dm.find_service(sentez_types::names::Workspace).unwrap();
    let id = dm
        .find_first_child_of_class(ws, sentez_types::names::Part)
        .unwrap();
    let mut s = EditorSession::with_model(dm, None);
    s.select(id, false);
    let mut panels = Panels::default();
    panels.explorer.expand(ws);
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    for panel in ["explorer", "properties"] {
        let mut draw = || {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(
                            sentez_render::ui_data::BENCH_PANEL_X,
                            sentez_render::ui_data::BENCH_PANEL_Y,
                        ),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| panels.show(panel, ui, &mut s));
                },
            );
        };
        draw();
        let t = Instant::now();
        for _ in 0..100 {
            draw();
        }
        println!("{panel} ms {:.4}", super::ms(t) / 100.);
    }
    let t = Instant::now();
    s.play();
    assert!(s.is_playing());
    println!("Play startup ms {:.4}", super::ms(t));
    let t = Instant::now();
    for _ in 0..60 {
        s.tick(1. / 60.);
    }
    println!("Play tick ms {:.4}", super::ms(t) / 60.);
    s.stop();
}
