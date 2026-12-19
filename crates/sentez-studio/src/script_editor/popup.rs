//! Completion list and signature-help box, drawn next to the caret.

use super::completion::{Completion, Item, ItemKind};
use super::signature::Signature;
use crate::config;
use crate::ui::rgb;
use egui::text::{LayoutJob, TextFormat};
use egui::{Align2, Area, Color32, FontId, Frame, Id, Order, Pos2, Sense, Vec2};

#[derive(Clone)]
pub struct CompletionState {
    pub completion: Completion,
    pub selected: usize,
}

fn glyph(kind: ItemKind) -> (&'static str, [u8; 3]) {
    match kind {
        ItemKind::Local => ("v", [120, 190, 255]),
        ItemKind::Function | ItemKind::Method => ("f", [220, 220, 170]),
        ItemKind::Property => ("p", [156, 220, 254]),
        ItemKind::Event => ("e", [255, 180, 80]),
        ItemKind::Enum | ItemKind::EnumItem => ("E", [180, 140, 255]),
        ItemKind::Service | ItemKind::Class => (sentez_types::names::C, [90, 200, 160]),
        ItemKind::Global => ("g", [86, 182, 255]),
        ItemKind::Keyword => ("k", [197, 134, 220]),
    }
}

/// Returns the item chosen with the mouse, if any.
pub fn show_completion(
    ctx: &egui::Context,
    at: Pos2,
    state: &mut CompletionState,
    font: &FontId,
) -> Option<Item> {
    let c = &config::theme().colors;
    let mut picked = None;
    let rows = state.completion.items.len().min(9);
    let first = state
        .selected
        .saturating_sub(rows.saturating_sub(1))
        .min(state.completion.items.len().saturating_sub(rows));
    let first = if state.selected < first + rows {
        first
    } else {
        state.selected + 1 - rows
    };
    Area::new(Id::new("script_completion"))
        .order(Order::Foreground)
        .fixed_pos(at)
        .show(ctx, |ui| {
            Frame::popup(ui.style())
                .fill(rgb(c.panel))
                .inner_margin(2.0)
                .show(ui, |ui| {
                    ui.set_width(340.0);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (i, item) in state
                        .completion
                        .items
                        .iter()
                        .enumerate()
                        .skip(first)
                        .take(rows)
                    {
                        let (rect, resp) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), font.size + 6.0),
                            Sense::click(),
                        );
                        if i == state.selected {
                            ui.painter().rect_filled(rect, 2.0, rgb(c.select_bg));
                        } else if resp.hovered() {
                            ui.painter().rect_filled(rect, 2.0, rgb(c.hover_bg));
                        }
                        let (g, col) = glyph(item.kind);
                        ui.painter().text(
                            rect.left_center()
                                + Vec2::new(
                                    sentez_render::ui_data::POPUP_ICON_X,
                                    sentez_render::ui_data::POPUP_ICON_Y,
                                ),
                            Align2::CENTER_CENTER,
                            g,
                            font.clone(),
                            rgb(col),
                        );
                        ui.painter().text(
                            rect.left_center()
                                + Vec2::new(
                                    sentez_render::ui_data::POPUP_TEXT_X,
                                    sentez_render::ui_data::POPUP_TEXT_Y,
                                ),
                            Align2::LEFT_CENTER,
                            &item.label,
                            font.clone(),
                            rgb(c.text),
                        );
                        let detail: String = item.detail.chars().take(34).collect();
                        ui.painter().text(
                            rect.right_center()
                                - Vec2::new(
                                    sentez_render::ui_data::POPUP_HINT_X,
                                    sentez_render::ui_data::POPUP_HINT_Y,
                                ),
                            Align2::RIGHT_CENTER,
                            detail,
                            FontId::proportional(font.size - 2.0),
                            rgb(c.text_dim),
                        );
                        if resp.clicked() {
                            picked = Some(item.clone());
                        }
                    }
                });
        });
    picked
}

pub fn show_signature(ctx: &egui::Context, above: Pos2, sig: &Signature, font: &FontId) {
    let c = &config::theme().colors;
    let mut job = LayoutJob::default();
    let normal = TextFormat {
        font_id: font.clone(),
        color: rgb(c.text_dim),
        ..Default::default()
    };
    let active = TextFormat {
        font_id: font.clone(),
        color: Color32::WHITE,
        underline: egui::Stroke::new(1.0_f32, Color32::WHITE),
        ..Default::default()
    };
    let open = sig.label.find('(').unwrap_or(0);
    job.append(
        &sig.label[..=open.min(sig.label.len() - 1)],
        0.0,
        normal.clone(),
    );
    let mut rest = &sig.label[(open + 1).min(sig.label.len())..];
    for (i, p) in sig.params.iter().enumerate() {
        if let Some(pos) = rest.find(p.as_str()) {
            job.append(&rest[..pos], 0.0, normal.clone());
            job.append(
                p,
                0.0,
                if i == sig.active {
                    active.clone()
                } else {
                    normal.clone()
                },
            );
            rest = &rest[pos + p.len()..];
        }
    }
    job.append(rest, 0.0, normal);
    Area::new(Id::new("script_signature"))
        .order(Order::Foreground)
        .pivot(Align2::LEFT_BOTTOM)
        .fixed_pos(above)
        .show(ctx, |ui| {
            Frame::popup(ui.style())
                .fill(rgb(c.panel))
                .inner_margin(4.0)
                .show(ui, |ui| {
                    ui.label(job);
                });
        });
}
