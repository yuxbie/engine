// Analytic sky: zenith / horizon / ground gradient, Mie-like sun glow and a bright sun disc.
fn sky_radiance(dir: vec3<f32>) -> vec3<f32> {
    let up = dir.y;
    var c = mix(g.sky_horizon.xyz, g.sky_zenith.xyz, pow(clamp(up, 0.0, 1.0), 0.5));
    c = mix(g.sky_ground.xyz, c, smoothstep(-0.25, 0.0, up));
    let sd = max(dot(dir, g.to_sun.xyz), 0.0);
    let glow = pow(sd, 8.0) * 0.06 + pow(sd, 64.0) * 0.22 + pow(sd, 512.0) * g.sky_ground.w;
    let disc = (1.0-g.sky_zenith.w) * smoothstep(g.sky_horizon.w - 0.00005, g.sky_horizon.w, sd) * 14.0;
    let haze = smoothstep(0.0, 0.5, sd) * (1.0 - smoothstep(0.0, 0.35, abs(up)));
    let tint = g.sun_color.xyz / max(max(g.sun_color.x, max(g.sun_color.y, g.sun_color.z)), 0.001);
    return c + tint * (glow + disc + haze * 0.05) * g.to_sun.w;
}

fn ambient_at(dir_y: f32) -> vec3<f32> {
    return mix(g.ambient_ground.xyz, g.ambient_sky.xyz, dir_y * 0.5 + 0.5);
}

// Reflection lookup: rough surfaces fall back to the smooth ambient gradient.
fn sky_blur(dir: vec3<f32>, rough: f32) -> vec3<f32> {
    let k = clamp(rough * 1.5 - 0.15, 0.0, 1.0);
    var light=sky_radiance(dir);
    if g.sky_zenith.w>0.0 {
        let lookup=face((g.sky_rotation*vec4<f32>(dir,0.0)).xyz,rough*f32(textureNumLevels(images)-1u));
        if lookup.a>0.01 {light=mix(light,lookup.rgb*(0.12+g.to_sun.w),lookup.a);}
    }
    return mix(light, ambient_at(dir.y) * 1.2, k);
}

fn fog_color(dir: vec3<f32>) -> vec3<f32> {
    return mix(g.sky_horizon.xyz, g.sky_zenith.xyz, pow(clamp(dir.y, 0.0, 1.0), 0.5));
}
