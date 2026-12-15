use sentez_dom::DataModel;
use sentez_physics::PhysicsWorld;
use sentez_types::{CFrame, InstanceId, Variant, Vector3};

fn dm() -> DataModel {
    DataModel::new(sentez_reflection::embedded())
}

fn part(dm: &mut DataModel, pos: Vector3, size: Vector3, anchored: bool) -> InstanceId {
    let ws = dm.get_service("Workspace").unwrap();
    let p = dm.create("Part").unwrap();
    dm.set_property(p, "Size", Variant::Vector3(size)).unwrap();
    dm.set_property(p, "CFrame", Variant::CFrame(CFrame::from_position(pos)))
        .unwrap();
    dm.set_property(p, "Anchored", Variant::Bool(anchored))
        .unwrap();
    dm.set_parent(p, Some(ws)).unwrap();
    p
}

fn pos(dm: &DataModel, id: InstanceId) -> Vector3 {
    dm.property(id, "CFrame")
        .unwrap()
        .as_cframe()
        .unwrap()
        .position
}

fn run(w: &mut PhysicsWorld, dm: &mut DataModel, seconds: f64) {
    for _ in 0..(seconds * 60.0) as usize {
        w.step(dm, 1.0 / 60.0);
    }
}

#[test]
fn unanchored_part_falls_and_rests_on_anchored_floor() {
    let mut dm = dm();
    let mut w = PhysicsWorld::new();
    let floor = part(&mut dm, Vector3::ZERO, Vector3::new(40.0, 2.0, 40.0), true);
    let brick = part(
        &mut dm,
        Vector3::new(0.0, 20.0, 0.0),
        Vector3::new(4.0, 2.0, 4.0),
        false,
    );
    run(&mut w, &mut dm, 4.0);
    assert_eq!(pos(&dm, floor), Vector3::ZERO);
    let y = pos(&dm, brick).y;
    assert!((y - 2.0).abs() < 0.1, "resting height {y}");
}

#[test]
fn anchored_parts_do_not_move_and_gravity_is_workspace_gravity() {
    let mut dm = dm();
    let ws = dm.get_service("Workspace").unwrap();
    dm.set_property(ws, "Gravity", Variant::Float(0.0)).unwrap();
    let mut w = PhysicsWorld::new();
    let a = part(&mut dm, Vector3::new(0.0, 50.0, 0.0), Vector3::ONE, true);
    let b = part(&mut dm, Vector3::new(5.0, 50.0, 0.0), Vector3::ONE, false);
    run(&mut w, &mut dm, 1.0);
    assert_eq!(pos(&dm, a).y, 50.0);
    assert!((pos(&dm, b).y - 50.0).abs() < 1e-3);
}

#[test]
fn script_writes_teleport_bodies_and_velocity_property_is_applied() {
    let mut dm = dm();
    let ws = dm.get_service("Workspace").unwrap();
    dm.set_property(ws, "Gravity", Variant::Float(0.0)).unwrap();
    let mut w = PhysicsWorld::new();
    let p = part(&mut dm, Vector3::ZERO, Vector3::ONE, false);
    run(&mut w, &mut dm, 0.1);
    dm.set_property(
        p,
        "AssemblyLinearVelocity",
        Variant::Vector3(Vector3::new(10.0, 0.0, 0.0)),
    )
    .unwrap();
    run(&mut w, &mut dm, 1.0);
    let x = pos(&dm, p).x;
    assert!((x - 10.0).abs() < 0.5, "x = {x}");
    dm.set_property(
        p,
        "CFrame",
        Variant::CFrame(CFrame::from_position(Vector3::new(0.0, 100.0, 0.0))),
    )
    .unwrap();
    run(&mut w, &mut dm, 0.1);
    assert!((pos(&dm, p).y - 100.0).abs() < 0.5);
}

#[test]
fn touched_events_begin_and_end() {
    let mut dm = dm();
    let mut w = PhysicsWorld::new();
    let floor = part(&mut dm, Vector3::ZERO, Vector3::new(40.0, 2.0, 40.0), true);
    let brick = part(
        &mut dm,
        Vector3::new(0.0, 6.0, 0.0),
        Vector3::new(4.0, 2.0, 4.0),
        false,
    );
    let mut began = Vec::new();
    for _ in 0..180 {
        for e in w.step(&mut dm, 1.0 / 60.0) {
            if e.began {
                began.push((e.a, e.b));
            }
        }
    }
    assert!(began
        .iter()
        .any(|(a, b)| [*a, *b].contains(&floor) && [*a, *b].contains(&brick)));
    assert_eq!(w.touching_parts(brick), vec![floor]);
    dm.set_property(
        brick,
        "CFrame",
        Variant::CFrame(CFrame::from_position(Vector3::new(0.0, 50.0, 0.0))),
    )
    .unwrap();
    let mut ended = false;
    for _ in 0..10 {
        ended |= w.step(&mut dm, 1.0 / 60.0).iter().any(|e| !e.began);
    }
    assert!(ended);
}

