use crate::gizmo::apply::{selected_starts, write_updates};
use crate::gizmo::frame::{frame, PartXf};
use crate::gizmo::{handle_at, handles, paint, Drag, Handle, Modifiers, Tool, View};
use crate::session::EditorSession;
use egui::{CursorIcon, Painter, PointerButton, Response, Ui};

/// Interaction state of the Move / Scale / Rotate gizmos inside the viewport.
#[derive(Default)]
pub struct TransformTool {
    drag: Option<Drag>,
    serial: u64,
}

impl TransformTool {
    /// Draws and drives the gizmo; true while the pointer is over a handle or dragging one,
    /// so the viewport does not treat the click as a selection.
    pub fn show(
        &mut self,
        ui: &Ui,
        resp: &Response,
        painter: &Painter,
        view: &View,
        s: &mut EditorSession,
    ) -> bool {
        let starts = selected_starts(s);
        if s.tool == Tool::Select || starts.is_empty() {
            self.drag = None;
            return false;
        }
        let xfs: Vec<PartXf> = starts.iter().map(|p| p.xf).collect();
        let shapes = handles::build(&xfs, s.pivot, s.tool, view);
        let pointer = resp.hover_pos().or(resp.interact_pointer_pos());
        let hover: Option<Handle> = match (&self.drag, pointer) {
            (None, Some(p)) => handle_at(&shapes, p),
            _ => None,
        };

        if resp.drag_started_by(PointerButton::Primary) && self.drag.is_none() {
            let origin = ui.input(|i| i.pointer.press_origin());
            if let Some((h, at)) = origin.and_then(|p| handle_at(&shapes, p).map(|h| (h, p))) {
                self.serial += 1;
                self.drag = Drag::begin(h, s.pivot, starts, view, at);
            }
        }
        if let Some(d) = &mut self.drag {
            if let (true, Some(p)) = (
                resp.dragged_by(PointerButton::Primary),
                resp.interact_pointer_pos(),
            ) {
                let mods = ui.input(|i| Modifiers {
                    alt: i.modifiers.alt,
                    ctrl: i.modifiers.command,
                });
                let updates = d.update(view, p, mods, &s.snap);
                write_updates(s, d.handle.tool, self.serial, &updates);
            }
        }
        if resp.drag_stopped() {
            self.drag = None;
        }

        let active = self.drag.is_some();
        if active {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        } else if hover.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
        let first_tool = s.tool.handle_tools().first().copied().unwrap_or(s.tool);
        let pivot = frame(&xfs, s.pivot, first_tool).and_then(|f| view.project(f.origin));
        paint::paint(painter, view, &shapes, hover, self.drag.as_ref(), pivot);
        active || hover.is_some()
    }
}
