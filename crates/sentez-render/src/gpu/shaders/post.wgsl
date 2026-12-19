@group(0) @binding(1) var hdr: texture_2d<f32>;
@group(0) @binding(2) var hdr_samp: sampler;

@group(0) @binding(3) var depth_buffer: texture_2d<f32>;
fn depth_at(p:vec2<f32>)->f32 {
    let coord=vec2<i32>(clamp(p,vec2<f32>(0.0),g.viewport.xy-vec2<f32>(1.0)));
    return g.screen.x / max(1e-7,textureLoad(depth_buffer,coord,0).x);
}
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

fn finish_post(input_color:vec3<f32>)->vec4<f32>{
    var color=input_color;
    let luminance=dot(color,vec3<f32>(0.2126,0.7152,0.0722));
    color=mix(vec3<f32>(luminance),color,1.0+g.correction.z);
    color=((color-vec3<f32>(0.5))*(1.0+g.correction.y)+vec3<f32>(0.5+g.correction.x))*g.tint.rgb;
    let mapped = tonemap(max(color * g.post.x, vec3<f32>(0.0)));
    return vec4<f32>(to_srgb(clamp(mapped, vec3<f32>(0.0), vec3<f32>(1.0))), 1.0);
}

@fragment
fn fs_fast(in:PostOut)->@location(0) vec4<f32>{
    return finish_post(textureSampleLevel(hdr,hdr_samp,in.uv,0.0).rgb);
}

@fragment
fn fs_post(in: PostOut) -> @location(0) vec4<f32> {
    var color = textureSampleLevel(hdr, hdr_samp, in.uv, 0.0).rgb;
    let z=depth_at(in.pos.xy);
    let light=g.view_proj*vec4<f32>(g.to_sun.xyz,0.0);
    let sun=vec2<f32>(0.5)+vec2<f32>(0.5,-0.5)*light.xy/max(0.0001,light.w);
    if g.screen.y>0.0 && z<g.screen.x*1e6 {
        var ao=0.0;
        var contact=0.0;
        let step=normalize((sun-in.uv)*g.viewport.xy+vec2<f32>(0.001));
        for(var i=0;i<8;i++) {
            let a=f32(i)*0.78539816;
            let q=vec2<f32>(cos(a),sin(a))*clamp(g.viewport.y*0.3/z,2.0,12.0);
            let dz=(z-depth_at(in.pos.xy+q))/z;
            ao+=smoothstep(0.003,0.025,dz)*(1.0-smoothstep(0.04,0.15,dz));
            let gap=(z-depth_at(in.pos.xy+step*f32(i+1)*1.5))/z;
            contact=max(contact,smoothstep(0.002,0.012,gap)*(1.0-smoothstep(0.02,0.06,gap)));
        }
        color*=1.0-g.screen.y*ao*0.125-g.screen.z*contact*g.to_sun.w*g.sun_color.w;
    }
    let blur=select(g.dof.z,g.dof.w,z>g.dof.x)*smoothstep(g.dof.y,g.dof.y+max(1.0,g.dof.x),abs(z-g.dof.x));
    if blur>0.001 {
        var sum=vec3<f32>(0.0);
        for(var i=0;i<8;i++) {
            let a=f32(i)*0.78539816;
            sum+=textureSampleLevel(hdr,hdr_samp,in.uv+vec2<f32>(cos(a),sin(a))*blur*g.viewport.zw*6.0,0.0).rgb;
        }
        color=mix(color,sum*0.125,blur);
    }
    if g.rays.x>0.0 && light.w>0.0 {
        var shaft=0.0;
        for(var i=0;i<12;i++) {
            let p=mix(in.uv,sun,g.rays.y*f32(i)/12.0);
            shaft+=select(0.0,1.0,depth_at(p*g.viewport.xy)>g.screen.x*1e6);
        }
        color+=g.sun_color.rgb*shaft*g.rays.x/12.0*max(0.0,1.0-distance(in.uv,sun));
    }
    if g.post.w > 0.5 {
        var glow = vec3<f32>(0.0);
        let radius = g.post.z;
        for (var i = 0; i < 24; i++) {
            let fi = f32(i) + 0.5;
            let r = sqrt(fi / 24.0) * radius;
            let ang = fi * 2.399963;
            let o = vec2<f32>(cos(ang), sin(ang)) * r * g.viewport.zw;
            let s = textureSampleLevel(hdr, hdr_samp, in.uv + o, 0.0).rgb;
            glow += max(s - vec3<f32>(g.correction.w), vec3<f32>(0.0));
        }
        color += glow / 24.0 * g.post.y;
    }
    return finish_post(color);
}
