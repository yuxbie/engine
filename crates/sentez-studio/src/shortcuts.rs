use crate::{actions::shortcuts::parse_shortcut, config, settings::RenderSettings};
use std::collections::BTreeMap;
pub type Keys = BTreeMap<String, String>;
fn defaults() -> Keys {
    let mut m = Keys::new();
    for i in config::menus().leaves() {
        if !i.disabled {
            if let Some(id) = &i.action {
                m.insert(id.clone(), i.shortcut.clone().unwrap_or_default());
            }
        }
    }
    for e in config::extra_shortcuts() {
        m.insert(e.action.clone(), e.keys.clone());
    }
    m
}
fn validate(keys: &Keys) -> Result<(), String> {
    let mut seen = vec![];
    for (id, key) in keys {
        if key.trim().is_empty() {
            continue;
        }
        let Some(k) = parse_shortcut(key) else {
            return Err(format!("Invalid shortcut: {id}"));
        };
        if let Some((_, other)) = seen.iter().find(|(s, _)| *s == k) {
            return Err(format!("Conflict: {other} / {id}"));
        }
        seen.push((k, id));
    }
    Ok(())
}
pub struct Editor {
    pub keys: std::sync::Arc<Keys>,
    draft: Option<Keys>,
    search: String,
    error: String,
}
impl Editor {
    pub fn load() -> Self {
        let mut keys = defaults();
        if let Some(saved) = RenderSettings::path()
            .and_then(|p| std::fs::read_to_string(p.with_file_name("shortcuts.json")).ok())
            .and_then(|v| serde_json::from_str::<Keys>(&v).ok())
        {
            for (id, v) in saved {
                if let Some(k) = keys.get_mut(&id) {
                    *k = v
                }
            }
        }
        Self {
            keys: keys.into(),
            draft: None,
            search: String::new(),
            error: String::new(),
        }
    }
    pub fn is_open(&self) -> bool {
        self.draft.is_some()
    }
    pub fn cancel(&mut self) {
        self.draft = None;
    }
    pub fn open(&mut self) {
        self.draft = Some((*self.keys).clone());
        self.error.clear()
    }
    pub fn show(&mut self, ctx: &egui::Context) {
        let Some(draft) = &mut self.draft else { return };
        let mut close = false;
        let mut visible = true;
        egui::Window::new("Keyboard and Mouse")
            .open(&mut visible)
            .collapsible(false)
            .default_pos(
                ctx.screen_rect().center()
                    - egui::Vec2::from(crate::config::theme().metrics.float_size) / 2.,
            )
            .constrain_to(ctx.screen_rect())
            .show(ctx, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .hint_text("Search actions or shortcuts"),
                );
                egui::ScrollArea::vertical()
                    .max_height(340.)
                    .show(ui, |ui| {
                        for (id, k) in draft.iter_mut() {
                            if !format!("{id} {k}")
                                .to_lowercase()
                                .contains(&self.search.to_lowercase())
                            {
                                continue;
                            }
                            ui.push_id(id, |ui| {
                                ui.horizontal(|ui| {
                                    ui.add_sized([180., 22.], egui::Label::new(id));
                                    ui.add(egui::TextEdit::singleline(k).desired_width(115.));
                                    if ui.button("Clear").clicked() {
                                        k.clear()
                                    }
                                });
                            });
                        }
                    });
                ui.label(&self.error);
                ui.horizontal(|ui| {
                    if ui.button("Reset all").clicked() {
                        *draft = defaults()
                    }
                    if ui.button("Apply").clicked() {
                        match validate(draft).and_then(|()| save(draft).map_err(|e| e.to_string()))
                        {
                            Ok(()) => {
                                self.keys = draft.clone().into();
                                close = true
                            }
                            Err(e) => self.error = e,
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        close = true
                    }
                });
            });
        if close || !visible {
            self.draft = None
        }
    }
}
fn save(keys: &Keys) -> std::io::Result<()> {
    let p = RenderSettings::path()
        .ok_or_else(|| std::io::Error::other("No configuration directory"))?
        .with_file_name("shortcuts.json");
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?
    }
    std::fs::write(p, serde_json::to_vec_pretty(keys)?)
}
#[test]
fn detect_duplicate_and_unbind() {
    let mut k = Keys::from([("a".into(), "Ctrl+S".into()), ("b".into(), "Cmd+S".into())]);
    assert!(validate(&k).is_err());
    k.get_mut("b").unwrap().clear();
    assert!(validate(&k).is_ok());
    assert!(validate(&defaults()).is_ok());
}
