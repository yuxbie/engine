//! `PVInstance:GetPivot` / `PivotTo` for parts and models.

use super::args::cframe;
use super::{ret, Registry};
use crate::datatypes::LCFrame;
use crate::instance::InstanceRef;
use mlua::{Lua, MultiValue};
use sentez_dom::DataModel;
use sentez_types::{CFrame, InstanceId, Variant};

type R = mlua::Result<MultiValue>;

fn cf_prop(dm: &DataModel, id: InstanceId, name: &str) -> CFrame {
    dm.property(id, name)
        .and_then(|v| v.as_cframe())
        .unwrap_or_default()
}

fn pivot_of(dm: &DataModel, id: InstanceId) -> CFrame {
    if dm.is_a(id, "BasePart") {
        return cf_prop(dm, id, "CFrame").mul_cframe(cf_prop(dm, id, "PivotOffset"));
    }
    if let Some(Variant::Ref(Some(primary))) = dm.property(id, "PrimaryPart") {
        if dm.exists(primary) {
            return pivot_of(dm, primary);
        }
    }
    cf_prop(dm, id, "WorldPivot")
}

fn get_pivot(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let cf = pivot_of(&this.shared.dm.borrow(), this.id);
    ret(lua, LCFrame(cf))
}

fn pivot_to(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let target = cframe(&args, 0, "PivotTo")?;
    let mut dm = this.shared.dm.borrow_mut();
    let delta = target.mul_cframe(pivot_of(&dm, this.id).inverse());
    let mut parts = Vec::new();
    if dm.is_a(this.id, "BasePart") {
        parts.push(this.id);
    }
    parts.extend(
        dm.descendants(this.id)
            .into_iter()
            .filter(|i| dm.is_a(*i, "BasePart")),
    );
    for part in parts {
        let moved = delta.mul_cframe(cf_prop(&dm, part, "CFrame"));
        dm.set_property(part, "CFrame", Variant::CFrame(moved))
            .map_err(|e| mlua::Error::runtime(e.to_string()))?;
    }
    if dm.is_a(this.id, "Model") {
        let _ = dm.set_property(this.id, "WorldPivot", Variant::CFrame(target));
    }
    ret(lua, ())
}

pub fn register(r: &mut Registry) {
    r.method("PVInstance", "GetPivot", get_pivot);
    r.method("PVInstance", "PivotTo", pivot_to);
}
