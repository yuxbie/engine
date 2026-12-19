//! `BasePart` physics members: mass, impulses, touching parts, joints, network ownership.

use super::args::*;
use super::{ret, Registry};
use crate::instance::{instance_to_lua, InstanceRef};
use mlua::{Lua, MultiValue, Value};
use sentez_types::{InstanceId, Variant, Vector3};

type R = mlua::Result<MultiValue>;

const ANCHORED_ERROR: &str =
    "Network Ownership API cannot be called on Anchored parts or parts welded to Anchored parts.";

fn synced<T>(this: &InstanceRef, f: impl FnOnce(&mut sentez_physics::PhysicsWorld) -> T) -> T {
    let mut dm = this.shared.dm.borrow_mut();
    let mut ph = this.shared.physics.borrow_mut();
    ph.sync(&mut dm);
    f(&mut ph)
}

fn get_mass(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, synced(this, |w| w.mass(this.id)).unwrap_or(0.0))
}

fn apply_impulse(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let i = vec3(&args, 0, "ApplyImpulse")?;
    synced(this, |w| w.apply_impulse(this.id, i, None));
    ret(lua, ())
}

fn apply_impulse_at(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let i = vec3(&args, 0, "ApplyImpulseAtPosition")?;
    let p = vec3(&args, 1, "ApplyImpulseAtPosition")?;
    synced(this, |w| w.apply_impulse(this.id, i, Some(p)));
    ret(lua, ())
}

fn apply_angular_impulse(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let i = vec3(&args, 0, "ApplyAngularImpulse")?;
    synced(this, |w| w.apply_angular_impulse(this.id, i));
    ret(lua, ())
}

fn touching_parts(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let ids = synced(this, |w| w.touching_parts(this.id));
    ret(lua, instance_table(lua, &this.shared, &ids)?)
}

fn connected_parts(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let recursive = matches!(args.front(), Some(Value::Boolean(true)));
    let ids = synced(this, |w| w.connected_parts(this.id, recursive));
    ret(lua, instance_table(lua, &this.shared, &ids)?)
}

fn get_joints(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let ids: Vec<InstanceId> = synced(this, |w| w.joints_of(this.id))
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    ret(lua, instance_table(lua, &this.shared, &ids)?)
}

fn no_collision_constraints(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let dm = this.shared.dm.borrow();
    let ws = dm.find_service(sentez_types::names::Workspace);
    let mut ids = Vec::new();
    for id in ws.map(|w| dm.descendants(w)).unwrap_or_default() {
        if dm.class(id) != Some(sentez_types::names::NoCollisionConstraint) {
            continue;
        }
        let part = |n: &str| match dm.property(id, n) {
            Some(Variant::Ref(r)) => r,
            _ => None,
        };
        if part(sentez_types::names::Part0) == Some(this.id)
            || part(sentez_types::names::Part1) == Some(this.id)
        {
            ids.push(id);
        }
    }
    drop(dm);
    ret(lua, instance_table(lua, &this.shared, &ids)?)
}

fn can_collide_with(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let other = instance(&args, 0, "CanCollideWith")?;
    ret(lua, synced(this, |w| w.can_collide_with(this.id, other)))
}

fn velocity_at(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let p = vec3(&args, 0, "GetVelocityAtPosition")?;
    let v: Vector3 = synced(this, |w| w.velocity_at(this.id, p));
    ret(lua, crate::datatypes::LVector3(v))
}

fn is_grounded(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, synced(this, |w| w.is_anchored_assembly(this.id)))
}

fn can_set_owner(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let grounded = synced(this, |w| w.is_anchored_assembly(this.id));
    if grounded {
        ret(lua, (false, ANCHORED_ERROR))
    } else {
        ret(lua, (true, Value::Nil))
    }
}

fn set_owner(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    if synced(this, |w| w.is_anchored_assembly(this.id)) {
        return Err(mlua::Error::runtime(ANCHORED_ERROR));
    }
    let owner = match args.front() {
        None | Some(Value::Nil) => None,
        Some(_) => Some(instance(&args, 0, "SetNetworkOwner")?),
    };
    this.shared
        .network_owners
        .borrow_mut()
        .insert(this.id, owner);
    ret(lua, ())
}

fn get_owner(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    if synced(this, |w| w.is_anchored_assembly(this.id)) {
        return Err(mlua::Error::runtime(ANCHORED_ERROR));
    }
    let owner = this
        .shared
        .network_owners
        .borrow()
        .get(&this.id)
        .copied()
        .flatten();
    match owner {
        Some(id) => ret(lua, instance_to_lua(lua, &this.shared, id)?),
        None => ret(lua, Value::Nil),
    }
}

fn get_auto(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    if synced(this, |w| w.is_anchored_assembly(this.id)) {
        return Err(mlua::Error::runtime(ANCHORED_ERROR));
    }
    ret(
        lua,
        !this.shared.network_owners.borrow().contains_key(&this.id),
    )
}

