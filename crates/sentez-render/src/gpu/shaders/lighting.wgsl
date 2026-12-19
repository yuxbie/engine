const PI: f32 = 3.14159265;

// Sun visibility: normal-offset, hardware-compared 3x3 PCF, faded near the edge of the map.
fn sun_visibility(world: vec3<f32>, ng: vec3<f32>, n_dot_l: f32) -> f32 {
    let offset = ng * (g.shadow.z * g.shadow.w) * (1.0 + (1.0 - n_dot_l));
    var lp = g.light_view_proj * vec4<f32>(world + offset, 1.0);
    var layer = 0;
    if g.shadow2.y>0.0 {
        let near=g.near_proj*vec4<f32>(world+offset*g.shadow2.y,1.0);
        if max(abs(near.x),abs(near.y))<0.96 && near.z>=0.0 && near.z<=1.0 {lp=near;layer=1;}
    }
    let uv = vec2<f32>(lp.x * 0.5 + 0.5, 0.5 - lp.y * 0.5);
    let z = lp.z - g.shadow2.x;
    var vis: f32;
    if g.shadow.y < 0.1 {
        vis = textureSampleCompareLevel(shadow_map, shadow_cmp, uv,layer, z);
    } else {
        var sum = 0.0;
        var count = 0.0;
        let step = g.shadow.x * max(g.shadow.y, 0.5);
        for (var y = -1; y <= 1; y++) {
            for (var x = -1; x <= 1; x++) {
                let o = vec2<f32>(f32(x), f32(y)) * step;
                sum += textureSampleCompareLevel(shadow_map, shadow_cmp, uv + o,layer, z);
                count += 1.0;
            }
        }
        vis = sum / count;
    }
    let edge = max(abs(uv.x - 0.5), abs(uv.y - 0.5)) * 2.0;
    let inside = select(0.0, 1.0, z <= 1.0 && z >= 0.0);
    vis = mix(1.0, vis, inside);
    return select(mix(vis, 1.0, smoothstep(0.85, 1.0, edge)),vis,layer==1);
}

fn ggx_d(n_dot_h: f32, a: f32) -> f32 {
    let a2 = a * a;
    let d = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    return a2 / (PI * d * d);
}

fn smith_vis(n_dot_v: f32, n_dot_l: f32, a: f32) -> f32 {
    let a2 = a * a;
    let gv = n_dot_l * sqrt(n_dot_v * n_dot_v * (1.0 - a2) + a2);
    let gl = n_dot_v * sqrt(n_dot_l * n_dot_l * (1.0 - a2) + a2);
    return 0.5 / max(gv + gl, 1e-4);
}

fn fresnel(f0: vec3<f32>, v_dot_h: f32) -> vec3<f32> {
    return f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - clamp(v_dot_h, 0.0, 1.0), 5.0);
}

// Analytic split-sum approximation of the environment BRDF (no lookup texture needed).
fn env_brdf(f0: vec3<f32>, rough: f32, n_dot_v: f32) -> vec3<f32> {
    let c0 = vec4<f32>(-1.0, -0.0275, -0.572, 0.022);
    let c1 = vec4<f32>(1.0, 0.0425, 1.04, -0.04);
    let r = rough * c0 + c1;
    let a004 = min(r.x * r.x, exp2(-9.28 * n_dot_v)) * r.x + r.y;
    let ab = vec2<f32>(-1.04, 1.04) * a004 + r.zw;
    return f0 * ab.x + vec3<f32>(ab.y);
}
