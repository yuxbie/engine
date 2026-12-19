use sentez_dom::DataModel;
use sentez_types::glam::Vec3;
use sentez_types::{CFrame, Color3, InstanceId, Vector3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Block,
    Ball,
    Cylinder,
    Wedge,
}

#[derive(Clone, Debug)]
pub struct DrawPart {
    pub id: InstanceId,
    pub cframe: CFrame,
    pub size: Vector3,
    pub color: Color3,
    pub transparency: f32,
    pub shape: Shape,
    pub material: String,
    pub reflectance: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub global_shadows: bool,
    pub parts: Vec<DrawPart>,
    /// Direction light travels (from the sun toward the world).
    pub light_dir: Vec3,
    /// 0 at night, 1 at midday.
    pub daylight: f32,
    pub sky: Option<Vector3>,
    pub sky_settings: crate::sky::Settings,
}

fn shape_of(dm: &DataModel, id: InstanceId) -> Shape {
    if dm.is_a(id, sentez_types::names::WedgePart) {
        return Shape::Wedge;
    }
    // Resolved by enum item *name* so it follows the API dump, not hard-coded numbers.
    let name = dm
        .property(id, sentez_types::names::Shape)
        .and_then(|v| v.as_enum_value())
        .and_then(|v| {
            dm.db()
                .enum_info("PartType")
                .and_then(|e| e.by_value(v))
                .map(|i| i.name.clone())
        });
    match name.as_deref() {
        Some("Ball") => Shape::Ball,
        Some("Cylinder") => Shape::Cylinder,
        _ => Shape::Block,
    }
}

pub fn extract(dm: &DataModel) -> Scene {
    let mut parts = Vec::new();
    if let Some(ws) = dm.find_service(sentez_types::names::Workspace) {
        for id in dm.descendants(ws) {
            if !dm.is_a(id, sentez_types::names::BasePart)
                || dm.is_a(id, sentez_types::names::Terrain)
            {
                continue;
            }
            let transparency = dm
                .property(id, sentez_types::names::Transparency)
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0) as f32;
            if transparency >= 1.0 {
                continue;
            }
            let (Some(cf), Some(size), Some(color)) = (
                dm.property(id, sentez_types::names::CFrame)
                    .and_then(|v| v.as_cframe()),
                dm.property(id, sentez_types::names::Size)
                    .and_then(|v| v.as_vector3()),
                dm.property(id, sentez_types::names::Color)
                    .and_then(|v| v.as_color3()),
            ) else {
                continue;
            };
            let material = dm
                .property(id, sentez_types::names::Material)
                .and_then(|v| v.as_enum_value())
                .and_then(|v| {
                    dm.db()
                        .enum_info(sentez_types::names::Material)
                        .and_then(|e| e.by_value(v))
                        .map(|i| i.name.clone())
                })
                .unwrap_or_else(|| "Plastic".to_string());
            let reflectance = dm
                .property(id, sentez_types::names::Reflectance)
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0) as f32;
            parts.push(DrawPart {
                id,
                cframe: cf,
                size,
                color,
                transparency,
                shape: shape_of(dm, id),
                material,
                reflectance,
            });
        }
    }
    let clock = dm
        .find_service(sentez_types::names::Lighting)
        .and_then(|l| dm.property(l, sentez_types::names::ClockTime))
        .and_then(|v| v.as_f64())
        .unwrap_or(14.0) as f32;
    let angle = (clock - 6.0) / 12.0 * std::f32::consts::PI; // sunrise 6h, noon 12h, sunset 18h
    let to_sun = Vec3::new(angle.cos() * 0.8, angle.sin(), 0.35).normalize();
    let (sky, sky_settings) = crate::sky::read(dm);
    Scene {
        global_shadows: dm
            .find_service(sentez_types::names::Lighting)
            .and_then(|id| dm.property(id, sentez_types::names::GlobalShadows))
            .and_then(|v| v.as_bool())
            .unwrap_or_default(),
        parts,
        sky,
        sky_settings,
        light_dir: -to_sun,
        daylight: angle.sin().clamp(0.0, 1.0),
    }
}
