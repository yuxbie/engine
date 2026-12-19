//! Renders scenes on the GPU (a software Vulkan/GL adapter is enough), compares them with the CPU
//! reference backend and, with `SENTEZ_SHOTS_DIR` set, writes PNGs for inspection.
//! Skipped when no adapter exists, unless `SENTEZ_REQUIRE_GPU=1`.

use sentez_render::camera::Camera;
use sentez_render::depth::{render as cpu_render, Image, Quality};
use sentez_render::gpu::{level, Headless};
use sentez_render::scene::{DrawPart, Scene, Shape};
use sentez_types::glam::Vec3;
use sentez_types::{CFrame, Color3, InstanceId, Vector3};

const W: u32 = 480;
const H: u32 = 300;

fn headless(level_name: &str) -> Option<Headless> {
    let h = Headless::new(level(level_name).unwrap());
    if h.is_none() {
        assert!(
            std::env::var("SENTEZ_REQUIRE_GPU").is_err(),
            "no GPU adapter but SENTEZ_REQUIRE_GPU is set"
        );
        eprintln!("skipped: no wgpu adapter");
    }
    h
}

struct Builder(Vec<DrawPart>);

impl Builder {
    fn part(
        &mut self,
        shape: Shape,
        pos: [f32; 3],
        size: [f32; 3],
        color: [f32; 3],
        material: &str,
        transparency: f32,
    ) -> &mut Self {
        self.0.push(DrawPart {
            id: InstanceId(self.0.len() as u64 + 1),
            cframe: CFrame::from_position(Vector3::new(pos[0], pos[1], pos[2])),
            size: Vector3::new(size[0], size[1], size[2]),
            color: Color3::new(color[0], color[1], color[2]),
            transparency,
            shape,
            material: material.to_string(),
            reflectance: 0.0,
        });
        self
    }
    fn ground(&mut self, material: &str) -> &mut Self {
        self.part(
            Shape::Block,
            [0.0, -0.5, 0.0],
            [300.0, 1.0, 300.0],
            [0.55, 0.62, 0.45],
            material,
            0.0,
        )
    }
    fn scene(&self) -> Scene {
        Scene {
            parts: self.0.clone(),
            global_shadows: true,
            light_dir: -Vec3::new(0.45, 0.8, 0.35).normalize(),
            daylight: 1.0,
            sky: None,
            sky_settings: Default::default(),
        }
    }
}

fn camera() -> Camera {
    Camera {
        eye: Vec3::new(0.0, 7.0, 16.0),
        yaw: 0.0,
        pitch: -0.28,
        ..Camera::default()
    }
}

fn px(img: &Image, x: usize, y: usize) -> [u8; 3] {
    let i = (y * img.width + x) * 4;
    [img.rgba[i], img.rgba[i + 1], img.rgba[i + 2]]
}

fn luma(c: [u8; 3]) -> f32 {
    0.2126 * c[0] as f32 + 0.7152 * c[1] as f32 + 0.0722 * c[2] as f32
}

