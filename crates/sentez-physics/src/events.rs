//! Collects rapier contact events during a step.

use rapier3d::prelude::*;
use std::sync::Mutex;

#[derive(Default)]
pub struct Collector {
    events: Mutex<Vec<(ColliderHandle, ColliderHandle, bool)>>,
}

impl Collector {
    pub fn take(&self) -> Vec<(ColliderHandle, ColliderHandle, bool)> {
        std::mem::take(&mut *self.events.lock().expect("collector lock"))
    }
}

impl EventHandler for Collector {
    fn handle_collision_event(
        &self,
        _bodies: &RigidBodySet,
        _colliders: &ColliderSet,
        event: CollisionEvent,
        _pair: Option<&ContactPair>,
    ) {
        self.events.lock().expect("collector lock").push((
            event.collider1(),
            event.collider2(),
            event.started(),
        ));
    }

    fn handle_contact_force_event(
        &self,
        _dt: Real,
        _bodies: &RigidBodySet,
        _colliders: &ColliderSet,
        _pair: &ContactPair,
        _total_force_magnitude: Real,
    ) {
    }
}

/// A `Touched` / `TouchEnded` notification between two parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TouchEvent {
    pub a: sentez_types::InstanceId,
    pub b: sentez_types::InstanceId,
    pub began: bool,
}
