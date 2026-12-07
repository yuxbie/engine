//! What the viewport pays per UI frame to learn whether the scene changed.

use sentez_dom::DataModel;
use sentez_render::Scene;
use std::time::Instant;

/// Milliseconds one idle frame spends on scene extraction and change detection.
pub fn idle_cost_ms(dm: &DataModel, scene: &mut Scene) -> f32 {
    let started = Instant::now();
    let runs = 5;
    let mut sink = 0u64;
    for _ in 0..runs {
        *scene = sentez_render::extract(dm);
        sink ^= crate::scene_texture::scene_key(scene);
    }
    std::hint::black_box(sink);
    started.elapsed().as_secs_f32() * 1000.0 / runs as f32
}
