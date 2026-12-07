use super::color::to_linear;
use crate::style::style;
use sentez_types::glam::Vec3;

/// Sky radiance along `dir`: horizon-to-zenith gradient, night tint and a sun glow.
pub fn sky_color(dir: Vec3, to_sun: Vec3, daylight: f32) -> Vec3 {
    let st = style();
    let top = to_linear(st.sky.top);
    let bottom = to_linear(st.sky.bottom);
    let t = dir.y.max(0.0).powf(0.6);
    let day = bottom.lerp(top, t);
    let night = Vec3::from(st.render.night_sky);
    let base = night.lerp(day, daylight);
    let glow = dir.dot(to_sun).max(0.0).powf(256.0) * st.render.sun_glow * daylight;
    base + Vec3::from(st.render.sun_color) * glow
}
