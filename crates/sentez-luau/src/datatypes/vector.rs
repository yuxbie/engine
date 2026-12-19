use super::num;
use crate::number_format::component;
use mlua::{Lua, MetaMethod, UserData, UserDataFields, UserDataMethods, UserDataRef, Value};
use sentez_types::{Vector2, Vector3};

#[derive(Clone, Copy)]
pub struct LVector3(pub Vector3);
#[derive(Clone, Copy)]
pub struct LVector2(pub Vector2);

fn v3(v: &Value) -> Option<Vector3> {
    v.as_userdata()?.borrow::<LVector3>().ok().map(|x| x.0)
}

enum Operand {
    Vec(Vector3),
    Num(f32),
}

fn operand(v: &Value, op: &str) -> mlua::Result<Operand> {
    if let Some(n) = num(v) {
        return Ok(Operand::Num(n as f32));
    }
    v3(v).map(Operand::Vec).ok_or_else(|| {
        mlua::Error::runtime(format!(
            "attempt to perform arithmetic ({op}) on Vector3 and {}",
            v.type_name()
        ))
    })
}

impl UserData for LVector3 {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, "Vector3");
        fields.add_field_method_get(sentez_types::names::X, |_, t| Ok(t.0.x));
        fields.add_field_method_get(sentez_types::names::Y, |_, t| Ok(t.0.y));
        fields.add_field_method_get("Z", |_, t| Ok(t.0.z));
        fields.add_field_method_get(sentez_types::names::Magnitude, |_, t| Ok(t.0.magnitude()));
        fields.add_field_method_get("Unit", |_, t| Ok(LVector3(t.0.unit())));
    }

    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("Dot", |_, t, o: UserDataRef<LVector3>| Ok(t.0.dot(o.0)));
        methods.add_method("Cross", |_, t, o: UserDataRef<LVector3>| {
            Ok(LVector3(t.0.cross(o.0)))
        });
        methods.add_method("Lerp", |_, t, (g, a): (UserDataRef<LVector3>, f32)| {
            Ok(LVector3(t.0.lerp(g.0, a)))
        });
        methods.add_method("Abs", |_, t, ()| Ok(LVector3(t.0.abs())));
        methods.add_method("Min", |_, t, o: UserDataRef<LVector3>| {
            Ok(LVector3(t.0.min(o.0)))
        });
        methods.add_method("Max", |_, t, o: UserDataRef<LVector3>| {
            Ok(LVector3(t.0.max(o.0)))
        });
        methods.add_method(
            "FuzzyEq",
            |_, t, (o, eps): (UserDataRef<LVector3>, Option<f32>)| {
                Ok((t.0 - o.0).magnitude() <= eps.unwrap_or(1e-5))
            },
        );

        methods.add_meta_function(MetaMethod::Add, |_, (a, b): (Value, Value)| {
            match (operand(&a, "add")?, operand(&b, "add")?) {
                (Operand::Vec(a), Operand::Vec(b)) => Ok(LVector3(a + b)),
                _ => Err(mlua::Error::runtime(
                    "attempt to perform arithmetic (add) on Vector3 and number",
                )),
            }
        });
        methods.add_meta_function(MetaMethod::Sub, |_, (a, b): (Value, Value)| {
            match (operand(&a, "sub")?, operand(&b, "sub")?) {
                (Operand::Vec(a), Operand::Vec(b)) => Ok(LVector3(a - b)),
                _ => Err(mlua::Error::runtime(
                    "attempt to perform arithmetic (sub) on Vector3 and number",
                )),
            }
        });
        methods.add_meta_function(MetaMethod::Mul, |_, (a, b): (Value, Value)| {
            Ok(LVector3(match (operand(&a, "mul")?, operand(&b, "mul")?) {
                (Operand::Vec(a), Operand::Vec(b)) => a * b,
                (Operand::Vec(a), Operand::Num(n)) | (Operand::Num(n), Operand::Vec(a)) => a * n,
                _ => return Err(mlua::Error::runtime("invalid Vector3 multiplication")),
            }))
        });
        methods.add_meta_function(MetaMethod::Div, |_, (a, b): (Value, Value)| {
            Ok(LVector3(match (operand(&a, "div")?, operand(&b, "div")?) {
                (Operand::Vec(a), Operand::Vec(b)) => a / b,
                (Operand::Vec(a), Operand::Num(n)) => a / n,
                _ => return Err(mlua::Error::runtime("invalid Vector3 division")),
            }))
        });
        methods.add_meta_method(MetaMethod::Unm, |_, t, ()| Ok(LVector3(-t.0)));
        methods.add_meta_function(
            MetaMethod::Eq,
            |_, (a, b): (UserDataRef<LVector3>, UserDataRef<LVector3>)| Ok(a.0 == b.0),
        );
        methods.add_meta_method(MetaMethod::ToString, |_, t, ()| {
            Ok(format!(
                "{}, {}, {}",
                component(t.0.x),
                component(t.0.y),
                component(t.0.z)
            ))
        });
    }
}

