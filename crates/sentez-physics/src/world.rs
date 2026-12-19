//! `PhysicsWorld`: keeps a rapier world in step with the Workspace of a `DataModel`.

use crate::config::Config;
use crate::convert::{cframe, iso, vec, vector3};
use crate::events::{Collector, TouchEvent};
use crate::groups::CollisionGroups;
use crate::hooks::NoCollide;
use crate::joints::{self, JointKind, JointSpec};
use crate::part_state::{self, vector_prop, PartState};
use crate::shapes::build_collider;
use rapier3d::prelude::*;
use sentez_dom::DataModel;
use sentez_types::{CFrame, InstanceId, Variant, Vector3};
use std::collections::{HashMap, HashSet};

const QUERY_FLAG_BIT: u32 = 100;

pub(crate) fn user_data(id: InstanceId, can_query: bool) -> u128 {
    id.0 as u128 | ((can_query as u128) << QUERY_FLAG_BIT)
}

pub(crate) fn id_of(data: u128) -> InstanceId {
    InstanceId(data as u64)
}

pub(crate) fn can_query(data: u128) -> bool {
    (data >> QUERY_FLAG_BIT) & 1 == 1
}

pub(crate) struct Tracked {
    pub body: RigidBodyHandle,
    pub collider: ColliderHandle,
    pub state: PartState,
    pub written: CFrame,
    pub written_lv: Vector3,
    pub written_av: Vector3,
    pub group_version: u64,
}

pub(crate) struct TrackedJoint {
    pub handle: ImpulseJointHandle,
    pub spec: JointSpec,
    pub bodies: (RigidBodyHandle, RigidBodyHandle),
}

pub struct PhysicsWorld {
    pub(crate) cfg: Config,
    /// (DataModel revision, group table version) right after the last sync or write-back; equal means nothing outside moved.
    synced: Option<(u64, u64)>,
    pipeline: PhysicsPipeline,
    params: IntegrationParameters,
    islands: IslandManager,
    broad: DefaultBroadPhase,
    narrow: NarrowPhase,
    pub(crate) bodies: RigidBodySet,
    pub(crate) colliders: ColliderSet,
    impulse_joints: ImpulseJointSet,
    multibody: MultibodyJointSet,
    ccd: CCDSolver,
    pub(crate) queries: QueryPipeline,
    collector: Collector,
    pub(crate) parts: HashMap<InstanceId, Tracked>,
    pub(crate) joints: HashMap<InstanceId, TrackedJoint>,
    pub groups: CollisionGroups,
    touching: HashSet<(InstanceId, InstanceId)>,
    no_collide: HashSet<(InstanceId, InstanceId)>,
    accumulator: f64,
    steps: u64,
    /// Frames skipped because every dynamic part was asleep and nothing moved outside.
    idle_frames: u64,
}

impl Default for PhysicsWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl PhysicsWorld {
    pub fn new() -> Self {
        let cfg = Config::load();
        let params = IntegrationParameters {
            dt: (1.0 / cfg.step_hz) as Real,
            ..IntegrationParameters::default()
        };
        let groups = CollisionGroups::new(&cfg.default_group, cfg.max_collision_groups);
        Self {
            cfg,
            pipeline: PhysicsPipeline::new(),
            params,
            islands: IslandManager::new(),
            broad: DefaultBroadPhase::new(),
            narrow: NarrowPhase::new(),
            bodies: RigidBodySet::new(),
            colliders: ColliderSet::new(),
            impulse_joints: ImpulseJointSet::new(),
            multibody: MultibodyJointSet::new(),
            ccd: CCDSolver::new(),
            queries: QueryPipeline::new(),
            collector: Collector::default(),
            parts: HashMap::new(),
            joints: HashMap::new(),
            groups,
            touching: HashSet::new(),
            no_collide: HashSet::new(),
            accumulator: 0.0,
            synced: None,
            steps: 0,
            idle_frames: 0,
        }
    }

    /// Number of fixed simulation steps taken so far (determinism checks, tests).
    pub fn steps_taken(&self) -> u64 {
        self.steps
    }

    pub fn tracked_parts(&self) -> usize {
        self.parts.len()
    }

    fn interaction_groups(&self, group: &str) -> InteractionGroups {
        let id = self.groups.id_or_default(group);
        InteractionGroups::new(
            Group::from_bits_truncate(1 << id),
            Group::from_bits_truncate(self.groups.filter_mask(id)),
        )
    }

