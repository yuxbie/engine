//! Per-frame uniform block shared by every pass. Field meaning is documented in `shaders/globals.wgsl`.

use super::settings::{config, QualityLevel};
use crate::camera::Camera;
use crate::scene::Scene;
use crate::style::style;
use bytemuck::{Pod, Zeroable};
use sentez_types::glam::{Mat4, Vec3, Vec4};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Globals {
    pub view_proj: [[f32; 4]; 4],
    pub near_proj: [[f32; 4]; 4],
    pub light_view_proj: [[f32; 4]; 4],
    pub inv_view_proj: [[f32; 4]; 4],
    pub eye: [f32; 4],
    pub to_sun: [f32; 4],
    pub sun_color: [f32; 4],
    pub sky_rotation: [[f32; 4]; 4],
    pub sky_zenith: [f32; 4],
    pub sky_horizon: [f32; 4],
    pub sky_ground: [f32; 4],
    pub ambient_sky: [f32; 4],
    pub ambient_ground: [f32; 4],
    pub shadow: [f32; 4],
    pub shadow2: [f32; 4],
    pub post: [f32; 4],
    pub viewport: [f32; 4],
    /// Selection outline colour (linear rgb, alpha = strength).
    pub celestial: [f32; 4],
    pub sel_color: [f32; 4],
    pub line: [f32; 4],
    pub fog: [f32; 4],
    pub correction: [f32; 4],
    pub tint: [f32; 4],
    pub dof: [f32; 4],
    pub screen: [f32; 4],
    pub rays: [f32; 4],
}

fn linear(c: [u8; 3]) -> Vec3 {
    Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32).map(|v| (v / 255.0).powf(2.2))
}

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub struct SkyColors {
    pub zenith: Vec3,
    pub horizon: Vec3,
    pub ground: Vec3,
}

/// Day / twilight / night sky derived from the sun elevation.
pub fn sky_colors(to_sun: Vec3) -> SkyColors {
    let st = style();
    let atm = &config().atmosphere;
    let elevation = to_sun.y;
    let day = smooth(-0.12, 0.25, elevation);
    let night = Vec3::from(st.render.night_sky);
    let zenith = night.lerp(linear(st.sky.top), day);
    let mut horizon = (night * 1.6).lerp(linear(st.sky.bottom), day);
    let twilight = 1.0 - ((elevation - 0.04).abs() / 0.3).clamp(0.0, 1.0);
    horizon = horizon.lerp(Vec3::from(atm.sunset_horizon), twilight * 0.75);
    SkyColors {
        zenith,
        horizon,
        ground: horizon * 0.35,
    }
}

pub struct FrameInputs<'a> {
    pub scene: &'a Scene,
    pub camera: &'a Camera,
    pub size: (u32, u32),
    pub level: &'a QualityLevel,
    pub light_matrix: Mat4,
    pub near_matrix: Mat4,
    pub texel_world: f32,
    pub shadows: bool,
    /// Outline colour in sRGB 0..=1; `None` leaves the field at zero.
    pub outline: Option<[f32; 3]>,
}

pub fn view_proj(camera: &Camera, aspect: f32) -> Mat4 {
    let st = style();
    Mat4::perspective_infinite_reverse_rh(camera.fov_degrees.to_radians(), aspect, st.camera.near)
        * camera.view()
}

