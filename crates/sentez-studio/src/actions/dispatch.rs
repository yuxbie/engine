use super::ActionContext;
use crate::app::StudioApp;
use crate::config;
use crate::dialogs::Dialog;
use crate::dock;
use crate::session::Tool;

impl StudioApp {
    pub fn action_context(&self) -> ActionContext {
        let s = &self.session;
        ActionContext {
            can_undo: s.history.can_undo(),
            can_redo: s.history.can_redo(),
            playing: s.is_playing(),
            has_selection: !s.selection.is_empty(),
            has_clipboard: !s.clipboard.is_empty(),
            stats_shown: self.viewport.perf.show,
            tool: s.tool,
            open_panels: config::layout()
                .iter()
                .filter(|p| dock::panel_open(&self.dock, &p.id))
                .map(|p| p.id.clone())
                .chain(self.commands.open.then(|| "command_bar".to_string()))
                .collect(),
        }
    }

    pub fn run_action(&mut self, id: &str) {
        if id.starts_with("tool.") || id.starts_with("test.") {
            self.viewport.flag = None;
        }
        let s = &mut self.session;
        match id {
            "file.import" | "file.obj" | "file.gltf" | "view.full" => {
                self.pending_action = Some(id.into())
            }
            "edit.anchor_tool" | "edit.lock_tool" => {
                s.tool = Tool::Select;
                self.viewport.flag = Some(if id == "edit.anchor_tool" {
                    sentez_types::names::Anchored
                } else {
                    sentez_types::names::Locked
                });
            }
            "model.color" | "model.material" => self.appearance = Some(id.to_owned()),
            "edit.all" | "edit.format" | "model.weld" | "model.rope" | "model.attachment"
            | "model.align_x" | "model.align_y" | "model.align_z" => super::model::apply(s, id),
            "view.in" => self.viewport.camera.dolly(1.),
            "view.out" => self.viewport.camera.dolly(-1.),
            "view.grid" => self.viewport.grid = !self.viewport.grid,
            cmd if cmd.starts_with("grid.") => {
                if let Ok(step) = cmd[5..].parse::<f32>() {
                    s.snap.move_step = step;
                    s.snap.move_on = true;
                    self.viewport.grid = true;
                }
            }
            "file.as_project" => self.picker.begin("file.save_as", s),
            "file.new" | "file.open_folder" | "file.recent" | "file.close" => {
                self.picker.begin(id, s)
            }
            "file.save_as"
                if s.path
                    .as_ref()
                    .and_then(|p| p.parent())
                    .is_some_and(|p| p.join("project.sentez").is_file()) =>
            {
                self.picker.begin(id, s)
            }
            "file.shortcuts" => self.bindings.open(),
            "window.command_bar" => self.commands.open = !self.commands.open,
            "file.open" => self.picker.begin(id, s),
            "file.save" => match s.path.clone() {
                Some(p) => s.save_to(p),
                None => self.dialog = Some(Dialog::save_as("MyGame.snplace".into())),
            },
            "file.save_as" => {
                let current = s.path.as_ref().map(|p| p.display().to_string());
                self.dialog = Some(Dialog::save_as(
                    current.unwrap_or_else(|| "MyGame.snplace".into()),
                ));
            }
            "file.export" => self.export(),
            "file.exit" => self.quit = true,
            "edit.undo" => s.undo(),
            "edit.redo" => s.redo(),
            "edit.cut" => s.cut_selection(),
            "edit.copy" => s.copy_selection(),
            "edit.paste" => s.paste(false),
            "edit.paste_into" => s.paste(true),
            "edit.group" => s.group_selection(sentez_types::names::Model),
            "edit.group_folder" => s.group_selection(sentez_types::names::Folder),
            "edit.ungroup" => s.ungroup_selection(),
            "edit.duplicate" => s.duplicate_selection(),
            "edit.delete" => s.delete_selection(),
            "edit.anchor" => s.toggle_flag_on_selection(sentez_types::names::Anchored),
            "edit.lock" => s.toggle_flag_on_selection(sentez_types::names::Locked),
            "view.focus" => s.focus_request = true,
            "view.stats" => self.viewport.perf.show = !self.viewport.perf.show,
            "test.play" => s.play(),
            "test.run" => s.start(sentez_luau::RunMode::Server),
            "test.pause" => {
                if let Some(play) = &mut s.play {
                    play.paused = !play.paused;
                    let paused = play.paused;
                    if paused && play.runtime.mode() == sentez_luau::RunMode::Play {
                        let _ = play.runtime.input("Blur", "", "End", 0., 0., 0.);
                    }
                    s.info(if paused { "Paused" } else { "Resumed" });
                }
            }
            "test.stop" => s.stop(),
            "file.settings" => self.open_settings(),
            "help.about" => self.dialog = Some(Dialog::about()),
            "tool.select" => s.tool = Tool::Select,
            "tool.move" => s.tool = Tool::Move,
            "tool.scale" => s.tool = Tool::Scale,
            "tool.rotate" => s.tool = Tool::Rotate,
            "tool.transform" => s.tool = Tool::Transform,
            "window.reset_layout" => self.dock = dock::default_state(),
            "window.save_layout" => match dock::documents::serialize(&self.dock, s) {
                Some(text) => match dock::persist::save(&text) {
                    Ok(()) => {
                        self.layout_saver.remember(&self.dock, s);
                        s.info("Layout saved");
                    }
                    Err(e) => s.error(format!("Could not save the layout: {e}")),
                },
                None => s.error("Could not save the layout"),
            },
            "window.restore_layout" => match dock::documents::load(s) {
                Some(state) => self.dock = state,
                None => s.error("There is no saved layout to restore"),
            },
            other => {
                if let Some(class) = other.strip_prefix("insert.") {
                    s.insert(class);
                } else if let Some(panel) = other
                    .strip_prefix("window.")
                    .filter(|p| config::layout().iter().any(|l| l.id == *p))
                {
                    dock::toggle_panel(&mut self.dock, panel);
                } else {
                    s.error(format!("Unknown action: {other}"));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_luau::LogKind;

    fn enabled_action_ids() -> Vec<String> {
        let mut ids: Vec<String> = config::menus()
            .leaves()
            .into_iter()
            .filter(|i| !i.disabled)
            .filter_map(|i| i.action.clone())
            .collect();
        for tab in &config::ribbon().tab {
            ids.extend(
                tab.item
                    .iter()
                    .filter(|i| !i.disabled)
                    .filter_map(|i| i.action.clone()),
            );
        }
        ids.extend(
            config::ribbon()
                .top_row
                .run_types
                .iter()
                .filter(|r| !r.disabled)
                .map(|r| r.action.clone()),
        );
        ids
    }

    #[test]
    fn every_enabled_action_in_data_is_handled() {
        for id in enabled_action_ids() {
            let mut app = StudioApp::new(None);
            app.run_action(&id);
            let unknown = app
                .session
                .log
                .lines()
                .iter()
                .any(|l| l.kind == LogKind::Error && l.text.starts_with("Unknown action"));
            assert!(!unknown, "{id} is enabled in data but has no handler");
        }
    }
}
#[test]
fn server_pause_and_player_containers() {
    let mut a = StudioApp::new(None);
    a.run_action("test.run");
    let rt = &a.session.play.as_ref().unwrap().runtime;
    rt.run_source("assert(not game:GetService('RunService'):IsClient()); assert(not game:GetService('Players').LocalPlayer)","server",None).unwrap();
    let start = rt.time();
    a.run_action("test.pause");
    a.session.tick(0.02);
    assert_eq!(a.session.play.as_ref().unwrap().runtime.time(), start);
    a.run_action("test.pause");
    a.session.tick(0.02);
    assert!(a.session.play.as_ref().unwrap().runtime.time() > start);
    a.run_action("test.stop");
    a.run_action("test.play");
    a.session
        .play
        .as_ref()
        .unwrap()
        .runtime
        .run_source(
            "local p=game:GetService('Players').LocalPlayer;assert(p.PlayerGui and p.Backpack)",
            "client",
            None,
        )
        .unwrap();
    a.run_action("test.stop");
}
