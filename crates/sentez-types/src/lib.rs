//! Value types that mirror Roblox's Luau datatypes.
//!
//! Every type here has a 1:1 Luau counterpart exposed by `sentez-luau`. Keeping them in a
//! dependency-light crate lets the DOM, renderer, physics and Luau bridge share one
//! definition. Add a new datatype by creating a module and a `Variant` arm.

pub use glam;

pub mod cframe;
pub mod color3;
pub mod direction;
pub mod enum_value;
pub mod instance_id;
pub mod physical_properties;
pub mod sequences;
pub mod spatial;
pub mod udim;
pub mod variant;
pub mod vector;

pub use cframe::CFrame;
pub use color3::Color3;
pub use direction::{Axes, Faces};
pub use enum_value::EnumValue;
pub use instance_id::InstanceId;
pub use physical_properties::PhysicalProps;
pub use sequences::{
    ColorSequence, ColorSequenceKeypoint, NumberRange, NumberSequence, NumberSequenceKeypoint,
};
pub use spatial::{Ray, Rect};
pub use udim::{UDim, UDim2};
pub use variant::Variant;
pub use vector::{Vector2, Vector3};

/// Exact class and property identifiers from the versioned API dump.
#[allow(non_upper_case_globals)]
pub mod names {
    include!(concat!(env!("OUT_DIR"), "/names.rs"));
}
