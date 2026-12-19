use super::frame::{frame, Frame, PartXf};
use super::settings::{Pivot, Tool};
use super::view::View;
use crate::config;
use egui::Pos2;
use sentez_types::glam::Vec3;

/// One grabbable piece of a gizmo: a tool, an axis (0..3) and the end of the axis (±1).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Handle {
    pub tool: Tool,
    pub axis: usize,
    pub sign: f32,
}

/// Screen-space polyline of a handle: two points for arrows, a ring outline for rotation.
pub struct HandleShape {
    pub handle: Handle,
    pub points: Vec<Pos2>,
}

pub fn build(parts: &[PartXf], pivot: Pivot, tool: Tool, view: &View) -> Vec<HandleShape> {
    let mut out = Vec::new();
    for &t in tool.handle_tools() {
        let Some(f) = frame(parts, pivot, t) else {
            continue;
        };
        let wpp = view.world_per_px(f.origin);
        for axis in 0..3 {
            match t {
                Tool::Move | Tool::Scale => arrows(&mut out, &f, t, axis, wpp, view),
                Tool::Rotate => ring(&mut out, &f, axis, wpp, view),
                Tool::Select | Tool::Transform => {}
            }
        }
    }
    out
}

fn arrows(out: &mut Vec<HandleShape>, f: &Frame, tool: Tool, axis: usize, wpp: f32, view: &View) {
    let g = config::gizmo();
    let (gap, len) = if tool == Tool::Move {
        (g.move_tool.gap_px, g.move_tool.arrow_px * 0.55)
    } else {
        (g.scale.gap_px, g.scale.handle_px)
    };
    let dir = f.axes.col(axis);
    for sign in [1.0f32, -1.0] {
        let base = f.origin + dir * sign * (f.half[axis] + gap * wpp);
        let tip = base + dir * sign * len * wpp;
        if let (Some(a), Some(b)) = (view.project(base), view.project(tip)) {
            out.push(HandleShape {
                handle: Handle { tool, axis, sign },
                points: vec![a, b],
            });
        }
    }
}

fn ring(out: &mut Vec<HandleShape>, f: &Frame, axis: usize, wpp: f32, view: &View) {
    let g = config::gizmo();
    let radius = g.rotate.ring_px * wpp;
    let (u, v): (Vec3, Vec3) = (f.axes.col((axis + 1) % 3), f.axes.col((axis + 2) % 3));
    let n = g.rotate.segments;
    let points: Vec<Pos2> = (0..=n)
        .filter_map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            view.project(f.origin + (u * a.cos() + v * a.sin()) * radius)
        })
        .collect();
    if points.len() > 2 {
        out.push(HandleShape {
            handle: Handle {
                tool: Tool::Rotate,
                axis,
                sign: 1.0,
            },
            points,
        });
    }
}

fn segment_distance(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_sq();
    let t = if len_sq == 0.0 {
        0.0
    } else {
        ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0)
    };
    (p - (a + ab * t)).length()
}

fn distance(shape: &HandleShape, p: Pos2) -> f32 {
    let pts = &shape.points;
    match shape.handle.tool {
        Tool::Scale => (pts[1] - p).length() - config::gizmo().scale.ball_hit_slack,
        _ => pts
            .windows(2)
            .map(|w| segment_distance(p, w[0], w[1]))
            .fold(f32::INFINITY, f32::min),
    }
}

/// The nearest handle within the hit distance of `p`.
pub fn handle_at(shapes: &[HandleShape], p: Pos2) -> Option<Handle> {
    let limit = config::gizmo().hit.distance_px;
    shapes
        .iter()
        .map(|s| (distance(s, p), s.handle))
        .filter(|(d, _)| *d < limit)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, h)| h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, Rect};
    use sentez_render::camera::Camera;
    use sentez_types::glam::Mat3;

    fn part() -> PartXf {
        PartXf {
            position: Vec3::ZERO,
            rotation: Mat3::IDENTITY,
            size: Vec3::splat(4.0),
        }
    }

    fn view(cam: &Camera) -> View<'_> {
        View {
            camera: cam,
            rect: Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(800.0, 600.0)),
        }
    }

    fn camera() -> Camera {
        Camera {
            eye: Vec3::new(0.0, 0.0, 30.0),
            yaw: 0.0,
            pitch: 0.0,
            ..Camera::default()
        }
    }

    #[test]
    fn move_has_two_arrows_per_axis_and_rotate_one_ring() {
        let cam = camera();
        let v = view(&cam);
        let moves = build(&[part()], Pivot::World, Tool::Move, &v);
        assert_eq!(moves.len(), 6);
        let rings = build(&[part()], Pivot::World, Tool::Rotate, &v);
        assert_eq!(rings.len(), 3);
        let all = build(&[part()], Pivot::World, Tool::Transform, &v);
        assert_eq!(all.len(), 6 + 6 + 3);
        assert!(build(&[part()], Pivot::World, Tool::Select, &v).is_empty());
    }

    #[test]
    fn nearest_handle_wins_the_hit_test() {
        let cam = camera();
        let v = view(&cam);
        let shapes = build(&[part()], Pivot::World, Tool::Move, &v);
        let x_arrow = shapes
            .iter()
            .find(|s| s.handle.axis == 0 && s.handle.sign > 0.0)
            .unwrap();
        let mid = x_arrow.points[0].lerp(x_arrow.points[1], 0.5);
        let hit = handle_at(&shapes, mid).unwrap();
        assert_eq!((hit.axis, hit.sign), (0, 1.0));
        assert!(handle_at(&shapes, pos2(5.0, 5.0)).is_none());
    }
}