pub fn build(f: &FrameInputs) -> Globals {
    let st = style();
    let atm = &config().atmosphere;
    let (w, h) = (f.size.0 as f32, f.size.1 as f32);
    let vp = view_proj(f.camera, w / h);
    let to_sun = (-f.scene.light_dir).normalize();
    let sky = sky_colors(to_sun);
    let day = f.scene.daylight;
    let ambient_level =
        st.lighting.night_ambient + (st.lighting.ambient - st.lighting.night_ambient) * day;
    let sun = Vec3::from(st.render.sun_color) * (atm.sun_intensity * day);
    let v4 = |v: Vec3, w: f32| Vec4::new(v.x, v.y, v.z, w).to_array();
    let l = &f.scene.sky_settings.lighting;
    let [start, end] = l.range.unwrap_or_default();
    let [density, offset] = l.air.unwrap_or_default();
    let [intensity, radius, threshold] = l.bloom.unwrap_or([
        atm.bloom_strength,
        atm.bloom_radius * atm.reference_height,
        1.,
    ]);
    let [rays, spread] = l.rays.unwrap_or_default();
    Globals {
        fog: v4(
            l.fog.map(Vec3::from).unwrap_or(sky.horizon),
            f32::from(l.air.is_none() && end > start),
        ),
        correction: v4(Vec3::from(l.correction.unwrap_or_default()), threshold),
        tint: v4(l.tint.map(Vec3::from).unwrap_or(Vec3::ONE), offset),
        dof: l.dof.unwrap_or_default(),
        screen: [
            st.camera.near,
            f.level.occlusion,
            f.level.contact,
            atm.reference_height,
        ],
        rays: [rays, spread, start, end],
        view_proj: vp.to_cols_array_2d(),
        near_proj: f.near_matrix.to_cols_array_2d(),
        light_view_proj: f.light_matrix.to_cols_array_2d(),
        inv_view_proj: vp.inverse().to_cols_array_2d(),
        eye: v4(
            f.camera.eye,
            atm.fog_density + density.max(0.) * atm.density_scale,
        ),
        to_sun: v4(to_sun, day),
        sun_color: v4(sun, if f.shadows { 1.0 } else { 0.0 }),
        sky_rotation: f
            .scene
            .sky
            .map_or(Mat4::IDENTITY, |a| {
                Mat4::from_euler(
                    sentez_types::glam::EulerRot::YXZ,
                    a.y.to_radians(),
                    a.x.to_radians(),
                    a.z.to_radians(),
                )
                .transpose()
            })
            .to_cols_array_2d(),
        sky_zenith: v4(sky.zenith, f32::from(f.scene.sky.is_some())),
        sky_horizon: v4(sky.horizon, atm.sun_disc_cos),
        sky_ground: v4(sky.ground, st.render.sun_glow),
        ambient_sky: v4(
            l.outdoor
                .map(Vec3::from)
                .unwrap_or(Vec3::from(st.render.sky_ambient) * ambient_level),
            0.0,
        ),
        ambient_ground: v4(
            l.ambient
                .map(Vec3::from)
                .unwrap_or(Vec3::from(st.render.ground_ambient) * ambient_level),
            0.0,
        ),
        shadow: [
            1.0 / f.level.shadow_map as f32,
            f.level.pcf_radius
                * l.softness
                    .map_or(1., |x| x.clamp(0., 1.) * atm.softness_scale),
            atm.normal_bias_texels,
            f.texel_world,
        ],
        shadow2: [atm.depth_bias, f.level.near_fraction, 0., 0.],
        post: [
            atm.exposure * l.exposure.unwrap_or_default().clamp(-16., 16.).exp2(),
            intensity,
            radius * h / atm.reference_height,
            if f.level.bloom && intensity > 0. {
                1.0
            } else {
                0.0
            },
        ],
        viewport: [w, h, 1.0 / w, 1.0 / h],
        celestial: f.scene.sky_settings.celestial,
        line: [style().selection.outline_width, 0., 0., 0.],
        sel_color: match f.outline {
            Some(c) => {
                let k = |v: f32| v.clamp(0.0, 1.0).powf(2.2);
                [k(c[0]), k(c[1]), k(c[2]), style().selection.fill_opacity]
            }
            None => [0.0; 4],
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn night_is_darker_than_noon_and_dusk_is_warmer_at_the_horizon() {
        let noon = sky_colors(Vec3::Y);
        let night = sky_colors(-Vec3::Y);
        let dusk = sky_colors(Vec3::new(1.0, 0.04, 0.0).normalize());
        assert!(night.zenith.length() < noon.zenith.length() * 0.3);
        assert!(dusk.horizon.x / dusk.horizon.z > noon.horizon.x / noon.horizon.z);
    }

    #[test]
    fn globals_block_is_vec4_aligned() {
        assert_eq!(std::mem::size_of::<Globals>() % 16, 0);
    }
}
