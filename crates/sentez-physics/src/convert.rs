//! Conversions between `sentez-types` and rapier/nalgebra values.

use rapier3d::math::{Isometry, Real, Vector};
use rapier3d::na::{Quaternion, Translation3, UnitQuaternion};
use sentez_types::glam::{Mat3, Quat};
use sentez_types::{CFrame, Vector3};

pub fn iso(cf: CFrame) -> Isometry<Real> {
    let q = Quat::from_mat3(&cf.rotation).normalize();
    Isometry::from_parts(
        Translation3::new(cf.position.x, cf.position.y, cf.position.z),
        UnitQuaternion::new_normalize(Quaternion::new(q.w, q.x, q.y, q.z)),
    )
}

pub fn cframe(i: &Isometry<Real>) -> CFrame {
    let q = i.rotation;
    let t = i.translation.vector;
    CFrame {
        position: Vector3::new(t.x, t.y, t.z),
        rotation: Mat3::from_quat(Quat::from_xyzw(q.i, q.j, q.k, q.w)),
    }
}

pub fn vec(v: Vector3) -> Vector<Real> {
    Vector::new(v.x, v.y, v.z)
}

pub fn vector3(v: &Vector<Real>) -> Vector3 {
    Vector3::new(v.x, v.y, v.z)
}
