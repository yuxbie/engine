//! `step` skips the Workspace walk while the DataModel is unchanged; outside edits must still land.

use sentez_dom::DataModel;
use sentez_physics::PhysicsWorld;
use sentez_types::{CFrame, InstanceId, Variant, Vector3};

fn part(dm: &mut DataModel, y: f32, anchored: bool) -> InstanceId {
    let ws = dm.get_service("Workspace").unwrap();
    let p = dm.create("Part").unwrap();
    dm.set_property(
        p,
        "CFrame",
        Variant::CFrame(CFrame::from_position(Vector3::new(0.0, y, 0.0))),
    )
    .unwrap();
    dm.set_property(p, "Anchored", Variant::Bool(anchored))
        .unwrap();
    dm.set_parent(p, Some(ws)).unwrap();
    p
}

fn y_of(dm: &DataModel, id: InstanceId) -> f32 {
    dm.property(id, "CFrame")
        .and_then(|v| v.as_cframe())
        .unwrap()
        .position
        .y
}

fn run(frames: usize) -> f32 {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let id = part(&mut dm, 100.0, false);
    let mut world = PhysicsWorld::new();
    for _ in 0..frames {
        world.step(&mut dm, 1.0 / 60.0);
    }
    y_of(&dm, id)
}

#[test]
fn consecutive_runs_are_bit_identical() {
    assert_eq!(run(30).to_bits(), run(30).to_bits());
    assert!(run(30) < 100.0);
}

#[test]
fn an_outside_teleport_is_picked_up_after_quiet_steps() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let id = part(&mut dm, 100.0, false);
    let mut world = PhysicsWorld::new();
    for _ in 0..5 {
        world.step(&mut dm, 1.0 / 60.0);
    }
    dm.set_property(
        id,
        "CFrame",
        Variant::CFrame(CFrame::from_position(Vector3::new(0.0, 500.0, 0.0))),
    )
    .unwrap();
    world.step(&mut dm, 1.0 / 60.0);
    assert!(y_of(&dm, id) > 400.0, "teleport was ignored");
}

#[test]
fn anchoring_a_falling_part_stops_it() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let id = part(&mut dm, 100.0, false);
    let mut world = PhysicsWorld::new();
    for _ in 0..5 {
        world.step(&mut dm, 1.0 / 60.0);
    }
    dm.set_property(id, "Anchored", Variant::Bool(true))
        .unwrap();
    world.step(&mut dm, 1.0 / 60.0);
    let held = y_of(&dm, id);
    for _ in 0..10 {
        world.step(&mut dm, 1.0 / 60.0);
    }
    assert_eq!(y_of(&dm, id), held);
}
