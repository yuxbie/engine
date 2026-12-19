use super::{
    drag::{Start, Update},
    frame::PartXf,
    Snap,
};
use crate::session::EditorSession;
use sentez_render::{camera::Ray, pick::pick, scene::Scene};
use sentez_types::glam::Vec3;

fn radius(b: PartXf, n: Vec3) -> f32 {
    (b.rotation.transpose() * n).abs().dot(b.size) * 0.5
}
fn axes(b: PartXf) -> [Vec3; 3] {
    [b.rotation.x_axis, b.rotation.y_axis, b.rotation.z_axis]
}

// Intersect time intervals on the fifteen separating axes. Translation and size vary linearly.
fn contact(a: PartXf, end: PartXf, b: PartXf) -> f32 {
    let aa = axes(a);
    let bb = axes(b);
    let mut lo = f32::NEG_INFINITY;
    let mut hi = f32::INFINITY;
    for axis in aa
        .into_iter()
        .chain(bb)
        .chain(aa.into_iter().flat_map(|u| bb.map(move |v| u.cross(v))))
    {
        let Some(n) = axis.try_normalize() else {
            continue;
        };
        let r = radius(a, n) + radius(b, n);
        let grow = radius(end, n) - radius(a, n);
        for sign in [-1., 1.] {
            let gap = sign * n.dot(b.position - a.position) - r;
            let speed = sign * n.dot(end.position - a.position) + grow;
            if speed.abs() < 1e-6 {
                if gap >= -1e-5 {
                    return 1.;
                }
            } else if speed > 0. {
                lo = lo.max(gap / speed)
            } else {
                hi = hi.min(gap / speed)
            }
        }
        if lo >= hi {
            return 1.;
        }
    }
    if lo < -1e-5 || hi <= 0. {
        1.
    } else {
        lo.clamp(0., 1.)
    }
}
struct Target {
    xf: PartXf,
    solid: bool,
}
#[derive(Default)]
pub struct Neighbours(Vec<Target>);
impl Neighbours {
    pub fn capture(scene: &Scene, s: &EditorSession, parts: &[Start]) -> Self {
        let dm = s.dm.borrow();
        Self(
            scene
                .parts
                .iter()
                .filter(|p| !parts.iter().any(|a| a.id == p.id))
                .map(|p| Target {
                    xf: PartXf {
                        position: p.cframe.position.to_glam(),
                        rotation: p.cframe.rotation,
                        size: p.size.to_glam(),
                    },
                    solid: !matches!(
                        dm.property(p.id, sentez_types::names::CanCollide),
                        Some(sentez_types::Variant::Bool(false))
                    ),
                })
                .collect(),
        )
    }
    pub fn constrain(&self, starts: &[Start], updates: &mut [Update], threshold: f32) -> f32 {
        let mut factor = 1.;
        let mut best = threshold;
        let mut limit = f32::INFINITY;
        for (start, u) in starts.iter().zip(updates.iter()) {
            let a = start.xf;
            let end = PartXf {
                position: u.position,
                rotation: u.rotation,
                size: u.size,
            };
            for target in &self.0 {
                let b = target.xf;
                if target.solid {
                    let t = contact(a, end, b);
                    if t < 1. {
                        limit = limit.min(t)
                    }
                }
                for n in axes(b) {
                    if axes(b).iter().any(|&v| {
                        v != n
                            && (b.position - end.position).dot(v).abs()
                                > radius(b, v) + radius(end, v) + threshold
                    }) {
                        continue;
                    }
                    for sign in [-1., 1.] {
                        let travel = (end.position - a.position).dot(n)
                            + sign * (radius(end, n) - radius(a, n));
                        if travel.abs() < 1e-5 {
                            continue;
                        }
                        let gap = (b.position - end.position).dot(n)
                            - sign * (radius(b, n) + radius(end, n));
                        let t = 1. + gap / travel;
                        if gap.abs() < best && (0.0..=1.5).contains(&t) {
                            best = gap.abs();
                            factor = t;
                        }
                    }
                }
            }
        }
        if factor > 1. {
            for (a, u) in starts.iter().zip(updates.iter()) {
                let end = PartXf {
                    position: a.xf.position.lerp(u.position, factor),
                    size: a.xf.size.lerp(u.size, factor),
                    rotation: u.rotation,
                };
                if end.size.min_element() <= 0. {
                    limit = limit.min(1.)
                }
                for b in &self.0 {
                    if b.solid {
                        limit = limit.min(factor * contact(a.xf, end, b.xf))
                    }
                }
            }
        }
        factor = factor.min(limit);
        for (a, u) in starts.iter().zip(updates) {
            u.position = a.xf.position.lerp(u.position, factor);
            u.size = a.xf.size.lerp(u.size, factor)
        }
        factor
    }
}

