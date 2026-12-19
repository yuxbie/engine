//! `Model` extents and movement.

use super::args::*;
use super::{ret, Registry};
use crate::datatypes::{LCFrame, LVector3};
use crate::instance::InstanceRef;
use mlua::{Lua, MultiValue};
use sentez_dom::DataModel;
use sentez_types::glam::Mat3;
use sentez_types::{CFrame, InstanceId, Variant, Vector3};

type R = mlua::Result<MultiValue>;

fn primary_cframe(dm: &DataModel, model: InstanceId) -> Option<CFrame> {
    match dm.property(model, sentez_types::names::PrimaryPart) {
        Some(Variant::Ref(Some(p))) if dm.exists(p) => {
            dm.property(p, sentez_types::names::CFrame)?.as_cframe()
        }
        _ => None,
    }
}

fn parts(dm: &DataModel, model: InstanceId) -> Vec<InstanceId> {
    dm.descendants(model)
        .into_iter()
        .filter(|i| dm.is_a(*i, sentez_types::names::BasePart))
        .collect()
}

/// Oriented like the primary part when there is one, else world-aligned.
fn bounds(dm: &DataModel, model: InstanceId) -> Option<(CFrame, Vector3)> {
    let rotation = primary_cframe(dm, model)
        .map(|c| c.rotation)
        .unwrap_or(Mat3::IDENTITY);
    let basis = CFrame {
        position: Vector3::ZERO,
        rotation,
    };
    let inverse = basis.inverse();
    let (mut lo, mut hi): (Option<Vector3>, Option<Vector3>) = (None, None);
    for id in parts(dm, model) {
        let cf = dm.property(id, sentez_types::names::CFrame)?.as_cframe()?;
        let size = dm.property(id, sentez_types::names::Size)?.as_vector3()?;
        for sx in [-0.5f32, 0.5] {
            for sy in [-0.5f32, 0.5] {
                for sz in [-0.5f32, 0.5] {
                    let corner =
                        cf.point_to_world(Vector3::new(sx * size.x, sy * size.y, sz * size.z));
                    let l = inverse.point_to_world(corner);
                    lo = Some(lo.map_or(l, |v| v.min(l)));
                    hi = Some(hi.map_or(l, |v| v.max(l)));
                }
            }
        }
    }
    let (lo, hi) = (lo?, hi?);
    Some((
        CFrame {
            position: basis.point_to_world((lo + hi) * 0.5),
            rotation,
        },
        hi - lo,
    ))
}

fn translate(dm: &mut DataModel, model: InstanceId, delta: Vector3) -> mlua::Result<()> {
    for id in parts(dm, model) {
        if let Some(cf) = dm
            .property(id, sentez_types::names::CFrame)
            .and_then(|v| v.as_cframe())
        {
            let moved = CFrame {
                position: cf.position + delta,
                ..cf
            };
            dm.set_property(id, sentez_types::names::CFrame, Variant::CFrame(moved))
                .map_err(|e| mlua::Error::runtime(e.to_string()))?;
        }
    }
    Ok(())
}

fn get_bounding_box(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let (cf, size) =
        bounds(&this.shared.dm.borrow(), this.id).unwrap_or((CFrame::IDENTITY, Vector3::ZERO));
    ret(lua, (LCFrame(cf), LVector3(size)))
}

fn get_extents_size(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let size = bounds(&this.shared.dm.borrow(), this.id)
        .map(|b| b.1)
        .unwrap_or(Vector3::ZERO);
    ret(lua, LVector3(size))
}

fn translate_by(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let delta = vec3(&args, 0, "TranslateBy")?;
    translate(&mut this.shared.dm.borrow_mut(), this.id, delta)?;
    ret(lua, ())
}

fn move_to(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let target = vec3(&args, 0, "MoveTo")?;
    let mut dm = this.shared.dm.borrow_mut();
    let from = match primary_cframe(&dm, this.id) {
        Some(c) => c.position,
        None => match bounds(&dm, this.id) {
            Some(b) => b.0.position,
            None => return ret(lua, ()),
        },
    };
    translate(&mut dm, this.id, target - from)?;
    ret(lua, ())
}

pub fn register(r: &mut Registry) {
    r.method(
        sentez_types::names::Model,
        "GetBoundingBox",
        get_bounding_box,
    );
    r.method(
        sentez_types::names::Model,
        "GetExtentsSize",
        get_extents_size,
    );
    r.method(sentez_types::names::Model, "TranslateBy", translate_by);
    r.method(sentez_types::names::Model, "MoveTo", move_to);
}
