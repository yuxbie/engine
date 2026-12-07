//! One simulation test per constraint class (the hinge has its own in `world.rs`).

use sentez_dom::DataModel;
use sentez_physics::PhysicsWorld;
use sentez_types::{CFrame, InstanceId, Variant, Vector3};

struct Rig {
    dm: DataModel,
    world: PhysicsWorld,
    anchor: InstanceId,
    body: InstanceId,
}

fn part(dm: &mut DataModel, pos: Vector3, size: Vector3, anchored: bool) -> InstanceId {
    let ws = dm.get_service("Workspace").unwrap();
    let p = dm.create("Part").unwrap();
    dm.set_property(p, "Size", Variant::Vector3(size)).unwrap();
    dm.set_property(p, "CFrame", Variant::CFrame(CFrame::from_position(pos)))
        .unwrap();
    dm.set_property(p, "Anchored", Variant::Bool(anchored))
        .unwrap();
    dm.set_property(p, "CanCollide", Variant::Bool(false))
        .unwrap();
    dm.set_parent(p, Some(ws)).unwrap();
    p
}

fn attach(dm: &mut DataModel, to: InstanceId, at: Vector3) -> InstanceId {
    let a = dm.create("Attachment").unwrap();
    dm.set_property(a, "CFrame", Variant::CFrame(CFrame::from_position(at)))
        .unwrap();
    dm.set_parent(a, Some(to)).unwrap();
    a
}

/// An anchored part at `anchor_at` and a free 1-stud part at `body_at`; attachments sit at the
/// anchor's origin and at `body_offset` in the body's space.
fn rig(
    class: &str,
    anchor_at: Vector3,
    body_at: Vector3,
    body_offset: Vector3,
    props: &[(&str, Variant)],
) -> Rig {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let anchor = part(&mut dm, anchor_at, Vector3::ONE, true);
    let body = part(&mut dm, body_at, Vector3::ONE, false);
    let a0 = attach(&mut dm, anchor, Vector3::ZERO);
    let a1 = attach(&mut dm, body, body_offset);
    let c = dm.create(class).unwrap();
    dm.set_property(c, "Attachment0", Variant::Ref(Some(a0)))
        .unwrap();
    dm.set_property(c, "Attachment1", Variant::Ref(Some(a1)))
        .unwrap();
    for (k, v) in props {
        dm.set_property(c, k, v.clone()).unwrap();
    }
    let ws = dm.get_service("Workspace").unwrap();
    dm.set_parent(c, Some(ws)).unwrap();
    Rig {
        dm,
        world: PhysicsWorld::new(),
        anchor,
        body,
    }
}

impl Rig {
    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0) as usize {
            self.world.step(&mut self.dm, 1.0 / 60.0);
        }
    }
    fn cframe(&self, id: InstanceId) -> CFrame {
        self.dm.property(id, "CFrame").unwrap().as_cframe().unwrap()
    }
    fn gap(&self) -> f32 {
        (self.cframe(self.body).position - self.cframe(self.anchor).position).magnitude()
    }
    fn push(&mut self, linear: Vector3, angular: Vector3) {
        let b = self.body;
        self.dm
            .set_property(b, "AssemblyLinearVelocity", Variant::Vector3(linear))
            .unwrap();
        self.dm
            .set_property(b, "AssemblyAngularVelocity", Variant::Vector3(angular))
            .unwrap();
    }
}

fn v(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3::new(x, y, z)
}

#[test]
fn ball_socket_swings_but_keeps_its_distance_to_the_pivot() {
    let mut r = rig(
        "BallSocketConstraint",
        v(0.0, 30.0, 0.0),
        v(3.0, 30.0, 0.0),
        v(-3.0, 0.0, 0.0),
        &[],
    );
    let mut lowest = f32::MAX;
    for _ in 0..90 {
        r.run(1.0 / 60.0);
        lowest = lowest.min(r.cframe(r.body).position.y);
        assert!((r.gap() - 3.0).abs() < 0.3, "gap {}", r.gap());
    }
    assert!(lowest < 27.5, "should have swung down, lowest y = {lowest}");
}

#[test]
fn ball_socket_twist_limits_stop_rotation_about_the_axis() {
    let limits = [
        ("TwistLimitsEnabled", Variant::Bool(true)),
        ("TwistLowerAngle", Variant::Float(-10.0)),
        ("TwistUpperAngle", Variant::Float(10.0)),
    ];
    let mut r = rig(
        "BallSocketConstraint",
        v(0.0, 30.0, 0.0),
        v(0.0, 30.0, 0.0),
        Vector3::ZERO,
        &limits,
    );
    r.dm.set_property(r.body, "Anchored", Variant::Bool(false))
        .unwrap();
    r.push(Vector3::ZERO, v(6.0, 0.0, 0.0));
    r.run(1.0);
    let twist = r.cframe(r.body).rotation.y_axis.y.clamp(-1.0, 1.0).acos();
    assert!(
        twist < 0.5,
        "twist limited to about 10 degrees, got {twist} rad"
    );
}

