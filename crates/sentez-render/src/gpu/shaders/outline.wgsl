struct EdgeVertex {
    @builtin(position) clip: vec4<f32>,
    @location(0) local: vec3<f32>,
    @location(1) normal: vec3<f32>,
};
@vertex
fn vs_outline(v: VIn) -> EdgeVertex {
    return EdgeVertex(g.view_proj * vec4<f32>(inst_world(v), 1.0), v.pos, v.normal);
}
@fragment
fn fs_outline(v: EdgeVertex) -> @location(0) vec4<f32> {
    let distance = (vec3<f32>(0.5) - abs(v.local)) / max(fwidth(v.local),vec3<f32>(0.00001));
    let edge = select(distance, vec3<f32>(1e6), abs(v.normal) > vec3<f32>(0.999));
    let px = min(edge.x,min(edge.y,edge.z));
    let alpha = mix(1.0,g.sel_color.a,smoothstep(g.line.x - 1.0,g.line.x,px));
    return vec4<f32>(g.sel_color.rgb * alpha, alpha);
}
