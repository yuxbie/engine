use crate::config;

/// Where the gizmo sits and how it is oriented for the current selection.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pivot {
    /// Axes of the primary part, origin at its centre.
    Local,
    /// World axes, origin at the centre of the selection bounds.
    World,
    /// World axes, origin at the primary part's position.
    Selection,
}

impl Pivot {
    pub const ALL: [Pivot; 3] = [Pivot::Local, Pivot::World, Pivot::Selection];

    pub fn label(self) -> &'static str {
        match self {
            Pivot::Local => "Local",
            Pivot::World => "World",
            Pivot::Selection => sentez_types::names::Selection,
        }
    }

    pub fn parse(text: &str) -> Pivot {
        Self::ALL
            .into_iter()
            .find(|p| p.label().eq_ignore_ascii_case(text))
            .unwrap_or(Pivot::Local)
    }
}

/// Move / rotate / scale increments and whether they are applied.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snap {
    pub move_on: bool,
    pub rotate_on: bool,
    pub move_step: f32,
    pub rotate_step: f32,
    pub scale_step: f32,
}

impl Default for Snap {
    fn default() -> Self {
        let d = &config::gizmo().defaults;
        Self {
            move_on: d.snap_enabled,
            rotate_on: d.snap_enabled,
            move_step: d.move_step,
            rotate_step: d.rotate_step,
            scale_step: d.scale_step,
        }
    }
}

impl Snap {
    pub fn round(value: f32, step: f32) -> f32 {
        if step > 0.0 {
            (value / step).round() * step
        } else {
            value
        }
    }

    pub fn translation(&self, d: f32) -> f32 {
        if self.move_on {
            Self::round(d, self.move_step)
        } else {
            d
        }
    }

    pub fn scaling(&self, d: f32) -> f32 {
        if self.move_on {
            Self::round(d, self.scale_step)
        } else {
            d
        }
    }

    pub fn rotation(&self, degrees: f32) -> f32 {
        if self.rotate_on {
            Self::round(degrees, self.rotate_step)
        } else {
            degrees
        }
    }
}

/// Which transform tool is active.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Select,
    Move,
    Scale,
    Rotate,
    Transform,
}

impl Tool {
    pub fn from_action(id: &str) -> Option<Tool> {
        Some(match id.strip_prefix("tool.")? {
            "select" => Tool::Select,
            "move" => Tool::Move,
            "scale" => Tool::Scale,
            "rotate" => Tool::Rotate,
            "transform" => Tool::Transform,
            _ => return None,
        })
    }

    /// Tools whose handles are drawn for this active tool.
    pub fn handle_tools(self) -> &'static [Tool] {
        match self {
            Tool::Select => &[],
            Tool::Move => &[Tool::Move],
            Tool::Scale => &[Tool::Scale],
            Tool::Rotate => &[Tool::Rotate],
            Tool::Transform => &[Tool::Move, Tool::Scale, Tool::Rotate],
        }
    }

    pub fn undo_label(self) -> &'static str {
        match self {
            Tool::Move => "Move",
            Tool::Scale => "Resize",
            Tool::Rotate => sentez_types::names::Rotate,
            Tool::Select | Tool::Transform => "Edit",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapping_rounds_only_when_enabled() {
        let mut s = Snap {
            move_on: false,
            rotate_on: false,
            move_step: 1.0,
            rotate_step: 45.0,
            scale_step: 0.5,
        };
        assert_eq!(s.translation(1.3), 1.3);
        s.move_on = true;
        s.rotate_on = true;
        assert_eq!(s.translation(1.3), 1.0);
        assert_eq!(s.scaling(1.3), 1.5);
        assert_eq!(s.rotation(50.0), 45.0);
    }

    #[test]
    fn pivot_names_round_trip() {
        for p in Pivot::ALL {
            assert_eq!(Pivot::parse(p.label()), p);
        }
        assert_eq!(Pivot::parse("nonsense"), Pivot::Local);
    }
}
