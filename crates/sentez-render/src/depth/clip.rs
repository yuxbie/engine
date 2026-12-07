use sentez_types::glam::Vec3;

#[derive(Clone, Copy)]
pub struct Vtx {
    pub view: Vec3,
    pub world: Vec3,
    pub normal: Vec3,
}

impl Vtx {
    fn lerp(self, o: Vtx, t: f32) -> Vtx {
        Vtx {
            view: self.view.lerp(o.view, t),
            world: self.world.lerp(o.world, t),
            normal: self.normal.lerp(o.normal, t),
        }
    }
}

/// Sutherland-Hodgman clip against the near plane (camera looks down -Z).
pub fn clip_near(poly: &[Vtx], near: f32) -> Vec<Vtx> {
    let inside = |v: &Vtx| v.view.z <= -near;
    let mut out = Vec::with_capacity(poly.len() + 1);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if inside(&a) {
            out.push(a);
        }
        if inside(&a) != inside(&b) {
            out.push(a.lerp(b, (-near - a.view.z) / (b.view.z - a.view.z)));
        }
    }
    out
}