pub struct FreeDrag {
    starts: Vec<Start>,
    grab: Vec3,
    plane: (Vec3, Vec3),
    targets: Scene,
}
impl FreeDrag {
    pub fn new(starts: Vec<Start>, grab: Vec3, scene: &Scene) -> Self {
        let mut targets = scene.clone();
        targets
            .parts
            .retain(|p| !starts.iter().any(|a| a.id == p.id));
        Self {
            starts,
            grab,
            plane: (grab, Vec3::Y),
            targets,
        }
    }
    pub fn update(
        &mut self,
        ray: Ray,
        snap: &Snap,
        shift: bool,
        near: &Neighbours,
        tolerance: f32,
    ) -> Option<Vec<Update>> {
        let mut surface = false;
        if let Some((id, t)) = pick(&self.targets, ray) {
            let b = self.targets.parts.iter().find(|b| b.id == id)?;
            let p = ray.origin + ray.dir * t;
            let local = b.cframe.rotation.transpose() * (p - b.cframe.position.to_glam())
                / b.size.to_glam();
            let i = (0..3).max_by(|&i, &j| local[i].abs().total_cmp(&local[j].abs()))?;
            self.plane = (p, b.cframe.rotation.col(i) * local[i].signum());
            surface = true;
        }
        let (p, n) = self.plane;
        let depth = (p - ray.origin).dot(n) / ray.dir.dot(n);
        if !depth.is_finite() || depth <= 0. {
            return None;
        }
        let mut delta = ray.origin + ray.dir * depth - self.grab;
        if !shift {
            let u = n.any_orthonormal_vector();
            let v = n.cross(u);
            for axis in [u, v] {
                let d = axis.dot(delta);
                delta += axis * (snap.translation(d) - d)
            }
        }
        if surface || p != self.grab {
            let low = self
                .starts
                .iter()
                .map(|a| (a.xf.position + delta - p).dot(n) - radius(a.xf, n))
                .fold(f32::INFINITY, f32::min);
            delta -= n * low;
        }
        let mut out: Vec<_> = self
            .starts
            .iter()
            .map(|a| Update {
                id: a.id,
                position: a.xf.position + delta,
                rotation: a.xf.rotation,
                size: a.xf.size,
            })
            .collect();
        near.constrain(&self.starts, &mut out, if shift { 0. } else { tolerance });
        Some(out)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use sentez_types::{glam::Mat3, InstanceId};
    fn cube(x: f32) -> PartXf {
        PartXf {
            position: Vec3::X * x,
            rotation: Mat3::IDENTITY,
            size: Vec3::ONE,
        }
    }
    #[test]
    fn continuous_contact_and_sliding() {
        assert_eq!(contact(cube(0.), cube(8.), cube(3.)), 0.25);
        assert_eq!(contact(cube(0.), cube(-3.), cube(1.)), 1.);
        let mut b = cube(2.);
        b.position.y = 1.;
        assert_eq!(contact(cube(0.), cube(8.), b), 1.)
    }
    #[test]
    fn snap_and_release() {
        let id = InstanceId(1);
        let starts = [Start { id, xf: cube(0.) }];
        let near = Neighbours(vec![Target {
            xf: cube(3.),
            solid: true,
        }]);
        let mut out = [Update {
            id,
            position: Vec3::X * 1.95,
            rotation: Mat3::IDENTITY,
            size: Vec3::ONE,
        }];
        near.constrain(&starts, &mut out, 0.1);
        assert!((out[0].position.x - 2.).abs() < 1e-5);
    }
    #[test]
    fn free_preserves_grab() {
        let mut d = FreeDrag::new(
            vec![Start {
                id: InstanceId(1),
                xf: cube(1.),
            }],
            Vec3::ZERO,
            &Scene::default(),
        );
        let u = d
            .update(
                Ray {
                    origin: Vec3::new(3., 2., 0.),
                    dir: -Vec3::Y,
                },
                &Snap::default(),
                true,
                &Neighbours::default(),
                0.,
            )
            .unwrap();
        assert_eq!(u[0].position.x, 4.);
    }
}
