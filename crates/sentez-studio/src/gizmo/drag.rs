use super::frame::{frame, Frame, PartXf};
use super::handles::Handle;
use super::settings::{Pivot, Snap, Tool};
use super::view::View;
use crate::config;
use egui::Pos2;
use sentez_types::glam::{Mat3, Vec3};
use sentez_types::InstanceId;

/// A part captured when the drag began; every update is computed from this, never accumulated.
#[derive(Clone, Copy, Debug)]
pub struct Start {
    pub id: InstanceId,
    pub xf: PartXf,
}

#[derive(Clone, Copy, Debug)]
pub struct Update {
    pub id: InstanceId,
    pub position: Vec3,
    pub rotation: Mat3,
    pub size: Vec3,
}

/// Alt scales every axis together, Ctrl scales about the centre.
#[derive(Clone, Copy, Default, Debug)]
pub struct Modifiers {
    pub alt: bool,
    pub ctrl: bool,
}

pub struct Drag {
    pub handle: Handle,
    pub frame: Frame,
    pub(crate) parts: Vec<Start>,
    start_param: f32,
    center_px: Pos2,
    last_angle: f32,
    turned: f32,
    facing: f32,
    /// Applied studs or degrees, for the on-screen readout.
    pub amount: f32,
}

/// Parameter along the line `origin + t * dir` closest to `ray`.
fn axis_param(ray_origin: Vec3, ray_dir: Vec3, origin: Vec3, dir: Vec3) -> Option<f32> {
    let w0 = ray_origin - origin;
    let b = ray_dir.dot(dir);
    let d = ray_dir.dot(w0);
    let e = dir.dot(w0);
    let denom = 1.0 - b * b;
    (denom.abs() > 1e-5).then(|| (e - b * d) / denom)
}

fn screen_angle(from: Pos2, to: Pos2) -> f32 {
    let d = to - from;
    d.y.atan2(d.x)
}

fn wrap(angle: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    (angle + std::f32::consts::PI).rem_euclid(tau) - std::f32::consts::PI
}

impl Drag {
    pub fn begin(
        handle: Handle,
        pivot: Pivot,
        parts: Vec<Start>,
        view: &View,
        at: Pos2,
    ) -> Option<Drag> {
        let xfs: Vec<PartXf> = parts.iter().map(|s| s.xf).collect();
        let frame = frame(&xfs, pivot, handle.tool)?;
        let dir = frame.axes.col(handle.axis);
        let ray = view.ray(at);
        let center_px = view.project(frame.origin)?;
        let start_param = match handle.tool {
            Tool::Move | Tool::Scale => axis_param(ray.origin, ray.dir, frame.origin, dir)?,
            _ => 0.0,
        };
        let facing = if dir.dot(view.camera.forward()) < 0.0 {
            -1.0
        } else {
            1.0
        };
        Some(Drag {
            handle,
            frame,
            parts,
            start_param,
            center_px,
            last_angle: screen_angle(center_px, at),
            turned: 0.0,
            facing,
            amount: 0.0,
        })
    }

    pub fn update(&mut self, view: &View, at: Pos2, mods: Modifiers, snap: &Snap) -> Vec<Update> {
        match self.handle.tool {
            Tool::Move => self.moved(view, at, snap),
            Tool::Scale => self.scaled(view, at, mods, snap),
            Tool::Rotate => self.rotated(at, snap),
            Tool::Select | Tool::Transform => Vec::new(),
        }
    }

    fn param(&self, view: &View, at: Pos2) -> Option<f32> {
        let ray = view.ray(at);
        let dir = self.frame.axes.col(self.handle.axis);
        axis_param(ray.origin, ray.dir, self.frame.origin, dir)
    }

    fn moved(&mut self, view: &View, at: Pos2, snap: &Snap) -> Vec<Update> {
        let Some(t) = self.param(view, at) else {
            return self.unchanged();
        };
        let d = snap.translation(t - self.start_param);
        self.amount = d;
        let offset = self.frame.axes.col(self.handle.axis) * d;
        self.parts
            .iter()
            .map(|s| Update {
                id: s.id,
                position: s.xf.position + offset,
                rotation: s.xf.rotation,
                size: s.xf.size,
            })
            .collect()
    }

