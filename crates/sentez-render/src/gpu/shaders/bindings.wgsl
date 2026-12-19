// Material table: 3 vec4 per material.
//  [0] roughness, metalness, tile studs, normal strength
//  [1] kind (0 standard, 1 neon, 2 glass, 3 forcefield), emissive, texture layer (-1 none), roughness scale
//  [2] tint mode (0 multiply, 1 none, 2 mix), tint strength, unused, reflectance
@group(0) @binding(1) var<uniform> mats: array<vec4<f32>, 192>;
@group(0) @binding(2) var shadow_map: texture_depth_2d_array;
@group(0) @binding(3) var shadow_cmp: sampler_comparison;
@group(0) @binding(4) var albedo_tex: texture_2d_array<f32>;
@group(0) @binding(5) var normal_tex: texture_2d_array<f32>;
@group(0) @binding(6) var tex_samp: sampler;
