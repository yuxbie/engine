@group(0) @binding(7) var panorama: texture_2d<f32>;
@group(0) @binding(8) var images: texture_2d_array<f32>;
fn face(d:vec3<f32>,lod:f32)->vec4<f32>{
 let a=abs(d);var i=0;var uv=vec2<f32>(-d.x,-d.y)/max(a.z,0.00001);
 if a.y>=max(a.x,a.z){i=select(1,5,d.y>0.0);uv=vec2<f32>(d.x,d.z*sign(d.y))/a.y;}
 else if a.x>=a.z{i=select(3,4,d.x>0.0);uv=vec2<f32>(d.z*sign(d.x),-d.y)/a.x;}
 else if d.z<0.0{i=2;uv.x=-uv.x;}
 return textureSampleLevel(images,tex_samp,clamp(uv*0.5+0.5,vec2<f32>(0.001),vec2<f32>(0.999)),i,lod);
}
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
        let layer=face(d,0.0);
        if layer.a>0.01 { c=mix(c,layer.rgb*(0.12+g.to_sun.w),layer.a); }
        else if layer.a==0.0 { c = mix(c, c * (0.56 + l) + g.sky_horizon.xyz * l * l * 0.6, smoothstep(-0.08,0.08,dir.y)); }
        if g.celestial.x>0.0 {
            let cell=floor(d*460.0);
            let hash=fract(sin(dot(cell,vec3<f32>(33.71,54.93,17.41)))*9471.9);
            if hash<clamp(g.celestial.y,0.0,10000.0)/2400000.0 && d.y>0.0 {c+=vec3<f32>(1.0-g.to_sun.w);}
            let sun=g.to_sun.xyz;let side=normalize(cross(sun,vec3<f32>(0.0,1.0,0.0001)));
            let facing=dot(dir,sun);let radius=sin(radians(clamp(select(g.celestial.w,g.celestial.z,facing>0.0),0.0,179.0))*0.5);
            let q=vec2<f32>(dot(dir,side),dot(dir,cross(sun,side)));
            if length(q)<radius && dir.y>0.0 {let body=textureSampleLevel(images,tex_samp,q/(2.0*radius)+0.5,select(7,6,facing>0.0),0.0);c=mix(c,body.rgb*select(1.0,6.0,facing>0.0),body.a);}
        }
    }
    return vec4<f32>(c, 1.0);
}
