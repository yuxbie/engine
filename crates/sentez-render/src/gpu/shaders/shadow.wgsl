@vertex
fn vs_shadow(v: VIn) -> @builtin(position) vec4<f32> {
    return g.light_view_proj * vec4<f32>(inst_world(v), 1.0);
}
@vertex
fn vs_near(v: VIn) -> @builtin(position) vec4<f32> {
    return g.near_proj * vec4<f32>(inst_world(v), 1.0);
}
