use crate::number_format::component;
use mlua::{Lua, MetaMethod, UserData, UserDataFields, UserDataMethods, UserDataRef};
use sentez_types::Color3;

#[derive(Clone, Copy)]
pub struct LColor3(pub Color3);

fn to_hsv(c: Color3) -> (f32, f32, f32) {
    let max = c.r.max(c.g).max(c.b);
    let min = c.r.min(c.g).min(c.b);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == c.r {
        ((c.g - c.b) / d).rem_euclid(6.0)
    } else if max == c.g {
        (c.b - c.r) / d + 2.0
    } else {
        (c.r - c.g) / d + 4.0
    } / 6.0;
    (h, if max == 0.0 { 0.0 } else { d / max }, max)
}

impl UserData for LColor3 {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, sentez_types::names::Color3);
        fields.add_field_method_get("R", |_, t| Ok(t.0.r));
        fields.add_field_method_get("G", |_, t| Ok(t.0.g));
        fields.add_field_method_get(sentez_types::names::B, |_, t| Ok(t.0.b));
    }
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("Lerp", |_, t, (o, a): (UserDataRef<LColor3>, f32)| {
            Ok(LColor3(t.0.lerp(o.0, a)))
        });
        methods.add_method("ToHSV", |_, t, ()| Ok(to_hsv(t.0)));
        methods.add_method("ToHex", |_, t, ()| Ok(t.0.to_hex()));
        methods.add_meta_function(
            MetaMethod::Eq,
            |_, (a, b): (UserDataRef<LColor3>, UserDataRef<LColor3>)| Ok(a.0 == b.0),
        );
        methods.add_meta_method(MetaMethod::ToString, |_, t, ()| {
            Ok(format!(
                "{}, {}, {}",
                component(t.0.r),
                component(t.0.g),
                component(t.0.b)
            ))
        });
    }
}

pub fn install(lua: &Lua) -> mlua::Result<()> {
    let t = lua.create_table()?;
    t.set(
        "new",
        lua.create_function(|_, (r, g, b): (Option<f32>, Option<f32>, Option<f32>)| {
            let c = |v: Option<f32>| v.unwrap_or(0.0).clamp(0.0, 1.0);
            Ok(LColor3(Color3::new(c(r), c(g), c(b))))
        })?,
    )?;
    t.set(
        "fromRGB",
        lua.create_function(|_, (r, g, b): (Option<f64>, Option<f64>, Option<f64>)| {
            let c = |v: Option<f64>| v.unwrap_or(0.0).clamp(0.0, 255.0) as u8;
            Ok(LColor3(Color3::from_rgb(c(r), c(g), c(b))))
        })?,
    )?;
    t.set(
        "fromHSV",
        lua.create_function(|_, (h, s, v): (f32, f32, f32)| {
            Ok(LColor3(Color3::from_hsv(h, s, v)))
        })?,
    )?;
    t.set(
        "fromHex",
        lua.create_function(|_, hex: String| {
            let h = hex.trim_start_matches('#');
            let p = u32::from_str_radix(h, 16)
                .map_err(|_| mlua::Error::runtime("Color3.fromHex: invalid hex"))?;
            Ok(LColor3(Color3::from_rgb(
                (p >> 16) as u8,
                (p >> 8) as u8,
                p as u8,
            )))
        })?,
    )?;
    lua.globals().set(sentez_types::names::Color3, t)?;
    Ok(())
}
