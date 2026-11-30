//! Script tab: Luau source editor with token highlighting driven by `data/theme/luau_syntax.toml`.

use crate::config;
use crate::session::EditorSession;
use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId};
use sn_types::{InstanceId, Variant};

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Splits `src` into (text, colour) runs. A scanner, not a parser: good enough for colouring.
pub fn highlight(src: &str, font: FontId) -> LayoutJob {
    let syn = config::syntax();
    let col = &syn.colors;
    let mut job = LayoutJob::default();
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut push = |job: &mut LayoutJob, s: &str, c: [u8; 3]| {
        job.append(
            s,
            0.0,
            TextFormat {
                font_id: font.clone(),
                color: rgb(c),
                ..Default::default()
            },
        );
    };
    while i < chars.len() {
        let start = i;
        let c = chars[i];
        if c == '-' && chars.get(i + 1) == Some(&'-') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            push(
                &mut job,
                &chars[start..i].iter().collect::<String>(),
                col.comment,
            );
        } else if c == '"' || c == '\'' {
            i += 1;
            while i < chars.len() && chars[i] != c && chars[i] != '\n' {
                if chars[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            i = (i + 1).min(chars.len());
            push(
                &mut job,
                &chars[start..i].iter().collect::<String>(),
                col.string,
            );
        } else if c.is_ascii_digit() {
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '.') {
                i += 1;
            }
            push(
                &mut job,
                &chars[start..i].iter().collect::<String>(),
                col.number,
            );
        } else if c.is_alphabetic() || c == '_' {
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let color = if syn.keywords.contains(&word) {
                col.keyword
            } else if syn.builtins.contains(&word) {
                col.builtin
            } else {
                col.default
            };
            push(&mut job, &word, color);
        } else {
            i += 1;
            push(&mut job, &c.to_string(), col.default);
        }
    }
    job
}

pub fn show(ui: &mut egui::Ui, s: &mut EditorSession, id: InstanceId) {
    let mut text = match s.dm.borrow().property(id, "Source") {
        Some(Variant::String(t)) => t,
        _ => String::new(),
    };
    let font = FontId::monospace(config::theme().metrics.code_font_size);
    let mut layouter = |ui: &egui::Ui, text: &str, wrap: f32| {
        let mut job = highlight(text, font.clone());
        job.wrap.max_width = wrap;
        ui.fonts(|f| f.layout_job(job))
    };
    egui::ScrollArea::both()
        .auto_shrink([false; 2])
        .show(ui, |ui| {
            let r = ui.add(
                egui::TextEdit::multiline(&mut text)
                    .code_editor()
                    .desired_width(f32::INFINITY)
                    .desired_rows(30)
                    .layouter(&mut layouter),
            );
            if r.changed() {
                s.set_property(id, "Source", Variant::String(text));
            }
        });
}
