//! Properties Roblox computes from another one. Files only store `CFrame`, but scripts and
//! the Properties panel read and write `Position` / `Orientation`.

use crate::DataModel;
use sentez_types::glam::{EulerRot, Mat3, Quat};
use sentez_types::{CFrame, InstanceId, Variant, Vector3};

/// Degrees, `(x, y, z)`, applied in Roblox's YXZ order.
fn orientation_of(cf: CFrame) -> Vector3 {
    let (y, x, z) = Quat::from_mat3(&cf.rotation).to_euler(EulerRot::YXZ);
    Vector3::new(x.to_degrees(), y.to_degrees(), z.to_degrees())
}

fn rotation_from(deg: Vector3) -> Mat3 {
    Mat3::from_euler(
        EulerRot::YXZ,
        deg.y.to_radians(),
        deg.x.to_radians(),
        deg.z.to_radians(),
    )
}

/// `Workspace.CurrentCamera`: the assigned camera while it is still a Camera in the place,
/// otherwise the first Camera child of Workspace (what Studio's loader restores).
fn current_camera(dm: &DataModel, id: InstanceId) -> Option<Variant> {
    if let Some(Variant::Ref(Some(cam))) = dm
        .instance(id)?
        .props
        .get(sentez_types::names::CurrentCamera)
    {
        if dm.exists(*cam)
            && dm.is_a(*cam, sentez_types::names::Camera)
            && dm.is_descendant_of(*cam, id)
        {
            return Some(Variant::Ref(Some(*cam)));
        }
    }
    Some(Variant::Ref(
        dm.find_first_child_of_class(id, sentez_types::names::Camera),
    ))
}

pub fn get(dm: &DataModel, id: InstanceId, name: &str) -> Option<Variant> {
    if name == sentez_types::names::CurrentCamera && dm.is_a(id, sentez_types::names::Workspace) {
        return current_camera(dm, id);
    }
    if !matches!(
        name,
        sentez_types::names::Position
            | sentez_types::names::Orientation
            | sentez_types::names::Rotation
    ) || !dm.is_a(id, sentez_types::names::BasePart)
    {
        return None;
    }
    let cf = dm.property(id, sentez_types::names::CFrame)?.as_cframe()?;
    Some(Variant::Vector3(if name == sentez_types::names::Position {
        cf.position
    } else {
        orientation_of(cf)
    }))
}

/// If `name` is virtual, returns the equivalent write to a real property.
pub fn translate_set(
    dm: &DataModel,
    id: InstanceId,
    name: &str,
    value: &Variant,
) -> Option<(&'static str, Variant)> {
    if !matches!(
        name,
        sentez_types::names::Position
            | sentez_types::names::Orientation
            | sentez_types::names::Rotation
    ) || !dm.is_a(id, sentez_types::names::BasePart)
    {
        return None;
    }
    let v = value.as_vector3()?;
    let cf = dm.property(id, sentez_types::names::CFrame)?.as_cframe()?;
    let new = if name == sentez_types::names::Position {
        CFrame { position: v, ..cf }
    } else {
        CFrame {
            rotation: rotation_from(v),
            ..cf
        }
    };
    Some((sentez_types::names::CFrame, Variant::CFrame(new)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_place_has_camera_and_terrain_and_current_camera_points_at_it() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let ws = dm.find_service("Workspace").unwrap();
        let cam = dm.find_first_child_of_class(ws, "Camera").expect("Camera");
        assert!(dm.find_first_child_of_class(ws, "Terrain").is_some());
        assert_eq!(
            dm.property(ws, "CurrentCamera"),
            Some(Variant::Ref(Some(cam)))
        );
        assert_eq!(dm.property(cam, "FieldOfView"), Some(Variant::Float(70.0)));
        let other = dm.create("Camera").unwrap();
        dm.set_parent(other, Some(ws)).unwrap();
        dm.set_property(ws, "CurrentCamera", Variant::Ref(Some(other)))
            .unwrap();
        assert_eq!(
            dm.property(ws, "CurrentCamera"),
            Some(Variant::Ref(Some(other)))
        );
        dm.destroy(other);
        assert_eq!(
            dm.property(ws, "CurrentCamera"),
            Some(Variant::Ref(Some(cam)))
        );
    }

    #[test]
    fn position_and_orientation_roundtrip_through_cframe() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let p = dm.create("Part").unwrap();
        dm.set_property(p, "Position", Variant::Vector3(Vector3::new(1.0, 2.0, 3.0)))
            .unwrap();
        dm.set_property(
            p,
            "Orientation",
            Variant::Vector3(Vector3::new(0.0, 90.0, 0.0)),
        )
        .unwrap();
        assert_eq!(
            dm.property(p, "Position").unwrap().as_vector3().unwrap(),
            Vector3::new(1.0, 2.0, 3.0)
        );
        let o = dm.property(p, "Orientation").unwrap().as_vector3().unwrap();
        assert!((o.y - 90.0).abs() < 1e-3, "{o:?}");
    }
}