fn save(name: &str, gpu: &Image, cpu: Option<&Image>) {
    let Ok(dir) = std::env::var("SENTEZ_SHOTS_DIR") else {
        return;
    };
    std::fs::create_dir_all(&dir).unwrap();
    let write = |path: String, img: &Image| {
        let file = std::fs::File::create(path).unwrap();
        let mut enc = png::Encoder::new(file, img.width as u32, img.height as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()
            .unwrap()
            .write_image_data(&img.rgba)
            .unwrap();
    };
    write(format!("{dir}/gpu-{name}.png"), gpu);
    if let Some(c) = cpu {
        write(format!("{dir}/cpu-{name}.png"), c);
    }
}

fn correlation(a: &Image, b: &Image) -> f32 {
    let block = 8;
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for by in (0..a.height - block).step_by(block) {
        for bx in (0..a.width - block).step_by(block) {
            let mean = |img: &Image| {
                let mut s = 0.0;
                for y in 0..block {
                    for x in 0..block {
                        s += luma(px(img, bx + x, by + y));
                    }
                }
                s / (block * block) as f32
            };
            xs.push(mean(a));
            ys.push(mean(b));
        }
    }
    let n = xs.len() as f32;
    let (mx, my) = (xs.iter().sum::<f32>() / n, ys.iter().sum::<f32>() / n);
    let cov: f32 = xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum();
    let vx: f32 = xs.iter().map(|x| (x - mx).powi(2)).sum();
    let vy: f32 = ys.iter().map(|y| (y - my).powi(2)).sum();
    cov / (vx.sqrt() * vy.sqrt()).max(1e-6)
}

fn pbr_scene() -> Scene {
    let mut b = Builder(Vec::new());
    b.ground("Grass");
    let mats = [
        "Brick",
        "Metal",
        "Marble",
        "Wood",
        "Concrete",
        "DiamondPlate",
        "Granite",
        "Fabric",
    ];
    for (i, m) in mats.iter().enumerate() {
        let x = -14.0 + i as f32 * 4.0;
        let shape = if i % 2 == 0 {
            Shape::Block
        } else {
            Shape::Ball
        };
        b.part(
            shape,
            [x, 1.6, -6.0],
            [3.2, 3.2, 3.2],
            [0.75, 0.72, 0.7],
            m,
            0.0,
        );
    }
    b.part(
        Shape::Cylinder,
        [-6.0, 1.0, -1.0],
        [4.0, 2.0, 2.0],
        [0.7, 0.2, 0.2],
        "SmoothPlastic",
        0.0,
    );
    b.part(
        Shape::Wedge,
        [0.0, 1.0, -1.0],
        [3.0, 2.0, 3.0],
        [0.2, 0.4, 0.8],
        "Plastic",
        0.0,
    );
    b.scene()
}

#[test]
fn pbr_materials_depth_and_sky_match_the_cpu_reference_structure() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let scene = pbr_scene();
    let img = gpu.render_image(&scene, &camera(), W, H);
    let cpu = cpu_render(&scene, &camera(), W as usize, H as usize, Quality::full());
    save("pbr", &img, Some(&cpu));
    let c = correlation(&img, &cpu);
    assert!(
        c > 0.7,
        "luminance structure differs from the CPU reference: r = {c}"
    );
    let sky = px(&img, 4, 4);
    assert!(
        sky[2] > sky[0],
        "sky should be blue-ish at the top: {sky:?}"
    );
    let unique: std::collections::HashSet<[u8; 3]> =
        (0..H as usize).map(|y| px(&img, 60, y)).collect();
    assert!(
        unique.len() > 40,
        "textured surfaces should vary: {}",
        unique.len()
    );
}

#[test]
fn sun_shadow_darkens_the_ground_behind_a_tall_block() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let mut b = Builder(Vec::new());
    b.ground("Concrete");
    b.part(
        Shape::Block,
        [0.0, 4.0, -4.0],
        [3.0, 8.0, 3.0],
        [0.8, 0.8, 0.8],
        "SmoothPlastic",
        0.0,
    );
    let scene = b.scene();
    let cam = Camera {
        eye: Vec3::new(0.0, 24.0, 18.0),
        yaw: 0.0,
        pitch: -0.9,
        ..Camera::default()
    };
    let img = gpu.render_image(&scene, &cam, W, H);
    save(
        "shadow",
        &img,
        Some(&cpu_render(
            &scene,
            &cam,
            W as usize,
            H as usize,
            Quality::full(),
        )),
    );
    let to_sun = -scene.light_dir;
    let offset = Vec3::new(to_sun.x, 0.0, to_sun.z) * (8.0 / to_sun.y) * 0.5;
    let shadow_world = Vec3::new(0.0, 0.0, -4.0) - offset;
    let lit_world = Vec3::new(14.0, 0.0, 6.0);
    let screen = |p: Vec3| {
        let s = cam
            .world_to_screen(p, sentez_types::glam::Vec2::new(W as f32, H as f32))
            .unwrap();
        (s.x as usize, s.y as usize)
    };
    let (sx, sy) = screen(shadow_world);
    let (lx, ly) = screen(lit_world);
    let (shadowed, lit) = (luma(px(&img, sx, sy)), luma(px(&img, lx, ly)));
    assert!(shadowed < lit * 0.75, "shadow {shadowed} vs lit {lit}");
}