    fn collider_fields_differ(a: &PartState, b: &PartState) -> bool {
        a.size != b.size
            || a.shape != b.shape
            || a.can_collide != b.can_collide
            || a.can_touch != b.can_touch
            || a.can_query != b.can_query
            || a.density != b.density
            || a.friction != b.friction
            || a.elasticity != b.elasticity
            || a.group != b.group
    }

    fn insert_collider(
        &mut self,
        id: InstanceId,
        state: &PartState,
        body: RigidBodyHandle,
    ) -> ColliderHandle {
        let collider = build_collider(
            state,
            user_data(id, state.can_query),
            self.interaction_groups(&state.group),
        )
        .build();
        self.colliders
            .insert_with_parent(collider, body, &mut self.bodies)
    }

    fn add_part(&mut self, dm: &DataModel, id: InstanceId, state: PartState) {
        let lv = vector_prop(dm, id, sentez_types::names::AssemblyLinearVelocity);
        let av = vector_prop(dm, id, sentez_types::names::AssemblyAngularVelocity);
        let body = RigidBodyBuilder::new(if state.anchored {
            RigidBodyType::Fixed
        } else {
            RigidBodyType::Dynamic
        })
        .position(iso(state.cframe))
        .linvel(vec(lv))
        .angvel(vec(av))
        .user_data(id.0 as u128)
        .build();
        let body = self.bodies.insert(body);
        let collider = self.insert_collider(id, &state, body);
        self.parts.insert(
            id,
            Tracked {
                body,
                collider,
                written: state.cframe,
                written_lv: lv,
                written_av: av,
                state,
                group_version: self.groups.version(),
            },
        );
    }

    /// Returns true when the spatial index needs a rebuild.
    fn sync_part(&mut self, dm: &DataModel, id: InstanceId) -> bool {
        let Some(state) = part_state::read(dm, id, &self.cfg) else {
            return false;
        };
        let Some(t) = self.parts.get(&id) else {
            self.add_part(dm, id, state);
            return true;
        };
        let (body_h, old_collider, old_state, written, group_version) = (
            t.body,
            t.collider,
            t.state.clone(),
            t.written,
            t.group_version,
        );
        let mut dirty = false;
        if state.anchored != old_state.anchored {
            if let Some(b) = self.bodies.get_mut(body_h) {
                b.set_body_type(
                    if state.anchored {
                        RigidBodyType::Fixed
                    } else {
                        RigidBodyType::Dynamic
                    },
                    true,
                );
            }
        }
        let regroup = group_version != self.groups.version();
        let mut collider = old_collider;
        if regroup || Self::collider_fields_differ(&old_state, &state) {
            self.colliders
                .remove(old_collider, &mut self.islands, &mut self.bodies, true);
            collider = self.insert_collider(id, &state, body_h);
            dirty = true;
        }
        if state.cframe != written {
            if let Some(b) = self.bodies.get_mut(body_h) {
                b.set_position(iso(state.cframe), true);
            }
            dirty = true;
        }
        let lv = vector_prop(dm, id, sentez_types::names::AssemblyLinearVelocity);
        let av = vector_prop(dm, id, sentez_types::names::AssemblyAngularVelocity);
        let t = self.parts.get_mut(&id).expect("tracked");
        if lv != t.written_lv {
            if let Some(b) = self.bodies.get_mut(body_h) {
                b.set_linvel(vec(lv), true);
            }
            t.written_lv = lv;
        }
        if av != t.written_av {
            if let Some(b) = self.bodies.get_mut(body_h) {
                b.set_angvel(vec(av), true);
            }
            t.written_av = av;
        }
        t.collider = collider;
        t.written = state.cframe;
        t.state = state;
        t.group_version = self.groups.version();
        dirty
    }

    fn remove_part(&mut self, id: InstanceId) {
        if let Some(t) = self.parts.remove(&id) {
            self.bodies.remove(
                t.body,
                &mut self.islands,
                &mut self.colliders,
                &mut self.impulse_joints,
                &mut self.multibody,
                true,
            );
        }
        self.touching.retain(|(a, b)| *a != id && *b != id);
    }

    fn drop_joint(&mut self, id: InstanceId) {
        if let Some(j) = self.joints.remove(&id) {
            self.impulse_joints.remove(j.handle, true);
        }
    }

