use crate::config;
use crate::parenting;
use crate::ui::rgb;
use crate::ui::widgets::class_row;
use egui::{Area, Frame, Id, Order, Pos2, TextEdit};
use sentez_reflection::ClassDb;
use sentez_types::InstanceId;

/// The searchable class list that opens from the Explorer's "+" button.
pub struct InsertPopup {
    pub parent: InstanceId,
    pub pos: Pos2,
    query: String,
    fresh: bool,
    groups: Vec<(String, Vec<String>)>,
}

pub enum PopupResult {
    Open,
    Close,
    Pick(String),
}

const WIDTH: f32 = 260.0;
const LIST_HEIGHT: f32 = 340.0;

/// Classes containing `query`, prefix matches first.
pub fn filter(groups: &[(String, Vec<String>)], query: &str) -> Vec<(String, Vec<String>)> {
    let q = query.trim().to_lowercase();
    groups
        .iter()
        .filter_map(|(cat, classes)| {
            let mut hits: Vec<String> = classes
                .iter()
                .filter(|c| q.is_empty() || c.to_lowercase().contains(&q))
                .cloned()
                .collect();
            hits.sort_by_key(|c| (!c.to_lowercase().starts_with(&q), c.clone()));
            (!hits.is_empty()).then(|| (cat.clone(), hits))
        })
        .collect()
}

impl InsertPopup {
    pub fn new(db: &ClassDb, parent: InstanceId, parent_class: &str, pos: Pos2) -> Self {
        Self {
            parent,
            pos,
            query: String::new(),
            fresh: true,
            groups: parenting::candidates(db, parent_class),
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, db: &ClassDb) -> PopupResult {
        let t = config::theme();
        let c = &t.colors;
        let mut result = PopupResult::Open;
        let shown = filter(&self.groups, &self.query);
        let first = shown.first().and_then(|(_, v)| v.first()).cloned();
        let pos = self.fit(ctx);
        let area = Area::new(Id::new("explorer_insert_popup"))
            .order(Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                Frame::popup(ui.style())
                    .fill(rgb(c.panel))
                    .inner_margin(4.0)
                    .show(ui, |ui| {
                        ui.set_width(WIDTH);
                        let edit = ui.add(
                            TextEdit::singleline(&mut self.query)
                                .hint_text("Search")
                                .desired_width(f32::INFINITY),
                        );
                        if self.fresh {
                            edit.request_focus();
                            self.fresh = false;
                        }
                        ui.add_space(2.0);
                        egui::ScrollArea::vertical()
                            .max_height(LIST_HEIGHT)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                for (category, classes) in &shown {
                                    ui.add_space(3.0);
                                    ui.label(
                                        egui::RichText::new(category)
                                            .small()
                                            .color(rgb(c.text_dim)),
                                    );
                                    for class in classes {
                                        let (icon, color) = config::class_icon(db, class);
                                        let resp = class_row(ui, class, icon, color);
                                        if resp.clicked() {
                                            result = PopupResult::Pick(class.clone());
                                        }
                                    }
                                }
                                if shown.is_empty() {
                                    ui.weak("No matching classes");
                                }
                            });
                    });
            });
        if ctx.input(|i| i.key_pressed(sentez_render::ui_data::TREE_CANCEL)) {
            return PopupResult::Close;
        }
        if ctx.input(|i| i.key_pressed(sentez_render::ui_data::TREE_ACCEPT)) {
            if let Some(class) = first {
                return PopupResult::Pick(class);
            }
        }
        let outside = ctx.input(|i| {
            i.pointer.any_pressed()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|p| !area.response.rect.contains(p))
        });
        if outside {
            return PopupResult::Close;
        }
        result
    }

    /// Keeps the popup on screen when the Explorer is near an edge.
    fn fit(&self, ctx: &egui::Context) -> Pos2 {
        let screen = ctx.screen_rect();
        let height = LIST_HEIGHT + 40.0;
        let mut p = self.pos;
        p.x = p.x.min(screen.max.x - WIDTH - 12.0).max(screen.min.x);
        if p.y + height > screen.max.y {
            p.y = (screen.max.y - height).max(screen.min.y);
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn groups() -> Vec<(String, Vec<String>)> {
        vec![
            (
                "Parts".into(),
                vec!["Part".into(), "WedgePart".into(), "TrussPart".into()],
            ),
            ("Scripts".into(), vec!["Script".into()]),
        ]
    }

    #[test]
    fn typing_filters_and_prefix_matches_come_first() {
        let r = filter(&groups(), "par");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].1, ["Part", "TrussPart", "WedgePart"]);
        assert!(filter(&groups(), "zzz").is_empty());
    }

    #[test]
    fn empty_query_keeps_every_category() {
        assert_eq!(filter(&groups(), "").len(), 2);
    }
}