#[test]
fn transparency_glass_and_neon_blend_over_the_scene() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let mut b = Builder(Vec::new());
    b.ground("Concrete");
    b.part(
        Shape::Block,
        [-6.0, 2.0, -6.0],
        [4.0, 4.0, 4.0],
        [0.1, 0.2, 0.9],
        "SmoothPlastic",
        0.0,
    );
    b.part(
        Shape::Block,
        [-6.0, 2.0, -3.0],
        [3.0, 3.0, 0.5],
        [1.0, 0.1, 0.1],
        "Plastic",
        0.5,
    );
    b.part(
        Shape::Block,
        [0.0, 2.0, -6.0],
        [4.0, 4.0, 4.0],
        [0.1, 0.2, 0.9],
        "SmoothPlastic",
        0.0,
    );
    b.part(
        Shape::Block,
        [0.0, 2.0, -3.0],
        [3.0, 3.0, 0.4],
        [0.8, 0.95, 1.0],
        "Glass",
        0.4,
    );
    b.part(
        Shape::Block,
        [6.0, 2.0, -6.0],
        [3.0, 3.0, 3.0],
        [0.1, 1.0, 0.2],
        "Neon",
        0.0,
    );
    b.part(
        Shape::Ball,
        [10.0, 2.0, -6.0],
        [3.0, 3.0, 3.0],
        [1.0, 0.2, 0.9],
        "ForceField",
        0.3,
    );
    let scene = b.scene();
    let img = gpu.render_image(&scene, &camera(), W, H);
    save(
        "transparency",
        &img,
        Some(&cpu_render(
            &scene,
            &camera(),
            W as usize,
            H as usize,
            Quality::full(),
        )),
    );
    let size = sentez_types::glam::Vec2::new(W as f32, H as f32);
    let at = |p: Vec3| {
        let s = camera().world_to_screen(p, size).unwrap();
        px(&img, s.x as usize, s.y as usize)
    };
    let behind_red = at(Vec3::new(-6.0, 2.0, -3.0));
    let plain_blue = at(Vec3::new(0.0, 2.0, -3.8));
    assert!(
        behind_red[0] > plain_blue[0] + 40,
        "red tint over blue: {behind_red:?} vs {plain_blue:?}"
    );
    assert!(
        behind_red[2] > 60,
        "blue must still show through: {behind_red:?}"
    );
    let neon = at(Vec3::new(6.0, 2.0, -4.6));
    assert!(
        neon[1] > 200 && neon[1] as i32 > neon[0] as i32 + 40,
        "neon is bright green: {neon:?}"
    );
}

#[test]
fn msaa_smooths_geometry_edges() {
    let (Some(mut high), Some(mut low)) = (headless("High"), headless("Low")) else {
        return;
    };
    if high.renderer.samples() == 1 {
        eprintln!("skipped: adapter has no MSAA");
        return;
    }
    let mut b = Builder(Vec::new());
    b.part(
        Shape::Block,
        [0.0, 0.0, -6.0],
        [6.0, 0.4, 6.0],
        [1.0, 1.0, 1.0],
        "SmoothPlastic",
        0.0,
    );
    let scene = b.scene();
    let cam = Camera {
        eye: Vec3::new(0.0, 3.0, 4.0),
        yaw: 0.0,
        pitch: -0.3,
        ..Camera::default()
    };
    let (a, bimg) = (
        high.render_image(&scene, &cam, W, H),
        low.render_image(&scene, &cam, W, H),
    );
    save("msaa-4x", &a, None);
    save("msaa-off", &bimg, None);
    let levels = |img: &Image| {
        let mut set = std::collections::BTreeSet::new();
        for y in 0..H as usize {
            for x in 0..W as usize {
                set.insert(px(img, x, y)[0] / 4);
            }
        }
        set.len()
    };
    assert!(
        levels(&a) > levels(&bimg),
        "{} vs {}",
        levels(&a),
        levels(&bimg)
    );
}

#[test]
fn night_scene_is_darker_and_has_no_shadow_pass_artifacts() {
    let Some(mut gpu) = headless("Medium") else {
        return;
    };
    let mut scene = pbr_scene();
    let day = gpu.render_image(&scene, &camera(), W, H);
    scene.daylight = 0.0;
    scene.light_dir = Vec3::Y;
    let night = gpu.render_image(&scene, &camera(), W, H);
    save("night", &night, None);
    let mean = |img: &Image| {
        img.rgba
            .chunks(4)
            .map(|p| luma([p[0], p[1], p[2]]))
            .sum::<f32>()
            / (W * H) as f32
    };
    assert!(mean(&night) < mean(&day) * 0.5);
}

#[test]
fn resizing_and_changing_quality_keep_rendering() {
    let Some(mut gpu) = headless("Low") else {
        return;
    };
    let scene = pbr_scene();
    let a = gpu.render_image(&scene, &camera(), 320, 200);
    assert_eq!((a.width, a.height), (320, 200));
    gpu.renderer.set_quality(level("Ultra").unwrap());
    let b = gpu.render_image(&scene, &camera(), 333, 211);
    assert_eq!((b.width, b.height), (333, 211));
    assert!(b.rgba.chunks(4).any(|p| p[0] != p[1]));
}

