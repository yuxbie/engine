//! Markdown table for benchmark results.

#[derive(Clone, Debug, Default)]
pub struct Row {
    pub parts: usize,
    pub extract_ms: f32,
    pub idle_update_ms: f32,
    pub frame_mean_ms: f32,
    pub frame_p95_ms: f32,
    pub gpu_ms: Option<f32>,
    pub draw_calls: u32,
    pub instances: u32,
    pub triangles: u64,
    pub physics_sync_ms: f32,
    pub physics_step_ms: f32,
}

pub fn table(adapter: &str, rows: &[Row]) -> String {
    let mut out = format!("Adapter: {adapter}\n\n");
    out.push_str(
        "| Parts | Extract | Idle update | Frame mean | Frame p95 | GPU | Draws | Instances | Triangles | Physics sync | Physics step |\n",
    );
    out.push_str("|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|\n");
    for r in rows {
        let gpu = r.gpu_ms.map_or("n/a".to_string(), |g| format!("{g:.2} ms"));
        out.push_str(&format!(
            "| {} | {:.2} ms | {:.3} ms | {:.2} ms | {:.2} ms | {} | {} | {} | {} | {:.2} ms | {:.2} ms |\n",
            r.parts,
            r.extract_ms,
            r.idle_update_ms,
            r.frame_mean_ms,
            r.frame_p95_ms,
            gpu,
            r.draw_calls,
            r.instances,
            r.triangles,
            r.physics_sync_ms,
            r.physics_step_ms
        ));
    }
    out
}

pub fn mean(values: &[f32]) -> f32 {
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f32>() / values.len() as f32
    }
}

pub fn p95(values: &[f32]) -> f32 {
    let mut v = values.to_vec();
    v.sort_by(f32::total_cmp);
    v.get(((v.len() as f32 * 0.95).ceil() as usize).saturating_sub(1))
        .copied()
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_has_a_header_and_one_line_per_row() {
        let t = table("x", &[Row::default(), Row::default()]);
        assert_eq!(t.lines().filter(|l| l.starts_with('|')).count(), 4);
    }

    #[test]
    fn percentile_picks_the_tail() {
        let v: Vec<f32> = (1..=100).map(|n| n as f32).collect();
        assert_eq!(p95(&v), 95.0);
        assert_eq!(mean(&[1.0, 3.0]), 2.0);
    }
}
