//! `RaycastParams`, `OverlapParams`, `RaycastResult` and `PhysicalProperties`.

use super::{num, LEnumItem, LVector3};
use crate::instance::{instance_to_lua, InstanceRef};
use crate::shared::Shared;
use mlua::{AnyUserData, Lua, MetaMethod, Table, UserData, UserDataFields, UserDataMethods, Value};
use sentez_physics::{QueryParams, RayHit};
use sentez_types::{InstanceId, PhysicalProps};
use std::collections::HashSet;
use std::rc::Rc;

const FILTER_ENUM: &str = "RaycastFilterType";

/// State shared by `RaycastParams` and `OverlapParams`.
pub struct FilterState {
    shared: Rc<Shared>,
    pub filter: Vec<InstanceId>,
    pub filter_type: i32,
    pub group: String,
    pub respect_can_collide: bool,
    pub brute_force: bool,
    pub ignore_water: bool,
    pub max_parts: i64,
}

impl FilterState {
    fn new(shared: &Rc<Shared>) -> Self {
        let exclude = shared
            .db
            .enum_info(FILTER_ENUM)
            .and_then(|e| e.items.iter().find(|i| i.name == "Exclude"))
            .map(|i| i.value)
            .unwrap_or(0);
        Self {
            shared: shared.clone(),
            filter: Vec::new(),
            filter_type: exclude,
            group: "Default".into(),
            respect_can_collide: false,
            brute_force: false,
            ignore_water: false,
            max_parts: 0,
        }
    }

    /// Expands the filter list to every listed instance and its descendants.
    pub fn to_query(&self) -> QueryParams {
        let dm = self.shared.dm.borrow();
        let mut ids = HashSet::new();
        for id in &self.filter {
            if dm.exists(*id) {
                ids.insert(*id);
                ids.extend(dm.descendants(*id));
            }
        }
        let whitelist = matches!(
            LEnumItem::lookup(&self.shared.db, FILTER_ENUM, self.filter_type)
                .name
                .as_str(),
            "Include" | "Whitelist"
        );
        QueryParams {
            filter: ids,
            whitelist,
            respect_can_collide: self.respect_can_collide,
            group: self.group.clone(),
            max_parts: self.max_parts.max(0) as usize,
        }
    }

    fn filter_table(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        for (i, id) in self.filter.iter().enumerate() {
            t.raw_set(i + 1, instance_to_lua(lua, &self.shared, *id)?)?;
        }
        Ok(t)
    }
}

fn instance_ids(v: &Value) -> mlua::Result<Vec<InstanceId>> {
    match v {
        Value::Table(t) => t
            .clone()
            .sequence_values::<AnyUserData>()
            .map(|u| Ok(u?.borrow::<InstanceRef>()?.id))
            .collect(),
        Value::UserData(u) => Ok(vec![u.borrow::<InstanceRef>()?.id]),
        Value::Nil => Ok(Vec::new()),
        other => Err(mlua::Error::runtime(format!(
            "table expected, got {}",
            other.type_name()
        ))),
    }
}

macro_rules! filter_userdata {
    ($ty:ident, $name:literal, $extra:ident) => {
        pub struct $ty(pub FilterState);

        impl UserData for $ty {
            fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
                fields.add_meta_field(MetaMethod::Type, $name);
                fields.add_field_method_get("FilterDescendantsInstances", |lua, t| {
                    t.0.filter_table(lua)
                });
                fields.add_field_method_set("FilterDescendantsInstances", |_, t, v: Value| {
                    t.0.filter = instance_ids(&v)?;
                    Ok(())
                });
                fields.add_field_method_get(sentez_types::names::FilterType, |_, t| {
                    Ok(LEnumItem::lookup(
                        &t.0.shared.db,
                        FILTER_ENUM,
                        t.0.filter_type,
                    ))
                });
                fields.add_field_method_set(
                    sentez_types::names::FilterType,
                    |_, t, v: mlua::UserDataRef<LEnumItem>| {
                        t.0.filter_type = v.value;
                        Ok(())
                    },
                );
                fields.add_field_method_get(sentez_types::names::CollisionGroup, |_, t| {
                    Ok(t.0.group.clone())
                });
                fields.add_field_method_set(
                    sentez_types::names::CollisionGroup,
                    |_, t, v: String| {
                        t.0.group = v;
                        Ok(())
                    },
                );
                fields
                    .add_field_method_get("RespectCanCollide", |_, t| Ok(t.0.respect_can_collide));
                fields.add_field_method_set("RespectCanCollide", |_, t, v: bool| {
                    t.0.respect_can_collide = v;
                    Ok(())
                });
                fields.add_field_method_get("BruteForceAllSlow", |_, t| Ok(t.0.brute_force));
                fields.add_field_method_set("BruteForceAllSlow", |_, t, v: bool| {
                    t.0.brute_force = v;
                    Ok(())
                });
                $extra(fields);
            }

            fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
                methods.add_method_mut("AddToFilter", |_, t, v: Value| {
                    t.0.filter.extend(instance_ids(&v)?);
                    Ok(())
                });
            }
        }
    };
}