#[test]
fn brick_normal_relief_faces_top_light() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let mut b = Builder(Vec::new());
    // Flat wall facing +Z with Brick material, lit strongly from above (+Y).
    b.part(
        Shape::Block,
        [0.0, 0.0, 0.0],
        [6.0, 6.0, 1.0],
        [0.85, 0.85, 0.85],
        "Brick",
        0.0,
    );
    let scene = Scene {
        parts: b.0,
        global_shadows: true,
        light_dir: -Vec3::new(0.0, 0.95, 0.31).normalize(),
        daylight: 1.0,
        sky: None,
        sky_settings: Default::default(),
    };
    let cam = Camera {
        eye: Vec3::new(0.0, 0.0, 5.5),
        yaw: 0.0,
        pitch: 0.0,
        ..Camera::default()
    };
    let img = gpu.render_image(&scene, &cam, W, H);
    save("brick-normal", &img, None);
    // Brick has 8 rows per tile (tile_studs = 6.0): mortar seams sit at world_y = 0.0, +/-0.75, +/-1.5, ...
    // Under overhead light, just below a mortar seam (top bevel of the brick below) must be brighter
    // than just above the mortar seam (bottom bevel of the brick above).
    let size = sentez_types::glam::Vec2::new(W as f32, H as f32);
    let mut top_bevel_sum = 0.0f32;
    let mut bot_bevel_sum = 0.0f32;
    for k in -2i32..=2 {
        let seam_y = k as f32 * 0.75;
        let seam_px = cam
            .world_to_screen(Vec3::new(0.0, seam_y, 0.5), size)
            .unwrap();
        let sy = seam_px.y.round() as usize;
        let sx = seam_px.x.round() as usize;
        // Top bevel of lower brick is +2..+3 px below seam; bottom bevel of upper brick is -3..-2 px above seam.
        top_bevel_sum += luma(px(&img, sx, sy + 2)) + luma(px(&img, sx, sy + 3));
        bot_bevel_sum += luma(px(&img, sx, sy - 2)) + luma(px(&img, sx, sy - 3));
    }
    assert!(
        top_bevel_sum > bot_bevel_sum + 30.0,
        "OpenGL Y+ normal check failed (inverted relief): top_bevel={top_bevel_sum} <= bot_bevel={bot_bevel_sum}"
    );
}

