@group(0) @binding(7) var panorama: texture_2d<f32>;
struct SkyOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

// Fullscreen triangle at the far plane (depth 0 with reversed-Z).
@vertex
fn vs_sky(@builtin(vertex_index) i: u32) -> SkyOut {
    let x = f32((i << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(i & 2u) * 2.0 - 1.0;
    var o: SkyOut;
    o.pos = vec4<f32>(x, y, 0.0, 1.0);
    o.ndc = vec2<f32>(x, y);
    return o;
}

@fragment
fn fs_sky(in: SkyOut) -> @location(0) vec4<f32> {
    let p = g.inv_view_proj * vec4<f32>(in.ndc, 1.0, 1.0);
    let dir = normalize(p.xyz / p.w - g.eye.xyz);
    var c = sky_radiance(dir);
    if g.sky_zenith.w > 0.0 {
        let d = (g.sky_rotation * vec4<f32>(dir, 0.0)).xyz;
        let uv = vec2<f32>(0.5 + atan2(d.z, d.x) / 6.2831853, clamp(acos(clamp(d.y,-1.0,1.0)) / 3.14159265, 0.0005, 0.9995));
        let l = textureSampleLevel(panorama, tex_samp, uv, 0.0).r;
        c = mix(c, c * (0.56 + l) + g.sky_horizon.xyz * l * l * 0.6, smoothstep(-0.08,0.08,dir.y));
    }
    return vec4<f32>(c, 1.0);
}
