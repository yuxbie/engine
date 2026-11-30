use crate::vector::Vector2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UDim {
    pub scale: f32,
    pub offset: i32,
}

impl UDim {
    pub const fn new(scale: f32, offset: i32) -> Self {
        Self { scale, offset }
    }
    pub fn resolve(self, parent_px: f32) -> f32 {
        self.scale * parent_px + self.offset as f32
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UDim2 {
    pub x: UDim,
    pub y: UDim,
}

impl UDim2 {
    pub const fn new(xs: f32, xo: i32, ys: f32, yo: i32) -> Self {
        Self {
            x: UDim::new(xs, xo),
            y: UDim::new(ys, yo),
        }
    }
    pub fn resolve(self, parent: Vector2) -> Vector2 {
        Vector2::new(self.x.resolve(parent.x), self.y.resolve(parent.y))
    }
}
