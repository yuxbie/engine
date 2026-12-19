//! Keeps the extracted render scene in step with the DataModel without re-walking it every frame.

use crate::scene_texture::scene_key;
use sentez_dom::DataModel;
use sentez_render::Scene;
use std::time::Instant;

/// A scene plus its content key, borrowed for one paint call.
pub struct SceneView<'a> {
    pub scene: &'a Scene,
    pub key: u64,
}

/// Re-extracts only when [`DataModel::revision`] moved.
#[derive(Default)]
pub struct SceneCache {
    revision: Option<u64>,
    epoch: u64,
    assets: Option<std::path::PathBuf>,
    scene: Scene,
    key: u64,
}

impl SceneCache {
    pub fn project(&mut self, epoch: u64, path: Option<&std::path::Path>) {
        if self.epoch != epoch {
            self.revision = None;
            self.epoch = epoch;
            self.assets = path.and_then(|p| p.parent()).map(|p| p.join("assets"));
        }
    }
    /// Returns true when the scene was rebuilt.
    pub fn refresh(&mut self, dm: &DataModel) -> bool {
        if self.revision == Some(dm.revision()) {
            return false;
        }
        self.scene = sentez_render::extract(dm);
        self.scene.sky_settings.assets.clone_from(&self.assets);
        self.key = scene_key(&self.scene);
        self.revision = Some(dm.revision());
        true
    }

    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    pub fn view(&self) -> SceneView<'_> {
        SceneView {
            scene: &self.scene,
            key: self.key,
        }
    }
}

/// Milliseconds one idle frame spends on scene change detection.
pub fn idle_cost_ms(dm: &DataModel, cache: &mut SceneCache) -> f32 {
    cache.refresh(dm);
    let started = Instant::now();
    let runs = 1000;
    let mut rebuilt = false;
    for _ in 0..runs {
        rebuilt |= cache.refresh(dm);
    }
    std::hint::black_box(rebuilt);
    started.elapsed().as_secs_f32() * 1000.0 / runs as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::viewport::camera_sync::CameraSync;
    use sentez_render::Camera;
    use sentez_types::Variant;

    fn place() -> (DataModel, sentez_types::InstanceId) {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let ws = dm.find_service("Workspace").unwrap();
        let part = dm.create("Part").unwrap();
        dm.set_parent(part, Some(ws)).unwrap();
        (dm, part)
    }

    #[test]
    fn an_unchanged_model_is_not_extracted_again() {
        let (dm, _) = place();
        let mut cache = SceneCache::default();
        assert!(cache.refresh(&dm));
        assert!(!cache.refresh(&dm));
        assert_eq!(cache.scene().parts.len(), 1);
    }

    #[test]
    fn a_property_change_rebuilds_the_scene_and_changes_its_key() {
        let (mut dm, part) = place();
        let mut cache = SceneCache::default();
        cache.refresh(&dm);
        let key = cache.view().key;
        let color = Variant::Color3(sentez_types::Color3 {
            r: 1.0,
            g: 0.0,
            b: 0.0,
        });
        dm.set_property(part, "Color", color).unwrap();
        assert!(cache.refresh(&dm));
        assert_ne!(cache.view().key, key);
    }

    #[test]
    fn moving_the_editor_camera_does_not_rebuild_the_scene() {
        let (mut dm, _) = place();
        let mut cache = SceneCache::default();
        let mut sync = CameraSync::default();
        let mut camera = Camera::default();
        sync.sync(&mut dm, &mut camera);
        cache.refresh(&dm);
        camera.eye.x += 10.0;
        sync.sync(&mut dm, &mut camera);
        assert!(!cache.refresh(&dm));
    }
}
