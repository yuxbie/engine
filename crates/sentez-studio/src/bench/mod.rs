//! `sentez-studio bench`: frame, scene-update and physics timings on synthetic places.

pub mod report;
pub mod scene;
pub mod window;

use report::{mean, p95, Row};
use sentez_dom::DataModel;
use sentez_render::gpu::{default_level, Headless};
use sentez_render::Camera;
use std::time::Instant;

pub struct Options {
    pub sizes: Vec<usize>,
    pub frames: usize,
    pub size: (u32, u32),
    pub gpu: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            sizes: vec![100, 10_000, 50_000],
            frames: 20,
            size: (1280, 720),
            gpu: true,
        }
    }
}

pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut o = Options::default();
    while let Some(arg) = args.next() {
        let mut value = |n: &str| args.next().ok_or_else(|| format!("{n} needs a value"));
        match arg.as_str() {
            "--sizes" => {
                o.sizes = value("--sizes")?
                    .split(',')
                    .map(|s| s.parse().map_err(|_| format!("invalid size {s}")))
                    .collect::<Result<_, _>>()?
            }
            "--no-gpu" => o.gpu = false,
            "--frames" => o.frames = value("--frames")?.parse().map_err(|_| "invalid --frames")?,
            other => return Err(format!("unknown bench option {other}")),
        }
    }
    Ok(o)
}

fn ms(since: Instant) -> f32 {
    since.elapsed().as_secs_f32() * 1000.0
}

fn camera_for(parts: usize, frame: usize) -> Camera {
    let extent = scene::grid_side(parts) as f32 * 6.0;
    Camera {
        eye: sentez_types::glam::Vec3::new(0.0, extent * 0.45 + 20.0, extent * 0.5 + 30.0),
        yaw: (frame as f32 * 0.02).sin() * 0.3,
        pitch: -0.5,
        ..Camera::default()
    }
}

fn physics(dm: &mut DataModel, frames: usize) -> (f32, f32) {
    let mut world = sentez_physics::PhysicsWorld::new();
    let started = Instant::now();
    world.sync(dm);
    let sync = ms(started);
    let mut steps = Vec::new();
    for _ in 0..frames.min(20) {
        let t = Instant::now();
        world.step(dm, 1.0 / 60.0);
        steps.push(ms(t));
    }
    (sync, mean(&steps))
}

pub fn measure(parts: usize, gpu: &mut Option<Headless>, o: &Options) -> Row {
    let mut dm = scene::build(parts);
    let mut row = Row {
        parts,
        ..Row::default()
    };
    let t = Instant::now();
    let mut extracted = sentez_render::extract(&dm);
    for _ in 0..4 {
        extracted = sentez_render::extract(&dm);
    }
    row.extract_ms = ms(t) / 5.0;
    row.idle_update_ms =
        crate::scene_update::idle_cost_ms(&dm, &mut crate::scene_update::SceneCache::default());
    if let Some(h) = gpu {
        let mut frames = Vec::new();
        let mut gpu_times = Vec::new();
        for f in 0..o.frames + 2 {
            let t = Instant::now();
            h.render_blocking(&extracted, &camera_for(parts, f), o.size.0, o.size.1);
            if f >= 2 {
                frames.push(ms(t));
                if let Some(g) = h.renderer.stats().gpu {
                    gpu_times.push(g.total());
                }
            }
        }
        row.frame_mean_ms = mean(&frames);
        row.frame_p95_ms = p95(&frames);
        row.gpu_ms = (!gpu_times.is_empty()).then(|| mean(&gpu_times));
        let s = h.renderer.stats();
        (row.draw_calls, row.instances, row.triangles) = (s.draw_calls, s.instances, s.triangles);
    }
    (row.physics_sync_ms, row.physics_step_ms) = physics(&mut dm, o.frames);
    row
}

pub fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let o = parse(args)?;
    let mut gpu = if o.gpu {
        Headless::new(default_level())
    } else {
        None
    };
    let adapter = match &gpu {
        Some(h) => {
            let mut text = h.report.summary();
            if let Some(w) = h.report.warning() {
                text.push_str(&format!("\nWARNING: {w}"));
            }
            text
        }
        None => "none (GPU columns skipped)".to_string(),
    };
    let rows: Vec<Row> = o.sizes.iter().map(|&n| measure(n, &mut gpu, &o)).collect();
    println!("{}", report::table(&adapter, &rows));
    Ok(())
}

#[cfg(test)]
mod profile;
