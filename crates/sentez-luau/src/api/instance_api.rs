//! `Instance` class members. https://create.roblox.com/docs/reference/engine/classes/Instance

use super::{ret, Registry};
use crate::convert::{lua_to_variant, variant_to_lua};
use crate::instance::{instance_to_lua, InstanceRef};
use mlua::{FromLuaMulti, Lua, MultiValue, Value};
use sentez_types::{InstanceId, Variant};

type R = mlua::Result<MultiValue>;

fn opt_inst(lua: &Lua, this: &InstanceRef, id: Option<InstanceId>) -> mlua::Result<Value> {
    match id {
        Some(i) => instance_to_lua(lua, &this.shared, i),
        None => Ok(Value::Nil),
    }
}

fn inst_list(lua: &Lua, this: &InstanceRef, ids: Vec<InstanceId>) -> mlua::Result<Value> {
    let t = lua.create_table()?;
    for (i, id) in ids.into_iter().enumerate() {
        t.raw_set(i + 1, instance_to_lua(lua, &this.shared, id)?)?;
    }
    Ok(Value::Table(t))
}

fn destroy(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    this.shared.dm.borrow_mut().destroy(this.id);
    ret(lua, ())
}

fn clear_all_children(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let kids: Vec<_> = this.shared.dm.borrow().children(this.id).to_vec();
    let mut dm = this.shared.dm.borrow_mut();
    for k in kids {
        dm.destroy(k);
    }
    ret(lua, ())
}

fn clone(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let id = this.shared.dm.borrow_mut().clone_instance(this.id);
    let v = opt_inst(lua, this, id)?;
    ret(lua, v)
}

fn find_first_child(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let (name, rec): (String, Option<bool>) = FromLuaMulti::from_lua_multi(args, lua)?;
    let id = this
        .shared
        .dm
        .borrow()
        .find_first_child(this.id, &name, rec.unwrap_or(false));
    let v = opt_inst(lua, this, id)?;
    ret(lua, v)
}

fn find_first_child_of_class(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let class: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let id = this
        .shared
        .dm
        .borrow()
        .find_first_child_of_class(this.id, &class);
    let v = opt_inst(lua, this, id)?;
    ret(lua, v)
}

fn find_first_child_which_is_a(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let (class, rec): (String, Option<bool>) = FromLuaMulti::from_lua_multi(args, lua)?;
    let id =
        this.shared
            .dm
            .borrow()
            .find_first_child_which_is_a(this.id, &class, rec.unwrap_or(false));
    let v = opt_inst(lua, this, id)?;
    ret(lua, v)
}

fn find_first_ancestor(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let id = this.shared.dm.borrow().find_first_ancestor(this.id, &name);
    let v = opt_inst(lua, this, id)?;
    ret(lua, v)
}

fn find_first_ancestor_which_is_a(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let class: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let id = this
        .shared
        .dm
        .borrow()
        .find_first_ancestor_which_is_a(this.id, &class);
    let v = opt_inst(lua, this, id)?;
    ret(lua, v)
}

fn find_first_ancestor_of_class(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let class: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let id = {
        let dm = this.shared.dm.borrow();
        let mut cur = dm.parent(this.id);
        loop {
            match cur {
                Some(p) if dm.class(p) == Some(class.as_str()) => break Some(p),
                Some(p) => cur = dm.parent(p),
                None => break None,
            }
        }
    };
    let v = opt_inst(lua, this, id)?;
    ret(lua, v)
}

fn get_children(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let ids = this.shared.dm.borrow().children(this.id).to_vec();
    let v = inst_list(lua, this, ids)?;
    ret(lua, v)
}

fn get_descendants(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let ids = this.shared.dm.borrow().descendants(this.id);
    let v = inst_list(lua, this, ids)?;
    ret(lua, v)
}

fn is_a(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let class: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let r = this.shared.dm.borrow().is_a(this.id, &class);
    ret(lua, r)
}

fn other_id(lua: &Lua, args: MultiValue) -> mlua::Result<InstanceId> {
    let r: mlua::UserDataRef<InstanceRef> = FromLuaMulti::from_lua_multi(args, lua)?;
    Ok(r.id)
}

fn is_descendant_of(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let other = other_id(lua, args)?;
    let r = this.shared.dm.borrow().is_descendant_of(this.id, other);
    ret(lua, r)
}

fn is_ancestor_of(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let other = other_id(lua, args)?;
    let r = this.shared.dm.borrow().is_ancestor_of(this.id, other);
    ret(lua, r)
}

fn get_full_name(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let n = this.shared.dm.borrow().full_name(this.id);
    ret(lua, n)
}

fn set_attribute(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let (name, value): (String, Value) = FromLuaMulti::from_lua_multi(args, lua)?;
    let v = match value {
        Value::Nil => None,
        other => Some(lua_to_variant(&other, None)?),
    };
    this.shared.dm.borrow_mut().set_attribute(this.id, &name, v);
    ret(lua, ())
}

