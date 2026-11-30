use crate::config;
use crate::session::EditorSession;
use crate::ui::{icons, rgb};
use egui::{Align2, FontId, Sense};
use sn_reflection::{MemberKind, ValueCategory, ValueType};
use sn_types::{Color3, EnumValue, InstanceId, Variant, Vector3};
use std::collections::{BTreeMap, HashSet};

#[derive(Default)]
pub struct Properties {
    filter: String,
    closed: HashSet<String>,
    /// Text being typed into a string field: committed on blur so each keystroke isn't an edit.
    editing: Option<((InstanceId, String), String)>,
}

struct Prop {
    name: String,
    ty: ValueType,
    read_only: bool,
    value: Variant,
}

fn collect(s: &EditorSession, id: InstanceId) -> Vec<(String, Prop)> {
    let dm = s.dm.borrow();
    let Some(class) = dm.class(id) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for m in dm.db().properties(class) {
        let MemberKind::Property {
            ty,
            read_only,
            category,
            ..
        } = &m.kind
        else {
            continue;
        };
        let hidden = ["NotScriptable", "Hidden", "NotBrowsable", "Deprecated"]
            .iter()
            .any(|t| m.has_tag(t));
        if hidden || m.name == "Parent" || m.name == "Source" {
            continue;
        }
        if let Some(value) = dm.property(id, &m.name) {
            out.push((
                category.clone(),
                Prop {
                    name: m.name.clone(),
                    ty: ty.clone(),
                    read_only: *read_only,
                    value,
                },
            ));
        }
    }
    out
}

impl Properties {
    fn editor(
        &mut self,
        ui: &mut egui::Ui,
        s: &mut EditorSession,
        id: InstanceId,
        p: &Prop,
    ) -> Option<Variant> {
        let enabled = !p.read_only;
        ui.add_enabled_ui(enabled, |ui| match (&p.value, p.ty.category) {
            (Variant::Bool(b), _) => {
                let mut v = *b;
                ui.checkbox(&mut v, "")
                    .changed()
                    .then_some(Variant::Bool(v))
            }
            (Variant::Int(i), _) => {
                let mut v = *i;
                ui.add(egui::DragValue::new(&mut v).speed(1.0))
                    .changed()
                    .then_some(Variant::Int(v))
            }
            (Variant::Float(f), _) => {
                let mut v = *f;
                ui.add(egui::DragValue::new(&mut v).speed(0.05))
                    .changed()
                    .then_some(Variant::Float(v))
            }
            (Variant::String(cur) | Variant::Content(cur), _) => {
                let key = (id, p.name.clone());
                let mut text = match &self.editing {
                    Some((k, t)) if *k == key => t.clone(),
                    _ => cur.clone(),
                };
                let r = ui.add(egui::TextEdit::singleline(&mut text).desired_width(f32::INFINITY));
                if r.changed() || r.gained_focus() {
                    self.editing = Some((key, text.clone()));
                }
                if r.lost_focus() {
                    self.editing = None;
                    if text != *cur {
                        return Some(if matches!(p.value, Variant::Content(_)) {
                            Variant::Content(text)
                        } else {
                            Variant::String(text)
                        });
                    }
                }
                None
            }
            (Variant::Vector3(v), _) => {
                let mut a = [v.x, v.y, v.z];
                let mut changed = false;
                ui.horizontal(|ui| {
                    for (i, label) in ["X", "Y", "Z"].iter().enumerate() {
                        ui.label(*label);
                        changed |= ui.add(egui::DragValue::new(&mut a[i]).speed(0.1)).changed();
                    }
                });
                changed.then_some(Variant::Vector3(Vector3::new(a[0], a[1], a[2])))
            }
            (Variant::Color3(c), _) => {
                let mut rgb = [c.r, c.g, c.b];
                ui.color_edit_button_rgb(&mut rgb)
                    .changed()
                    .then_some(Variant::Color3(Color3::new(rgb[0], rgb[1], rgb[2])))
            }
            (Variant::Enum(e), ValueCategory::Enum) => {
                let db = sn_reflection::embedded();
                let info = db.enum_info(&e.enum_name)?;
                let mut chosen = None;
                let cur = info
                    .by_value(e.value)
                    .map(|i| i.name.clone())
                    .unwrap_or_else(|| e.value.to_string());
                egui::ComboBox::from_id_salt((id, &p.name))
                    .selected_text(cur)
                    .show_ui(ui, |ui| {
                        for item in &info.items {
                            if ui
                                .selectable_label(item.value == e.value, &item.name)
                                .clicked()
                            {
                                chosen = Some(Variant::Enum(EnumValue::new(
                                    e.enum_name.clone(),
                                    item.value,
                                )));
                            }
                        }
                    });
                chosen
            }
            (Variant::Ref(r), _) => {
                let name = r
                    .map(|i| s.dm.borrow().name(i).to_owned())
                    .unwrap_or_else(|| "nil".into());
                ui.label(name);
                None
            }
            (other, _) => {
                ui.weak(format!("<{}>", other.type_name()));
                None
            }
        })
        .inner
    }
}

