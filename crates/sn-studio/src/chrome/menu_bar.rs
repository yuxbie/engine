use crate::config::{menus, rgb, theme, MenuEntry};
use crate::icons;
use crate::state::StudioState;
use egui::{Align, Align2, FontId, Layout, Rect, RichText, Sense, Vec2};

const ITEM_HEIGHT: f32 = 22.0;
const LABEL_TRAIL: f32 = 28.0;
const SUBMENU_ARROW: f32 = 16.0;
const SHORTCUT_TRAIL: f32 = 16.0;
const SUB_INDENT: &str = "\u{2007}\u{2007}\u{2007}";

pub fn show(ui: &mut egui::Ui, st: &StudioState, out: &mut Vec<String>) {
    let (c, m) = (&theme().colors, &theme().metrics);
    egui::menu::bar(ui, |ui| {
        for menu in menus() {
            ui.menu_button(RichText::new(&menu.name).size(m.menu_font), |ui| {
                entries(ui, st, &menu.items, out)
            });
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(st.core.session.title()).color(rgb(c.text_dim)));
        });
    });
}

fn text_width(ui: &egui::Ui, text: &str) -> f32 {
    let font = FontId::proportional(theme().metrics.menu_font);
    ui.fonts(|f| {
        f.layout_no_wrap(text.to_owned(), font, rgb(theme().colors.text))
            .size()
            .x
    })
}

/// Width of the label column and of the whole menu, from its longest label and shortcut.
fn metrics(ui: &egui::Ui, items: &[MenuEntry]) -> (f32, f32) {
    let m = &theme().metrics;
    let (mut label, mut shortcut) = (0.0f32, 0.0f32);
    for e in items {
        let w = text_width(ui, e.label.as_deref().unwrap_or(""));
        label = label.max(if e.items.is_some() {
            w + SUBMENU_ARROW
        } else {
            w
        });
        shortcut = shortcut.max(text_width(ui, e.shortcut.as_deref().unwrap_or("")));
    }
    let column = m.menu_check_column + label + LABEL_TRAIL;
    (
        column,
        (column + shortcut + SHORTCUT_TRAIL).max(m.menu_min_width),
    )
}

fn entries(ui: &mut egui::Ui, st: &StudioState, items: &[MenuEntry], out: &mut Vec<String>) {
    let (column, width) = metrics(ui, items);
    ui.set_width(width);
    for e in items {
        if e.separator {
            ui.separator();
            continue;
        }
        let label = e.label.as_deref().unwrap_or("");
        if let Some(sub) = &e.items {
            let title =
                RichText::new(format!("{SUB_INDENT}{label}")).size(theme().metrics.menu_font);
            ui.menu_button(title, |ui| entries(ui, st, sub, out));
            continue;
        }
        let action = e.action.as_deref().unwrap_or("");
        let enabled = !e.planned && st.enabled(action);
        let shortcut = e.shortcut.as_deref().unwrap_or("");
        if item(
            ui,
            label,
            shortcut,
            enabled,
            st.checked(action),
            column,
            width,
        ) {
            out.push(action.to_owned());
            ui.close_menu();
        }
    }
}

fn item(
    ui: &mut egui::Ui,
    label: &str,
    shortcut: &str,
    enabled: bool,
    checked: Option<bool>,
    column: f32,
    width: f32,
) -> bool {
    let (c, m) = (&theme().colors, &theme().metrics);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, ITEM_HEIGHT), sense);
    let p = ui.painter();
    if enabled && resp.hovered() {
        p.rect_filled(rect, 2.0, rgb(c.hover_bg));
    }
    let color = if enabled {
        rgb(c.text)
    } else {
        rgb(c.text_dim)
    };
    if checked == Some(true) {
        let box_rect = Rect::from_center_size(
            egui::pos2(rect.min.x + m.menu_check_column * 0.5, rect.center().y),
            Vec2::splat(14.0),
        );
        icons::paint(p, box_rect, "check", color);
    }
    let font = FontId::proportional(m.menu_font);
    p.text(
        egui::pos2(rect.min.x + m.menu_check_column, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font.clone(),
        color,
    );
    p.text(
        egui::pos2(rect.min.x + column, rect.center().y),
        Align2::LEFT_CENTER,
        shortcut,
        font,
        rgb(c.text_dim),
    );
    enabled && resp.clicked()
}