#[test]
fn can_collide_false_passes_through_but_still_touches() {
    let mut dm = dm();
    let mut w = PhysicsWorld::new();
    let _floor = part(&mut dm, Vector3::ZERO, Vector3::new(40.0, 2.0, 40.0), true);
    let ghost = part(
        &mut dm,
        Vector3::new(0.0, 6.0, 0.0),
        Vector3::new(4.0, 2.0, 4.0),
        false,
    );
    dm.set_property(ghost, "CanCollide", Variant::Bool(false))
        .unwrap();
    let mut touched = false;
    for _ in 0..120 {
        touched |= w.step(&mut dm, 1.0 / 60.0).iter().any(|e| e.began);
    }
    assert!(touched);
    assert!(pos(&dm, ghost).y < -1.0);
}

#[test]
fn collision_groups_disable_collisions() {
    let mut dm = dm();
    let mut w = PhysicsWorld::new();
    w.groups.register("Ghosts").unwrap();
    w.groups.set_collidable("Ghosts", "Default", false).unwrap();
    let _floor = part(&mut dm, Vector3::ZERO, Vector3::new(40.0, 2.0, 40.0), true);
    let g = part(
        &mut dm,
        Vector3::new(0.0, 6.0, 0.0),
        Vector3::new(4.0, 2.0, 4.0),
        false,
    );
    dm.set_property(g, "CollisionGroup", Variant::String("Ghosts".into()))
        .unwrap();
    run(&mut w, &mut dm, 2.0);
    assert!(pos(&dm, g).y < -5.0);
}

#[test]
fn weld_constraint_keeps_parts_together_and_removed_parts_leave_the_world() {
    let mut dm = dm();
    let mut w = PhysicsWorld::new();
    let _floor = part(&mut dm, Vector3::ZERO, Vector3::new(40.0, 2.0, 40.0), true);
    let a = part(
        &mut dm,
        Vector3::new(0.0, 10.0, 0.0),
        Vector3::new(2.0, 2.0, 2.0),
        false,
    );
    let b = part(
        &mut dm,
        Vector3::new(3.0, 10.0, 0.0),
        Vector3::new(2.0, 2.0, 2.0),
        false,
    );
    let weld = dm.create("WeldConstraint").unwrap();
    dm.set_property(weld, "Part0", Variant::Ref(Some(a)))
        .unwrap();
    dm.set_property(weld, "Part1", Variant::Ref(Some(b)))
        .unwrap();
    dm.set_parent(weld, Some(a)).unwrap();
    run(&mut w, &mut dm, 3.0);
    let (pa, pb) = (pos(&dm, a), pos(&dm, b));
    assert!(((pb.x - pa.x) - 3.0).abs() < 0.2, "offset {}", pb.x - pa.x);
    assert!((pa.y - pb.y).abs() < 0.2);
    assert_eq!(w.connected_parts(a, false), vec![b]);
    let before = w.tracked_parts();
    dm.destroy(b);
    w.step(&mut dm, 1.0 / 60.0);
    assert_eq!(w.tracked_parts(), before - 1);
}

#[test]
fn fixed_step_simulation_is_deterministic() {
    fn trial() -> Vec<Vector3> {
        let mut dm = dm();
        let mut w = PhysicsWorld::new();
        part(
            &mut dm,
            Vector3::ZERO,
            Vector3::new(1000.0, 2.0, 1000.0),
            true,
        );
        let ids: Vec<_> = (0..6)
            .map(|i| {
                part(
                    &mut dm,
                    Vector3::new(i as f32 * 0.7, 5.0 + i as f32 * 2.5, 0.0),
                    Vector3::new(2.0, 2.0, 2.0),
                    false,
                )
            })
            .collect();
        for _ in 0..240 {
            w.step(&mut dm, 1.0 / 60.0);
        }
        ids.into_iter().map(|i| pos(&dm, i)).collect()
    }
    assert_eq!(trial(), trial());
}

