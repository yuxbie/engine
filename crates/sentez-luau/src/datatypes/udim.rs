use crate::number_format::component;
use mlua::{Lua, MetaMethod, UserData, UserDataFields, UserDataMethods, UserDataRef};
use sentez_types::{UDim, UDim2};

#[derive(Clone, Copy)]
pub struct LUDim(pub UDim);
#[derive(Clone, Copy)]
pub struct LUDim2(pub UDim2);

impl UserData for LUDim {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, "UDim");
        fields.add_field_method_get(sentez_types::names::Scale, |_, t| Ok(t.0.scale));
        fields.add_field_method_get(sentez_types::names::Offset, |_, t| Ok(t.0.offset));
    }
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_function(
            MetaMethod::Eq,
            |_, (a, b): (UserDataRef<LUDim>, UserDataRef<LUDim>)| Ok(a.0 == b.0),
        );
        methods.add_meta_method(MetaMethod::ToString, |_, t, ()| {
            Ok(format!("{}, {}", component(t.0.scale), t.0.offset))
        });
    }
}

impl UserData for LUDim2 {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, "UDim2");
        fields.add_field_method_get(sentez_types::names::X, |_, t| Ok(LUDim(t.0.x)));
        fields.add_field_method_get(sentez_types::names::Y, |_, t| Ok(LUDim(t.0.y)));
        fields.add_field_method_get(sentez_types::names::Width, |_, t| Ok(LUDim(t.0.x)));
        fields.add_field_method_get(sentez_types::names::Height, |_, t| Ok(LUDim(t.0.y)));
    }
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_function(
            MetaMethod::Eq,
            |_, (a, b): (UserDataRef<LUDim2>, UserDataRef<LUDim2>)| Ok(a.0 == b.0),
        );
        methods.add_meta_method(MetaMethod::ToString, |_, t, ()| {
            Ok(format!(
                "{{{}, {}}}, {{{}, {}}}",
                component(t.0.x.scale),
                t.0.x.offset,
                component(t.0.y.scale),
                t.0.y.offset
            ))
        });
    }
}

pub fn install(lua: &Lua) -> mlua::Result<()> {
    let d = lua.create_table()?;
    d.set(
        "new",
        lua.create_function(|_, (s, o): (Option<f32>, Option<i32>)| {
            Ok(LUDim(UDim::new(s.unwrap_or(0.0), o.unwrap_or(0))))
        })?,
    )?;
    lua.globals().set("UDim", d)?;

    let t = lua.create_table()?;
    t.set(
        "new",
        lua.create_function(
            |_, (xs, xo, ys, yo): (Option<f32>, Option<i32>, Option<f32>, Option<i32>)| {
                Ok(LUDim2(UDim2::new(
                    xs.unwrap_or(0.0),
                    xo.unwrap_or(0),
                    ys.unwrap_or(0.0),
                    yo.unwrap_or(0),
                )))
            },
        )?,
    )?;
    t.set(
        "fromScale",
        lua.create_function(|_, (x, y): (f32, f32)| Ok(LUDim2(UDim2::new(x, 0, y, 0))))?,
    )?;
    t.set(
        "fromOffset",
        lua.create_function(|_, (x, y): (i32, i32)| Ok(LUDim2(UDim2::new(0.0, x, 0.0, y))))?,
    )?;
    lua.globals().set("UDim2", t)?;
    Ok(())
}