fn set_auto(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    if synced(this, |w| w.is_anchored_assembly(this.id)) {
        return Err(mlua::Error::runtime(ANCHORED_ERROR));
    }
    this.shared.network_owners.borrow_mut().remove(&this.id);
    ret(lua, ())
}

/// `Resize(normalId, deltaAmount)`: grows the part along one face, keeping the opposite face fixed.
fn resize(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let face = match args.front() {
        Some(Value::UserData(u)) => u
            .borrow::<crate::datatypes::LEnumItem>()
            .map(|e| e.name.clone())
            .map_err(|_| {
                mlua::Error::runtime("invalid argument #1 to 'Resize' (NormalId expected)")
            })?,
        other => {
            return Err(mlua::Error::runtime(format!(
                "invalid argument #1 to 'Resize' (NormalId expected, got {})",
                other.map(Value::type_name).unwrap_or("nil")
            )))
        }
    };
    let delta = number(&args, 1, "Resize")?;
    let (axis, sign) = match face.as_str() {
        sentez_types::names::Right => (0, 1.0),
        sentez_types::names::Left => (0, -1.0),
        "Top" => (1, 1.0),
        "Bottom" => (1, -1.0),
        "Back" => (2, 1.0),
        "Front" => (2, -1.0),
        _ => {
            return Err(mlua::Error::runtime(
                "invalid argument #1 to 'Resize' (NormalId expected)",
            ))
        }
    };
    let mut dm = this.shared.dm.borrow_mut();
    let (Some(Variant::Vector3(size)), Some(Variant::CFrame(cf))) = (
        dm.property(this.id, sentez_types::names::Size),
        dm.property(this.id, sentez_types::names::CFrame),
    ) else {
        return ret(lua, false);
    };
    let mut s = [size.x, size.y, size.z];
    if s[axis] + delta < 0.05 {
        return ret(lua, false);
    }
    s[axis] += delta;
    let mut local = [0.0f32; 3];
    local[axis] = sign * delta * 0.5;
    let shift = cf.vector_to_world(Vector3::new(local[0], local[1], local[2]));
    let new_cf = sentez_types::CFrame {
        position: cf.position + shift,
        ..cf
    };
    let ok = dm
        .set_property(
            this.id,
            sentez_types::names::Size,
            Variant::Vector3(Vector3::new(s[0], s[1], s[2])),
        )
        .and_then(|_| {
            dm.set_property(
                this.id,
                sentez_types::names::CFrame,
                Variant::CFrame(new_cf),
            )
        })
        .is_ok();
    ret(lua, ok)
}

fn closest_point(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let p = vec3(&args, 0, "GetClosestPointOnSurface")?;
    let dm = this.shared.dm.borrow();
    let (Some(Variant::Vector3(size)), Some(Variant::CFrame(cf))) = (
        dm.property(this.id, sentez_types::names::Size),
        dm.property(this.id, sentez_types::names::CFrame),
    ) else {
        return ret(lua, Value::Nil);
    };
    let h = size * 0.5;
    let l = cf.point_to_object(p);
    let inside = l.x.abs() <= h.x && l.y.abs() <= h.y && l.z.abs() <= h.z;
    let c = if inside {
        let gaps = [h.x - l.x.abs(), h.y - l.y.abs(), h.z - l.z.abs()];
        let axis = (0..3)
            .min_by(|a, b| gaps[*a].total_cmp(&gaps[*b]))
            .unwrap_or(0);
        let mut v = [l.x, l.y, l.z];
        let half = [h.x, h.y, h.z];
        v[axis] = half[axis].copysign(v[axis]);
        Vector3::new(v[0], v[1], v[2])
    } else {
        Vector3::new(
            l.x.clamp(-h.x, h.x),
            l.y.clamp(-h.y, h.y),
            l.z.clamp(-h.z, h.z),
        )
    };
    ret(lua, crate::datatypes::LVector3(cf.point_to_world(c)))
}

pub fn register(r: &mut Registry) {
    for (name, f) in [
        ("GetMass", get_mass as super::MethodFn),
        ("ApplyImpulse", apply_impulse),
        ("ApplyImpulseAtPosition", apply_impulse_at),
        ("ApplyAngularImpulse", apply_angular_impulse),
        ("GetTouchingParts", touching_parts),
        ("GetConnectedParts", connected_parts),
        ("GetJoints", get_joints),
        ("GetNoCollisionConstraints", no_collision_constraints),
        ("CanCollideWith", can_collide_with),
        ("GetVelocityAtPosition", velocity_at),
        ("IsGrounded", is_grounded),
        ("CanSetNetworkOwnership", can_set_owner),
        ("SetNetworkOwner", set_owner),
        ("GetNetworkOwner", get_owner),
        ("GetNetworkOwnershipAuto", get_auto),
        ("SetNetworkOwnershipAuto", set_auto),
        ("Resize", resize),
        ("GetClosestPointOnSurface", closest_point),
    ] {
        r.method(sentez_types::names::BasePart, name, f);
    }
}