#[test]
fn prismatic_slides_along_its_axis_inside_its_limits_and_never_rotates() {
    let props = [
        ("LimitsEnabled", Variant::Bool(true)),
        ("LowerLimit", Variant::Float(0.0)),
        ("UpperLimit", Variant::Float(5.0)),
    ];
    let mut r = rig(
        "PrismaticConstraint",
        v(0.0, 30.0, 0.0),
        v(0.0, 30.0, 3.0),
        v(0.0, 0.0, -3.0),
        &props,
    );
    r.push(v(10.0, 0.0, 0.0), v(4.0, 0.0, 0.0));
    r.run(2.0);
    let cf = r.cframe(r.body);
    assert!(
        cf.position.x > 3.0 && cf.position.x < 5.3,
        "x = {}",
        cf.position.x
    );
    assert!((cf.position.y - 30.0).abs() < 0.2, "y = {}", cf.position.y);
    assert!(cf.rotation.y_axis.y > 0.99, "prismatic must not rotate");
}

#[test]
fn cylindrical_slides_like_a_prismatic_but_also_spins_about_the_axis() {
    let props = [
        ("LimitsEnabled", Variant::Bool(true)),
        ("LowerLimit", Variant::Float(0.0)),
        ("UpperLimit", Variant::Float(5.0)),
    ];
    let mut r = rig(
        "CylindricalConstraint",
        v(0.0, 30.0, 0.0),
        v(0.0, 30.0, 0.0),
        Vector3::ZERO,
        &props,
    );
    r.push(v(10.0, 0.0, 0.0), v(4.0, 0.0, 0.0));
    r.run(1.0);
    let cf = r.cframe(r.body);
    assert!(cf.position.x < 5.3, "x = {}", cf.position.x);
    assert!((cf.position.y - 30.0).abs() < 0.2, "y = {}", cf.position.y);
    assert!(
        cf.rotation.y_axis.y < 0.9,
        "spun about the sliding axis, up.y = {}",
        cf.rotation.y_axis.y
    );
}

#[test]
fn spring_pulls_a_stretched_part_back_to_near_its_free_length() {
    let props = [
        ("FreeLength", Variant::Float(4.0)),
        ("Stiffness", Variant::Float(5000.0)),
        ("Damping", Variant::Float(100.0)),
    ];
    let mut r = rig(
        "SpringConstraint",
        v(0.0, 30.0, 0.0),
        v(0.0, 24.0, 0.0),
        Vector3::ZERO,
        &props,
    );
    r.run(6.0);
    assert!(r.gap() > 3.7 && r.gap() < 4.5, "gap {}", r.gap());
}

#[test]
fn rope_lets_a_part_fall_until_taut_then_holds_its_length() {
    let mut r = rig(
        "RopeConstraint",
        v(0.0, 30.0, 0.0),
        v(4.0, 30.0, 0.0),
        Vector3::ZERO,
        &[("Length", Variant::Float(5.0))],
    );
    r.run(0.1);
    assert!(r.gap() < 5.05);
    r.run(2.0);
    assert!(r.gap() < 5.3, "gap {}", r.gap());
    assert!(r.cframe(r.body).position.y < 29.0, "should have fallen");
}

#[test]
fn rod_keeps_an_exact_distance() {
    let mut r = rig(
        "RodConstraint",
        v(0.0, 30.0, 0.0),
        v(5.0, 30.0, 0.0),
        Vector3::ZERO,
        &[("Length", Variant::Float(5.0))],
    );
    r.run(2.0);
    assert!((r.gap() - 5.0).abs() < 0.3, "gap {}", r.gap());
    assert!(r.cframe(r.body).position.y < 29.0, "should have swung down");
}

#[test]
fn massless_part_welded_to_a_massful_one_adds_no_mass() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let heavy = part(&mut dm, v(0.0, 50.0, 0.0), Vector3::ONE, false);
    let light = part(&mut dm, v(3.0, 50.0, 0.0), v(2.0, 2.0, 2.0), false);
    let alone = part(&mut dm, v(20.0, 50.0, 0.0), v(2.0, 2.0, 2.0), false);
    for id in [light, alone] {
        dm.set_property(id, "Massless", Variant::Bool(true))
            .unwrap();
    }
    let weld = dm.create("WeldConstraint").unwrap();
    dm.set_property(weld, "Part0", Variant::Ref(Some(heavy)))
        .unwrap();
    dm.set_property(weld, "Part1", Variant::Ref(Some(light)))
        .unwrap();
    let ws = dm.get_service("Workspace").unwrap();
    dm.set_parent(weld, Some(ws)).unwrap();
    let mut w = PhysicsWorld::new();
    w.sync(&mut dm);
    assert!(w.mass(light).unwrap() < 0.001, "welded massless part");
    assert!((w.mass(heavy).unwrap() - 0.7).abs() < 0.01);
    assert!(
        (w.mass(alone).unwrap() - 5.6).abs() < 0.01,
        "lone part keeps mass"
    );
    dm.set_property(light, "Massless", Variant::Bool(false))
        .unwrap();
    w.sync(&mut dm);
    assert!((w.mass(light).unwrap() - 5.6).abs() < 0.01, "mass restored");
}
