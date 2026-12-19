use crate::vector::Vector3;
use glam::{Affine3A, EulerRot, Mat3, Vec3};
use serde::{Deserialize, Serialize};

/// Position + rotation, same semantics as Roblox's `CFrame` (right-handed, Y up,
/// look vector = -Z).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CFrame {
    pub position: Vector3,
    /// Rotation matrix, column-major (columns are Right, Up, -Look).
    pub rotation: Mat3,
}

impl Default for CFrame {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl CFrame {
    pub const IDENTITY: Self = Self {
        position: Vector3::ZERO,
        rotation: Mat3::IDENTITY,
    };

    pub fn from_position(p: Vector3) -> Self {
        Self {
            position: p,
            rotation: Mat3::IDENTITY,
        }
    }

    /// `CFrame.Angles(rx, ry, rz)`: Roblox applies rotations in Z * Y * X order (XYZ intrinsic).
    pub fn from_euler_angles_xyz(rx: f32, ry: f32, rz: f32) -> Self {
        let rotation = Mat3::from_euler(EulerRot::ZYX, rz, ry, rx);
        Self {
            position: Vector3::ZERO,
            rotation,
        }
    }

    pub fn to_euler_angles_xyz(self) -> (f32, f32, f32) {
        let (z, y, x) = glam::Quat::from_mat3(&self.rotation).to_euler(EulerRot::ZYX);
        (x, y, z)
    }

    /// `CFrame.lookAt(at, lookAt, up)`.
    pub fn look_at(at: Vector3, target: Vector3, up: Vector3) -> Self {
        let look = (target - at).unit();
        if look == Vector3::ZERO {
            return Self::from_position(at);
        }
        let mut right = look.cross(up).unit();
        if right == Vector3::ZERO {
            right = Vector3::X_AXIS;
        }
        let true_up = right.cross(look);
        let back = -look;
        Self {
            position: at,
            rotation: Mat3::from_cols(right.to_glam(), true_up.to_glam(), back.to_glam()),
        }
    }

    pub fn right_vector(self) -> Vector3 {
        Vector3::from_glam(self.rotation.x_axis)
    }
    pub fn up_vector(self) -> Vector3 {
        Vector3::from_glam(self.rotation.y_axis)
    }
    pub fn look_vector(self) -> Vector3 {
        -Vector3::from_glam(self.rotation.z_axis)
    }

    /// Rigid transforms must stay on SO(3): transpose is only an inverse there.
    pub fn rigid(self) -> Option<Self> {
        if !self.position.to_glam().is_finite()
            || !self.rotation.is_finite()
            || self.rotation.determinant() <= f32::EPSILON
        {
            return None;
        }
        let q = glam::Quat::from_mat3(&self.rotation).normalize();
        q.is_finite().then(|| Self {
            rotation: Mat3::from_quat(q),
            ..self
        })
    }

    pub fn inverse(self) -> Self {
        let inv = self.rotation.transpose();
        let p = inv * -self.position.to_glam();
        Self {
            position: Vector3::from_glam(p),
            rotation: inv,
        }
    }

    pub fn mul_cframe(self, o: Self) -> Self {
        Self {
            position: self.point_to_world(o.position),
            rotation: self.rotation * o.rotation,
        }
    }

    pub fn point_to_world(self, p: Vector3) -> Vector3 {
        Vector3::from_glam(self.rotation * p.to_glam() + self.position.to_glam())
    }
    pub fn point_to_object(self, p: Vector3) -> Vector3 {
        self.inverse().point_to_world(p)
    }
    pub fn vector_to_world(self, v: Vector3) -> Vector3 {
        Vector3::from_glam(self.rotation * v.to_glam())
    }

    pub fn to_affine(self) -> Affine3A {
        Affine3A::from_mat3_translation(self.rotation, self.position.to_glam())
    }

    pub fn translate(self, delta: Vector3) -> Self {
        Self {
            position: self.position + delta,
            ..self
        }
    }

    pub fn from_axis_angle(axis: Vector3, angle: f32) -> Self {
        let a: Vec3 = axis.unit().to_glam();
        Self {
            position: Vector3::ZERO,
            rotation: Mat3::from_axis_angle(a, angle),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_roundtrip() {
        let c =
            CFrame::from_euler_angles_xyz(0.3, 1.1, -0.4).translate(Vector3::new(1.0, 2.0, 3.0));
        let p = Vector3::new(4.0, -5.0, 6.0);
        let q = c.point_to_object(c.point_to_world(p));
        assert!((q - p).magnitude() < 1e-4);
    }

    #[test]
    fn identity_look_is_negative_z() {
        assert_eq!(CFrame::IDENTITY.look_vector(), Vector3::new(0.0, 0.0, -1.0));
    }
}
