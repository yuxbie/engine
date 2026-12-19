//! `Enum.*`, generated entirely from the reflection database.

use mlua::{Lua, MetaMethod, UserData, UserDataFields, UserDataMethods, UserDataRef};
use sentez_reflection::ClassDb;
use std::sync::Arc;

#[derive(Clone)]
pub struct LEnumItem {
    pub enum_name: String,
    pub name: String,
    pub value: i32,
    pub db: Arc<ClassDb>,
}

#[derive(Clone)]
pub struct LEnumTable {
    pub name: String,
    pub db: Arc<ClassDb>,
}

struct LEnums(Arc<ClassDb>);

impl LEnumItem {
    pub fn lookup(db: &Arc<ClassDb>, enum_name: &str, value: i32) -> Self {
        let name = db
            .enum_info(enum_name)
            .and_then(|e| e.by_value(value))
            .map(|i| i.name.clone())
            .unwrap_or_else(|| value.to_string());
        Self {
            enum_name: enum_name.to_owned(),
            name,
            value,
            db: db.clone(),
        }
    }
}

impl UserData for LEnumItem {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, "EnumItem");
        fields.add_field_method_get(sentez_types::names::Name, |_, t| Ok(t.name.clone()));
        fields.add_field_method_get(sentez_types::names::Value, |_, t| Ok(t.value));
        fields.add_field_method_get("EnumType", |_, t| {
            Ok(LEnumTable {
                name: t.enum_name.clone(),
                db: t.db.clone(),
            })
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_function(
            MetaMethod::Eq,
            |_, (a, b): (UserDataRef<LEnumItem>, UserDataRef<LEnumItem>)| {
                Ok(a.enum_name == b.enum_name && a.value == b.value)
            },
        );
        methods.add_meta_method(MetaMethod::ToString, |_, t, ()| {
            Ok(format!("Enum.{}.{}", t.enum_name, t.name))
        });
    }
}

impl UserData for LEnumTable {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, "Enum");
    }
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("GetEnumItems", |_, t, ()| {
            let info =
                t.db.enum_info(&t.name)
                    .ok_or_else(|| mlua::Error::runtime("unknown enum"))?;
            Ok(info
                .items
                .iter()
                .map(|i| LEnumItem::lookup(&t.db, &t.name, i.value))
                .collect::<Vec<_>>())
        });
        methods.add_method("FromValue", |_, t, v: i32| {
            Ok(t.db
                .enum_info(&t.name)
                .and_then(|e| e.by_value(v))
                .map(|_| LEnumItem::lookup(&t.db, &t.name, v)))
        });
        methods.add_method("FromName", |_, t, n: String| {
            Ok(t.db
                .enum_info(&t.name)
                .and_then(|e| e.by_name(&n))
                .map(|i| LEnumItem::lookup(&t.db, &t.name, i.value)))
        });
        methods.add_meta_method(MetaMethod::Index, |_, t, key: String| {
            t.db.enum_info(&t.name)
                .and_then(|e| e.by_name(&key))
                .map(|i| LEnumItem::lookup(&t.db, &t.name, i.value))
                .ok_or_else(|| {
                    mlua::Error::runtime(format!(
                        "{key} is not a valid EnumItem of Enum.{}",
                        t.name
                    ))
                })
        });
        methods.add_meta_method(MetaMethod::ToString, |_, t, ()| Ok(t.name.clone()));
    }
}

impl UserData for LEnums {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, "Enums");
    }
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("GetEnums", |_, t, ()| {
            Ok(t.0
                .enums()
                .map(|e| LEnumTable {
                    name: e.name.clone(),
                    db: t.0.clone(),
                })
                .collect::<Vec<_>>())
        });
        methods.add_meta_method(MetaMethod::Index, |_, t, key: String| {
            t.0.enum_info(&key)
                .map(|e| LEnumTable {
                    name: e.name.clone(),
                    db: t.0.clone(),
                })
                .ok_or_else(|| {
                    mlua::Error::runtime(format!("{key} is not a valid member of Enums"))
                })
        });
        methods.add_meta_method(MetaMethod::ToString, |_, _, ()| Ok("Enums".to_owned()));
    }
}

pub fn install(lua: &Lua, db: &Arc<ClassDb>) -> mlua::Result<()> {
    lua.globals().set("Enum", LEnums(db.clone()))
}
