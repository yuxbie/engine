@group(0) @binding(1) var hdr: texture_2d<f32>;
@group(0) @binding(2) var hdr_samp: sampler;

struct PostOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_post(@builtin(vertex_index) i: u32) -> PostOut {
    let x = f32((i << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(i & 2u) * 2.0 - 1.0;
    var o: PostOut;
    o.pos = vec4<f32>(x, y, 0.0, 1.0);
    o.uv = vec2<f32>(x * 0.5 + 0.5, 0.5 - y * 0.5);
    return o;
}

// Khronos PBR Neutral: keeps base colours intact and rolls highlights off.
fn tonemap(color: vec3<f32>) -> vec3<f32> {
    let start = 0.76;
    let desat = 0.15;
    let x = min(color.r, min(color.g, color.b));
    let offset = select(0.04, x - 6.25 * x * x, x < 0.08);
    var c = color - vec3<f32>(offset);
    let peak = max(c.r, max(c.g, c.b));
    if peak < start {
        return c;
    }
    let d = 1.0 - start;
    let new_peak = 1.0 - d * d / (peak + d - start);
    c = c * (new_peak / peak);
    let k = 1.0 - 1.0 / (desat * (peak - new_peak) + 1.0);
    return mix(c, vec3<f32>(new_peak), k);
}

fn to_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = c * 12.92;
    let hi = 1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - vec3<f32>(0.055);
    return select(hi, lo, c <= vec3<f32>(0.0031308));
}

@fragment
fn fs_post(in: PostOut) -> @location(0) vec4<f32> {
    var color = textureSampleLevel(hdr, hdr_samp, in.uv, 0.0).rgb;
    if g.post.w > 0.5 {
        var glow = vec3<f32>(0.0);
        let radius = g.post.z;
        for (var i = 0; i < 24; i++) {
            let fi = f32(i) + 0.5;
            let r = sqrt(fi / 24.0) * radius;
            let ang = fi * 2.399963;
            let o = vec2<f32>(cos(ang), sin(ang)) * r * g.viewport.zw;
            let s = textureSampleLevel(hdr, hdr_samp, in.uv + o, 0.0).rgb;
            glow += max(s - vec3<f32>(1.0), vec3<f32>(0.0));
        }
        color += glow / 24.0 * g.post.y;
    }
    let mapped = tonemap(max(color * g.post.x, vec3<f32>(0.0)));
    return vec4<f32>(to_srgb(clamp(mapped, vec3<f32>(0.0), vec3<f32>(1.0))), 1.0);
}
