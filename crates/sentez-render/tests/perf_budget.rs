//! Loose frame-budget budgets, run in CI. They are not performance targets: they catch a
//! regression that makes a frame an order of magnitude more expensive than it is today.
//! Numbers come from a 2-vCPU software-rasterizer sandbox, so the limits are deliberately wide.

use sentez_dom::DataModel;
use sentez_render::gpu::Headless;
use sentez_types::{CFrame, Variant, Vector3};

fn grid(parts: usize) -> DataModel {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.find_service("Workspace").expect("Workspace");
    let side = (parts as f32).sqrt().ceil() as usize;
    for i in 0..parts {
        let id = dm.create("Part").unwrap();
        let (x, z) = ((i % side) as f32, (i / side) as f32);
        dm.set_property(
            id,
            "CFrame",
            Variant::CFrame(CFrame::from_position(Vector3::new(
                x * 6.0 - side as f32 * 3.0,
                2.0,
                z * 6.0 - side as f32 * 3.0,
            ))),
        )
        .unwrap();
        dm.set_property(id, "Size", Variant::Vector3(Vector3::new(4.0, 4.0, 4.0)))
            .unwrap();
        dm.set_property(id, "Anchored", Variant::Bool(true))
            .unwrap();
        dm.set_parent(id, Some(ws)).unwrap();
    }
    dm
}

#[test]
fn scene_extraction_of_ten_thousand_parts_is_one_digit_milliseconds() {
    let dm = grid(10_000);
    let started = std::time::Instant::now();
    let scene = sentez_render::extract(&dm);
    let ms = started.elapsed().as_secs_f32() * 1000.0;
    assert_eq!(scene.parts.len(), 10_000);
    assert!(ms < 500.0, "extract took {ms:.1} ms for 10k parts");
}

#[test]
fn culling_and_instance_building_stay_off_the_frame_budget() {
    let mut dm = grid(10_000);
    let lighting = dm.get_service(sentez_types::names::Lighting).unwrap();
    assert!(!sentez_render::extract(&dm).global_shadows);
    dm.set_property(
        lighting,
        sentez_types::names::GlobalShadows,
        Variant::Bool(true),
    )
    .unwrap();
    let scene = sentez_render::extract(&dm);
    assert!(scene.global_shadows);
    let camera = sentez_render::Camera::default();
    let frustum = sentez_render::cull::Frustum::for_camera(&camera, 16.0 / 9.0);
    let started = std::time::Instant::now();
    let (visible, stats) = sentez_render::cull::visible(&scene.parts, &frustum, camera.eye, 800.0);
    let batches = sentez_render::gpu::instances::build_visible(&scene, camera.eye, Some(&visible));
    let ms = started.elapsed().as_secs_f32() * 1000.0;
    assert_eq!(stats.input, 10_000);
    assert!(
        batches.instances.len() < stats.input,
        "the camera sees a slice of the grid, not all of it"
    );
    assert!(ms < 100.0, "cull + instance build took {ms:.1} ms");
}

#[cfg(feature = "gpu")]
#[test]
fn a_frame_of_ten_thousand_parts_renders_on_whatever_adapter_exists() {
    let Some(mut h) = Headless::new(sentez_render::gpu::default_level()) else {
        eprintln!("no GPU adapter: skipping the render budget");
        return;
    };
    let mut dm = grid(10_000);
    let lighting = dm.get_service(sentez_types::names::Lighting).unwrap();
    assert!(!sentez_render::extract(&dm).global_shadows);
    dm.set_property(
        lighting,
        sentez_types::names::GlobalShadows,
        Variant::Bool(true),
    )
    .unwrap();
    let scene = sentez_render::extract(&dm);
    assert!(scene.global_shadows);
    let camera = sentez_render::Camera::default();
    h.render_blocking(&scene, &camera, 1280, 720);
    let first = h.renderer.stats().clone();
    assert!(first.instance_upload);
    assert!(!first.shadow_cached, "the first frame draws the shadow map");
    let started = std::time::Instant::now();
    for _ in 0..3 {
        h.render_blocking(&scene, &camera, 1280, 720);
    }
    let ms = started.elapsed().as_secs_f32() * 1000.0 / 3.0;
    let stats = h.renderer.stats().clone();
    assert!(!stats.instance_upload);
    assert!(stats.cull.culled() > 0, "the grid extends past the view");
    h.render_blocking(&scene, &camera, 1280, 720);
    assert!(
        h.renderer.stats().shadow_cached,
        "an unchanged scene reuses its shadow map"
    );
    assert!(
        ms < 5_000.0,
        "10k-part frame took {ms:.1} ms ({})",
        h.adapter_name
    );
    eprintln!(
        "10k parts: {:.1} ms, {} draws, {} instances, culled {}",
        ms,
        stats.draw_calls,
        stats.instances,
        stats.cull.culled()
    );
}