fn raycast_extra<F: UserDataFields<LRaycastParams>>(fields: &mut F) {
    fields.add_field_method_get("IgnoreWater", |_, t| Ok(t.0.ignore_water));
    fields.add_field_method_set("IgnoreWater", |_, t, v: bool| {
        t.0.ignore_water = v;
        Ok(())
    });
}

fn overlap_extra<F: UserDataFields<LOverlapParams>>(fields: &mut F) {
    fields.add_field_method_get("MaxParts", |_, t| Ok(t.0.max_parts));
    fields.add_field_method_set("MaxParts", |_, t, v: i64| {
        t.0.max_parts = v;
        Ok(())
    });
}

filter_userdata!(LRaycastParams, "RaycastParams", raycast_extra);
filter_userdata!(LOverlapParams, "OverlapParams", overlap_extra);

pub struct LRaycastResult {
    pub shared: Rc<Shared>,
    pub hit: RayHit,
}

impl UserData for LRaycastResult {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, "RaycastResult");
        fields.add_field_method_get(sentez_types::names::Instance, |lua, t| {
            instance_to_lua(lua, &t.shared, t.hit.part)
        });
        fields.add_field_method_get(sentez_types::names::Position, |_, t| {
            Ok(LVector3(t.hit.position))
        });
        fields.add_field_method_get("Normal", |_, t| Ok(LVector3(t.hit.normal)));
        fields.add_field_method_get("Distance", |_, t| Ok(t.hit.distance));
        fields.add_field_method_get(sentez_types::names::Material, |lua, t| {
            let v = t
                .shared
                .dm
                .borrow()
                .property(t.hit.part, sentez_types::names::Material);
            match v {
                Some(v) => crate::convert::variant_to_lua(lua, &t.shared, &v),
                None => Ok(Value::Nil),
            }
        });
    }
}

#[derive(Clone, Copy)]
pub struct LPhysicalProperties(pub PhysicalProps);

impl UserData for LPhysicalProperties {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, "PhysicalProperties");
        fields.add_field_method_get(sentez_types::names::Density, |_, t| Ok(t.0.density));
        fields.add_field_method_get(sentez_types::names::Friction, |_, t| Ok(t.0.friction));
        fields.add_field_method_get(sentez_types::names::Elasticity, |_, t| Ok(t.0.elasticity));
        fields.add_field_method_get(sentez_types::names::FrictionWeight, |_, t| {
            Ok(t.0.friction_weight)
        });
        fields.add_field_method_get("ElasticityWeight", |_, t| Ok(t.0.elasticity_weight));
    }
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_function(
            MetaMethod::Eq,
            |_,
             (a, b): (
                mlua::UserDataRef<LPhysicalProperties>,
                mlua::UserDataRef<LPhysicalProperties>,
            )| Ok(a.0 == b.0),
        );
        methods.add_meta_method(MetaMethod::ToString, |_, t, ()| {
            Ok(format!(
                "PhysicalProperties({}, {}, {}, {}, {})",
                t.0.density,
                t.0.friction,
                t.0.elasticity,
                t.0.friction_weight,
                t.0.elasticity_weight
            ))
        });
    }
}

pub fn install(lua: &Lua, shared: &Rc<Shared>) -> mlua::Result<()> {
    let g = lua.globals();

    let s = shared.clone();
    let rp = lua.create_table()?;
    rp.set(
        "new",
        lua.create_function(move |_, ()| Ok(LRaycastParams(FilterState::new(&s))))?,
    )?;
    g.set("RaycastParams", rp)?;

    let s = shared.clone();
    let op = lua.create_table()?;
    op.set(
        "new",
        lua.create_function(move |_, ()| Ok(LOverlapParams(FilterState::new(&s))))?,
    )?;
    g.set("OverlapParams", op)?;

    let materials = sentez_physics::config::Config::load();
    let pp = lua.create_table()?;
    pp.set(
        "new",
        lua.create_function(move |_, args: mlua::MultiValue| {
            let first = args.front();
            if let Some(Value::UserData(u)) = first {
                if let Ok(item) = u.borrow::<LEnumItem>() {
                    let m = materials.material_props(&item.name);
                    return Ok(LPhysicalProperties(PhysicalProps::new(
                        m.density,
                        m.friction,
                        m.elasticity,
                    )));
                }
            }
            let n = |i: usize, d: f32| -> mlua::Result<f32> {
                match args.get(i) {
                    None | Some(Value::Nil) => Ok(d),
                    Some(v) => num(v).map(|x| x as f32).ok_or_else(|| {
                        mlua::Error::runtime(format!(
                            "invalid argument #{} to 'new' (number expected, got {})",
                            i + 1,
                            v.type_name()
                        ))
                    }),
                }
            };
            Ok(LPhysicalProperties(PhysicalProps {
                density: n(0, 1.0)?,
                friction: n(1, 0.3)?,
                elasticity: n(2, 0.5)?,
                friction_weight: n(3, 1.0)?,
                elasticity_weight: n(4, 1.0)?,
            }))
        })?,
    )?;
    g.set("PhysicalProperties", pp)?;
    Ok(())
}