fn get_attribute(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let v = this.shared.dm.borrow().attribute(this.id, &name).cloned();
    match v {
        Some(v) => {
            let l = variant_to_lua(lua, &this.shared, &v)?;
            ret(lua, l)
        }
        None => ret(lua, Value::Nil),
    }
}

fn get_attributes(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let attrs: Vec<(String, Variant)> = {
        let dm = this.shared.dm.borrow();
        dm.instance(this.id)
            .map(|i| {
                i.attributes
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect()
            })
            .unwrap_or_default()
    };
    let t = lua.create_table()?;
    for (k, v) in attrs {
        t.set(k, variant_to_lua(lua, &this.shared, &v)?)?;
    }
    ret(lua, t)
}

fn signal(lua: &Lua, this: &InstanceRef, name: String) -> R {
    let s = crate::signals::LSignal {
        shared: this.shared.clone(),
        owner: this.id,
        name,
    };
    ret(lua, lua.create_userdata(s)?)
}

fn get_property_changed_signal(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let prop: String = FromLuaMulti::from_lua_multi(args, lua)?;
    signal(lua, this, format!("PropertyChanged:{prop}"))
}

fn get_attribute_changed_signal(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let attr: String = FromLuaMulti::from_lua_multi(args, lua)?;
    signal(lua, this, format!("AttributeChanged:{attr}"))
}

fn add_tag(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let tag: String = FromLuaMulti::from_lua_multi(args, lua)?;
    this.shared.dm.borrow_mut().add_tag(this.id, &tag);
    ret(lua, ())
}

fn remove_tag(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let tag: String = FromLuaMulti::from_lua_multi(args, lua)?;
    this.shared.dm.borrow_mut().remove_tag(this.id, &tag);
    ret(lua, ())
}

fn has_tag(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let tag: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let r = this.shared.dm.borrow().has_tag(this.id, &tag);
    ret(lua, r)
}

fn get_tags(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let tags: Vec<String> = this
        .shared
        .dm
        .borrow()
        .instance(this.id)
        .map(|i| i.tags.iter().cloned().collect())
        .unwrap_or_default();
    ret(lua, tags)
}

pub fn register(r: &mut Registry) {
    r.method(sentez_types::names::Instance, "Destroy", destroy);
    r.method(sentez_types::names::Instance, "Remove", destroy);
    r.method(
        sentez_types::names::Instance,
        "ClearAllChildren",
        clear_all_children,
    );
    r.method(sentez_types::names::Instance, "Clone", clone);
    r.method(
        sentez_types::names::Instance,
        "FindFirstChild",
        find_first_child,
    );
    r.method(
        sentez_types::names::Instance,
        "FindFirstChildOfClass",
        find_first_child_of_class,
    );
    r.method(
        sentez_types::names::Instance,
        "FindFirstChildWhichIsA",
        find_first_child_which_is_a,
    );
    r.method(
        sentez_types::names::Instance,
        "FindFirstAncestor",
        find_first_ancestor,
    );
    r.method(
        sentez_types::names::Instance,
        "FindFirstAncestorOfClass",
        find_first_ancestor_of_class,
    );
    r.method(
        sentez_types::names::Instance,
        "FindFirstAncestorWhichIsA",
        find_first_ancestor_which_is_a,
    );
    r.method(sentez_types::names::Instance, "GetChildren", get_children);
    r.method(
        sentez_types::names::Instance,
        "GetDescendants",
        get_descendants,
    );
    r.method(sentez_types::names::Instance, "IsA", is_a);
    r.method(
        sentez_types::names::Instance,
        "IsDescendantOf",
        is_descendant_of,
    );
    r.method(
        sentez_types::names::Instance,
        "IsAncestorOf",
        is_ancestor_of,
    );
    r.method(sentez_types::names::Instance, "GetFullName", get_full_name);
    r.method(sentez_types::names::Instance, "SetAttribute", set_attribute);
    r.method(sentez_types::names::Instance, "GetAttribute", get_attribute);
    r.method(
        sentez_types::names::Instance,
        "GetAttributes",
        get_attributes,
    );
    r.method(
        sentez_types::names::Instance,
        "GetPropertyChangedSignal",
        get_property_changed_signal,
    );
    r.method(
        sentez_types::names::Instance,
        "GetAttributeChangedSignal",
        get_attribute_changed_signal,
    );
    r.method(sentez_types::names::Instance, "AddTag", add_tag);
    r.method(sentez_types::names::Instance, "RemoveTag", remove_tag);
    r.method(sentez_types::names::Instance, "HasTag", has_tag);
    r.method(sentez_types::names::Instance, "GetTags", get_tags);
}
