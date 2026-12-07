//! `BasePart.Massless`: a massless part welded into an assembly that has at least one massful
//! part adds no mass to it. A lone part, or an assembly made only of massless parts, keeps its mass.

use crate::joints::JointKind;
use crate::world::PhysicsWorld;
use sentez_types::InstanceId;
use std::collections::{HashMap, HashSet};

/// Rapier needs a positive density; this is far below anything Roblox materials use.
const MASSLESS_DENSITY: f32 = 1.0e-6;

impl PhysicsWorld {
    pub(crate) fn apply_massless(&mut self) {
        let mut links: HashMap<InstanceId, Vec<InstanceId>> = HashMap::new();
        for j in self.joints.values() {
            if matches!(j.spec.kind, JointKind::Weld | JointKind::WeldConstraint) {
                links.entry(j.spec.part0).or_default().push(j.spec.part1);
                links.entry(j.spec.part1).or_default().push(j.spec.part0);
            }
        }
        let mut weightless: HashSet<InstanceId> = HashSet::new();
        let mut seen: HashSet<InstanceId> = HashSet::new();
        for start in links.keys().copied().collect::<Vec<_>>() {
            if !seen.insert(start) {
                continue;
            }
            let mut component = vec![start];
            let mut i = 0;
            while i < component.len() {
                for next in links.get(&component[i]).into_iter().flatten() {
                    if seen.insert(*next) {
                        component.push(*next);
                    }
                }
                i += 1;
            }
            let massless = |id: &InstanceId| self.parts.get(id).is_some_and(|t| t.state.massless);
            if component.iter().any(|id| !massless(id)) {
                weightless.extend(component.iter().filter(|id| massless(id)));
            }
        }
        for (id, tracked) in &self.parts {
            let wanted = if weightless.contains(id) {
                MASSLESS_DENSITY
            } else {
                tracked.state.density.max(0.0001)
            };
            if let Some(c) = self.colliders.get_mut(tracked.collider) {
                if c.density() != wanted {
                    c.set_density(wanted);
                }
            }
        }
    }
}
