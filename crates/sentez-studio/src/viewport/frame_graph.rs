use crate::ui::rgb;
use egui::{Color32, FontId, Painter, Rect, Stroke};
use std::{collections::VecDeque, sync::OnceLock};
#[derive(serde::Deserialize)]
struct Config {
    samples: usize,
    width: f32,
    height: f32,
    padding: f32,
    font: f32,
    max_ms: f32,
    target_ms: f32,
    idle_ms: f32,
    line: [u8; 3],
    threshold: [u8; 3],
    background_alpha: u8,
    stroke: f32,
    radius: f32,
}
fn config() -> &'static Config {
    static C: OnceLock<Config> = OnceLock::new();
    C.get_or_init(|| {
        toml::from_str(include_str!("../../../../data/config/frame_graph.toml"))
            .expect("frame graph config")
    })
}
#[derive(Default)]
pub struct Graph {
    pub show: bool,
    history: VecDeque<f32>,
}
impl Graph {
    pub fn sample(&mut self, ms: f32) {
        let c = config();
        if ms >= c.idle_ms {
            return;
        }
        if self.history.len() == c.samples {
            self.history.pop_front();
        }
        self.history.push_back(ms);
    }
    pub fn paint(&self, p: &Painter, rect: Rect) {
        if !self.show {
            return;
        }
        let c = config();
        let r = rect.shrink(c.padding);
        let width = c.width.min(r.width()) - c.padding * 2.;
        if width <= 0. {
            return;
        }
        let text = format!(
            "Frame {:.1} ms · target {:.1} ms",
            self.history.back().copied().unwrap_or_default(),
            c.target_ms
        );
        let label = p.layout(text, FontId::monospace(c.font), Color32::WHITE, width);
        let panel = Rect::from_min_size(
            r.left_top(),
            egui::vec2(
                width + c.padding * 2.,
                c.height + label.size().y + c.padding * 3.,
            ),
        );
        let graph = Rect::from_min_size(
            panel.left_bottom() + egui::vec2(c.padding, -c.height - c.padding),
            egui::vec2(width, c.height),
        );
        p.rect_filled(
            panel,
            c.radius,
            Color32::from_black_alpha(c.background_alpha),
        );
        p.galley(panel.shrink(c.padding).min, label, Color32::WHITE);
        let y = |ms: f32| graph.bottom() - graph.height() * (ms / c.max_ms).min(1.);
        p.hline(
            graph.x_range(),
            y(c.target_ms),
            Stroke::new(c.stroke, rgb(c.threshold)),
        );
        let points: Vec<_> = self
            .history
            .iter()
            .rev()
            .enumerate()
            .map(|(i, &ms)| {
                egui::pos2(
                    graph.right() - width * i as f32 / (c.samples - 1) as f32,
                    y(ms),
                )
            })
            .collect();
        if points.len() > 1 {
            p.add(egui::Shape::line(
                points,
                Stroke::new(c.stroke, rgb(c.line)),
            ));
        }
    }
}
#[test]
fn bounded_history() {
    let mut graph = Graph::default();
    for _ in 0..config().samples * 2 {
        graph.sample(config().target_ms);
    }
    graph.sample(config().idle_ms);
    assert_eq!(graph.history.len(), config().samples);
    assert_eq!(graph.history.back(), Some(&config().target_ms));
}
