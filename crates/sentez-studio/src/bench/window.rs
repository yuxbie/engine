//! Real event-loop intervals; no forced waits for the GPU.
use super::{camera_for, mean, p95, scene};
use crate::{app::StudioApp, perf::Perf};
use std::time::Instant;

const PARTS: usize = 1200;
const WARM: usize = 5;
const COUNT: usize = 32;

pub fn app() -> StudioApp {
    let mut app = StudioApp::new(None);
    *app.session.dm.borrow_mut() = scene::build(PARTS);
    app.probe = Some(Probe::default());
    app
}

#[derive(Default)]
pub struct Probe {
    start: Option<Instant>,
    frame: usize,
    intervals: Vec<f32>,
}
impl Probe {
    pub fn start(&mut self, ctx: &egui::Context, camera: &mut sentez_render::Camera) {
        let now = Instant::now();
        if let Some(last) = self.start.replace(now) {
            if self.frame > WARM {
                self.intervals
                    .push(now.duration_since(last).as_secs_f32() * 1000.);
            }
        }
        if self.intervals.len() == COUNT {
            println!(
                "window mean={:.3} p95={:.3} ms n={COUNT}",
                mean(&self.intervals),
                p95(&self.intervals)
            );
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        *camera = camera_for(PARTS, self.frame);
        self.frame += 1;
        ctx.request_repaint();
    }
    pub fn end(&self, perf: &Perf) {
        if let (Some(start), Some(stats)) = (self.start, &perf.render) {
            println!(
                "frame={} ui={:.3} build={:.3} record={:.3} gpu={:?} instances={}",
                self.frame,
                start.elapsed().as_secs_f32() * 1000.,
                stats.build_ms,
                stats.record_ms,
                stats.gpu,
                stats.instances
            );
        }
    }
}