#[test]
fn all_materials_color_grid_renders_clean_tints() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let mut names: Vec<&str> = sentez_render::gpu::texture_pack::embedded_names().collect();
    names.sort();
    assert_eq!(names.len(), 38);

    let colors: [(&str, [f32; 3]); 5] = [
        ("red", [0.90, 0.12, 0.12]),
        ("blue", [0.12, 0.35, 0.92]),
        ("yellow", [0.95, 0.85, 0.12]),
        ("white", [0.95, 0.95, 0.95]),
        ("black", [0.06, 0.06, 0.06]),
    ];

    let mut b = Builder(Vec::new());
    let mut targets: Vec<(&str, &str, Vec3)> = Vec::new();
    // Arrange 38 materials x 5 colors as 2 side-by-side groups of 19 rows x 5 cols facing +Z.
    for (idx, mat) in names.iter().enumerate() {
        let group = idx / 19;
        let row = idx % 19;
        let y = 18.0 - row as f32 * 2.0;
        for (col, (cname, rgb)) in colors.iter().enumerate() {
            let x = -11.0 + group as f32 * 12.0 + col as f32 * 2.2;
            b.part(Shape::Block, [x, y, 0.0], [1.8, 1.6, 1.0], *rgb, mat, 0.0);
            targets.push((mat, cname, Vec3::new(x, y, 0.5)));
        }
    }
    let scene = Scene {
        parts: b.0,
        global_shadows: true,
        light_dir: -Vec3::new(0.25, 0.75, 0.60).normalize(),
        daylight: 1.0,
        sky: None,
        sky_settings: Default::default(),
    };
    let cam = Camera {
        eye: Vec3::new(0.0, 0.0, 38.0),
        yaw: 0.0,
        pitch: 0.0,
        ..Camera::default()
    };
    let (gw, gh) = (1000u32, 1200u32);
    let img = gpu.render_image(&scene, &cam, gw, gh);
    save("materials-grid", &img, None);

    let size = sentez_types::glam::Vec2::new(gw as f32, gh as f32);
    let t = sentez_render::gpu::material_table::table();
    for (mat, cname, world) in targets {
        let entry = t.entry(t.index_of(mat));
        let s = cam.world_to_screen(world, size).unwrap();
        let cx = (s.x as usize).clamp(7, gw as usize - 8);
        let cy = (s.y as usize).clamp(7, gh as usize - 8);
        let mut avg = [0u32; 3];
        for dy in -6i32..=6 {
            for dx in -6i32..=6 {
                let p = px(&img, (cx as i32 + dx) as usize, (cy as i32 + dy) as usize);
                avg[0] += p[0] as u32;
                avg[1] += p[1] as u32;
                avg[2] += p[2] as u32;
            }
        }
        let rgb = [avg[0] / 169, avg[1] / 169, avg[2] / 169];
        if entry.tint == sentez_render::gpu::material_table::TintMode::Multiply {
            match cname {
                "red" => assert!(
                    rgb[0] > rgb[1] + 40 && rgb[0] > rgb[2] + 40,
                    "{mat} red muddy: {rgb:?}"
                ),
                "blue" => assert!(
                    rgb[2] > rgb[0] + 40 && rgb[2] > rgb[1] + 20,
                    "{mat} blue muddy: {rgb:?}"
                ),
                "yellow" => assert!(
                    rgb[0] > rgb[2] + 40 && rgb[1] > rgb[2] + 40,
                    "{mat} yellow muddy: {rgb:?}"
                ),
                "white" => {
                    let spread =
                        rgb.iter().copied().max().unwrap() - rgb.iter().copied().min().unwrap();
                    let lum = luma([rgb[0] as u8, rgb[1] as u8, rgb[2] as u8]);
                    if entry.metalness >= 0.5 {
                        assert!(
                            spread < 45 && lum > 55.0,
                            "{mat} metallic white reflection check: {rgb:?}"
                        );
                    } else {
                        assert!(
                            spread < 24 && rgb[0] > 120,
                            "{mat} white should be bright neutral: {rgb:?}"
                        );
                    }
                }
                "black" => {
                    let lum = luma([rgb[0] as u8, rgb[1] as u8, rgb[2] as u8]);
                    assert!(lum < 70.0, "{mat} black too bright: {rgb:?}");
                }
                _ => {}
            }
        }
    }
}
#[test]
fn panorama_times() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let mut scene = Builder(vec![]).scene();
    let mut cam = camera();
    cam.pitch = 0.22;
    let plain = gpu.render_image(&scene, &cam, W, H);
    scene.sky = Some(Vector3::ZERO);
    assert_ne!(plain.rgba, gpu.render_image(&scene, &cam, W, H).rgba);
    let mut values = vec![];
    for (name, alt) in [("noon", 1.0_f32), ("sunset", 0.03), ("night", -1.0)] {
        scene.light_dir = -Vec3::new(0.2, alt, 0.1).normalize();
        scene.daylight = alt.max(0.0);
        let img = gpu.render_image(&scene, &cam, W, H);
        save(name, &img, None);
        values.push(luma(px(&img, 240, 80)));
    }
    assert!(values[0] > values[2]);
    assert_ne!(values[1], values[2]);
}
#[test]
fn sky_property_capture() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let k = &*sentez_render::sky::FIELDS;
    let mut dm = sentez_dom::DataModel::new(sentez_reflection::embedded());
    let l = dm.get_service(&k.service).unwrap();
    let id = dm
        .find_first_child_of_class(l, &k.class)
        .unwrap_or_else(|| {
            let id = dm.create(&k.class).unwrap();
            dm.set_parent(id, Some(l)).unwrap();
            id
        });
    let mut cam = camera();
    cam.pitch = 0.25;
    let initial = gpu.render_image(&sentez_render::extract(&dm), &cam, W, H);
    for key in &k.images[..6] {
        dm.set_property(
            id,
            key,
            sentez_types::Variant::Content("builtin://sky/clear".into()),
        )
        .unwrap();
    }
    let after = gpu.render_image(&sentez_render::extract(&dm), &cam, W, H);
    assert_ne!(
        initial.rgba, after.rgba,
        "face properties must affect output"
    );
}
#[test]
fn selection_pair() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let scene = pbr_scene();
    let cam = camera();
    let a = gpu.render_image(&scene, &cam, W, H);
    let b = gpu.selection_image(&scene, &cam, W, H, &[InstanceId(5), InstanceId(6)]);
    let c = gpu.selection_image(&scene, &cam, W, H, &[InstanceId(5), InstanceId(7)]);
    let diff = a
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(b.rgba.as_chunks::<4>().0.iter())
        .filter(|(l, r)| l != r)
        .count();
    println!("{}: {diff} changed pixels", gpu.adapter_name);
    assert!(diff > 0);
    assert!(b.rgba != c.rgba);
    save("selection-off", &a, None);
    save("selection-on", &b, None);
}