    fn snap_weld(&mut self, dm: &mut DataModel, spec: &JointSpec) {
        let (Some(t0), Some(t1)) = (self.parts.get(&spec.part0), self.parts.get(&spec.part1))
        else {
            return;
        };
        let (cf0, cf1) = (t0.written, t1.written);
        let (anchored0, anchored1) = (t0.state.anchored, t1.state.anchored);
        let (target, id) = if !anchored1 || anchored0 {
            (
                cf0.mul_cframe(spec.frame0)
                    .mul_cframe(spec.frame1.inverse()),
                spec.part1,
            )
        } else {
            (
                cf1.mul_cframe(spec.frame1)
                    .mul_cframe(spec.frame0.inverse()),
                spec.part0,
            )
        };
        if dm
            .set_property(id, sentez_types::names::CFrame, Variant::CFrame(target))
            .is_ok()
        {
            if let Some(t) = self.parts.get_mut(&id) {
                t.written = target;
                t.state.cframe = target;
                if let Some(b) = self.bodies.get_mut(t.body) {
                    b.set_position(iso(target), true);
                }
            }
        }
    }

    fn sync_joints(&mut self, dm: &mut DataModel, found: &[(InstanceId, JointKind)]) {
        let live: HashSet<InstanceId> = found.iter().map(|(id, _)| *id).collect();
        let stale: Vec<_> = self
            .joints
            .keys()
            .filter(|id| !live.contains(id))
            .copied()
            .collect();
        for id in stale {
            self.drop_joint(id);
        }
        for (id, kind) in found {
            let spec = joints::read_spec(dm, *id, *kind);
            let bodies = spec.as_ref().and_then(|s| {
                Some((
                    self.parts.get(&s.part0)?.body,
                    self.parts.get(&s.part1)?.body,
                ))
            });
            let (Some(spec), Some(bodies)) = (spec, bodies) else {
                self.drop_joint(*id);
                continue;
            };
            if self
                .joints
                .get(id)
                .is_some_and(|j| j.spec == spec && j.bodies == bodies)
            {
                continue;
            }
            self.drop_joint(*id);
            if spec.kind == JointKind::Weld {
                self.snap_weld(dm, &spec);
            }
            let (cf0, cf1) = (
                self.parts[&spec.part0].written,
                self.parts[&spec.part1].written,
            );
            let joint = joints::build(&spec, cf0.inverse().mul_cframe(cf1));
            let handle = self.impulse_joints.insert(bodies.0, bodies.1, joint, true);
            self.joints.insert(
                *id,
                TrackedJoint {
                    handle,
                    spec,
                    bodies,
                },
            );
        }
    }

    /// Brings the physics world in line with the DataModel (new, removed or edited parts/joints).
    pub fn sync(&mut self, dm: &mut DataModel) {
        let Some(ws) = dm.find_service(sentez_types::names::Workspace) else {
            return;
        };
        let mut seen = HashSet::new();
        let mut found = Vec::new();
        let mut no_collide = HashSet::new();
        let mut dirty = false;
        for id in dm.descendants(ws) {
            if dm.is_a(id, sentez_types::names::BasePart) {
                if dm.class(id) == Some(self.cfg.terrain_class.as_str()) {
                    continue;
                }
                seen.insert(id);
                dirty |= self.sync_part(dm, id);
            } else if let Some(kind) = joints::is_joint_class(dm, id, &self.cfg) {
                found.push((id, kind));
            } else if dm
                .class(id)
                .is_some_and(|c| self.cfg.no_collision_classes.iter().any(|n| n == c))
                && dm
                    .property(id, sentez_types::names::Enabled)
                    .and_then(|v| v.as_bool())
                    != Some(false)
            {
                if let (Some(a), Some(b)) = (
                    part_state::ref_prop(dm, id, sentez_types::names::Part0),
                    part_state::ref_prop(dm, id, sentez_types::names::Part1),
                ) {
                    no_collide.insert((a.min(b), a.max(b)));
                }
            }
        }
        let gone: Vec<_> = self
            .parts
            .keys()
            .filter(|id| !seen.contains(id))
            .copied()
            .collect();
        dirty |= !gone.is_empty();
        for id in gone {
            self.remove_part(id);
        }
        self.no_collide = no_collide;
        self.sync_joints(dm, &found);
        self.apply_massless();
        if dirty {
            self.queries.update(&self.colliders);
        }
    }

    fn gravity(dm: &DataModel) -> Vector<Real> {
        let Some(ws) = dm.find_service(sentez_types::names::Workspace) else {
            return Vector::zeros();
        };
        let g = part_state::float_prop(dm, ws, sentez_types::names::Gravity, 196.2);
        let dir = dm
            .property(ws, sentez_types::names::GravityDirection)
            .and_then(|v| v.as_vector3())
            .unwrap_or(Vector3::new(0.0, -1.0, 0.0));
        vec(dir.unit() * g)
    }

