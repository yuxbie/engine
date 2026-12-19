//! Everything physics needs to know about one `BasePart`, read from the DataModel.

use crate::config::Config;
use sentez_dom::DataModel;
use sentez_types::{CFrame, InstanceId, Variant, Vector3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeKind {
    Block,
    Ball,
    Cylinder,
    Wedge,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PartState {
    pub cframe: CFrame,
    pub size: Vector3,
    pub anchored: bool,
    pub can_collide: bool,
    pub can_touch: bool,
    pub can_query: bool,
    pub massless: bool,
    pub shape: ShapeKind,
    pub density: f32,
    pub friction: f32,
    pub elasticity: f32,
    pub group: String,
}

fn flag(dm: &DataModel, id: InstanceId, name: &str, default: bool) -> bool {
    dm.property(id, name)
        .and_then(|v| v.as_bool())
        .unwrap_or(default)
}

fn enum_item_name(dm: &DataModel, id: InstanceId, prop: &str, enum_name: &str) -> Option<String> {
    let value = dm.property(id, prop)?.as_enum_value()?;
    dm.db()
        .enum_info(enum_name)
        .and_then(|e| e.by_value(value))
        .map(|i| i.name.clone())
}

fn shape_of(dm: &DataModel, id: InstanceId, cfg: &Config) -> ShapeKind {
    if dm
        .class(id)
        .is_some_and(|c| cfg.wedge_classes.iter().any(|w| w == c))
    {
        return ShapeKind::Wedge;
    }
    match enum_item_name(dm, id, sentez_types::names::Shape, &cfg.shape_enum).as_deref() {
        Some("Ball") => ShapeKind::Ball,
        Some("Cylinder") => ShapeKind::Cylinder,
        _ => ShapeKind::Block,
    }
}

pub fn read(dm: &DataModel, id: InstanceId, cfg: &Config) -> Option<PartState> {
    let cframe = dm.property(id, sentez_types::names::CFrame)?.as_cframe()?;
    let size = dm.property(id, sentez_types::names::Size)?.as_vector3()?;
    let material = enum_item_name(dm, id, sentez_types::names::Material, &cfg.material_enum)
        .unwrap_or_default();
    let base = cfg.material_props(&material);
    let (density, friction, elasticity) =
        match dm.property(id, sentez_types::names::CustomPhysicalProperties) {
            Some(Variant::PhysicalProperties(Some(p))) => (p.density, p.friction, p.elasticity),
            _ => (base.density, base.friction, base.elasticity),
        };
    Some(PartState {
        cframe,
        size,
        anchored: flag(dm, id, sentez_types::names::Anchored, false),
        can_collide: flag(dm, id, sentez_types::names::CanCollide, true),
        can_touch: flag(dm, id, sentez_types::names::CanTouch, true),
        can_query: flag(dm, id, sentez_types::names::CanQuery, true),
        massless: flag(dm, id, sentez_types::names::Massless, false),
        shape: shape_of(dm, id, cfg),
        density,
        friction,
        elasticity,
        group: dm
            .property(id, sentez_types::names::CollisionGroup)
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_else(|| cfg.default_group.clone()),
    })
}

pub fn vector_prop(dm: &DataModel, id: InstanceId, name: &str) -> Vector3 {
    dm.property(id, name)
        .and_then(|v| v.as_vector3())
        .unwrap_or(Vector3::ZERO)
}

pub fn ref_prop(dm: &DataModel, id: InstanceId, name: &str) -> Option<InstanceId> {
    match dm.property(id, name)? {
        Variant::Ref(r) => r,
        _ => None,
    }
}

pub fn float_prop(dm: &DataModel, id: InstanceId, name: &str, default: f32) -> f32 {
    dm.property(id, name)
        .and_then(|v| v.as_f64())
        .map(|f| f as f32)
        .unwrap_or(default)
}
