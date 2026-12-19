//! `WorldRoot` / `Workspace` / `PhysicsService`: spatial queries, collision groups, stepping.

use super::args::*;
use super::{ret, Registry};
use crate::datatypes::LRaycastResult;
use crate::instance::InstanceRef;
use mlua::{Lua, MultiValue, Value};
use sentez_physics::RayHit;
use sentez_types::{CFrame, Variant};

type R = mlua::Result<MultiValue>;

fn hit_result(lua: &Lua, this: &InstanceRef, hit: Option<RayHit>) -> R {
    match hit {
        Some(hit) => ret(
            lua,
            LRaycastResult {
                shared: this.shared.clone(),
                hit,
            },
        ),
        None => ret(lua, Value::Nil),
    }
}

fn raycast(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let origin = vec3(&args, 0, "Raycast")?;
    let dir = vec3(&args, 1, "Raycast")?;
    let q = query_params(&this.shared, &args, 2)?;
    let hit = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .raycast(&mut dm, origin, dir, &q)
    };
    hit_result(lua, this, hit)
}

fn blockcast(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let at = cframe(&args, 0, "Blockcast")?;
    let size = vec3(&args, 1, "Blockcast")?;
    let dir = vec3(&args, 2, "Blockcast")?;
    let q = query_params(&this.shared, &args, 3)?;
    let hit = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .blockcast(&mut dm, at, size, dir, &q)
    };
    hit_result(lua, this, hit)
}

fn spherecast(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let pos = vec3(&args, 0, "Spherecast")?;
    let radius = number(&args, 1, "Spherecast")?;
    let dir = vec3(&args, 2, "Spherecast")?;
    let q = query_params(&this.shared, &args, 3)?;
    let hit = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .spherecast(&mut dm, pos, radius, dir, &q)
    };
    hit_result(lua, this, hit)
}

fn shapecast(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let part = instance(&args, 0, "Shapecast")?;
    let dir = vec3(&args, 1, "Shapecast")?;
    let q = query_params(&this.shared, &args, 2)?;
    let hit = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .shapecast(&mut dm, part, dir, &q)
    };
    hit_result(lua, this, hit)
}

fn parts_in_box(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let at = cframe(&args, 0, "GetPartBoundsInBox")?;
    let size = vec3(&args, 1, "GetPartBoundsInBox")?;
    let q = query_params(&this.shared, &args, 2)?;
    let ids = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .parts_in_box(&mut dm, at, size, &q)
    };
    ret(lua, instance_table(lua, &this.shared, &ids)?)
}

fn parts_in_radius(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let pos = vec3(&args, 0, "GetPartBoundsInRadius")?;
    let radius = number(&args, 1, "GetPartBoundsInRadius")?;
    let q = query_params(&this.shared, &args, 2)?;
    let ids = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .parts_in_radius(&mut dm, pos, radius, &q)
    };
    ret(lua, instance_table(lua, &this.shared, &ids)?)
}

fn parts_in_part(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let part = instance(&args, 0, "GetPartsInPart")?;
    let q = query_params(&this.shared, &args, 1)?;
    let ids = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .parts_in_part(&mut dm, part, &q)
    };
    ret(lua, instance_table(lua, &this.shared, &ids)?)
}

fn are_parts_touching_others(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let list = instance_list(&args, 0, "ArePartsTouchingOthers")?;
    let ignored = opt_number(&args, 1, "ArePartsTouchingOthers", 0.1)?;
    let touching = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .parts_touching_others(&mut dm, &list, ignored)
    };
    ret(lua, touching)
}

fn bulk_move_to(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let parts = instance_list(&args, 0, "BulkMoveTo")?;
    let cframes: Vec<CFrame> = match args.get(1) {
        Some(Value::Table(t)) => t
            .clone()
            .sequence_values::<mlua::UserDataRef<crate::datatypes::LCFrame>>()
            .map(|c| Ok(c?.0))
            .collect::<mlua::Result<_>>()?,
        _ => {
            return Err(mlua::Error::runtime(
                "invalid argument #2 to 'BulkMoveTo' (table expected)",
            ))
        }
    };
    if parts.len() != cframes.len() {
        return Err(mlua::Error::runtime(
            "BulkMoveTo: the part list and the CFrame list must have the same length",
        ));
    }
    let mut dm = this.shared.dm.borrow_mut();
    for (id, cf) in parts.into_iter().zip(cframes) {
        dm.set_property(id, sentez_types::names::CFrame, Variant::CFrame(cf))
            .map_err(|e| mlua::Error::runtime(e.to_string()))?;
    }
    ret(lua, ())
}

fn step_physics(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let dt = number(&args, 0, "StepPhysics")? as f64;
    crate::physics_step::advance(lua, &this.shared, dt);
    ret(lua, ())
}

fn group_err(e: String) -> mlua::Error {
    mlua::Error::runtime(e)
}

fn register_group(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "RegisterCollisionGroup")?;
    this.shared
        .physics
        .borrow_mut()
        .groups
        .register(&name)
        .map_err(group_err)?;
    ret(lua, ())
}

