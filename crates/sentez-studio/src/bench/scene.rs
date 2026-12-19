//! Synthetic benchmark places: a grid of mostly identical parts plus some Neon, Glass and translucent ones.

use sentez_dom::DataModel;
use sentez_types::{CFrame, Color3, EnumValue, Variant, Vector3};

const SPACING: f32 = 6.0;

fn enum_item(dm: &DataModel, enum_name: &str, item: &str) -> Option<Variant> {
    let value = dm.db().enum_info(enum_name)?.by_name(item)?.value;
    Some(Variant::Enum(EnumValue::new(enum_name, value)))
}

pub fn grid_side(parts: usize) -> usize {
    (parts as f32).sqrt().ceil() as usize
}

pub fn build(parts: usize) -> DataModel {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let lighting = dm.get_service(sentez_types::names::Lighting).unwrap();
    dm.set_property(
        lighting,
        sentez_types::names::GlobalShadows,
        Variant::Bool(true),
    )
    .unwrap();
    let ws = dm
        .get_service(sentez_types::names::Workspace)
        .expect("Workspace exists");
    let side = grid_side(parts);
    let half = side as f32 * SPACING * 0.5;
    let neon = enum_item(&dm, sentez_types::names::Material, "Neon");
    let glass = enum_item(&dm, sentez_types::names::Material, "Glass");
    let brick = enum_item(&dm, sentez_types::names::Material, "Brick");
    let ball = enum_item(&dm, "PartType", "Ball");
    let set = |dm: &mut DataModel, id, name: &str, v: Variant| {
        dm.set_property(id, name, v).expect("benchmark property");
    };
    let floor = dm
        .create(sentez_types::names::Part)
        .expect(sentez_types::names::Part);
    set(
        &mut dm,
        floor,
        sentez_types::names::Anchored,
        Variant::Bool(true),
    );
    set(
        &mut dm,
        floor,
        sentez_types::names::Size,
        Variant::Vector3(Vector3::new(half * 2.0 + 40.0, 2.0, half * 2.0 + 40.0)),
    );
    set(
        &mut dm,
        floor,
        sentez_types::names::CFrame,
        Variant::CFrame(CFrame::from_position(Vector3::new(0.0, -1.0, 0.0))),
    );
    dm.set_parent(floor, Some(ws)).expect("parent");
    for i in 0..parts {
        let id = dm
            .create(sentez_types::names::Part)
            .expect(sentez_types::names::Part);
        let (gx, gz) = ((i % side) as f32, (i / side) as f32);
        let height = 2.0 + (i % 5) as f32;
        let position = Vector3::new(
            gx * SPACING - half,
            height,
            gz * SPACING - half - side as f32 * SPACING * 0.5,
        );
        set(
            &mut dm,
            id,
            sentez_types::names::CFrame,
            Variant::CFrame(CFrame::from_position(position)),
        );
        set(
            &mut dm,
            id,
            sentez_types::names::Size,
            Variant::Vector3(Vector3::new(4.0, 4.0, 4.0)),
        );
        let shade = 0.3 + (i % 7) as f32 * 0.08;
        set(
            &mut dm,
            id,
            sentez_types::names::Color,
            Variant::Color3(Color3::new(shade, 0.5, 1.0 - shade)),
        );
        set(
            &mut dm,
            id,
            sentez_types::names::Anchored,
            Variant::Bool(i % 10 != 3),
        );
        match i % 50 {
            0 => {
                if let Some(m) = &neon {
                    set(&mut dm, id, sentez_types::names::Material, m.clone());
                }
            }
            1 => {
                if let Some(m) = &glass {
                    set(&mut dm, id, sentez_types::names::Material, m.clone());
                }
                set(
                    &mut dm,
                    id,
                    sentez_types::names::Transparency,
                    Variant::Float(0.5),
                );
            }
            2 => set(
                &mut dm,
                id,
                sentez_types::names::Transparency,
                Variant::Float(0.3),
            ),
            3 | 4 => {
                if let Some(m) = &brick {
                    set(&mut dm, id, sentez_types::names::Material, m.clone());
                }
            }
            _ => {}
        }
        if i % 10 == 5 {
            if let Some(b) = &ball {
                set(&mut dm, id, sentez_types::names::Shape, b.clone());
            }
        }
        dm.set_parent(id, Some(ws)).expect("parent");
    }
    dm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_has_the_requested_parts_and_a_material_mix() {
        let dm = build(200);
        let scene = sentez_render::extract(&dm);
        assert_eq!(scene.parts.len(), 201);
        assert!(scene.parts.iter().any(|p| p.material == "Neon"));
        assert!(scene.parts.iter().any(|p| p.transparency > 0.0));
        assert!(scene
            .parts
            .iter()
            .any(|p| p.shape == sentez_render::scene::Shape::Ball));
    }
}
