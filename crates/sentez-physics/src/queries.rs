//! Spatial queries: raycast, shape casts and overlap tests (`Workspace:Raycast` and friends).

use crate::convert::{iso, vec, vector3};
use crate::shapes::{build_shape, half_extents};
use crate::world::{can_query, id_of, PhysicsWorld};
use rapier3d::math::{Isometry, Point, Real};
use rapier3d::parry::bounding_volume::Aabb;
use rapier3d::parry::query::{intersection_test, ShapeCastOptions};
use rapier3d::parry::shape::{Ball, Cuboid, Shape};
use rapier3d::prelude::*;
use sentez_dom::DataModel;
use sentez_types::{CFrame, InstanceId, Vector3};
use std::collections::HashSet;

/// Mirrors `RaycastParams` / `OverlapParams`.
#[derive(Clone, Debug)]
pub struct QueryParams {
    pub filter: HashSet<InstanceId>,
    pub whitelist: bool,
    pub respect_can_collide: bool,
    pub group: String,
    pub max_parts: usize,
}

impl QueryParams {
    pub fn new(default_group: &str) -> Self {
        Self {
            filter: HashSet::new(),
            whitelist: false,
            respect_can_collide: false,
            group: default_group.to_owned(),
            max_parts: 0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RayHit {
    pub part: InstanceId,
    pub position: Vector3,
    pub normal: Vector3,
    pub distance: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlapMode {
    /// Part bounding boxes (`GetPartBoundsInBox`, `GetPartBoundsInRadius`).
    Bounds,
    /// Real collision shapes (`GetPartsInPart`).
    Exact,
}

pub fn default_params(world: &PhysicsWorld) -> QueryParams {
    QueryParams::new(&world.cfg.default_group)
}

impl PhysicsWorld {
    fn accepts(&self, collider: &Collider, p: &QueryParams) -> bool {
        let ud = collider.user_data;
        if !can_query(ud) {
            return false;
        }
        let id = id_of(ud);
        if p.filter.contains(&id) != p.whitelist {
            return false;
        }
        let Some(t) = self.parts.get(&id) else {
            return false;
        };
        if p.respect_can_collide && !t.state.can_collide {
            return false;
        }
        let want = self.groups.id_or_default(&p.group);
        self.groups
            .collidable(want, self.groups.id_or_default(&t.state.group))
    }

    pub fn raycast(
        &mut self,
        dm: &mut DataModel,
        origin: Vector3,
        direction: Vector3,
        p: &QueryParams,
    ) -> Option<RayHit> {
        self.sync(dm);
        let len = direction.magnitude();
        if len <= 0.0 || !len.is_finite() {
            return None;
        }
        let ray = Ray::new(
            Point::new(origin.x, origin.y, origin.z),
            vec(direction / len),
        );
        let pred = |_h: ColliderHandle, c: &Collider| {
            self.accepts(c, p) && !c.shape().contains_point(c.position(), &ray.origin)
        };
        let filter = QueryFilter::new().predicate(&pred);
        let (handle, hit) = self.queries.cast_ray_and_get_normal(
            &self.bodies,
            &self.colliders,
            &ray,
            len,
            true,
            filter,
        )?;
        let c = self.colliders.get(handle)?;
        let point = ray.point_at(hit.time_of_impact);
        Some(RayHit {
            part: id_of(c.user_data),
            position: Vector3::new(point.x, point.y, point.z),
            normal: vector3(&hit.normal),
            distance: hit.time_of_impact,
        })
    }

    fn cast(
        &mut self,
        dm: &mut DataModel,
        shape: &dyn Shape,
        at: CFrame,
        direction: Vector3,
        p: &QueryParams,
    ) -> Option<RayHit> {
        self.sync(dm);
        let len = direction.magnitude();
        if len <= 0.0 || !len.is_finite() {
            return None;
        }
        let pred = |_h: ColliderHandle, c: &Collider| self.accepts(c, p);
        let filter = QueryFilter::new().predicate(&pred);
        let options = ShapeCastOptions {
            max_time_of_impact: 1.0,
            target_distance: 0.0,
            stop_at_penetration: true,
            compute_impact_geometry_on_penetration: true,
        };
        let (handle, hit) = self.queries.cast_shape(
            &self.bodies,
            &self.colliders,
            &iso(at),
            &vec(direction),
            shape,
            options,
            filter,
        )?;
        let c = self.colliders.get(handle)?;
        let world_point = c.position() * hit.witness2;
        let normal = c.position().rotation * hit.normal2.into_inner();
        Some(RayHit {
            part: id_of(c.user_data),
            position: Vector3::new(world_point.x, world_point.y, world_point.z),
            normal: vector3(&normal),
            distance: hit.time_of_impact * len,
        })
    }

    pub fn blockcast(
        &mut self,
        dm: &mut DataModel,
        at: CFrame,
        size: Vector3,
        direction: Vector3,
        p: &QueryParams,
    ) -> Option<RayHit> {
        let h = half_extents(size);
        self.cast(dm, &Cuboid::new(h), at, direction, p)
    }

    pub fn spherecast(
        &mut self,
        dm: &mut DataModel,
        position: Vector3,
        radius: f32,
        direction: Vector3,
        p: &QueryParams,
    ) -> Option<RayHit> {
        self.cast(
            dm,
            &Ball::new(radius.max(0.001)),
            CFrame::from_position(position),
            direction,
            p,
        )
    }

    fn overlap(
        &mut self,
        dm: &mut DataModel,
        shape: &dyn Shape,
        at: &Isometry<Real>,
        mode: OverlapMode,
        p: &QueryParams,
    ) -> Vec<InstanceId> {
        self.sync(dm);
        let aabb: Aabb = shape.compute_aabb(at);
        let mut candidates = Vec::new();
        self.queries
            .colliders_with_aabb_intersecting_aabb(&aabb, |h| {
                candidates.push(*h);
                true
            });
        let mut out: Vec<InstanceId> = candidates
            .into_iter()
            .filter_map(|h| {
                let c = self.colliders.get(h)?;
                if !self.accepts(c, p) {
                    return None;
                }
                let id = id_of(c.user_data);
                let hit = match mode {
                    OverlapMode::Exact => {
                        intersection_test(at, shape, c.position(), c.shape()).unwrap_or(false)
                    }
                    OverlapMode::Bounds => {
                        let t = self.parts.get(&id)?;
                        let bounds = Cuboid::new(half_extents(t.state.size));
                        intersection_test(at, shape, &iso(t.state.cframe), &bounds).unwrap_or(false)
                    }
                };
                hit.then_some(id)
            })
            .collect();
        out.sort();
        out.dedup();
        if p.max_parts > 0 {
            out.truncate(p.max_parts);
        }
        out
    }

    pub fn parts_in_box(
        &mut self,
        dm: &mut DataModel,
        at: CFrame,
        size: Vector3,
        p: &QueryParams,
    ) -> Vec<InstanceId> {
        let cuboid = Cuboid::new(half_extents(size));
        self.overlap(dm, &cuboid, &iso(at), OverlapMode::Bounds, p)
    }

    pub fn parts_in_radius(
        &mut self,
        dm: &mut DataModel,
        position: Vector3,
        radius: f32,
        p: &QueryParams,
    ) -> Vec<InstanceId> {
        let ball = Ball::new(radius.max(0.001));
        let at = iso(CFrame::from_position(position));
        self.overlap(dm, &ball, &at, OverlapMode::Bounds, p)
    }

    /// Casts `part`'s own collision shape along `direction`.
    pub fn shapecast(
        &mut self,
        dm: &mut DataModel,
        part: InstanceId,
        direction: Vector3,
        p: &QueryParams,
    ) -> Option<RayHit> {
        self.sync(dm);
        let state = self.parts.get(&part)?.state.clone();
        let (shape, offset) = build_shape(&state);
        let mut p = p.clone();
        p.filter.insert(part);
        let at = crate::convert::cframe(&(iso(state.cframe) * offset));
        self.cast(dm, shape.as_ref(), at, direction, &p)
    }

    /// True when any part of `list` penetrates a part outside the list by more than `ignored`.
    pub fn parts_touching_others(
        &mut self,
        dm: &mut DataModel,
        list: &[InstanceId],
        ignored: f32,
    ) -> bool {
        let params = default_params(self);
        for part in list {
            let Some(state) = self.parts.get(part).map(|t| t.state.clone()).or_else(|| {
                self.sync(dm);
                self.parts.get(part).map(|t| t.state.clone())
            }) else {
                continue;
            };
            let (shape, offset) = build_shape(&state);
            let at = iso(state.cframe) * offset;
            for other in self.parts_in_part(dm, *part, &params) {
                if list.contains(&other) {
                    continue;
                }
                let Some(c) = self.colliders.get(self.parts[&other].collider) else {
                    continue;
                };
                let depth = rapier3d::parry::query::contact(
                    &at,
                    shape.as_ref(),
                    c.position(),
                    c.shape(),
                    0.0,
                )
                .ok()
                .flatten()
                .map(|c| -c.dist)
                .unwrap_or(0.0);
                if depth > ignored {
                    return true;
                }
            }
        }
        false
    }

    /// Parts overlapping `part`'s collision shape, excluding `part` itself.
    pub fn parts_in_part(
        &mut self,
        dm: &mut DataModel,
        part: InstanceId,
        p: &QueryParams,
    ) -> Vec<InstanceId> {
        self.sync(dm);
        let Some(state) = self.parts.get(&part).map(|t| t.state.clone()) else {
            return Vec::new();
        };
        let (shape, offset) = build_shape(&state);
        let at = iso(state.cframe) * offset;
        let mut out = self.overlap(dm, shape.as_ref(), &at, OverlapMode::Exact, p);
        out.retain(|i| *i != part);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(dm: &mut DataModel, pos: Vector3, size: Vector3, anchored: bool) -> InstanceId {
        let ws = dm.get_service("Workspace").unwrap();
        let p = dm.create("Part").unwrap();
        dm.set_property(p, "Size", sentez_types::Variant::Vector3(size))
            .unwrap();
        dm.set_property(
            p,
            "CFrame",
            sentez_types::Variant::CFrame(CFrame::from_position(pos)),
        )
        .unwrap();
        dm.set_property(p, "Anchored", sentez_types::Variant::Bool(anchored))
            .unwrap();
        dm.set_parent(p, Some(ws)).unwrap();
        p
    }

    #[test]
    fn raycast_hits_top_face_and_respects_filter() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let mut w = PhysicsWorld::new();
        let floor = make(&mut dm, Vector3::ZERO, Vector3::new(10.0, 2.0, 10.0), true);
        let params = default_params(&w);
        let hit = w
            .raycast(
                &mut dm,
                Vector3::new(0.0, 10.0, 0.0),
                Vector3::new(0.0, -20.0, 0.0),
                &params,
            )
            .unwrap();
        assert_eq!(hit.part, floor);
        assert!((hit.position.y - 1.0).abs() < 1e-3);
        assert!((hit.distance - 9.0).abs() < 1e-3);
        assert!((hit.normal.y - 1.0).abs() < 1e-3);
        let mut ignore = params.clone();
        ignore.filter.insert(floor);
        assert!(w
            .raycast(
                &mut dm,
                Vector3::new(0.0, 10.0, 0.0),
                Vector3::new(0.0, -20.0, 0.0),
                &ignore
            )
            .is_none());
        assert!(w
            .raycast(
                &mut dm,
                Vector3::new(0.0, 10.0, 0.0),
                Vector3::new(0.0, -5.0, 0.0),
                &params
            )
            .is_none());
    }

    #[test]
    fn overlap_queries() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let mut w = PhysicsWorld::new();
        let a = make(&mut dm, Vector3::ZERO, Vector3::new(4.0, 4.0, 4.0), true);
        let b = make(
            &mut dm,
            Vector3::new(3.0, 0.0, 0.0),
            Vector3::new(4.0, 4.0, 4.0),
            true,
        );
        let _far = make(
            &mut dm,
            Vector3::new(50.0, 0.0, 0.0),
            Vector3::new(4.0, 4.0, 4.0),
            true,
        );
        let params = default_params(&w);
        let in_box = w.parts_in_box(
            &mut dm,
            CFrame::IDENTITY,
            Vector3::new(2.0, 2.0, 2.0),
            &params,
        );
        assert_eq!(in_box, vec![a, b]);
        let in_radius = w.parts_in_radius(&mut dm, Vector3::new(50.0, 0.0, 0.0), 1.0, &params);
        assert_eq!(in_radius.len(), 1);
        assert_eq!(w.parts_in_part(&mut dm, a, &params), vec![b]);
        let cast = w
            .spherecast(
                &mut dm,
                Vector3::new(20.0, 0.0, 0.0),
                1.0,
                Vector3::new(-40.0, 0.0, 0.0),
                &params,
            )
            .unwrap();
        assert_eq!(cast.part, b);
        assert!((cast.distance - 14.0).abs() < 0.1, "{}", cast.distance);
    }
}