    fn write_back(&mut self, dm: &mut DataModel) {
        let mut fallen = Vec::new();
        let destroy_height = dm
            .find_service(sentez_types::names::Workspace)
            .map(|ws| {
                part_state::float_prop(
                    dm,
                    ws,
                    sentez_types::names::FallenPartsDestroyHeight,
                    -500.0,
                )
            })
            .unwrap_or(-500.0);
        for (&id, t) in self.parts.iter_mut() {
            let Some(body) = self.bodies.get(t.body) else {
                continue;
            };
            if t.state.anchored || body.is_sleeping() {
                continue;
            }
            let cf = cframe(body.position());
            let lv = vector3(body.linvel());
            let av = vector3(body.angvel());
            if cf != t.written {
                t.written = cf;
                t.state.cframe = cf;
                let _ = dm.set_property(id, sentez_types::names::CFrame, Variant::CFrame(cf));
            }
            if lv != t.written_lv {
                t.written_lv = lv;
                let _ = dm.set_property(
                    id,
                    sentez_types::names::AssemblyLinearVelocity,
                    Variant::Vector3(lv),
                );
            }
            if av != t.written_av {
                t.written_av = av;
                let _ = dm.set_property(
                    id,
                    sentez_types::names::AssemblyAngularVelocity,
                    Variant::Vector3(av),
                );
            }
            if cf.position.y < destroy_height {
                fallen.push(id);
            }
        }
        for id in fallen {
            dm.destroy(id);
        }
    }

    fn collect_touches(&mut self) -> Vec<TouchEvent> {
        let mut out = Vec::new();
        for (c1, c2, started) in self.collector.take() {
            let (Some(a), Some(b)) = (self.colliders.get(c1), self.colliders.get(c2)) else {
                continue;
            };
            let (a, b) = (id_of(a.user_data), id_of(b.user_data));
            if a == b {
                continue;
            }
            let both_touch = [a, b]
                .iter()
                .all(|i| self.parts.get(i).is_some_and(|t| t.state.can_touch));
            if !both_touch {
                continue;
            }
            let key = (a.min(b), a.max(b));
            let changed = if started {
                self.touching.insert(key)
            } else {
                self.touching.remove(&key)
            };
            if changed {
                out.push(TouchEvent {
                    a,
                    b,
                    began: started,
                });
            }
        }
        out
    }

    /// Advances the simulation by `dt` wall-clock seconds in fixed steps and writes the result
    /// back to the DataModel. Returns the touch events produced.
    pub fn step(&mut self, dm: &mut DataModel, dt: f64) -> Vec<TouchEvent> {
        if self.synced != Some((dm.revision(), self.groups.version())) {
            self.sync(dm);
        }
        if self.all_asleep() {
            // Nothing can move: drop the backlog so a later disturbance resumes cleanly.
            self.accumulator = 0.0;
            self.idle_frames += 1;
            return Vec::new();
        }
        let h = 1.0 / self.cfg.step_hz;
        self.accumulator = (self.accumulator + dt).min(h * self.cfg.max_substeps_per_frame as f64);
        let gravity = Self::gravity(dm);
        let mut stepped = false;
        while self.accumulator >= h {
            self.accumulator -= h;
            self.pipeline.step(
                &gravity,
                &self.params,
                &mut self.islands,
                &mut self.broad,
                &mut self.narrow,
                &mut self.bodies,
                &mut self.colliders,
                &mut self.impulse_joints,
                &mut self.multibody,
                &mut self.ccd,
                Some(&mut self.queries),
                &NoCollide::new(&self.no_collide),
                &self.collector,
            );
            self.steps += 1;
            stepped = true;
        }
        if !stepped {
            return Vec::new();
        }
        self.write_back(dm);
        self.synced = Some((dm.revision(), self.groups.version()));
        self.collect_touches()
    }

    pub fn touching_parts(&self, id: InstanceId) -> Vec<InstanceId> {
        let mut v: Vec<_> = self
            .touching
            .iter()
            .filter_map(|(a, b)| {
                if *a == id {
                    Some(*b)
                } else if *b == id {
                    Some(*a)
                } else {
                    None
                }
            })
            .collect();
        v.sort();
        v
    }

    pub fn mass(&self, id: InstanceId) -> Option<f32> {
        let t = self.parts.get(&id)?;
        Some(self.colliders.get(t.collider)?.mass())
    }

    pub fn is_sleeping(&self, id: InstanceId) -> bool {
        self.parts
            .get(&id)
            .and_then(|t| self.bodies.get(t.body))
            .is_some_and(|b| b.is_sleeping())
    }

