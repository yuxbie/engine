//! Smoothed frame measurements behind the Stats overlay.

use sentez_render::gpu::{AdapterReport, FrameStats};

/// Exponential moving average; the first sample seeds it.
#[derive(Default, Clone, Copy)]
pub struct Ema(Option<f32>);

impl Ema {
    pub fn push(&mut self, v: f32) {
        self.0 = Some(match self.0 {
            None => v,
            Some(old) => old + (v - old) * 0.1,
        });
    }

    pub fn get(&self) -> f32 {
        self.0.unwrap_or(0.0)
    }
}

#[derive(Default)]
pub struct Perf {
    pub show: bool,
    pub frame: Ema,
    pub history: std::collections::VecDeque<f32>,
    pub ui: Ema,
    pub extract: Ema,
    pub step: Ema,
    pub parts: usize,
    pub selected: usize,
    pub adapter: Option<AdapterReport>,
    pub render: Option<FrameStats>,
    pub gpu_path: bool,
    pub shadow_cached: bool,
    pub outline: bool,
    pub playing: bool,
    pub cull: sentez_render::cull::CullStats,
}

pub struct Line {
    pub text: String,
    pub warn: bool,
}

fn line(text: String) -> Line {
    Line { text, warn: false }
}

fn count(n: u64) -> String {
    match n {
        0..=9_999 => n.to_string(),
        10_000..=999_999 => format!("{:.1}k", n as f64 / 1e3),
        _ => format!("{:.2}M", n as f64 / 1e6),
    }
}

impl Perf {
    pub fn sample(&mut self, ms: f32) {
        if self.history.len() == 120 {
            self.history.pop_front();
        }
        self.history.push_back(ms);
        self.frame.push(ms);
    }
    pub fn fps(&self) -> f32 {
        let ms = self.frame.get();
        if ms > 0.0 {
            1000.0 / ms
        } else {
            0.0
        }
    }

    pub fn lines(&self) -> Vec<Line> {
        let mut out = vec![
            line(format!(
                "FPS {:.0}   frame {:.1} ms",
                self.fps(),
                self.frame.get()
            )),
            line(format!(
                "CPU  ui {:.2}   extract {:.2}   play step {:.2} ms",
                self.ui.get(),
                self.extract.get(),
                self.step.get()
            )),
        ];
        match (&self.render, self.gpu_path) {
            (Some(r), true) => {
                out.push(line(match r.gpu {
                    Some(g) => format!(
                        "GPU  {:.2} ms   shadow {:.2}{}   scene {:.2}   post {:.2}",
                        g.total(),
                        g.shadow,
                        if r.shadow_drawn { "" } else { " (off)" },
                        g.scene,
                        g.post
                    ),
                    None => "GPU  timestamp queries unavailable".to_string(),
                }));
                out.push(line(format!(
                    "Draws {}   instances {}   triangles {}   build {:.2} / record {:.2} ms",
                    r.draw_calls,
                    count(r.instances as u64),
                    count(r.triangles),
                    r.build_ms,
                    r.record_ms
                )));
                out.push(line(format!(
                    "Cull {} of {} ({} offscreen, {} small)",
                    r.cull.culled(),
                    r.cull.input,
                    r.cull.offscreen,
                    r.cull.small
                )));
                out.push(line(format!(
                    "Shadow map: {}   outline: {}",
                    if !r.shadow_drawn {
                        "off"
                    } else if self.shadow_cached {
                        "cached"
                    } else {
                        "redrawn"
                    },
                    if self.outline {
                        format!("{} selected", self.selected)
                    } else {
                        "skipped (no selection)".to_string()
                    }
                )));
            }
            _ => out.push(Line {
                text: "CPU reference renderer (no GPU path)".into(),
                warn: true,
            }),
        }
        out.push(line(format!("Parts {}", count(self.parts as u64))));
        if let Some(a) = &self.adapter {
            out.push(line(a.summary()));
            if let Some(w) = a.warning() {
                out.push(Line {
                    text: w,
                    warn: true,
                });
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_is_bounded() {
        let mut p = Perf::default();
        for i in 0..150 {
            p.sample(i as f32);
        }
        assert_eq!(p.history.len(), 120);
        assert_eq!(p.history[0], 30.);
    }
    #[test]
    fn ema_seeds_then_smooths() {
        let mut e = Ema::default();
        e.push(10.0);
        assert_eq!(e.get(), 10.0);
        e.push(20.0);
        assert!((e.get() - 11.0).abs() < 1e-4);
    }

    #[test]
    fn counts_are_compact() {
        assert_eq!(count(950), "950");
        assert_eq!(count(50_000), "50.0k");
        assert_eq!(count(2_500_000), "2.50M");
    }

    #[test]
    fn software_adapter_produces_a_warning_line() {
        let p = Perf {
            adapter: Some(AdapterReport {
                name: "llvmpipe".into(),
                backend: "Vulkan",
                kind: "Software",
                software: true,
            }),
            ..Perf::default()
        };
        assert!(p
            .lines()
            .iter()
            .any(|l| l.warn && l.text.contains("software")));
    }
}
