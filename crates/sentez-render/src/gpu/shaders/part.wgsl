struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) n_world: vec3<f32>,
    @location(2) n_obj: vec3<f32>,
    @location(3) color: vec4<f32>,
    @location(4) @interpolate(flat) info: vec4<f32>,
    @location(5) @interpolate(flat) r0: vec3<f32>,
    @location(6) @interpolate(flat) r1: vec3<f32>,
    @location(7) @interpolate(flat) r2: vec3<f32>,
    @location(8) @interpolate(flat) center: vec3<f32>,
};

@vertex
fn vs_part(v: VIn) -> VOut {
    var o: VOut;
    let w = inst_world(v);
    o.pos = g.view_proj * vec4<f32>(w, 1.0);
    o.world = w;
    o.n_world = inst_normal(v);
    o.n_obj = v.normal;
    o.color = v.color;
    o.info = vec4<f32>(v.pos_mat.w, v.extra.x, 0.0, 0.0);
    o.r0 = v.m0.xyz;
    o.r1 = v.m1.xyz;
    o.r2 = v.m2.xyz;
    o.center = v.pos_mat.xyz;
    return o;
}

struct Frame {
    t: vec3<f32>,
    b: vec3<f32>,
}

fn project_frame(in: VOut) -> Frame {
    let a = abs(in.n_obj);
    var t: vec3<f32>;
    var axis: vec3<f32>;
    if a.x >= a.y && a.x >= a.z {
        let sx = select(-1.0, 1.0, in.n_obj.x >= 0.0);
        t = in.r2 * -sx;
        axis = in.r0 * sx;
    } else if a.y >= a.z {
        let sy = select(-1.0, 1.0, in.n_obj.y >= 0.0);
        t = in.r0;
        axis = in.r1 * sy;
    } else {
        let sz = select(-1.0, 1.0, in.n_obj.z >= 0.0);
        t = in.r0 * sz;
        axis = in.r2 * sz;
    }
    return Frame(t, cross(axis, t));
}

@fragment
fn fs_part(in: VOut) -> @location(0) vec4<f32> {
    let mi = u32(in.info.x + 0.5);
    let p0 = mats[mi * 3u];
    let p1 = mats[mi * 3u + 1u];
    let p2 = mats[mi * 3u + 2u];
    let kind = u32(p1.x + 0.5);
    let has_tex = p1.z >= 0.0;
    let layer = max(i32(p1.z), 0);
    let alpha = 1.0 - in.color.w;

    let frame = project_frame(in);
    let prel = in.world - in.center;
    let inv_tile = select(0.0, 1.0 / max(p0.z, 0.001), p0.z > 0.0);
    let uv = vec2<f32>(dot(prel, frame.t), -dot(prel, frame.b)) * inv_tile;
    let tex = textureSample(albedo_tex, tex_samp, uv, layer);
    let nm = textureSample(normal_tex, tex_samp, uv, layer).rg;

    var n = normalize(in.n_world);
    let tg = normalize(frame.t - n * dot(n, frame.t));
    let bt = cross(n, tg);
    var tn = (nm * 2.0 - vec2<f32>(1.0)) * p0.w * select(0.0, 1.0, has_tex);
    let tz = sqrt(max(1.0 - dot(tn, tn), 0.05));
    n = normalize(tg * tn.x + bt * tn.y + n * tz);

    var base = in.color.rgb;
    if has_tex {
        let tint_mode = u32(p2.x + 0.5);
        if tint_mode == 1u {
            base = tex.rgb;
        } else if tint_mode == 2u {
            base = mix(tex.rgb, in.color.rgb * tex.rgb, p2.y);
        } else {
            base = in.color.rgb * tex.rgb;
        }
    }
    var rough = select(p0.x, tex.a * p1.w, has_tex);
    let part_refl = in.info.y;
    rough = clamp(mix(rough, 0.03, part_refl), 0.04, 1.0);
    let metal = clamp(p0.y + part_refl * 0.6, 0.0, 1.0);
    let f0_dielectric = 0.16 * p2.w * p2.w;

    let v = normalize(g.eye.xyz - in.world);
    let n_dot_v = max(dot(n, v), 1e-3);
    let f0 = mix(vec3<f32>(f0_dielectric), base, metal);
    let diffuse = base * (1.0 - metal);
    let l = g.to_sun.xyz;
    let h = normalize(l + v);
    let n_dot_l = clamp(dot(n, l), 0.0, 1.0);
    let n_dot_h = clamp(dot(n, h), 0.0, 1.0);
    let v_dot_h = clamp(dot(v, h), 0.0, 1.0);
    var shadow = 1.0;
    if g.sun_color.w > 0.5 && n_dot_l > 0.0 {
        shadow = sun_visibility(in.world, normalize(in.n_world), n_dot_l);
    }
    let a = rough * rough;
    let spec_sun = ggx_d(n_dot_h, a) * smith_vis(n_dot_v, n_dot_l, a) * fresnel(f0, v_dot_h);
    let sun = g.sun_color.xyz * n_dot_l * shadow;
    let direct = (diffuse * (vec3<f32>(1.0)-fresnel(f0,v_dot_h)) / PI + spec_sun) * sun;
    let r = reflect(-v, n);
    let horizon_fade = clamp(r.y * 4.0 + 1.0, 0.0, 1.0);
    let ambient = diffuse * (vec3<f32>(1.0)-fresnel(f0,n_dot_v)) * ambient_at(n.y) + sky_blur(r, rough) * env_brdf(f0, rough, n_dot_v) * mix(0.35, 1.0, horizon_fade);

    var rgb = direct + ambient;
    if kind == 0u && p1.y > 0.0 && has_tex {
        let lum = dot(tex.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
        rgb += base * p1.y * smoothstep(0.45, 0.85, lum);
    }
    var out_alpha = alpha;
    var premult = rgb * alpha;

    if kind == 1u {
        premult = in.color.rgb * p1.y * alpha;
    } else if kind == 2u {
        let fres = fresnel(vec3<f32>(0.04 + 0.1 * p2.w), n_dot_v).x;
        let body = base * ambient_at(n.y) * 0.35;
        let mirror = sky_blur(r, rough) * fres;
        premult = body * alpha + mirror + spec_sun * sun;
        out_alpha = clamp(alpha + fres, 0.0, 1.0);
    } else if kind == 3u {
        let rim = 0.35 + 0.65 * pow(1.0 - n_dot_v, 2.0);
        out_alpha = alpha * rim;
        premult = in.color.rgb * p1.y * rim * alpha;
    }

    let to_eye = in.world - g.eye.xyz;
    let dist = length(to_eye);
    let fog = 1.0 - exp(-dist * g.eye.w * max(0.0,1.0-g.tint.w*to_eye.y/max(dist,1e-4)));
    premult = mix(premult, fog_color(to_eye / max(dist, 1e-4)) * out_alpha, fog);
    let linear_fog = clamp((dist-g.rays.z)/max(0.001,g.rays.w-g.rays.z),0.0,1.0)*g.fog.w;
    return vec4<f32>(mix(premult,g.fog.rgb*out_alpha,linear_fog),out_alpha);
}
