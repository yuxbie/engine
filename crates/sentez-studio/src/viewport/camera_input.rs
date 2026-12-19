use crate::session::EditorSession;
use egui::{Context, CursorGrab, PointerButton as B, Pos2, Response, Ui, ViewportCommand as Cmd};
use sentez_render::{style, Camera, Scene};
use sentez_types::{
    glam::{Vec2, Vec3},
    Variant,
};

#[derive(Default)]
pub struct Controls {
    grab: Option<Grab>,
    velocity: Vec3,
    remaining: Vec3,
    pub seen: bool,
}
struct Grab {
    start: Pos2,
    anchor: Pos2,
    mode: CursorGrab,
    button: Option<B>,
}
impl Controls {
    pub fn release(&mut self, ctx: &Context) {
        if let Some(g) = self.grab.take() {
            ctx.send_viewport_cmd(Cmd::CursorGrab(CursorGrab::None));
            ctx.send_viewport_cmd(Cmd::CursorPosition(g.start));
            ctx.send_viewport_cmd(Cmd::CursorVisible(true));
        }
    }
    fn capture(
        &mut self,
        ctx: &Context,
        focused: bool,
        request: Option<(Pos2, Pos2, Option<B>)>,
        pos: Option<Pos2>,
    ) {
        let Some((start, anchor, button)) = request.filter(|_| focused) else {
            self.release(ctx);
            return;
        };
        if self
            .grab
            .as_ref()
            .is_some_and(|g| g.button != button || g.anchor != anchor)
        {
            self.release(ctx);
        }
        let g = self.grab.get_or_insert_with(|| {
            ctx.send_viewport_cmd(Cmd::CursorVisible(false));
            if start != anchor {
                ctx.send_viewport_cmd(Cmd::CursorPosition(anchor));
            }
            ctx.send_viewport_cmd(Cmd::CursorGrab(CursorGrab::Locked));
            Grab {
                start,
                anchor,
                mode: CursorGrab::Locked,
                button,
            }
        });
        if pos.is_some_and(|p| p.distance(g.anchor) * ctx.pixels_per_point() > 1.0) {
            if g.mode == CursorGrab::Locked {
                g.mode = CursorGrab::Confined;
                ctx.send_viewport_cmd(Cmd::CursorGrab(g.mode));
            }
            ctx.send_viewport_cmd(Cmd::CursorPosition(g.anchor));
        }
        ctx.set_cursor_icon(egui::CursorIcon::None);
        ctx.request_repaint();
    }
    pub fn pointer(
        &mut self,
        ui: &Ui,
        resp: &Response,
        s: &EditorSession,
        game: bool,
    ) -> (egui::Vec2, bool) {
        self.seen = true;
        let cfg = &style().camera;
        let lock = if game && s.play.as_ref().is_some_and(|p| !p.paused) {
            let dm = s.dm.borrow();
            match dm
                .find_service(&cfg.input_service)
                .and_then(|id| dm.property(id, &cfg.behavior))
            {
                Some(Variant::Enum(e)) => Some(e.value),
                _ => None,
            }
        } else {
            None
        };
        let (focused, pos, delta, press, held, shift) = ui.input(|i| {
            let p = &i.pointer;
            let press = i.events.iter().find_map(|e| match e {
                egui::Event::PointerButton {
                    pos,
                    button: B::Secondary | B::Middle,
                    pressed: true,
                    ..
                } if resp.rect.contains(*pos) => Some((
                    *pos,
                    if p.middle_down() {
                        B::Middle
                    } else {
                        B::Secondary
                    },
                )),
                _ => None,
            });
            (
                i.focused && !i.viewport().close_requested(),
                p.latest_pos(),
                p.motion().unwrap_or_else(|| p.delta()),
                press,
                self.grab
                    .as_ref()
                    .and_then(|g| g.button)
                    .is_some_and(|b| p.button_down(b)),
                i.modifiers.shift,
            )
        });
        let request = if lock == Some(cfg.lock_center) || lock == Some(cfg.lock_current) {
            let start = self
                .grab
                .as_ref()
                .map(|g| g.start)
                .or(pos)
                .unwrap_or(resp.rect.center());
            Some((
                start,
                if lock == Some(cfg.lock_center) {
                    resp.rect.center()
                } else {
                    start
                },
                None,
            ))
        } else if held {
            self.grab.as_ref().map(|g| (g.start, g.anchor, g.button))
        } else {
            press
                .filter(|(_, b)| {
                    ui.input(|i| i.pointer.button_down(*b)) && ui.rect_contains_pointer(resp.rect)
                })
                .map(|(p, b)| (p, p, Some(b)))
        };
        self.capture(ui.ctx(), focused, request, pos);
        match &self.grab {
            Some(g) => (delta, !game && (shift || g.button == Some(B::Middle))),
            None => Default::default(),
        }
    }
    fn integrate(&mut self, cam: &mut Camera, target: Vec3, dt: f32) -> bool {
        let c = &style().camera;
        let dt = dt.clamp(0., c.max_dt);
        let rate = if target == Vec3::ZERO {
            c.damping
        } else {
            c.acceleration
        };
        let diff = self.velocity - target;
        let decay = (-rate * dt).exp();
        cam.eye += target * dt + diff * ((1. - decay) / rate);
        self.velocity = target + diff * decay;
        let offset = self.remaining * (1. - (-c.transition * dt).exp());
        cam.eye += offset;
        self.remaining -= offset;
        if self.remaining.length() < c.settle {
            cam.eye += self.remaining;
            self.remaining = Vec3::ZERO;
        }
        if self.velocity.length() < c.settle {
            self.velocity = Vec3::ZERO;
        }
        self.velocity != Vec3::ZERO || self.remaining != Vec3::ZERO
    }
    pub fn update(
        &mut self,
        ui: &Ui,
        resp: &Response,
        cam: &mut Camera,
        s: &mut EditorSession,
        scene: &Scene,
        (d, pan): (egui::Vec2, bool),
    ) {
        let c = &style().camera;
        let size = Vec2::new(resp.rect.width(), resp.rect.height()).max(Vec2::ONE);
        if d != egui::Vec2::ZERO {
            self.remaining = Vec3::ZERO;
            if pan {
                cam.eye +=
                    (cam.right().cross(cam.forward()) * d.y - cam.right() * d.x) * c.pan_speed;
            } else {
                cam.look(d.x, d.y);
            }
        }
        let active = (resp.hovered() || self.grab.is_some()) && !ui.ctx().wants_keyboard_input();
        let (target, dt, focus) = ui.input(|i| {
            let ax = |p, n| (i.key_down(p) as i32 - i.key_down(n) as i32) as f32;
            use egui::Key::*;
            let mut v = Vec3::ZERO;
            if active && i.focused {
                v = (cam.right() * ax(D, A) + Vec3::Y * ax(E, Q) + cam.forward() * ax(W, S))
                    .normalize_or_zero()
                    * c.move_speed;
                if i.modifiers.shift && !pan {
                    v *= c.fast_multiplier;
                }
            }
            if resp.hovered() && i.raw_scroll_delta.y != 0. {
                let p = i.pointer.hover_pos().unwrap_or(resp.rect.center()) - resp.rect.min;
                self.remaining += cam.ray(Vec2::new(p.x, p.y), size).dir
                    * i.raw_scroll_delta.y
                    * c.scroll_zoom
                    * c.zoom_scale;
            }
            (v, i.unstable_dt, active && i.key_pressed(F))
        });
        if std::mem::take(&mut s.focus_request) || focus {
            let dm = s.dm.borrow();
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = -lo;
            for p in scene.parts.iter().filter(|p| {
                p.transparency < 1.
                    && s.selection
                        .iter()
                        .any(|id| p.id == *id || dm.is_descendant_of(p.id, *id))
            }) {
                let r = p.cframe.rotation;
                let h = p.size.to_glam() * 0.5;
                let ext = r.x_axis.abs() * h.x + r.y_axis.abs() * h.y + r.z_axis.abs() * h.z;
                let center = p.cframe.position.to_glam();
                lo = lo.min(center - ext);
                hi = hi.max(center + ext);
            }
            if lo.is_finite() {
                let angle =
                    ((cam.fov_degrees.to_radians() * 0.5).tan() * (size.x / size.y).min(1.)).atan();
                self.velocity = Vec3::ZERO;
                self.remaining = (lo + hi) * 0.5
                    - cam.forward() * ((hi - lo).length() * 0.5 * c.margin / angle.sin() + c.near)
                    - cam.eye;
            }
        }
        if self.integrate(cam, target, dt) {
            ui.ctx().request_repaint();
        }
        s.insert_point = cam.eye + cam.forward() * c.insert_distance;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn integration() {
        fn run(times: &[f32]) -> Camera {
            let mut c = Camera::default();
            let mut ctl = Controls {
                remaining: Vec3::Z,
                ..Default::default()
            };
            for &dt in times {
                c.look(100. * dt, 10. * dt);
                ctl.integrate(&mut c, Vec3::X * 20., dt);
            }
            c
        }
        let a = run(&[0.02; 10]);
        let b = run(&[0.01, 0.03].repeat(5));
        assert!(a.eye.distance(b.eye) < 0.0001 && (a.yaw - b.yaw).abs() < 0.0001);
        assert_eq!(run(&[10.]).eye, run(&[style().camera.max_dt]).eye);
    }
    #[test]
    fn lifecycle() {
        let mut c = Controls::default();
        let ctx = Context::default();
        let p = Pos2::ZERO;
        let req = Some((p, p, Some(B::Secondary)));
        for lost in [false, true] {
            c.capture(&ctx, true, req, Some(p));
            assert_eq!(c.grab.as_ref().unwrap().mode, CursorGrab::Locked);
            c.capture(&ctx, true, req, Some(egui::pos2(5., 5.)));
            assert_eq!(c.grab.as_ref().unwrap().mode, CursorGrab::Confined);
            c.capture(&ctx, !lost, if lost { req } else { None }, None);
            assert!(c.grab.is_none());
        }
    }
}
