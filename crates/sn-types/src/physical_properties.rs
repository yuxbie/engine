use serde::{Deserialize, Serialize};

/// `PhysicalProperties` datatype: the override of a part's material physics.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhysicalProps {
    pub density: f32,
    pub friction: f32,
    pub elasticity: f32,
    pub friction_weight: f32,
    pub elasticity_weight: f32,
}

impl PhysicalProps {
    pub fn new(density: f32, friction: f32, elasticity: f32) -> Self {
        Self {
            density,
            friction,
            elasticity,
            friction_weight: 1.0,
            elasticity_weight: 1.0,
        }
    }
}
