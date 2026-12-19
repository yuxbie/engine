use egui::{Event, PointerButton, Response, Ui};
use sentez_luau::LuauRuntime;

pub fn update(ui: &Ui, resp: &Response, rt: &LuauRuntime) {
    let rect = resp.rect;
    let blocked = ui.memory(|m| m.focused().is_some_and(|id| id != resp.id));
    let (events, delta, wheel, shift, focus, pt) = ui.input(|i| {
        (
            i.events.clone(),
            i.pointer.delta(),
            i.raw_scroll_delta.y,
            i.modifiers.shift,
            i.focused,
            i.pointer.hover_pos().unwrap_or(rect.center()) - rect.min,
        )
    });
    let send = |kind: &str, key: &str, state: &str, z: f32| {
        if let Err(e) = rt.input(kind, key, state, pt.x, pt.y, z) {
            eprintln!("{e}");
        }
    };
    if blocked || !focus {
        send("Blur", "", "End", 0.);
        return;
    }
    let look = if resp.dragged_by(PointerButton::Secondary) {
        delta
    } else {
        egui::Vec2::ZERO
    };
    let _ = rt.viewport(
        rect.width(),
        rect.height(),
        look.x,
        look.y,
        if resp.hovered() { wheel } else { 0. },
    );
    let phase = |down| if down { "Begin" } else { "End" };
    let id = resp.id.with("shift");
    let old = ui.data_mut(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    if shift != old {
        send("Keyboard", "LeftShift", phase(shift), 0.);
        ui.data_mut(|d| d.insert_temp(id, shift));
    }
    for event in events {
        match event {
            Event::Key {
                key,
                pressed,
                repeat: false,
                ..
            } => send("Keyboard", &format!("{key:?}"), phase(pressed), 0.),
            Event::PointerButton {
                button, pressed, ..
            } if resp.hovered() || !pressed => {
                let kind = match button {
                    PointerButton::Primary => "MouseButton1",
                    PointerButton::Secondary => "MouseButton2",
                    _ => continue,
                };
                send(kind, "Unknown", phase(pressed), 0.);
            }
            _ => {}
        }
    }
    if resp.hovered() {
        if delta != egui::Vec2::ZERO {
            send("MouseMovement", "Unknown", "Change", 0.);
        }
        if wheel != 0. {
            send("MouseWheel", "Unknown", "Change", wheel);
        }
        if let Ok((visible, mode)) = rt.cursor() {
            if !visible {
                ui.ctx().set_cursor_icon(egui::CursorIcon::None);
            }
            if mode == "LockCenter" {
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::CursorPosition(rect.center()));
            }
        }
    }
}