    pub fn apply_impulse(&mut self, id: InstanceId, impulse: Vector3, at: Option<Vector3>) {
        let Some(t) = self.parts.get(&id) else { return };
        let Some(b) = self.bodies.get_mut(t.body) else {
            return;
        };
        match at {
            Some(p) => b.apply_impulse_at_point(
                vec(impulse),
                rapier3d::math::Point::new(p.x, p.y, p.z),
                true,
            ),
            None => b.apply_impulse(vec(impulse), true),
        }
    }

    pub fn apply_angular_impulse(&mut self, id: InstanceId, impulse: Vector3) {
        if let Some(b) = self
            .parts
            .get(&id)
            .and_then(|t| self.bodies.get_mut(t.body))
        {
            b.apply_torque_impulse(vec(impulse), true);
        }
    }

    pub fn velocity_at(&self, id: InstanceId, point: Vector3) -> Vector3 {
        let Some(b) = self.parts.get(&id).and_then(|t| self.bodies.get(t.body)) else {
            return Vector3::ZERO;
        };
        b.velocity_at_point(&rapier3d::math::Point::new(point.x, point.y, point.z))
            .into_vector3()
    }

    /// Parts reachable through welds only (`recursive = false`) or through any joint.
    pub fn connected_parts(&self, id: InstanceId, recursive: bool) -> Vec<InstanceId> {
        let mut seen = HashSet::from([id]);
        let mut stack = vec![id];
        while let Some(cur) = stack.pop() {
            for j in self.joints.values() {
                let rigid = matches!(j.spec.kind, JointKind::Weld | JointKind::WeldConstraint);
                if !recursive && !rigid {
                    continue;
                }
                let other = if j.spec.part0 == cur {
                    j.spec.part1
                } else if j.spec.part1 == cur {
                    j.spec.part0
                } else {
                    continue;
                };
                if seen.insert(other) {
                    stack.push(other);
                }
            }
        }
        seen.remove(&id);
        let mut v: Vec<_> = seen.into_iter().collect();
        v.sort();
        v
    }

    pub fn is_anchored_assembly(&self, id: InstanceId) -> bool {
        std::iter::once(id)
            .chain(self.connected_parts(id, false))
            .any(|p| self.parts.get(&p).is_some_and(|t| t.state.anchored))
    }

    /// Whether two parts would collide: both `CanCollide`, groups allow it, no `NoCollisionConstraint`.
    pub fn can_collide_with(&self, a: InstanceId, b: InstanceId) -> bool {
        let (Some(ta), Some(tb)) = (self.parts.get(&a), self.parts.get(&b)) else {
            return false;
        };
        ta.state.can_collide
            && tb.state.can_collide
            && self.groups.collidable(
                self.groups.id_or_default(&ta.state.group),
                self.groups.id_or_default(&tb.state.group),
            )
            && !self.no_collide.contains(&(a.min(b), a.max(b)))
    }

    /// Joint instances (welds and constraints) attached to `part`, with whether they are rigid.
    pub fn joints_of(&self, part: InstanceId) -> Vec<(InstanceId, bool)> {
        let mut v: Vec<_> = self
            .joints
            .iter()
            .filter(|(_, j)| j.spec.part0 == part || j.spec.part1 == part)
            .map(|(id, j)| (*id, matches!(j.spec.kind, JointKind::Weld)))
            .collect();
        v.sort();
        v
    }

    pub fn no_collision_pairs(&self) -> Vec<(InstanceId, InstanceId)> {
        self.no_collide.iter().copied().collect()
    }

    /// True when there is at least one dynamic body and every one of them is sleeping.
    pub fn all_asleep(&self) -> bool {
        let mut dynamic = 0;
        for t in self.parts.values() {
            if t.state.anchored {
                continue;
            }
            dynamic += 1;
            let awake = self.bodies.get(t.body).is_some_and(|b| !b.is_sleeping());
            if awake {
                return false;
            }
        }
        dynamic > 0
    }

    /// Frames `step` skipped because the world was asleep.
    pub fn idle_frames(&self) -> u64 {
        self.idle_frames
    }

    pub fn awake_parts(&self) -> usize {
        self.parts
            .values()
            .filter(|t| !t.state.anchored)
            .filter(|t| self.bodies.get(t.body).is_some_and(|b| !b.is_sleeping()))
            .count()
    }

    pub fn joint_count(&self) -> usize {
        self.joints.len()
    }
}

trait IntoVector3 {
    fn into_vector3(self) -> Vector3;
}

impl IntoVector3 for Vector<Real> {
    fn into_vector3(self) -> Vector3 {
        vector3(&self)
    }
}
