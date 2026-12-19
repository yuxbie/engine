// Selection silhouette: depth test against the scene, so only the visible part of the selected
// mesh is tinted. Drawn after the scene pass with the same instance data.
@fragment
fn fs_outline() -> @location(0) vec4<f32> {
    return vec4<f32>(g.sel_color.rgb * g.sel_color.a, g.sel_color.a);
}
