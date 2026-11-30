//! Properties Roblox computes from another one. Files only store `CFrame`, but scripts and
//! the Properties panel read and write `Position` / `Orientation`.

use crate::DataModel;
use sn_types::glam::{EulerRot, Mat3, Quat};
use sn_types::{CFrame, InstanceId, Variant, Vector3};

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

pub fn get(dm: &DataModel, id: InstanceId, name: &str) -> Option<Variant> {
    if !matches!(name, "Position" | "Orientation" | "Rotation") || !dm.is_a(id, "BasePart") {
        return None;
    }
    let cf = dm.property(id, "CFrame")?.as_cframe()?;
    Some(Variant::Vector3(if name == "Position" {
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
    if !matches!(name, "Position" | "Orientation" | "Rotation") || !dm.is_a(id, "BasePart") {
        return None;
    }
    let v = value.as_vector3()?;
    let cf = dm.property(id, "CFrame")?.as_cframe()?;
    let new = if name == "Position" {
        CFrame { position: v, ..cf }
    } else {
        CFrame {
            rotation: rotation_from(v),
            ..cf
        }
    };
    Some(("CFrame", Variant::CFrame(new)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_and_orientation_roundtrip_through_cframe() {
        let mut dm = DataModel::new(sn_reflection::embedded());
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
