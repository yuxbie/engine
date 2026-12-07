//! Frame-time benchmark: `cargo run --release -p sentez-physics --example bench`.
//! Drops a pile of boxes on a floor and reports the per-frame cost of `PhysicsWorld::step`.

use sentez_dom::DataModel;
use sentez_physics::PhysicsWorld;
use sentez_types::{CFrame, Variant, Vector3};
use std::time::Instant;

fn scene(count: usize) -> DataModel {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service("Workspace").unwrap();
    let mut add = |pos: Vector3, size: Vector3, anchored: bool| {
        let p = dm.create("Part").unwrap();
        dm.set_property(p, "Size", Variant::Vector3(size)).unwrap();
        dm.set_property(p, "CFrame", Variant::CFrame(CFrame::from_position(pos)))
            .unwrap();
        dm.set_property(p, "Anchored", Variant::Bool(anchored))
            .unwrap();
        dm.set_parent(p, Some(ws)).unwrap();
    };
    add(Vector3::ZERO, Vector3::new(200.0, 2.0, 200.0), true);
    let side = (count as f32).cbrt().ceil() as usize;
    for i in 0..count {
        let (x, y, z) = (i % side, (i / side) % side, i / (side * side));
        add(
            Vector3::new(
                x as f32 * 2.2 - 20.0,
                5.0 + y as f32 * 2.2,
                z as f32 * 2.2 - 20.0,
            ),
            Vector3::new(2.0, 2.0, 2.0),
            false,
        );
    }
    dm
}

fn main() {
    println!(
        "{:>8} {:>10} {:>10} {:>10} {:>10}",
        "boxes", "mean ms", "p95 ms", "max ms", "awake"
    );
    for count in [100, 500, 1000, 2000] {
        let mut dm = scene(count);
        let mut world = PhysicsWorld::new();
        let mut times = Vec::new();
        for _ in 0..300 {
            let t = Instant::now();
            world.step(&mut dm, 1.0 / 60.0);
            times.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        times.sort_by(|a, b| a.total_cmp(b));
        let mean = times.iter().sum::<f64>() / times.len() as f64;
        println!(
            "{:>8} {:>10.2} {:>10.2} {:>10.2} {:>10}",
            count,
            mean,
            times[times.len() * 95 / 100],
            times[times.len() - 1],
            world.awake_parts()
        );
    }
}
