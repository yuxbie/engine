use serde::Deserialize;

#[derive(Deserialize)]
pub struct GizmoColors {
    pub axis_x: [u8; 3],
    pub axis_y: [u8; 3],
    pub axis_z: [u8; 3],
    pub hover: [u8; 3],
    pub guide: [u8; 3],
    pub pivot_ring: [u8; 3],
    pub pivot_dot: [u8; 3],
    pub readout_fill: [u8; 3],
    pub readout_stroke: [u8; 3],
    pub readout_text: [u8; 3],
}

#[derive(Deserialize)]
pub struct MoveStyle {
    pub arrow_px: f32,
    pub gap_px: f32,
    pub line_width: f32,
    pub head_length: f32,
    pub head_half_width: f32,
}

#[derive(Deserialize)]
pub struct ScaleStyle {
    pub handle_px: f32,
    pub gap_px: f32,
    pub line_width: f32,
    pub ball_radius: f32,
    pub ball_hit_slack: f32,
    pub min_size: f32,
}

#[derive(Deserialize)]
pub struct RotateStyle {
    pub ring_px: f32,
    pub segments: usize,
    pub width: f32,
    pub width_hover: f32,
}

#[derive(Deserialize)]
pub struct HitStyle {
    pub distance_px: f32,
}

#[derive(Deserialize)]
pub struct PivotStyle {
    pub ring_radius: f32,
    pub dot_radius: f32,
}

#[derive(Deserialize)]
pub struct ReadoutStyle {
    pub font_px: f32,
    pub offset: [f32; 2],
    pub padding: [f32; 2],
    pub rounding: f32,
}

#[derive(Deserialize)]
pub struct GizmoDefaults {
    pub move_step: f32,
    pub rotate_step: f32,
    pub scale_step: f32,
    pub snap_enabled: bool,
    pub pivot: String,
}

#[derive(Deserialize)]
pub struct GizmoConfig {
    pub colors: GizmoColors,
    #[serde(rename = "move")]
    pub move_tool: MoveStyle,
    pub scale: ScaleStyle,
    pub rotate: RotateStyle,
    pub hit: HitStyle,
    pub pivot: PivotStyle,
    pub readout: ReadoutStyle,
    pub defaults: GizmoDefaults,
}

embedded_toml!(gizmo, GizmoConfig, "../../../../data/config/gizmo.toml");

impl GizmoColors {
    pub fn axis(&self, axis: usize) -> [u8; 3] {
        [self.axis_x, self.axis_y, self.axis_z][axis]
    }
}