fn unregister_group(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "UnregisterCollisionGroup")?;
    this.shared
        .physics
        .borrow_mut()
        .groups
        .unregister(&name)
        .map_err(group_err)?;
    ret(lua, ())
}

fn rename_group(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let from = string(&args, 0, "RenameCollisionGroup")?;
    let to = string(&args, 1, "RenameCollisionGroup")?;
    this.shared
        .physics
        .borrow_mut()
        .groups
        .rename(&from, &to)
        .map_err(group_err)?;
    ret(lua, ())
}

fn set_collidable(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let a = string(&args, 0, "CollisionGroupSetCollidable")?;
    let b = string(&args, 1, "CollisionGroupSetCollidable")?;
    let on = boolean(&args, 2, "CollisionGroupSetCollidable")?;
    this.shared
        .physics
        .borrow_mut()
        .groups
        .set_collidable(&a, &b, on)
        .map_err(group_err)?;
    ret(lua, ())
}

fn are_collidable(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let a = string(&args, 0, "CollisionGroupsAreCollidable")?;
    let b = string(&args, 1, "CollisionGroupsAreCollidable")?;
    let ph = this.shared.physics.borrow();
    let (Some(ia), Some(ib)) = (ph.groups.id_of(&a), ph.groups.id_of(&b)) else {
        let bad = if ph.groups.id_of(&a).is_none() { a } else { b };
        return Err(group_err(format!(
            "{bad} is not a valid collision group name."
        )));
    };
    ret(lua, ph.groups.collidable(ia, ib))
}

fn is_registered(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "IsCollisionGroupRegistered")?;
    ret(
        lua,
        this.shared.physics.borrow().groups.id_of(&name).is_some(),
    )
}

fn registered_groups(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let ph = this.shared.physics.borrow();
    let out = lua.create_table()?;
    for (n, (id, name)) in ph.groups.registered().enumerate() {
        let t = lua.create_table()?;
        t.set("name", name)?;
        t.set("id", id)?;
        t.set("mask", ph.groups.filter_mask(id))?;
        out.raw_set(n + 1, t)?;
    }
    ret(lua, out)
}

fn max_groups(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, this.shared.physics.borrow().groups.limit() as i64)
}

fn jump_power(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let h = number(&args, 0, "CalculateJumpPower")?;
    ret(lua, (2.0 * gravity(this) * h).sqrt())
}

fn jump_height(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let p = number(&args, 0, "CalculateJumpHeight")?;
    ret(lua, p * p / (2.0 * gravity(this)))
}

fn jump_distance(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let speed = number(&args, 0, "CalculateJumpDistance")?;
    let power = number(&args, 1, "CalculateJumpDistance")?;
    ret(lua, speed * 2.0 * power / gravity(this))
}

fn gravity(this: &InstanceRef) -> f32 {
    this.shared
        .dm
        .borrow()
        .property(this.id, sentez_types::names::Gravity)
        .and_then(|v| v.as_f64())
        .unwrap_or(196.2) as f32
}

fn awake_parts(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, this.shared.physics.borrow().awake_parts() as i64)
}

fn server_time(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, this.shared.time.get())
}

pub fn register(r: &mut Registry) {
    for (name, f) in [
        ("Raycast", raycast as super::MethodFn),
        ("Blockcast", blockcast),
        ("Spherecast", spherecast),
        ("Shapecast", shapecast),
        ("GetPartBoundsInBox", parts_in_box),
        ("GetPartBoundsInRadius", parts_in_radius),
        ("GetPartsInPart", parts_in_part),
        ("ArePartsTouchingOthers", are_parts_touching_others),
        ("BulkMoveTo", bulk_move_to),
        ("StepPhysics", step_physics),
    ] {
        r.method(sentez_types::names::WorldRoot, name, f);
    }
    for class in [
        sentez_types::names::WorldRoot,
        sentez_types::names::PhysicsService,
    ] {
        r.method(class, "RegisterCollisionGroup", register_group);
        r.method(class, "UnregisterCollisionGroup", unregister_group);
        r.method(class, "RenameCollisionGroup", rename_group);
        r.method(class, "CollisionGroupSetCollidable", set_collidable);
        r.method(class, "CollisionGroupsAreCollidable", are_collidable);
        r.method(class, "IsCollisionGroupRegistered", is_registered);
        r.method(class, "GetRegisteredCollisionGroups", registered_groups);
        r.method(class, "GetMaxCollisionGroups", max_groups);
    }
    r.method(
        sentez_types::names::Workspace,
        "CalculateJumpPower",
        jump_power,
    );
    r.method(
        sentez_types::names::Workspace,
        "CalculateJumpHeight",
        jump_height,
    );
    r.method(
        sentez_types::names::Workspace,
        "CalculateJumpDistance",
        jump_distance,
    );
    r.method(
        sentez_types::names::Workspace,
        "GetNumAwakeParts",
        awake_parts,
    );
    r.method(
        sentez_types::names::Workspace,
        "GetServerTimeNow",
        server_time,
    );
}
