//! Value editors per type: each draws into the value column and reports an edit.

use super::collect::Row;
use super::{components, format};
use crate::config;
use crate::session::EditorSession;
use crate::ui::rgb;
use crate::ui::widgets::{
    bitset_editor, brick_color_editor, cell, checkbox, color_sequence_editor, dropdown,
    number_sequence_editor, number_slider, property_text, swatch_picker, CellEvent, CheckState,
};
use egui::{Color32, Id, Rect, Sense, Ui, Vec2};
use sentez_reflection::ValueCategory;
use sentez_types::{Color3, EnumValue, Variant};

/// What the user changed. Component edits are applied per instance so multi-selections keep
/// the components they did not touch.
pub enum Edit {
    Whole(Variant),
    Component(usize, f64),
    Reset,
}

fn scrub_step(v: &Variant, index: usize) -> f64 {
    match v {
        Variant::Color3(_) => 0.5,
        Variant::UDim(_) | Variant::UDim2(_) => {
            if index % 2 == 1 {
                0.5
            } else {
                0.005
            }
        }
        Variant::CFrame(_) if index >= 3 => 0.5,
        _ => 0.05,
    }
}

/// Fractional drag distance is kept between frames so slow integer scrubbing still moves.
fn scrub_amount(ui: &Ui, id: Id, dx: f32, step: f64, whole: bool) -> f64 {
    let key = id.with("scrub");
    let acc = ui.memory(|m| m.data.get_temp::<f64>(key)).unwrap_or(0.0) + dx as f64 * step;
    if whole {
        let n = acc.trunc();
        ui.memory_mut(|m| m.data.insert_temp(key, acc - n));
        n
    } else {
        ui.memory_mut(|m| m.data.remove::<f64>(key));
        (acc * 1000.0).round() / 1000.0
    }
}

fn ink(read_only: bool) -> Color32 {
    let c = &config::theme().colors;
    rgb(if read_only { c.text_dim } else { c.text })
}

fn number_cell(ui: &mut Ui, id: Id, rect: Rect, text: &str, read_only: bool) -> CellEvent {
    cell(ui, id, rect, text, ink(read_only), !read_only, true)
}

fn enum_dropdown(ui: &mut Ui, id: Id, rect: Rect, row: &Row, e: &EnumValue) -> Option<Edit> {
    let db = sentez_reflection::embedded();
    let info = db.enum_info(&e.enum_name)?;
    let items: Vec<String> = info.items.iter().map(|i| i.name.clone()).collect();
    let selected = info.items.iter().position(|i| i.value == e.value);
    let mixed = row.mixed();
    let shown = if mixed {
        String::new()
    } else {
        selected.map_or_else(|| e.value.to_string(), |i| items[i].clone())
    };
    let chosen = dropdown(
        ui,
        id,
        rect,
        &shown,
        &items,
        selected.filter(|_| !mixed),
        !row.read_only,
    )?;
    Some(Edit::Whole(Variant::Enum(EnumValue::new(
        e.enum_name.clone(),
        info.items[chosen].value,
    ))))
}

fn compound_cell(ui: &mut Ui, id: Id, rect: Rect, row: &Row, text_rect: Rect) -> Option<Edit> {
    let v = row.first();
    let text = if row.mixed() {
        String::new()
    } else {
        format::summary(v).unwrap_or_default()
    };
    match cell(
        ui,
        id,
        text_rect,
        &text,
        ink(row.read_only),
        !row.read_only,
        false,
    ) {
        CellEvent::Commit(t) => format::parse_compound(v, &t).map(Edit::Whole),
        _ => {
            let _ = rect;
            None
        }
    }
}

