use super::*;
use crate::scene::{DrawPart, Shape};
use sentez_types::{CFrame, Color3, InstanceId, Vector3};

fn block(id: u64, pos: [f32; 3], size: [f32; 3], color: [f32; 3]) -> DrawPart {
    DrawPart {
        id: InstanceId(id),
        cframe: CFrame::from_position(Vector3::new(pos[0], pos[1], pos[2])),
        size: Vector3::new(size[0], size[1], size[2]),
        color: Color3::new(color[0], color[1], color[2]),
        transparency: 0.0,
        shape: Shape::Block,
        material: "Plastic".to_string(),
        reflectance: 0.0,
    }
}

fn scene(parts: Vec<DrawPart>, light_dir: Vec3) -> Scene {
    Scene {
        parts,
        global_shadows: true,
        light_dir: light_dir.normalize(),
        daylight: 1.0,
        sky: None,
        sky_settings: Default::default(),
    }
}

fn draft() -> Quality {
    Quality {
        ssaa: 1,
        shadows: true,
    }
}

fn pixel(img: &Image, x: usize, y: usize) -> [u8; 3] {
    let i = (y * img.width + x) * 4;
    [img.rgba[i], img.rgba[i + 1], img.rgba[i + 2]]
}

fn luma(p: [u8; 3]) -> f32 {
    p[0] as f32 * 0.3 + p[1] as f32 * 0.6 + p[2] as f32 * 0.1
}

#[test]
fn depth_buffer_makes_draw_order_irrelevant() {
    let near = block(1, [0.0, 0.0, -8.0], [4.0, 4.0, 4.0], [1.0, 0.0, 0.0]);
    let wall = block(2, [0.0, 0.0, -30.0], [60.0, 60.0, 2.0], [0.0, 0.0, 1.0]);
    let camera = Camera {
        eye: Vec3::ZERO,
        yaw: 0.0,
        pitch: 0.0,
        ..Camera::default()
    };
    let sun = Vec3::new(0.3, -1.0, 0.2);
    let a = render(
        &scene(vec![near.clone(), wall.clone()], sun),
        &camera,
        160,
        100,
        draft(),
    );
    let b = render(&scene(vec![wall, near], sun), &camera, 160, 100, draft());
    assert_eq!(a.rgba, b.rgba);
    let centre = pixel(&a, 80, 50);
    assert!(
        centre[0] > centre[2],
        "near red block must hide the blue wall: {centre:?}"
    );
    let corner = pixel(&a, 5, 5);
    assert!(
        corner[2] > corner[0],
        "blue wall visible around the block: {corner:?}"
    );
}

#[test]
fn a_block_casts_a_shadow_on_the_ground() {
    let ground = block(1, [0.0, -1.0, 0.0], [200.0, 2.0, 200.0], [0.6, 0.6, 0.6]);
    let occluder = block(2, [0.0, 8.0, 0.0], [4.0, 1.0, 4.0], [0.9, 0.2, 0.2]);
    let camera = Camera {
        eye: Vec3::new(0.0, 25.0, 35.0),
        yaw: 0.0,
        pitch: -0.62,
        ..Camera::default()
    };
    let (w, h) = (320, 200);
    let img = render(
        &scene(vec![ground, occluder], Vec3::new(0.0, -1.0, 0.0)),
        &camera,
        w,
        h,
        draft(),
    );
    let size = Vec2::new(w as f32, h as f32);
    let at = |p: Vec3| {
        let s = camera
            .world_to_screen(p, size)
            .expect("point is in front of the camera");
        pixel(&img, s.x as usize, s.y as usize)
    };
    let shadowed = luma(at(Vec3::ZERO));
    let lit = luma(at(Vec3::new(14.0, 0.0, 6.0)));
    assert!(
        shadowed < lit * 0.7,
        "shadow {shadowed} should be darker than lit ground {lit}"
    );
}

#[test]
fn empty_scene_shows_a_sky_gradient() {
    let camera = Camera {
        eye: Vec3::ZERO,
        yaw: 0.0,
        pitch: 0.4,
        ..Camera::default()
    };
    let img = render(
        &scene(vec![], Vec3::new(0.3, -1.0, 0.2)),
        &camera,
        64,
        64,
        draft(),
    );
    let (top, bottom) = (pixel(&img, 32, 1), pixel(&img, 32, 62));
    assert_ne!(top, bottom);
    assert!(top[2] > top[0], "zenith is blue: {top:?}");
}

#[test]
fn camera_inside_geometry_does_not_break_the_near_clip() {
    let big = block(1, [0.0, 0.0, 0.0], [100.0, 100.0, 100.0], [0.5, 0.5, 0.5]);
    let camera = Camera {
        eye: Vec3::ZERO,
        yaw: 0.3,
        pitch: 0.1,
        ..Camera::default()
    };
    let img = render(
        &scene(vec![big], Vec3::new(0.1, -1.0, 0.1)),
        &camera,
        48,
        32,
        draft(),
    );
    assert_eq!((img.width, img.height), (48, 32));
}

#[test]
fn supersampling_keeps_the_requested_size() {
    let camera = Camera::default();
    let img = render(
        &scene(vec![], Vec3::new(0.0, -1.0, 0.0)),
        &camera,
        50,
        30,
        Quality {
            ssaa: 2,
            shadows: false,
        },
    );
    assert_eq!(
        (img.width, img.height, img.rgba.len()),
        (50, 30, 50 * 30 * 4)
    );
}
