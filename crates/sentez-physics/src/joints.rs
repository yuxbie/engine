//! Welds and constraints: reading them from the DataModel and turning them into rapier joints.

use crate::config::Config;
use crate::convert::iso;
use crate::part_state::{float_prop, ref_prop};
use rapier3d::math::Point;
use rapier3d::prelude::*;
use sentez_dom::DataModel;
use sentez_types::{CFrame, InstanceId, Variant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JointKind {
    Weld,
    WeldConstraint,
    Hinge,
    Ball,
    Prismatic,
    Cylindrical,
    Spring,
    Rope,
    Rod,
}

impl JointKind {
    fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "weld" => Self::Weld,
            "weld_constraint" => Self::WeldConstraint,
            "hinge" => Self::Hinge,
            "ball" => Self::Ball,
            "prismatic" => Self::Prismatic,
            "cylindrical" => Self::Cylindrical,
            "spring" => Self::Spring,
            "rope" => Self::Rope,
            "rod" => Self::Rod,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct JointSpec {
    pub kind: JointKind,
    pub part0: InstanceId,
    pub part1: InstanceId,
    pub frame0: CFrame,
    pub frame1: CFrame,
    pub params: Vec<f32>,
}

fn enum_name(dm: &DataModel, id: InstanceId, prop: &str) -> Option<String> {
    let v = dm.property(id, prop)?;
    let Variant::Enum(e) = v else { return None };
    dm.db()
        .enum_info(&e.enum_name)
        .and_then(|i| i.by_value(e.value))
        .map(|i| i.name.clone())
}

fn flag(dm: &DataModel, id: InstanceId, name: &str) -> bool {
    dm.property(id, name)
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

fn attachment(dm: &DataModel, id: InstanceId, prop: &str) -> Option<(InstanceId, CFrame)> {
    let att = ref_prop(dm, id, prop)?;
    let part = dm.parent(att)?;
    if !dm.is_a(part, sentez_types::names::BasePart) {
        return None;
    }
    let cf = dm.property(att, sentez_types::names::CFrame)?.as_cframe()?;
    Some((part, cf))
}

fn frame_prop(dm: &DataModel, id: InstanceId, prop: &str) -> CFrame {
    dm.property(id, prop)
        .and_then(|v| v.as_cframe())
        .unwrap_or_default()
}

fn actuator(dm: &DataModel, id: InstanceId) -> f32 {
    match enum_name(dm, id, sentez_types::names::ActuatorType).as_deref() {
        Some(sentez_types::names::Motor) => 1.0,
        Some("Servo") => 2.0,
        _ => 0.0,
    }
}

pub fn is_joint_class(dm: &DataModel, id: InstanceId, cfg: &Config) -> Option<JointKind> {
    let class = dm.class(id)?;
    JointKind::parse(cfg.joint_classes.get(class)?)
}

/// Returns `None` when the joint is disabled or incomplete.
pub fn read_spec(dm: &DataModel, id: InstanceId, kind: JointKind) -> Option<JointSpec> {
    if dm
        .property(id, sentez_types::names::Enabled)
        .and_then(|v| v.as_bool())
        == Some(false)
    {
        return None;
    }
    let f = |name: &str, d: f32| float_prop(dm, id, name, d);
    let rad = |name: &str, d: f32| float_prop(dm, id, name, d).to_radians();
    let (part0, part1, frame0, frame1, params) = match kind {
        JointKind::Weld | JointKind::WeldConstraint => {
            let p0 = ref_prop(dm, id, sentez_types::names::Part0)?;
            let p1 = ref_prop(dm, id, sentez_types::names::Part1)?;
            let (c0, c1) = if kind == JointKind::Weld {
                (
                    frame_prop(dm, id, sentez_types::names::C0),
                    frame_prop(dm, id, sentez_types::names::C1),
                )
            } else {
                (CFrame::IDENTITY, CFrame::IDENTITY)
            };
            (p0, p1, c0, c1, vec![])
        }
        _ => {
            let (p0, c0) = attachment(dm, id, sentez_types::names::Attachment0)?;
            let (p1, c1) = attachment(dm, id, sentez_types::names::Attachment1)?;
            let params = match kind {
                JointKind::Hinge => vec![
                    flag(dm, id, sentez_types::names::LimitsEnabled) as u8 as f32,
                    rad(sentez_types::names::LowerAngle, -45.0),
                    rad(sentez_types::names::UpperAngle, 45.0),
                    actuator(dm, id),
                    f(sentez_types::names::AngularVelocity, 0.0),
                    f(sentez_types::names::MotorMaxTorque, 0.0),
                    rad(sentez_types::names::TargetAngle, 0.0),
                    f(sentez_types::names::ServoMaxTorque, 0.0),
                    f(sentez_types::names::AngularResponsiveness, 45.0),
                ],
                JointKind::Ball => vec![
                    flag(dm, id, sentez_types::names::TwistLimitsEnabled) as u8 as f32,
                    rad(sentez_types::names::TwistLowerAngle, -45.0),
                    rad(sentez_types::names::TwistUpperAngle, 45.0),
                ],
                JointKind::Prismatic | JointKind::Cylindrical => vec![
                    flag(dm, id, sentez_types::names::LimitsEnabled) as u8 as f32,
                    f(sentez_types::names::LowerLimit, 0.0),
                    f(sentez_types::names::UpperLimit, 5.0),
                    actuator(dm, id),
                    f(sentez_types::names::Velocity, 0.0),
                    f(sentez_types::names::MotorMaxForce, 0.0),
                    f(sentez_types::names::TargetPosition, 0.0),
                    f(sentez_types::names::ServoMaxForce, 0.0),
                ],
                JointKind::Spring => vec![
                    f(sentez_types::names::FreeLength, 1.0),
                    f(sentez_types::names::Stiffness, 0.0),
                    f(sentez_types::names::Damping, 0.0),
                    flag(dm, id, sentez_types::names::LimitsEnabled) as u8 as f32,
                    f(sentez_types::names::MinLength, 0.0),
                    f(sentez_types::names::MaxLength, 5.0),
                ],
                JointKind::Rope | JointKind::Rod => vec![f(sentez_types::names::Length, 5.0)],
                JointKind::Weld | JointKind::WeldConstraint => unreachable!(),
            };
            (p0, p1, c0, c1, params)
        }
    };
    Some(JointSpec {
        kind,
        part0,
        part1,
        frame0,
        frame1,
        params,
    })
}

fn anchor(cf: CFrame) -> Point<Real> {
    Point::new(cf.position.x, cf.position.y, cf.position.z)
}

fn motor_force(max: f32) -> f32 {
    if max.is_finite() {
        max
    } else {
        f32::MAX
    }
}

/// `relative` is `part0.cframe:inverse() * part1.cframe`, used by `WeldConstraint`, which keeps
/// the offset the parts have when it starts.
pub fn build(spec: &JointSpec, relative: CFrame) -> GenericJoint {
    let p = &spec.params;
    match spec.kind {
        JointKind::Weld => GenericJointBuilder::new(JointAxesMask::LOCKED_FIXED_AXES)
            .local_frame1(iso(spec.frame0))
            .local_frame2(iso(spec.frame1))
            .contacts_enabled(false)
            .build(),
        JointKind::WeldConstraint => GenericJointBuilder::new(JointAxesMask::LOCKED_FIXED_AXES)
            .local_frame1(iso(relative))
            .local_frame2(iso(CFrame::IDENTITY))
            .contacts_enabled(false)
            .build(),
        JointKind::Hinge => {
            let mut b = GenericJointBuilder::new(JointAxesMask::LOCKED_REVOLUTE_AXES)
                .local_frame1(iso(spec.frame0))
                .local_frame2(iso(spec.frame1));
            if p[0] > 0.5 {
                b = b.limits(JointAxis::AngX, [p[1], p[2]]);
            }
            if p[3] == 1.0 {
                b = b
                    .motor_velocity(JointAxis::AngX, p[4], 1.0)
                    .motor_max_force(JointAxis::AngX, motor_force(p[5]));
            } else if p[3] == 2.0 {
                b = b
                    .motor_position(JointAxis::AngX, p[6], p[8].max(1.0) * 100.0, 10.0)
                    .motor_max_force(JointAxis::AngX, motor_force(p[7]));
            }
            b.build()
        }
        JointKind::Ball => {
            let mut b = GenericJointBuilder::new(JointAxesMask::LOCKED_SPHERICAL_AXES)
                .local_frame1(iso(spec.frame0))
                .local_frame2(iso(spec.frame1));
            if p[0] > 0.5 {
                b = b.limits(JointAxis::AngX, [p[1], p[2]]);
            }
            b.build()
        }
        JointKind::Prismatic => {
            let mut b = GenericJointBuilder::new(JointAxesMask::LOCKED_PRISMATIC_AXES)
                .local_frame1(iso(spec.frame0))
                .local_frame2(iso(spec.frame1));
            if p[0] > 0.5 {
                b = b.limits(JointAxis::LinX, [p[1], p[2]]);
            }
            if p[3] == 1.0 {
                b = b
                    .motor_velocity(JointAxis::LinX, p[4], 1.0)
                    .motor_max_force(JointAxis::LinX, motor_force(p[5]));
            } else if p[3] == 2.0 {
                b = b
                    .motor_position(JointAxis::LinX, p[6], 1000.0, 50.0)
                    .motor_max_force(JointAxis::LinX, motor_force(p[7]));
            }
            b.build()
        }
        JointKind::Cylindrical => {
            let mask = JointAxesMask::LIN_Y
                | JointAxesMask::LIN_Z
                | JointAxesMask::ANG_Y
                | JointAxesMask::ANG_Z;
            let mut b = GenericJointBuilder::new(mask)
                .local_frame1(iso(spec.frame0))
                .local_frame2(iso(spec.frame1));
            if p[0] > 0.5 {
                b = b.limits(JointAxis::LinX, [p[1], p[2]]);
            }
            b.build()
        }
        JointKind::Spring => SpringJointBuilder::new(p[0], p[1], p[2])
            .local_anchor1(anchor(spec.frame0))
            .local_anchor2(anchor(spec.frame1))
            .build()
            .into(),
        JointKind::Rope => RopeJointBuilder::new(p[0])
            .local_anchor1(anchor(spec.frame0))
            .local_anchor2(anchor(spec.frame1))
            .build()
            .into(),
        JointKind::Rod => GenericJointBuilder::new(JointAxesMask::FREE_FIXED_AXES)
            .coupled_axes(JointAxesMask::LIN_AXES)
            .limits(JointAxis::LinX, [p[0], p[0]])
            .local_frame1(iso(CFrame::from_position(spec.frame0.position)))
            .local_frame2(iso(CFrame::from_position(spec.frame1.position)))
            .build(),
    }
}
