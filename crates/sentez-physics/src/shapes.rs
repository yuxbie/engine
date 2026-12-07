//! Collider shapes for each part kind. Axes follow the renderer: cylinders run along X,
//! wedges rise toward +Z.

use crate::part_state::{PartState, ShapeKind};
use rapier3d::math::{Isometry, Point, Real, Vector};
use rapier3d::prelude::*;
use std::f32::consts::FRAC_PI_2;

const MIN_EXTENT: f32 = 0.001;

pub fn half_extents(size: sentez_types::Vector3) -> Vector<Real> {
    Vector::new(
        (size.x.abs() * 0.5).max(MIN_EXTENT),
        (size.y.abs() * 0.5).max(MIN_EXTENT),
        (size.z.abs() * 0.5).max(MIN_EXTENT),
    )
}

/// Shape plus its offset inside the body frame.
pub fn build_shape(state: &PartState) -> (SharedShape, Isometry<Real>) {
    let h = half_extents(state.size);
    match state.shape {
        ShapeKind::Block => (SharedShape::cuboid(h.x, h.y, h.z), Isometry::identity()),
        ShapeKind::Ball => (
            SharedShape::ball(h.x.min(h.y).min(h.z)),
            Isometry::identity(),
        ),
        ShapeKind::Cylinder => (
            SharedShape::cylinder(h.x, h.y.min(h.z)),
            Isometry::rotation(Vector::z() * FRAC_PI_2),
        ),
        ShapeKind::Wedge => {
            let p = |x: f32, y: f32, z: f32| Point::new(x * h.x, y * h.y, z * h.z);
            let pts = [
                p(-1., -1., -1.),
                p(1., -1., -1.),
                p(1., -1., 1.),
                p(-1., -1., 1.),
                p(-1., 1., 1.),
                p(1., 1., 1.),
            ];
            (
                SharedShape::convex_hull(&pts)
                    .unwrap_or_else(|| SharedShape::cuboid(h.x, h.y, h.z)),
                Isometry::identity(),
            )
        }
    }
}

pub fn build_collider(
    state: &PartState,
    user_data: u128,
    groups: InteractionGroups,
) -> ColliderBuilder {
    let (shape, offset) = build_shape(state);
    ColliderBuilder::new(shape)
        .position(offset)
        .density(state.density.max(0.0001))
        .friction(state.friction)
        .restitution(state.elasticity)
        .friction_combine_rule(CoefficientCombineRule::Average)
        .restitution_combine_rule(CoefficientCombineRule::Average)
        .sensor(!state.can_collide)
        .collision_groups(groups)
        .active_events(if state.can_touch {
            ActiveEvents::COLLISION_EVENTS
        } else {
            ActiveEvents::empty()
        })
        .active_hooks(ActiveHooks::FILTER_CONTACT_PAIRS)
        .user_data(user_data)
}
