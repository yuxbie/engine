//! Turns a `Scene` into per-instance GPU data, split into an opaque pass (grouped by shape) and a
//! back-to-front sorted transparent pass.

use super::geometry::{shape_index, SHAPES};
use super::material_table::{table, Kind};
use crate::scene::{DrawPart, Scene};
use bytemuck::{Pod, Zeroable};
use sentez_types::glam::Vec3;
use std::ops::Range;

/// Rotation columns carry the part size in `w`; `pos_mat.w` is the material index.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
pub struct Instance {
    pub m0: [f32; 4],
    pub m1: [f32; 4],
    pub m2: [f32; 4],
    pub pos_mat: [f32; 4],
    pub color: [f32; 4],
    pub extra: [f32; 4],
}

pub const INSTANCE_STRIDE: u64 = std::mem::size_of::<Instance>() as u64;

#[derive(Default)]
pub struct Batches {
    pub instances: Vec<Instance>,
    pub opaque: [Range<u32>; 4],
    /// Instance index and shape index, far to near.
    pub transparent: Vec<(u32, usize)>,
    /// Indices into `transparent` that still cast a shadow.
    pub transparent_casters: Vec<usize>,
    /// Instance index and shape index of every selected part (selection outline).
    pub selected: Vec<(u32, usize)>,
    pub bounds: Vec<(Vec3, f32)>,
}

