//! Orthographic sun matrix that follows the camera, snapped to shadow texels so edges do not shimmer.

use sentez_types::glam::{Mat4, Vec3};

pub struct Fit {
    pub matrix: Mat4,
    pub texel_world: f32,
}

pub fn fit(to_sun: Vec3, focus: Vec3, half: f32, resolution: u32, bounds: &[(Vec3, f32)]) -> Fit {
    let up = if to_sun.y.abs() > 0.95 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    let view = Mat4::look_to_rh(Vec3::ZERO, -to_sun, up);
    let texel = 2.0 * half / resolution as f32;
    let f = view.transform_point3(focus);
    let (cx, cy) = ((f.x / texel).round() * texel, (f.y / texel).round() * texel);
    let (mut near, mut far) = (f32::MAX, f32::MIN);
    for (c, r) in bounds {
        let p = view.transform_point3(*c);
        if (p.x - cx).abs() > half + r || (p.y - cy).abs() > half + r {
            continue;
        }
        near = near.min(-p.z - r);
        far = far.max(-p.z + r);
    }
    if near > far {
        near = -half;
        far = half;
    }
    let margin = 1.0 + 0.02 * (far - near);
    let proj = Mat4::orthographic_rh(
        cx - half,
        cx + half,
        cy - half,
        cy + half,
        near - margin,
        far + margin,
    );
    Fit {
        matrix: proj * view,
        texel_world: texel,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_lands_inside_the_unit_cube() {
        let sun = Vec3::new(0.3, 0.8, 0.2).normalize();
        let focus = Vec3::new(10.0, 0.0, -4.0);
        let f = fit(
            sun,
            focus,
            50.0,
            2048,
            &[(focus, 2.0), (focus + Vec3::Y * 30.0, 2.0)],
        );
        let p = f.matrix.project_point3(focus);
        assert!(p.x.abs() < 0.05 && p.y.abs() < 0.05);
        assert!((0.0..=1.0).contains(&p.z));
    }

    #[test]
    fn caster_between_sun_and_focus_is_not_clipped() {
        let sun = Vec3::Y;
        let high = Vec3::new(0.0, 40.0, 0.0);
        let f = fit(
            sun,
            Vec3::ZERO,
            20.0,
            1024,
            &[(high, 1.0), (Vec3::ZERO, 1.0)],
        );
        let z = f.matrix.project_point3(high).z;
        assert!((0.0..=1.0).contains(&z), "z = {z}");
    }

    #[test]
    fn moving_the_focus_by_less_than_a_texel_keeps_the_matrix() {
        let sun = Vec3::new(0.2, 0.9, 0.1).normalize();
        let a = fit(sun, Vec3::ZERO, 50.0, 2048, &[]);
        let b = fit(sun, Vec3::new(0.01, 0.0, 0.01), 50.0, 2048, &[]);
        assert!(a.matrix.abs_diff_eq(b.matrix, 1e-5));
    }
}