#[test]
fn hinge_constraint_swings_a_part_about_its_attachment() {
    let mut dm = dm();
    let mut w = PhysicsWorld::new();
    let ws = dm.get_service("Workspace").unwrap();
    let anchor = part(&mut dm, Vector3::new(0.0, 20.0, 0.0), Vector3::ONE, true);
    let arm = part(
        &mut dm,
        Vector3::new(4.0, 20.0, 0.0),
        Vector3::new(8.0, 1.0, 1.0),
        false,
    );
    let a0 = dm.create("Attachment").unwrap();
    dm.set_parent(a0, Some(anchor)).unwrap();
    let a1 = dm.create("Attachment").unwrap();
    let turn = CFrame::from_euler_angles_xyz(0.0, std::f32::consts::FRAC_PI_2, 0.0);
    dm.set_property(a0, "CFrame", Variant::CFrame(turn))
        .unwrap();
    let at_end = CFrame {
        position: Vector3::new(-4.0, 0.0, 0.0),
        ..turn
    };
    dm.set_property(a1, "CFrame", Variant::CFrame(at_end))
        .unwrap();
    dm.set_parent(a1, Some(arm)).unwrap();
    let hinge = dm.create("HingeConstraint").unwrap();
    dm.set_property(hinge, "Attachment0", Variant::Ref(Some(a0)))
        .unwrap();
    dm.set_property(hinge, "Attachment1", Variant::Ref(Some(a1)))
        .unwrap();
    dm.set_parent(hinge, Some(ws)).unwrap();
    run(&mut w, &mut dm, 1.5);
    let p = pos(&dm, arm);
    assert!(p.y < 18.0, "arm should have swung down, y = {}", p.y);
    let d = ((p.x).powi(2) + (p.y - 20.0).powi(2)).sqrt();
    assert!(
        (d - 4.0).abs() < 0.3,
        "arm centre stays 4 studs from the pivot, got {d}"
    );
}

#[test]
fn no_collision_constraint_lets_parts_pass_through_each_other() {
    let mut dm = dm();
    let mut w = PhysicsWorld::new();
    let ws = dm.get_service("Workspace").unwrap();
    let floor = part(&mut dm, Vector3::ZERO, Vector3::new(40.0, 2.0, 40.0), true);
    let brick = part(
        &mut dm,
        Vector3::new(0.0, 8.0, 0.0),
        Vector3::new(4.0, 2.0, 4.0),
        false,
    );
    let nc = dm.create("NoCollisionConstraint").unwrap();
    dm.set_property(nc, "Part0", Variant::Ref(Some(floor)))
        .unwrap();
    dm.set_property(nc, "Part1", Variant::Ref(Some(brick)))
        .unwrap();
    dm.set_parent(nc, Some(ws)).unwrap();
    run(&mut w, &mut dm, 2.0);
    assert!(pos(&dm, brick).y < -5.0);
    assert!(!w.can_collide_with(floor, brick));
}

#[test]
fn a_settled_world_stops_stepping_until_something_moves() {
    let mut dm = dm();
    let mut w = PhysicsWorld::new();
    part(&mut dm, Vector3::ZERO, Vector3::new(40.0, 2.0, 40.0), true);
    let brick = part(
        &mut dm,
        Vector3::new(0.0, 4.0, 0.0),
        Vector3::new(4.0, 4.0, 4.0),
        false,
    );
    // Long enough for the box to land and rapier to put it to sleep.
    run(&mut w, &mut dm, 10.0);
    assert!(w.all_asleep(), "box should be asleep after settling");
    let before = w.steps_taken();
    let idle = w.idle_frames();
    for _ in 0..10 {
        assert!(w.step(&mut dm, 1.0 / 60.0).is_empty());
    }
    assert_eq!(w.steps_taken(), before, "no physics steps while asleep");
    assert_eq!(w.idle_frames(), idle + 10);
    // Moving the body wakes it and stepping resumes.
    let lifted = Vector3::new(0.0, 20.0, 0.0);
    dm.set_property(
        brick,
        "CFrame",
        Variant::CFrame(CFrame::from_position(lifted)),
    )
    .unwrap();
    for _ in 0..30 {
        w.step(&mut dm, 1.0 / 60.0);
    }
    assert!(
        w.steps_taken() > before,
        "play resumes after an outside edit"
    );
    assert!(pos(&dm, brick).y < 20.0, "the moved box falls again");
}
