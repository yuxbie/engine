// Vertex input: unit mesh vertex + one instance. m0..m2 are rotation columns, w holds the size.
struct VIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) m0: vec4<f32>,
    @location(3) m1: vec4<f32>,
    @location(4) m2: vec4<f32>,
    @location(5) pos_mat: vec4<f32>,
    @location(6) color: vec4<f32>,
    @location(7) extra: vec4<f32>,
};

fn inst_world(v: VIn) -> vec3<f32> {
    let l = v.pos * vec3<f32>(v.m0.w, v.m1.w, v.m2.w);
    return v.m0.xyz * l.x + v.m1.xyz * l.y + v.m2.xyz * l.z + v.pos_mat.xyz;
}

fn inst_normal(v: VIn) -> vec3<f32> {
    let l = v.normal / vec3<f32>(v.m0.w, v.m1.w, v.m2.w);
    return normalize(v.m0.xyz * l.x + v.m1.xyz * l.y + v.m2.xyz * l.z);
}
