use super::num;
use super::vector::LVector3;
use crate::number_format::component;
use mlua::{
    Lua, MetaMethod, MultiValue, UserData, UserDataFields, UserDataMethods, UserDataRef, Value,
};
use sentez_types::glam::{Mat3, Quat, Vec3};
use sentez_types::{CFrame, Vector3};

#[derive(Clone, Copy)]
pub struct LCFrame(pub CFrame);

fn vec3_of(v: &Value) -> Option<Vector3> {
    v.as_userdata()?.borrow::<LVector3>().ok().map(|x| x.0)
}

fn cf_of(v: &Value) -> Option<CFrame> {
    v.as_userdata()?.borrow::<LCFrame>().ok().map(|x| x.0)
}

/// `CFrame.new` overloads: (), (pos), (x,y,z), (pos, lookAt), (x,y,z,qx,qy,qz,qw), 12 numbers.
fn construct(args: MultiValue) -> mlua::Result<LCFrame> {
    let a: Vec<Value> = args.into_iter().collect();
    let n: Vec<f64> = a.iter().filter_map(num).collect();
    let cf = match (a.len(), n.len()) {
        (0, _) => CFrame::IDENTITY,
        (1, _) => CFrame::from_position(
            vec3_of(&a[0]).ok_or_else(|| mlua::Error::runtime("CFrame.new: Vector3 expected"))?,
        ),
        (2, _) => match (vec3_of(&a[0]), vec3_of(&a[1])) {
            (Some(at), Some(look)) => CFrame::look_at(at, look, Vector3::Y_AXIS),
            _ => {
                return Err(mlua::Error::runtime(
                    "CFrame.new: (Vector3, Vector3) expected",
                ))
            }
        },
        (3, 3) => CFrame::from_position(Vector3::new(n[0] as f32, n[1] as f32, n[2] as f32)),
        (7, 7) => {
            let q = Quat::from_xyzw(n[3] as f32, n[4] as f32, n[5] as f32, n[6] as f32).normalize();
            CFrame {
                position: Vector3::new(n[0] as f32, n[1] as f32, n[2] as f32),
                rotation: Mat3::from_quat(q),
            }
        }
        (12, 12) => {
            let f = |i: usize| n[i] as f32;
            CFrame {
                position: Vector3::new(f(0), f(1), f(2)),
                rotation: Mat3::from_cols(
                    Vec3::new(f(3), f(6), f(9)),
                    Vec3::new(f(4), f(7), f(10)),
                    Vec3::new(f(5), f(8), f(11)),
                ),
            }
        }
        _ => return Err(mlua::Error::runtime("CFrame.new: invalid argument count")),
    };
    Ok(LCFrame(cf))
}

