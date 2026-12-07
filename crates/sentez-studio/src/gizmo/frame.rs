use super::settings::{Pivot, Tool};
use sentez_types::glam::{Mat3, Vec3};

/// A selected part as the gizmo sees it.
#[derive(Clone, Copy, Debug)]
pub struct PartXf {
    pub position: Vec3,
    pub rotation: Mat3,
    pub size: Vec3,
}

/// Origin, axes and half extents the handles are laid out around.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub origin: Vec3,
    pub axes: Mat3,
    pub half: Vec3,
}

fn aabb(parts: &[PartXf]) -> (Vec3, Vec3) {
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    for p in parts {
        let h = p.size * 0.5;
        let r = p.rotation;
        let ext = Vec3::new(
            r.x_axis.x.abs() * h.x + r.y_axis.x.abs() * h.y + r.z_axis.x.abs() * h.z,
            r.x_axis.y.abs() * h.x + r.y_axis.y.abs() * h.y + r.z_axis.y.abs() * h.z,
            r.x_axis.z.abs() * h.x + r.y_axis.z.abs() * h.y + r.z_axis.z.abs() * h.z,
        );
        lo = lo.min(p.position - ext);
        hi = hi.max(p.position + ext);
    }
    (lo, hi)
}

/// The frame for `tool`. A single part always scales along its own axes, whatever the pivot.
pub fn frame(parts: &[PartXf], pivot: Pivot, tool: Tool) -> Option<Frame> {
    let first = parts.first()?;
    let (lo, hi) = aabb(parts);
    let bounds_half = (hi - lo) * 0.5;
    let single_scale = tool == Tool::Scale && parts.len() == 1;
    Some(match pivot {
        Pivot::Local => Frame {
            origin: first.position,
            axes: first.rotation,
            half: if parts.len() == 1 {
                first.size * 0.5
            } else {
                bounds_half
            },
        },
        _ if single_scale => Frame {
            origin: first.position,
            axes: first.rotation,
            half: first.size * 0.5,
        },
        Pivot::Selection => Frame {
            origin: first.position,
            axes: Mat3::IDENTITY,
            half: (hi - first.position).abs().max((lo - first.position).abs()),
        },
        _ => Frame {
            origin: (lo + hi) * 0.5,
            axes: Mat3::IDENTITY,
            half: bounds_half,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(x: f32, rot: Mat3) -> PartXf {
        PartXf {
            position: Vec3::new(x, 0.0, 0.0),
            rotation: rot,
            size: Vec3::new(2.0, 2.0, 2.0),
        }
    }

    #[test]
    fn world_pivot_centres_on_bounds() {
        let f = frame(
            &[part(0.0, Mat3::IDENTITY), part(10.0, Mat3::IDENTITY)],
            Pivot::World,
            Tool::Move,
        )
        .unwrap();
        assert_eq!(f.origin, Vec3::new(5.0, 0.0, 0.0));
        assert_eq!(f.half, Vec3::new(6.0, 1.0, 1.0));
        assert_eq!(f.axes, Mat3::IDENTITY);
    }

    #[test]
    fn local_pivot_follows_first_part() {
        let rot = Mat3::from_rotation_y(0.5);
        let f = frame(&[part(3.0, rot)], Pivot::Local, Tool::Move).unwrap();
        assert_eq!(f.axes, rot);
        assert_eq!(f.origin.x, 3.0);
    }

    #[test]
    fn single_part_scales_along_its_own_axes_in_world_pivot() {
        let rot = Mat3::from_rotation_y(0.5);
        let f = frame(&[part(3.0, rot)], Pivot::World, Tool::Scale).unwrap();
        assert_eq!(f.axes, rot);
        assert_eq!(f.half, Vec3::ONE);
    }

    #[test]
    fn selection_pivot_sits_on_the_first_part() {
        let f = frame(
            &[part(0.0, Mat3::IDENTITY), part(10.0, Mat3::IDENTITY)],
            Pivot::Selection,
            Tool::Move,
        )
        .unwrap();
        assert_eq!(f.origin, Vec3::ZERO);
        assert_eq!(f.axes, Mat3::IDENTITY);
    }

    #[test]
    fn empty_selection_has_no_frame() {
        assert!(frame(&[], Pivot::Local, Tool::Move).is_none());
    }
}