impl UserData for LVector2 {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, "Vector2");
        fields.add_field_method_get(sentez_types::names::X, |_, t| Ok(t.0.x));
        fields.add_field_method_get(sentez_types::names::Y, |_, t| Ok(t.0.y));
        fields.add_field_method_get(sentez_types::names::Magnitude, |_, t| Ok(t.0.magnitude()));
    }
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("Dot", |_, t, o: UserDataRef<LVector2>| Ok(t.0.dot(o.0)));
        methods.add_meta_function(
            MetaMethod::Add,
            |_, (a, b): (UserDataRef<LVector2>, UserDataRef<LVector2>)| Ok(LVector2(a.0 + b.0)),
        );
        methods.add_meta_function(
            MetaMethod::Sub,
            |_, (a, b): (UserDataRef<LVector2>, UserDataRef<LVector2>)| Ok(LVector2(a.0 - b.0)),
        );
        methods.add_meta_function(MetaMethod::Mul, |_, (a, b): (Value, Value)| {
            if let (Some(u), Some(n)) = (a.as_userdata(), num(&b)) {
                return Ok(LVector2(u.borrow::<LVector2>()?.0 * n as f32));
            }
            if let (Some(n), Some(u)) = (num(&a), b.as_userdata()) {
                return Ok(LVector2(u.borrow::<LVector2>()?.0 * n as f32));
            }
            Err(mlua::Error::runtime("invalid Vector2 multiplication"))
        });
        methods.add_meta_function(
            MetaMethod::Eq,
            |_, (a, b): (UserDataRef<LVector2>, UserDataRef<LVector2>)| Ok(a.0 == b.0),
        );
        methods.add_meta_method(MetaMethod::ToString, |_, t, ()| {
            Ok(format!("{}, {}", component(t.0.x), component(t.0.y)))
        });
    }
}

pub fn install(lua: &Lua) -> mlua::Result<()> {
    let t = lua.create_table()?;
    t.set(
        "new",
        lua.create_function(|_, (x, y, z): (Option<f32>, Option<f32>, Option<f32>)| {
            Ok(LVector3(Vector3::new(
                x.unwrap_or(0.0),
                y.unwrap_or(0.0),
                z.unwrap_or(0.0),
            )))
        })?,
    )?;
    t.set("zero", LVector3(Vector3::ZERO))?;
    t.set("one", LVector3(Vector3::ONE))?;
    t.set("xAxis", LVector3(Vector3::X_AXIS))?;
    t.set("yAxis", LVector3(Vector3::Y_AXIS))?;
    t.set("zAxis", LVector3(Vector3::Z_AXIS))?;
    lua.globals().set("Vector3", t)?;

    let t2 = lua.create_table()?;
    t2.set(
        "new",
        lua.create_function(|_, (x, y): (Option<f32>, Option<f32>)| {
            Ok(LVector2(Vector2::new(x.unwrap_or(0.0), y.unwrap_or(0.0))))
        })?,
    )?;
    t2.set("zero", LVector2(Vector2::ZERO))?;
    t2.set("one", LVector2(Vector2::new(1.0, 1.0)))?;
    lua.globals().set("Vector2", t2)?;
    Ok(())
}
