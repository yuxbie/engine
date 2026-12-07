use crate::style::style;
use sentez_types::glam::Vec3;

/// Hemisphere ambient + sun diffuse + Blinn-Phong highlight, all in linear space.
pub fn shade(
    albedo: Vec3,
    normal: Vec3,
    to_eye: Vec3,
    to_sun: Vec3,
    daylight: f32,
    visibility: f32,
) -> Vec3 {
    let st = style();
    let (l, r) = (&st.lighting, &st.render);
    let hemi = Vec3::from(r.ground_ambient).lerp(Vec3::from(r.sky_ambient), normal.y * 0.5 + 0.5);
    let ambient = hemi * (l.night_ambient + (l.ambient - l.night_ambient) * daylight);
    let n_dot_l = normal.dot(to_sun).max(0.0);
    let sun = Vec3::from(r.sun_color) * (n_dot_l * l.diffuse * daylight * visibility * 1.6);
    let half = (to_sun + to_eye).normalize_or_zero();
    let spec = normal.dot(half).max(0.0).powf(r.shininess) * r.specular * daylight * visibility;
    albedo * (ambient + sun) + Vec3::splat(spec) * n_dot_l.min(1.0).signum().max(0.0)
}
