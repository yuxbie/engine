use sentez_types::glam::Vec3;

const GAMMA: f32 = 2.2;

pub fn to_linear(c: [u8; 3]) -> Vec3 {
    srgb_to_linear(Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32) / 255.0)
}

pub fn srgb_to_linear(c: Vec3) -> Vec3 {
    Vec3::new(c.x.powf(GAMMA), c.y.powf(GAMMA), c.z.powf(GAMMA))
}

pub fn linear_to_srgb8(c: Vec3) -> [u8; 3] {
    let enc = |v: f32| (v.clamp(0.0, 1.0).powf(1.0 / GAMMA) * 255.0).round() as u8;
    [enc(c.x), enc(c.y), enc(c.z)]
}
