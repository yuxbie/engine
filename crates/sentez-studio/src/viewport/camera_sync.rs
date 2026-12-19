//! Keeps the place's `Workspace.CurrentCamera` in step with the editor camera while editing, so
//! scripts and plugins that read it see what the viewport shows, and edits to it move the view.

use sentez_dom::DataModel;
use sentez_render::camera::Camera;
use sentez_types::glam::Mat3;
use sentez_types::{CFrame, InstanceId, Variant, Vector3};

/// Distance of `Camera.Focus` in front of the camera, as Studio keeps it.
const FOCUS_DISTANCE: f32 = 1.5;

#[derive(Default)]
pub struct CameraSync {
    last: Option<(InstanceId, CFrame)>,
}

pub fn cframe_of(camera: &Camera) -> CFrame {
    let f = camera.forward();
    let r = camera.right();
    let u = r.cross(f);
    CFrame {
        position: Vector3::from_glam(camera.eye),
        rotation: Mat3::from_cols(r, u, -f),
    }
}

/// Inverse of [`cframe_of`]: yaw 0 looks down -Z and positive yaw turns left.
pub fn apply_cframe(camera: &mut Camera, cf: CFrame) {
    let look = -cf.rotation.z_axis;
    camera.eye = cf.position.to_glam();
    camera.yaw = (-look.x).atan2(-look.z);
    camera.pitch = look.y.clamp(-1.0, 1.0).asin();
}

fn camera_of(dm: &DataModel) -> Option<InstanceId> {
    let ws = dm.find_service(sentez_types::names::Workspace)?;
    match dm.property(ws, sentez_types::names::CurrentCamera)? {
        Variant::Ref(Some(id)) => Some(id),
        _ => None,
    }
}

/// The view of the place's current camera, used while playing (scripts drive the instance).
pub fn game_camera(dm: &DataModel) -> Option<Camera> {
    let id = camera_of(dm)?;
    let cf = dm.property(id, sentez_types::names::CFrame)?.as_cframe()?;
    let mut camera = Camera::default();
    apply_cframe(&mut camera, cf);
    if let Some(fov) = dm
        .property(id, sentez_types::names::FieldOfView)
        .and_then(|v| v.as_f64())
    {
        camera.fov_degrees = fov.clamp(1., 120.) as f32;
    }
    Some(camera)
}

/// Studio adds a Camera when it opens a place that has none.
fn create_camera(dm: &mut DataModel) -> Option<InstanceId> {
    let ws = dm.find_service(sentez_types::names::Workspace)?;
    let cam = dm.create(sentez_types::names::Camera).ok()?;
    dm.set_parent(cam, Some(ws)).ok()?;
    Some(cam)
}

impl CameraSync {
    /// Called once per frame. A change to the instance made by someone else (Properties, a
    /// script) wins over the editor camera; otherwise the editor camera is written out.
    pub fn sync(&mut self, dm: &mut DataModel, camera: &mut Camera) {
        dm.untracked(|dm| self.sync_tracked(dm, camera));
    }

    fn sync_tracked(&mut self, dm: &mut DataModel, camera: &mut Camera) {
        let Some(id) = camera_of(dm).or_else(|| create_camera(dm)) else {
            return;
        };
        let stored = dm
            .property(id, sentez_types::names::CFrame)
            .and_then(|v| v.as_cframe());
        let last = self
            .last
            .filter(|(last_id, _)| *last_id == id)
            .map(|(_, cf)| cf);
        match (last, stored) {
            (Some(last), Some(stored)) if last != stored => apply_cframe(camera, stored),
            (None, Some(stored)) => apply_cframe(camera, stored),
            _ => {}
        }
        let cf = cframe_of(camera);
        let focus = CFrame {
            position: Vector3::from_glam(camera.eye + camera.forward() * FOCUS_DISTANCE),
            ..cf
        };
        let _ = dm.set_property(id, sentez_types::names::CFrame, Variant::CFrame(cf));
        let _ = dm.set_property(id, sentez_types::names::Focus, Variant::CFrame(focus));
        self.last = dm
            .property(id, sentez_types::names::CFrame)
            .and_then(|v| v.as_cframe())
            .map(|c| (id, c));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_types::glam::Vec3;

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-4
    }

    #[test]
    fn cframe_round_trips_through_the_editor_camera() {
        let cam = Camera {
            yaw: 1.1,
            pitch: -0.4,
            ..Camera::default()
        };
        let mut back = Camera::default();
        apply_cframe(&mut back, cframe_of(&cam));
        assert!(close(back.forward(), cam.forward()));
        assert!(close(back.eye, cam.eye));
    }

    #[test]
    fn the_game_view_follows_the_camera_instance() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let id = camera_of(&dm).unwrap();
        let cf = CFrame::from_position(Vector3::new(0.0, 10.0, 30.0));
        dm.set_property(id, "CFrame", Variant::CFrame(cf)).unwrap();
        let view = game_camera(&dm).unwrap();
        assert!(close(view.eye, Vec3::new(0.0, 10.0, 30.0)));
    }

    #[test]
    fn a_place_without_a_camera_gets_one() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let id = camera_of(&dm).unwrap();
        dm.destroy(id);
        assert!(camera_of(&dm).is_none());
        CameraSync::default().sync(&mut dm, &mut Camera::default());
        assert!(camera_of(&dm).is_some());
    }

    #[test]
    fn editing_the_camera_instance_moves_the_editor_view() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let mut cam = Camera::default();
        let mut sync = CameraSync::default();
        sync.sync(&mut dm, &mut cam);
        let id = camera_of(&dm).unwrap();
        let moved = CFrame::from_position(sentez_types::Vector3::new(5.0, 6.0, 7.0));
        dm.set_property(id, "CFrame", Variant::CFrame(moved))
            .unwrap();
        sync.sync(&mut dm, &mut cam);
        assert!(close(cam.eye, Vec3::new(5.0, 6.0, 7.0)));
        assert!(close(cam.forward(), Vec3::NEG_Z));
    }

    #[test]
    fn moving_the_editor_camera_updates_the_instance_and_focus() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let mut cam = Camera::default();
        let mut sync = CameraSync::default();
        sync.sync(&mut dm, &mut cam);
        cam.eye = Vec3::new(1.0, 2.0, 3.0);
        sync.sync(&mut dm, &mut cam);
        let id = camera_of(&dm).unwrap();
        let cf = dm.property(id, "CFrame").unwrap().as_cframe().unwrap();
        assert!(close(cf.position.to_glam(), Vec3::new(1.0, 2.0, 3.0)));
        let focus = dm.property(id, "Focus").unwrap().as_cframe().unwrap();
        assert!(close(
            focus.position.to_glam(),
            cam.eye + cam.forward() * FOCUS_DISTANCE
        ));
    }
}