fn srgb_to_linear(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn instance_of(part: &DrawPart, material: u32) -> Instance {
    let r = part.cframe.rotation;
    let (x, y, z) = (r.x_axis, r.y_axis, r.z_axis);
    let p = part.cframe.position;
    Instance {
        m0: [x.x, x.y, x.z, part.size.x],
        m1: [y.x, y.y, y.z, part.size.y],
        m2: [z.x, z.y, z.z, part.size.z],
        pos_mat: [p.x, p.y, p.z, material as f32],
        color: [
            srgb_to_linear(part.color.r),
            srgb_to_linear(part.color.g),
            srgb_to_linear(part.color.b),
            part.transparency.clamp(0.0, 1.0),
        ],
        extra: [part.reflectance.clamp(0.0, 1.0), 0.0, 0.0, 0.0],
    }
}

/// Builds the instance buffer. With `visible` only those part indices are considered (culling).
pub fn build_visible(scene: &Scene, eye: Vec3, visible: Option<&[usize]>) -> Batches {
    build_selected(scene, eye, visible, &[])
}

/// As [`build_visible`], additionally recording the instances the outline pass should tint.
pub fn build_selected(
    scene: &Scene,
    eye: Vec3,
    visible: Option<&[usize]>,
    selection: &[sentez_types::InstanceId],
) -> Batches {
    let mut scratch = Scratch::default();
    scratch.prepare(scene, eye, visible, selection);
    scratch.output
}

#[derive(Default)]
pub(super) struct Scratch {
    output: Batches,
    opaque: [Vec<Instance>; 4],
    transparent: Vec<(f32, Instance, usize, bool, bool)>,
    selected: Vec<(usize, usize)>,
}
impl Scratch {
    pub fn prepare(
        &mut self,
        scene: &Scene,
        eye: Vec3,
        visible: Option<&[usize]>,
        selection: &[sentez_types::InstanceId],
    ) -> &Batches {
        let t = table();
        let Self {
            opaque,
            transparent,
            selected,
            output,
        } = self;
        for group in opaque.iter_mut() {
            group.clear();
        }
        transparent.clear();
        selected.clear();
        let Batches {
            instances,
            opaque: ranges,
            transparent: list,
            transparent_casters: casters,
            selected: outline,
            bounds,
        } = output;
        instances.clear();
        list.clear();
        casters.clear();
        outline.clear();
        bounds.clear();
        for i in 0..visible.map_or(scene.parts.len(), <[usize]>::len) {
            let part = &scene.parts[visible.map_or(i, |v| v[i])];
            let mat = t.index_of(&part.material);
            let entry = t.entry(mat);
            let inst = instance_of(part, mat);
            let shape = shape_index(part.shape);
            let center = Vec3::new(inst.pos_mat[0], inst.pos_mat[1], inst.pos_mat[2]);
            let size = Vec3::new(part.size.x, part.size.y, part.size.z);
            bounds.push((center, size.length() * 0.5));
            let is_selected = !selection.is_empty() && selection.contains(&part.id);
            let alpha = 1.0 - part.transparency;
            let see_through = alpha < 0.999 || entry.kind == Kind::Forcefield;
            if see_through {
                let casts = alpha > 0.5 && entry.casts_shadow;
                transparent.push((
                    (center - eye).length_squared(),
                    inst,
                    shape,
                    casts,
                    is_selected,
                ));
            } else {
                if is_selected {
                    selected.push((opaque[shape].len(), shape));
                }
                opaque[shape].push(inst);
            }
        }
        transparent.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        for (range, group) in ranges.iter_mut().zip(opaque.iter()) {
            let start = instances.len() as u32;
            instances.extend_from_slice(group);
            *range = start..instances.len() as u32;
        }
        for &(index, shape) in selected.iter() {
            outline.push((ranges[shape].start + index as u32, shape));
        }
        for (i, (_, inst, shape, casts, is_selected)) in transparent.iter().copied().enumerate() {
            if is_selected {
                outline.push((instances.len() as u32, shape));
            }
            list.push((instances.len() as u32, shape));
            instances.push(inst);
            if casts {
                casters.push(i);
            }
        }
        debug_assert_eq!(SHAPES.len(), 4);
        output
    }
}

/// Everything visible: no culling (CPU reference path, tests).
pub fn build(scene: &Scene, eye: Vec3) -> Batches {
    build_visible(scene, eye, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Shape;
    use sentez_types::{CFrame, Color3, InstanceId, Vector3};

    fn part(id: u64, x: f32, shape: Shape, material: &str, transparency: f32) -> DrawPart {
        DrawPart {
            id: InstanceId(id),
            cframe: CFrame::from_position(Vector3::new(x, 0.0, 0.0)),
            size: Vector3::new(2.0, 2.0, 2.0),
            color: Color3::new(0.5, 0.5, 0.5),
            transparency,
            shape,
            material: material.to_string(),
            reflectance: 0.0,
        }
    }

    fn scene(parts: Vec<DrawPart>) -> Scene {
        Scene {
            parts,
            light_dir: -Vec3::Y,
            daylight: 1.0,
            sky: None,
            sky_settings: Default::default(),
        }
    }

    #[test]
    fn repeated_camera_build_reuses_storage_and_clears_selection() {
        let mut scratch = Scratch::default();
        let scene = scene(vec![
            part(1, 0., Shape::Block, "Plastic", 0.),
            part(2, 4., Shape::Ball, "Glass", 0.4),
        ]);
        let a = scratch.prepare(&scene, Vec3::ZERO, None, &[InstanceId(1)]);
        let ptr = a.instances.as_ptr();
        assert_eq!(a.selected.len(), 1);
        let b = scratch.prepare(&scene, Vec3::X, None, &[]);
        assert!(b.selected.is_empty());
        assert_eq!(b.instances.as_ptr(), ptr);
        assert_eq!(b.bounds.len(), 2);
    }
    #[test]
    fn selection_uses_final_shape_offsets() {
        let s = scene(vec![
            part(1, 2., Shape::Ball, "Plastic", 0.),
            part(2, 4., Shape::Block, "Plastic", 0.),
            part(3, 8., Shape::Ball, "Glass", 0.4),
        ]);
        let batch = build_selected(&s, Vec3::ZERO, None, &[InstanceId(1), InstanceId(3)]);
        assert_eq!(batch.selected.len(), 2);
        assert_eq!(batch.instances[batch.selected[0].0 as usize].pos_mat[0], 2.);
        assert!(build_selected(&s, Vec3::ZERO, Some(&[1]), &[InstanceId(1)])
            .selected
            .is_empty());
    }
    #[test]
    fn opaque_instances_are_grouped_by_shape() {
        let b = build(
            &scene(vec![
                part(1, 0.0, Shape::Ball, "Plastic", 0.0),
                part(2, 1.0, Shape::Block, "Plastic", 0.0),
                part(3, 2.0, Shape::Ball, "Brick", 0.0),
            ]),
            Vec3::ZERO,
        );
        assert_eq!(b.opaque[shape_index(Shape::Block)].len(), 1);
        assert_eq!(b.opaque[shape_index(Shape::Ball)].len(), 2);
        assert!(b.transparent.is_empty());
    }

    #[test]
    fn transparent_parts_sort_far_to_near_and_fade_shadow() {
        let b = build(
            &scene(vec![
                part(1, 5.0, Shape::Block, "Glass", 0.4),
                part(2, 50.0, Shape::Block, "Plastic", 0.7),
                part(3, 20.0, Shape::Block, "Plastic", 0.2),
            ]),
            Vec3::ZERO,
        );
        let xs: Vec<f32> = b
            .transparent
            .iter()
            .map(|(i, _)| b.instances[*i as usize].pos_mat[0])
            .collect();
        assert_eq!(xs, vec![50.0, 20.0, 5.0]);
        assert_eq!(b.transparent_casters, vec![1]);
    }

    #[test]
    fn material_index_and_linear_colour_are_packed() {
        let b = build(
            &scene(vec![part(1, 0.0, Shape::Block, "Neon", 0.0)]),
            Vec3::ZERO,
        );
        let i = b.instances[0];
        assert_eq!(i.pos_mat[3] as u32, table().index_of("Neon"));
        assert!((i.color[0] - ((0.5f32 + 0.055) / 1.055).powf(2.4)).abs() < 1e-6);
        assert_eq!(i.m0[3], 2.0);
    }
}