/// The editor for a whole row.
pub fn value(
    ui: &mut Ui,
    rect: Rect,
    row: &Row,
    session: &EditorSession,
    reference_request: &mut bool,
) -> Option<Edit> {
    let id = ui.id().with(("prop", &row.name));
    let mixed = row.mixed();
    let enabled = !row.read_only;
    if row.ty.name == sentez_types::names::BrickColor {
        if let Variant::Int(color) = row.first() {
            return brick_color_editor(ui, id, rect, *color, mixed, enabled)
                .map(|value| Edit::Whole(Variant::Int(value)));
        }
    }
    if row.ty.name == sentez_types::names::Font {
        if let Variant::String(current) = row.first() {
            let fonts = &config::property_editors().font;
            let items: Vec<String> = fonts.iter().map(|font| font.name.clone()).collect();
            let selected = fonts.iter().position(|font| font.value == *current);
            let shown = if mixed { "" } else { current.as_str() };
            return dropdown(
                ui,
                id,
                rect,
                shown,
                &items,
                selected.filter(|_| !mixed),
                enabled,
            )
            .map(|index| Edit::Whole(Variant::String(fonts[index].value.clone())));
        }
    }
    if let Some(spec) = config::properties_layout().slider(&row.name) {
        if let Some(current) = row.first().as_f64() {
            return number_slider(
                ui, id, rect, current, spec.min, spec.max, spec.step, mixed, enabled,
            )
            .map(|value| {
                if matches!(row.first(), Variant::Int(_)) {
                    Edit::Whole(Variant::Int(value.round() as i64))
                } else {
                    Edit::Whole(Variant::Float(value))
                }
            });
        }
    }
    match (row.first(), row.ty.category) {
        (Variant::Bool(b), _) => {
            let state = if mixed {
                CheckState::Mixed
            } else if *b {
                CheckState::On
            } else {
                CheckState::Off
            };
            let inset = Rect::from_min_max(
                rect.min
                    + Vec2::new(
                        sentez_render::ui_data::PROPERTY_INSET_X,
                        sentez_render::ui_data::PROPERTY_INSET_Y,
                    ),
                rect.max,
            );
            checkbox(ui, inset, state, enabled)
                .clicked()
                .then_some(Edit::Whole(Variant::Bool(mixed || !*b)))
        }
        (Variant::Int(i), _) => {
            let text = if mixed { String::new() } else { i.to_string() };
            match number_cell(ui, id, rect, &text, row.read_only) {
                CellEvent::Commit(t) => t
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .map(|x| Edit::Whole(Variant::Int(x.round() as i64))),
                CellEvent::Scrub(dx) => {
                    let n = scrub_amount(ui, id, dx, 0.25, true);
                    (n != 0.0).then(|| Edit::Whole(Variant::Int(*i + n as i64)))
                }
                CellEvent::Idle => None,
            }
        }
        (Variant::Float(f), _) => {
            let text = if mixed {
                String::new()
            } else {
                format::number(*f)
            };
            match number_cell(ui, id, rect, &text, row.read_only) {
                CellEvent::Commit(t) => t
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .map(|x| Edit::Whole(Variant::Float(x))),
                CellEvent::Scrub(dx) => {
                    let d = scrub_amount(ui, id, dx, 0.05, false);
                    (d != 0.0)
                        .then(|| Edit::Whole(Variant::Float(((*f + d) * 1000.0).round() / 1000.0)))
                }
                CellEvent::Idle => None,
            }
        }
        (Variant::String(cur) | Variant::Content(cur), _) => {
            let mut rect = rect;
            if enabled
                && matches!(
                    row.ty.name.as_str(),
                    "Content" | sentez_types::names::ContentId
                )
            {
                if let Some(path) = ui
                    .interact(rect, id.with("asset_drop"), Sense::hover())
                    .dnd_release_payload::<crate::panels::assets::AssetPath>()
                {
                    return Some(Edit::Whole(Variant::Content(path.0.clone())));
                }
                let mut button = rect;
                button.min.x = button.max.x - 27.;
                rect.max.x = button.min.x;
                if let Some(id) = crate::panels::assets::picker(ui, button, session) {
                    return Some(Edit::Whole(Variant::Content(id)));
                }
            }
            let text = if mixed { "" } else { cur.as_str() };
            match cell(ui, id, rect, text, ink(row.read_only), enabled, false) {
                CellEvent::Commit(t) if t != *cur || mixed => {
                    Some(Edit::Whole(match row.first() {
                        Variant::Content(_) => Variant::Content(t),
                        _ => Variant::String(t),
                    }))
                }
                _ => None,
            }
        }
        (Variant::Color3(c), _) => {
            let picked = swatch_picker(
                ui,
                id.with("swatch"),
                rect,
                (!mixed).then_some([c.r, c.g, c.b]),
                enabled,
            )
            .map(|v| Edit::Whole(Variant::Color3(Color3::new(v[0], v[1], v[2]))));
            let text_rect = Rect::from_min_max(
                rect.min
                    + Vec2::new(
                        sentez_render::ui_data::PROPERTY_TEXT_X,
                        sentez_render::ui_data::PROPERTY_TEXT_Y,
                    ),
                rect.max,
            );
            picked.or_else(|| compound_cell(ui, id, rect, row, text_rect))
        }
        (Variant::Enum(e), ValueCategory::Enum) => enum_dropdown(ui, id, rect, row, e),
        (Variant::NumberSequence(sequence), _) => {
            number_sequence_editor(ui, id, rect, sequence, enabled)
                .map(|value| Edit::Whole(Variant::NumberSequence(value)))
        }
        (Variant::ColorSequence(sequence), _) => {
            color_sequence_editor(ui, id, rect, sequence, enabled)
                .map(|value| Edit::Whole(Variant::ColorSequence(value)))
        }
        (Variant::Faces(faces), _) => bitset_editor(
            ui,
            id,
            rect,
            &sentez_types::Faces::NAMES,
            faces.0,
            mixed,
            enabled,
        )
        .map(|bits| Edit::Whole(Variant::Faces(sentez_types::Faces(bits)))),
        (Variant::Axes(axes), _) => bitset_editor(
            ui,
            id,
            rect,
            &sentez_types::Axes::NAMES,
            axes.0,
            mixed,
            enabled,
        )
        .map(|bits| Edit::Whole(Variant::Axes(sentez_types::Axes(bits)))),
        (v, _) if components::labels(v).is_some() => compound_cell(ui, id, rect, row, rect),
        (Variant::Ref(r), _) => {
            let name = match r {
                Some(_) if mixed => String::new(),
                Some(id) => {
                    let dm = session.dm.borrow();
                    if dm.exists(*id) {
                        format!(
                            "{} ({})",
                            dm.name(*id),
                            dm.class(*id).unwrap_or(sentez_types::names::Instance)
                        )
                    } else {
                        format!("{id} (destroyed)")
                    }
                }
                None => "nil".into(),
            };
            let response = ui.interact(
                rect,
                id.with("reference"),
                if enabled {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            property_text(ui, rect, &name, ink(!enabled));
            if response.clicked() {
                *reference_request = true;
            }
            None
        }
        (other, _) => {
            property_text(ui, rect, &format!("<{}>", other.type_name()), ink(true));
            None
        }
    }
}

/// The editor for component `index` of a compound row.
pub fn component(ui: &mut Ui, rect: Rect, row: &Row, index: usize) -> Option<Edit> {
    let id = ui.id().with(("prop", &row.name, index));
    let comp = |v: &Variant| components::get(v).and_then(|n| n.get(index).copied());
    let current = comp(row.first())?;
    let mixed = row.values.iter().skip(1).any(|v| comp(v) != Some(current));
    let text = if mixed {
        String::new()
    } else {
        format::number(current)
    };
    match number_cell(ui, id, rect, &text, row.read_only) {
        CellEvent::Commit(t) => t
            .trim()
            .parse::<f64>()
            .ok()
            .map(|x| Edit::Component(index, x)),
        CellEvent::Scrub(dx) => {
            let step = scrub_step(row.first(), index);
            let d = scrub_amount(ui, id, dx, step, step >= 0.5);
            (d != 0.0).then_some(Edit::Component(index, current + d))
        }
        CellEvent::Idle => None,
    }
}