    fn scaled(&mut self, view: &View, at: Pos2, mods: Modifiers, snap: &Snap) -> Vec<Update> {
        let Some(t) = self.param(view, at) else {
            return self.unchanged();
        };
        let axis = self.handle.axis;
        let dir = self.frame.axes.col(axis);
        let extent = (self.frame.half[axis] * 2.0).max(1e-4);
        let grow = snap.scaling((t - self.start_param) * self.handle.sign);
        let grow = grow.max(config::gizmo().scale.min_size - extent);
        self.amount = grow;
        // Both faces move when scaling about the centre.
        let factor = if mods.ctrl {
            (extent + grow * 2.0) / extent
        } else {
            (extent + grow) / extent
        }
        .max(1e-3);
        let anchor = if mods.ctrl {
            self.frame.origin
        } else {
            self.frame.origin - dir * self.handle.sign * self.frame.half[axis]
        };
        let min = config::gizmo().scale.min_size;
        self.parts
            .iter()
            .map(|s| {
                let rel = s.xf.position - anchor;
                let position = if mods.alt {
                    anchor + rel * factor
                } else {
                    s.xf.position + dir * (rel.dot(dir) * (factor - 1.0))
                };
                let mut size = s.xf.size;
                if mods.alt {
                    size *= factor;
                } else {
                    let comp = dominant_component(s.xf.rotation, dir);
                    size[comp] *= factor;
                }
                Update {
                    id: s.id,
                    position,
                    rotation: s.xf.rotation,
                    size: size.max(Vec3::splat(min)),
                }
            })
            .collect()
    }

    fn rotated(&mut self, at: Pos2, snap: &Snap) -> Vec<Update> {
        let angle = screen_angle(self.center_px, at);
        self.turned += wrap(angle - self.last_angle);
        self.last_angle = angle;
        let degrees = snap.rotation((self.turned * self.facing).to_degrees());
        self.amount = degrees;
        let r = Mat3::from_axis_angle(self.frame.axes.col(self.handle.axis), degrees.to_radians());
        self.parts
            .iter()
            .map(|s| Update {
                id: s.id,
                position: self.frame.origin + r * (s.xf.position - self.frame.origin),
                rotation: r * s.xf.rotation,
                size: s.xf.size,
            })
            .collect()
    }

    fn unchanged(&self) -> Vec<Update> {
        self.parts
            .iter()
            .map(|s| Update {
                id: s.id,
                position: s.xf.position,
                rotation: s.xf.rotation,
                size: s.xf.size,
            })
            .collect()
    }
}

