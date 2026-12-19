use egui::{
    viewport::CursorGrab, Context, PointerButton as Button, Pos2, Response, ViewportCommand as Cmd,
};

#[derive(Default)]
pub struct Capture {
    origin: Option<Pos2>,
    button: Option<Button>,
    confined: bool,
    visited: bool,
    cancelled: bool,
}

impl Capture {
    pub fn begin_frame(&mut self) {
        self.visited = false;
    }
    pub fn end_frame(&mut self, ctx: &Context) {
        if !self.visited {
            self.release(ctx);
        }
    }
    fn release(&mut self, ctx: &Context) {
        if let Some(point) = self.origin.take() {
            self.button = None;
            ctx.send_viewport_cmd(Cmd::CursorGrab(CursorGrab::None));
            if ctx.input(|i| i.focused) {
                ctx.send_viewport_cmd(Cmd::CursorPosition(point));
            }
            ctx.send_viewport_cmd(Cmd::CursorVisible(true));
            ctx.set_cursor_icon(egui::CursorIcon::Default);
        }
    }
    fn transition(&mut self, ctx: &Context, at: Option<Pos2>, wanted: bool) {
        if !wanted || !ctx.input(|i| i.focused) {
            self.release(ctx);
            return;
        }
        if self.origin.is_none() {
            let Some(point) = at else {
                return;
            };
            self.origin = Some(point);
            self.confined = cfg!(target_os = "windows")
                || (cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_none());
            ctx.send_viewport_cmd(Cmd::CursorGrab(if self.confined {
                CursorGrab::Confined
            } else {
                CursorGrab::Locked
            }));
        }
        ctx.set_cursor_icon(egui::CursorIcon::None);
        ctx.send_viewport_cmd(Cmd::CursorVisible(false));
    }
    pub fn update(&mut self, resp: &Response, play: Option<&str>) -> Option<Button> {
        let ctx = &resp.ctx;
        self.visited = true;
        let (focused, escape, at, press, held) = ctx.input(|i| {
            let press = [Button::Secondary, Button::Middle]
                .into_iter()
                .find(|&b| i.pointer.button_pressed(b) && i.pointer.button_down(b));
            (
                i.focused,
                i.key_pressed(sentez_render::ui_data::CAPTURE_CANCEL),
                i.pointer.latest_pos(),
                press,
                self.button.is_some_and(|b| i.pointer.button_down(b)),
            )
        });
        let blocked = !focused
            || ctx.memory(|m| m.focused().is_some_and(|id| id != resp.id) || m.any_popup_open());
        if escape {
            self.cancelled = true;
        }
        if press.is_some() || play.is_none() {
            self.cancelled = false;
        }
        if blocked || escape || self.cancelled {
            self.release(ctx);
            return None;
        }
        if !held {
            self.button = None;
        }
        let over = resp.hovered() || resp.is_pointer_button_down_on();
        if over && press.is_some() {
            self.button = press;
        }
        let locked = matches!(play, Some("LockCenter" | "LockCurrentPosition"));
        let wanted = self.button.is_some() || (locked && (over || self.origin.is_some()));
        let start = if press.is_some() {
            ctx.input(|i| i.pointer.press_origin()).or(at)
        } else {
            at
        };
        self.transition(ctx, start, wanted);
        let origin = self.origin?;
        let anchor = if play == Some("LockCenter") {
            resp.rect.center()
        } else {
            origin
        };
        if self.confined && at.is_some_and(|p| p.distance_sq(anchor) > 0.25) {
            ctx.send_viewport_cmd(Cmd::CursorPosition(anchor));
        }
        self.button
    }
    pub fn active(&self) -> bool {
        self.origin.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capture_restores_original_position_only_once() {
        let ctx = Context::default();
        let mut state = Capture::default();
        let start = egui::pos2(22., 33.);
        let out = ctx.run(
            egui::RawInput {
                focused: true,
                ..Default::default()
            },
            |ctx| {
                state.transition(ctx, Some(start), true);
                state.transition(ctx, Some(Pos2::ZERO), true);
                assert_eq!(state.origin, Some(start));
                state.transition(ctx, None, false);
                state.release(ctx);
            },
        );
        assert!(!state.active());
        assert_eq!(
            out.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .filter(|c| matches!(c,Cmd::CursorPosition(p) if *p==start))
                .count(),
            1
        );
    }
    #[test]
    fn blur_or_missing_panel_releases() {
        let ctx = Context::default();
        let mut state = Capture::default();
        for focused in [true, false] {
            let _ = ctx.run(
                egui::RawInput {
                    focused,
                    ..Default::default()
                },
                |ctx| {
                    state.transition(ctx, Some(Pos2::ZERO), true);
                    assert_eq!(state.active(), focused);
                },
            );
        }
        let _ = ctx.run(
            egui::RawInput {
                focused: true,
                ..Default::default()
            },
            |ctx| {
                state.transition(ctx, Some(Pos2::ZERO), true);
                state.begin_frame();
                state.end_frame(ctx);
                assert!(!state.active());
            },
        );
    }
}
