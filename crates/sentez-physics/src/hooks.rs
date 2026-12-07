//! `NoCollisionConstraint`: contact filtering between specific part pairs.

use crate::world::id_of;
use rapier3d::prelude::*;
use sentez_types::InstanceId;
use std::collections::HashSet;

pub struct NoCollide<'a> {
    pairs: &'a HashSet<(InstanceId, InstanceId)>,
}

impl<'a> NoCollide<'a> {
    pub fn new(pairs: &'a HashSet<(InstanceId, InstanceId)>) -> Self {
        Self { pairs }
    }
}

impl PhysicsHooks for NoCollide<'_> {
    fn filter_contact_pair(&self, ctx: &PairFilterContext) -> Option<SolverFlags> {
        if self.pairs.is_empty() {
            return Some(SolverFlags::COMPUTE_IMPULSES);
        }
        let a = id_of(ctx.colliders[ctx.collider1].user_data);
        let b = id_of(ctx.colliders[ctx.collider2].user_data);
        if self.pairs.contains(&(a.min(b), a.max(b))) {
            None
        } else {
            Some(SolverFlags::COMPUTE_IMPULSES)
        }
    }
}