impl Properties {
    pub fn title(&self, s: &EditorSession) -> String {
        let Some(id) = s.primary() else {
            return "Properties".into();
        };
        let dm = s.dm.borrow();
        format!(
            "Properties - {} \"{}\"",
            dm.class(id).unwrap_or("?"),
            dm.name(id)
        )
    }

    pub fn show(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        ui.add(
            egui::TextEdit::singleline(&mut self.filter)
                .hint_text("Filter Properties (Ctrl+Shift+P)")
                .desired_width(f32::INFINITY),
        );
        ui.add_space(2.0);
        let Some(id) = s.primary() else {
            return;
        };
        let needle = self.filter.to_lowercase();
        let mut groups: BTreeMap<String, Vec<Prop>> = BTreeMap::new();
        for (cat, p) in collect(s, id) {
            if needle.is_empty() || p.name.to_lowercase().contains(&needle) {
                groups.entry(cat).or_default().push(p);
            }
        }
        let mut edits: Vec<(String, Variant)> = Vec::new();
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (cat, props) in &groups {
                    let open = self.section_header(ui, cat);
                    if !open {
                        continue;
                    }
                    for p in props {
                        if let Some(v) = self.row(ui, s, id, p) {
                            edits.push((p.name.clone(), v));
                        }
                    }
                }
            });
        for (name, v) in edits {
            s.set_property(id, &name, v);
        }
    }

    fn section_header(&mut self, ui: &mut egui::Ui, cat: &str) -> bool {
        let t = config::theme();
        let (c, m) = (&t.colors, &t.metrics);
        let (rect, resp) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), m.properties_row_height + 2.0),
            Sense::click(),
        );
        if resp.clicked() && !self.closed.remove(cat) {
            self.closed.insert(cat.to_owned());
        }
        let open = !self.closed.contains(cat);
        let painter = ui.painter_at(rect);
        let glyph = if open {
            "chevron-down"
        } else {
            "chevron-right"
        };
        icons::paint(
            &painter,
            egui::Rect::from_center_size(
                egui::pos2(rect.min.x + 8.0, rect.center().y),
                egui::Vec2::splat(12.0),
            ),
            glyph,
            rgb(c.text_dim),
        );
        painter.text(
            egui::pos2(rect.min.x + 20.0, rect.center().y),
            Align2::LEFT_CENTER,
            cat,
            FontId::proportional(m.properties_font_size),
            rgb(c.text),
        );
        open
    }

    fn row(
        &mut self,
        ui: &mut egui::Ui,
        s: &mut EditorSession,
        id: InstanceId,
        p: &Prop,
    ) -> Option<Variant> {
        let t = config::theme();
        let (c, m) = (&t.colors, &t.metrics);
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), m.properties_row_height),
            Sense::hover(),
        );
        let split = rect.min.x + rect.width() * m.properties_label_fraction;
        let color = if p.read_only {
            rgb(c.text_dim).gamma_multiply(0.7)
        } else {
            rgb(c.text_dim)
        };
        ui.painter_at(rect).text(
            egui::pos2(rect.min.x + 12.0, rect.center().y),
            Align2::LEFT_CENTER,
            &p.name,
            FontId::proportional(m.properties_font_size),
            color,
        );
        let value_rect = egui::Rect::from_min_max(egui::pos2(split, rect.min.y), rect.max);
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(value_rect), |ui| {
            ui.set_clip_rect(value_rect.intersect(ui.clip_rect()));
            ui.spacing_mut().interact_size.y = m.properties_row_height - 2.0;
            self.editor(ui, s, id, p)
        })
        .inner
    }
}