impl UserData for LCFrame {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, sentez_types::names::CFrame);
        fields.add_field_method_get(sentez_types::names::Position, |_, t| {
            Ok(LVector3(t.0.position))
        });
        fields.add_field_method_get(sentez_types::names::X, |_, t| Ok(t.0.position.x));
        fields.add_field_method_get(sentez_types::names::Y, |_, t| Ok(t.0.position.y));
        fields.add_field_method_get("Z", |_, t| Ok(t.0.position.z));
        fields.add_field_method_get("LookVector", |_, t| Ok(LVector3(t.0.look_vector())));
        fields.add_field_method_get("RightVector", |_, t| Ok(LVector3(t.0.right_vector())));
        fields.add_field_method_get("UpVector", |_, t| Ok(LVector3(t.0.up_vector())));
        fields.add_field_method_get(sentez_types::names::Rotation, |_, t| {
            Ok(LCFrame(CFrame {
                position: Vector3::ZERO,
                ..t.0
            }))
        });
    }

    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("Inverse", |_, t, ()| Ok(LCFrame(t.0.inverse())));
        methods.add_method("ToWorldSpace", |_, t, o: UserDataRef<LCFrame>| {
            Ok(LCFrame(t.0.mul_cframe(o.0)))
        });
        methods.add_method("ToObjectSpace", |_, t, o: UserDataRef<LCFrame>| {
            Ok(LCFrame(t.0.inverse().mul_cframe(o.0)))
        });
        methods.add_method("PointToWorldSpace", |_, t, v: UserDataRef<LVector3>| {
            Ok(LVector3(t.0.point_to_world(v.0)))
        });
        methods.add_method("PointToObjectSpace", |_, t, v: UserDataRef<LVector3>| {
            Ok(LVector3(t.0.point_to_object(v.0)))
        });
        methods.add_method("VectorToWorldSpace", |_, t, v: UserDataRef<LVector3>| {
            Ok(LVector3(t.0.vector_to_world(v.0)))
        });
        methods.add_method("VectorToObjectSpace", |_, t, v: UserDataRef<LVector3>| {
            Ok(LVector3(t.0.inverse().vector_to_world(v.0)))
        });
        methods.add_method("ToEulerAnglesXYZ", |_, t, ()| Ok(t.0.to_euler_angles_xyz()));
        methods.add_method("Lerp", |_, t, (g, a): (UserDataRef<LCFrame>, f32)| {
            let qa = Quat::from_mat3(&t.0.rotation);
            let qb = Quat::from_mat3(&g.0.rotation);
            Ok(LCFrame(CFrame {
                position: t.0.position.lerp(g.0.position, a),
                rotation: Mat3::from_quat(qa.normalize().slerp(qb.normalize(), a).normalize()),
            }))
        });

        methods.add_meta_function(
            MetaMethod::Mul,
            |lua, (a, b): (UserDataRef<LCFrame>, Value)| {
                if let Some(cf) = cf_of(&b) {
                    return Ok(Value::UserData(
                        lua.create_userdata(LCFrame(a.0.mul_cframe(cf)))?,
                    ));
                }
                if let Some(v) = vec3_of(&b) {
                    return Ok(Value::UserData(
                        lua.create_userdata(LVector3(a.0.point_to_world(v)))?,
                    ));
                }
                Err(mlua::Error::runtime(
                    "attempt to multiply CFrame by an unsupported value",
                ))
            },
        );
        methods.add_meta_function(
            MetaMethod::Add,
            |_, (a, b): (UserDataRef<LCFrame>, UserDataRef<LVector3>)| {
                Ok(LCFrame(a.0.translate(b.0)))
            },
        );
        methods.add_meta_function(
            MetaMethod::Sub,
            |_, (a, b): (UserDataRef<LCFrame>, UserDataRef<LVector3>)| {
                Ok(LCFrame(a.0.translate(-b.0)))
            },
        );
        methods.add_meta_function(
            MetaMethod::Eq,
            |_, (a, b): (UserDataRef<LCFrame>, UserDataRef<LCFrame>)| Ok(a.0 == b.0),
        );
        methods.add_meta_method(MetaMethod::ToString, |_, t, ()| {
            let p = t.0.position;
            let r = t.0.rotation;
            let parts = [
                p.x, p.y, p.z, r.x_axis.x, r.y_axis.x, r.z_axis.x, r.x_axis.y, r.y_axis.y,
                r.z_axis.y, r.x_axis.z, r.y_axis.z, r.z_axis.z,
            ];
            let parts: Vec<String> = parts.into_iter().map(component).collect();
            Ok(parts.join(", "))
        });
    }
}

pub fn install(lua: &Lua) -> mlua::Result<()> {
    let t = lua.create_table()?;
    t.set(
        "new",
        lua.create_function(|_, args: MultiValue| construct(args))?,
    )?;
    t.set("identity", LCFrame(CFrame::IDENTITY))?;
    let angles = lua.create_function(|_, (x, y, z): (Option<f32>, Option<f32>, Option<f32>)| {
        Ok(LCFrame(CFrame::from_euler_angles_xyz(
            x.unwrap_or(0.0),
            y.unwrap_or(0.0),
            z.unwrap_or(0.0),
        )))
    })?;
    t.set("Angles", angles.clone())?;
    t.set("fromEulerAnglesXYZ", angles)?;
    t.set(
        "lookAt",
        lua.create_function(
            |_,
             (at, target, up): (
                UserDataRef<LVector3>,
                UserDataRef<LVector3>,
                Option<UserDataRef<LVector3>>,
            )| {
                Ok(LCFrame(CFrame::look_at(
                    at.0,
                    target.0,
                    up.map(|u| u.0).unwrap_or(Vector3::Y_AXIS),
                )))
            },
        )?,
    )?;
    t.set(
        "fromAxisAngle",
        lua.create_function(|_, (axis, angle): (UserDataRef<LVector3>, f32)| {
            Ok(LCFrame(CFrame::from_axis_angle(axis.0, angle)))
        })?,
    )?;
    lua.globals().set(sentez_types::names::CFrame, t)?;
    Ok(())
}
