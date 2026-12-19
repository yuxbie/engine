use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Faces(pub u8);

impl Faces {
    pub const NAMES: [&'static str; 6] = [
        crate::names::Right,
        "Top",
        "Back",
        crate::names::Left,
        "Bottom",
        "Front",
    ];

    pub fn from_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Self {
        let mut bits = 0;
        for name in names {
            if let Some(index) = Self::NAMES.iter().position(|n| *n == name) {
                bits |= 1 << index;
            }
        }
        Self(bits)
    }

    pub fn contains(self, index: usize) -> bool {
        index < 6 && self.0 & (1 << index) != 0
    }

    pub fn with(mut self, index: usize, enabled: bool) -> Self {
        if index < 6 {
            if enabled {
                self.0 |= 1 << index;
            } else {
                self.0 &= !(1 << index);
            }
        }
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Axes(pub u8);

impl Axes {
    pub const NAMES: [&'static str; 3] = [crate::names::X, crate::names::Y, "Z"];

    pub fn from_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Self {
        let mut bits = 0;
        for name in names {
            if let Some(index) = Self::NAMES.iter().position(|n| *n == name) {
                bits |= 1 << index;
            }
        }
        Self(bits)
    }

    pub fn contains(self, index: usize) -> bool {
        index < 3 && self.0 & (1 << index) != 0
    }

    pub fn with(mut self, index: usize, enabled: bool) -> Self {
        if index < 3 {
            if enabled {
                self.0 |= 1 << index;
            } else {
                self.0 &= !(1 << index);
            }
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direction_sets_toggle_individual_bits() {
        let faces = Faces::from_names(["Right", "Front"]).with(0, false);
        assert!(!faces.contains(0));
        assert!(faces.contains(5));
        let axes = Axes::from_names(["X", "Z"]).with(1, true);
        assert_eq!(axes.0, 0b111);
    }
}
