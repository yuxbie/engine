use super::LVector3;
use mlua::{Lua, MetaMethod, UserData, UserDataFields, UserDataRef};
use sentez_types::Ray;
pub struct LRay(pub Ray);
impl UserData for LRay {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_meta_field(MetaMethod::Type, "Ray");
        f.add_field_method_get(sentez_types::names::Origin, |_, r| Ok(LVector3(r.0.origin)));
        f.add_field_method_get("Direction", |_, r| Ok(LVector3(r.0.direction)));
        f.add_field_method_get("Unit", |_, r| {
            Ok(LRay(Ray::new(r.0.origin, r.0.direction.unit())))
        });
    }
}
pub fn install(lua: &Lua) -> mlua::Result<()> {
    let t = lua.create_table()?;
    t.set(
        "new",
        lua.create_function(
            |_, (o, d): (UserDataRef<LVector3>, UserDataRef<LVector3>)| {
                Ok(LRay(Ray::new(o.0, d.0)))
            },
        )?,
    )?;
    lua.globals().set("Ray", t)
}
