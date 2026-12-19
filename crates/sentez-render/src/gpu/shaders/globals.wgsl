// Per-frame block. Mirrors `gpu/globals.rs`.
// eye.w = fog density, to_sun.w = daylight, sun_color.w = shadows on, sky_horizon.w = cos(sun disc),
// sky_ground.w = sun glow, shadow = (1/res, pcf radius, normal bias texels, texel world size),
// shadow2.x = depth bias, post = (exposure, bloom strength, bloom radius px, bloom on).
struct Globals {
    view_proj: mat4x4<f32>,
    near_proj:mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    eye: vec4<f32>,
    to_sun: vec4<f32>,
    sun_color: vec4<f32>,
    sky_rotation: mat4x4<f32>,
    sky_zenith: vec4<f32>,
    sky_horizon: vec4<f32>,
    sky_ground: vec4<f32>,
    ambient_sky: vec4<f32>,
    ambient_ground: vec4<f32>,
    shadow: vec4<f32>,
    shadow2: vec4<f32>,
    post: vec4<f32>,
    viewport: vec4<f32>,
    celestial: vec4<f32>,
    sel_color: vec4<f32>,
    line: vec4<f32>,
    fog: vec4<f32>,
    correction: vec4<f32>,
    tint: vec4<f32>,
    dof: vec4<f32>,
    screen: vec4<f32>,
    rays: vec4<f32>,

};

@group(0) @binding(0) var<uniform> g: Globals;