/// Which of a part's own axes `dir` is most aligned with: that size component scales.
fn dominant_component(rotation: Mat3, dir: Vec3) -> usize {
    (0..3)
        .max_by(|&a, &b| {
            rotation
                .col(a)
                .dot(dir)
                .abs()
                .total_cmp(&rotation.col(b).dot(dir).abs())
        })
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, Rect};
    use sentez_render::camera::Camera;

    fn camera() -> Camera {
        Camera {
            eye: Vec3::new(0.0, 0.0, 30.0),
            yaw: 0.0,
            pitch: 0.0,
            ..Camera::default()
        }
    }

    fn start() -> Start {
        Start {
            id: InstanceId(0),
            xf: PartXf {
                position: Vec3::ZERO,
                rotation: Mat3::IDENTITY,
                size: Vec3::splat(4.0),
            },
        }
    }

    fn view(cam: &Camera) -> View<'_> {
        View {
            camera: cam,
            rect: Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(800.0, 600.0)),
        }
    }

    fn handle(tool: Tool, axis: usize, sign: f32) -> Handle {
        Handle { tool, axis, sign }
    }

    fn no_snap() -> Snap {
        Snap {
            move_on: false,
            rotate_on: false,
            ..Snap::default()
        }
    }

    #[test]
    fn moving_along_x_follows_the_pointer_in_studs() {
        let cam = camera();
        let v = view(&cam);
        let o = v.project(Vec3::ZERO).unwrap();
        let tip = v.project(Vec3::new(5.0, 0.0, 0.0)).unwrap();
        let mut d = Drag::begin(
            handle(Tool::Move, 0, 1.0),
            Pivot::World,
            vec![start()],
            &v,
            o,
        )
        .unwrap();
        let out = d.update(&v, tip, Modifiers::default(), &no_snap());
        assert!((out[0].position.x - 5.0).abs() < 0.05, "{:?}", out[0]);
        assert!(out[0].position.y.abs() < 1e-3);
    }

    #[test]
    fn move_snaps_to_the_step() {
        let cam = camera();
        let v = view(&cam);
        let o = v.project(Vec3::ZERO).unwrap();
        let to = v.project(Vec3::new(2.4, 0.0, 0.0)).unwrap();
        let snap = Snap {
            move_on: true,
            move_step: 1.0,
            ..Snap::default()
        };
        let mut d = Drag::begin(
            handle(Tool::Move, 0, 1.0),
            Pivot::World,
            vec![start()],
            &v,
            o,
        )
        .unwrap();
        let out = d.update(&v, to, Modifiers::default(), &snap);
        assert_eq!(out[0].position.x, 2.0);
        assert_eq!(d.amount, 2.0);
    }

    #[test]
    fn scaling_the_positive_face_keeps_the_negative_face_fixed() {
        let cam = camera();
        let v = view(&cam);
        let from = v.project(Vec3::new(2.0, 0.0, 0.0)).unwrap();
        let to = v.project(Vec3::new(4.0, 0.0, 0.0)).unwrap();
        let mut d = Drag::begin(
            handle(Tool::Scale, 0, 1.0),
            Pivot::World,
            vec![start()],
            &v,
            from,
        )
        .unwrap();
        let out = d.update(&v, to, Modifiers::default(), &no_snap());
        assert!((out[0].size.x - 6.0).abs() < 0.1, "{:?}", out[0]);
        assert!((out[0].position.x - 1.0).abs() < 0.05);
        assert_eq!(out[0].size.y, 4.0);
    }

    #[test]
    fn ctrl_scales_about_the_centre_and_alt_scales_every_axis() {
        let cam = camera();
        let v = view(&cam);
        let from = v.project(Vec3::new(2.0, 0.0, 0.0)).unwrap();
        let to = v.project(Vec3::new(3.0, 0.0, 0.0)).unwrap();
        let mut d = Drag::begin(
            handle(Tool::Scale, 0, 1.0),
            Pivot::World,
            vec![start()],
            &v,
            from,
        )
        .unwrap();
        let centred = d.update(
            &v,
            to,
            Modifiers {
                ctrl: true,
                alt: false,
            },
            &no_snap(),
        );
        assert!(centred[0].position.x.abs() < 1e-3);
        assert!((centred[0].size.x - 6.0).abs() < 0.1);
        let uniform = d.update(
            &v,
            to,
            Modifiers {
                alt: true,
                ctrl: true,
            },
            &no_snap(),
        );
        assert!((uniform[0].size.y - uniform[0].size.x).abs() < 1e-3);
    }

    #[test]
    fn scaling_never_goes_below_the_minimum_size() {
        let cam = camera();
        let v = view(&cam);
        let from = v.project(Vec3::new(2.0, 0.0, 0.0)).unwrap();
        let to = v.project(Vec3::new(-20.0, 0.0, 0.0)).unwrap();
        let mut d = Drag::begin(
            handle(Tool::Scale, 0, 1.0),
            Pivot::World,
            vec![start()],
            &v,
            from,
        )
        .unwrap();
        let out = d.update(&v, to, Modifiers::default(), &no_snap());
        assert!(out[0].size.x >= config::gizmo().scale.min_size - 1e-6);
    }

    #[test]
    fn rotating_a_quarter_turn_snaps_and_turns_the_part() {
        let cam = camera();
        let v = view(&cam);
        let c = v.project(Vec3::ZERO).unwrap();
        let mut d = Drag::begin(
            handle(Tool::Rotate, 1, 1.0),
            Pivot::World,
            vec![start()],
            &v,
            c + egui::vec2(80.0, 0.0),
        )
        .unwrap();
        let snap = Snap {
            rotate_on: true,
            rotate_step: 45.0,
            ..Snap::default()
        };
        d.update(&v, c + egui::vec2(60.0, 60.0), Modifiers::default(), &snap);
        let out = d.update(&v, c + egui::vec2(0.0, 80.0), Modifiers::default(), &snap);
        assert_eq!(d.amount.abs(), 90.0);
        let turned = out[0].rotation * Vec3::X;
        assert!(turned.x.abs() < 1e-4 && (turned.z.abs() - 1.0).abs() < 1e-4);
    }
}
