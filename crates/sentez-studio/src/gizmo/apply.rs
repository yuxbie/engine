use super::drag::{Start, Update};
use super::frame::PartXf;
use super::settings::Tool;
use crate::session::EditorSession;
use sentez_types::glam::Vec3;
use sentez_types::{CFrame, Variant, Vector3};
use std::collections::HashSet;

/// Selected parts, including the parts inside selected models, with their current transforms.
pub fn selected_starts(s: &EditorSession) -> Vec<Start> {
    let dm = s.dm.borrow();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for &root in &s.selection {
        let mut ids = vec![root];
        ids.extend(dm.descendants(root));
        for id in ids {
            if !dm.is_a(id, sentez_types::names::BasePart) || !seen.insert(id) {
                continue;
            }
            let (Some(Variant::CFrame(cf)), Some(Variant::Vector3(size))) = (
                dm.property(id, sentez_types::names::CFrame),
                dm.property(id, sentez_types::names::Size),
            ) else {
                continue;
            };
            out.push(Start {
                id,
                xf: PartXf {
                    position: cf.position.to_glam(),
                    rotation: cf.rotation,
                    size: size.to_glam(),
                },
            });
        }
    }
    out
}

/// Writes drag results; consecutive writes of one drag merge into a single undo step.
pub fn write_updates(s: &mut EditorSession, tool: Tool, drag_key: u64, updates: &[Update]) {
    let key = format!("gizmo.{drag_key}");
    let resize = tool == Tool::Scale;
    s.edit(tool.undo_label(), Some(key), |dm| {
        for u in updates {
            let cf = CFrame {
                position: Vector3::from_glam(u.position),
                rotation: u.rotation,
            };
            let _ = dm.set_property(u.id, sentez_types::names::CFrame, Variant::CFrame(cf));
            if resize {
                let _ = dm.set_property(
                    u.id,
                    sentez_types::names::Size,
                    Variant::Vector3(Vector3::from_glam(u.size.max(Vec3::splat(0.0)))),
                );
            }
        }
    });
}
