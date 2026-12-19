use crate::session::EditorSession;
use base64::Engine;
use sentez_types::glam::Vec3;
use serde_json::json;
use std::fmt::Write;
fn triangles(s: &EditorSession) -> Vec<Vec3> {
    let dm = s.dm.borrow();
    let mut selected = std::collections::HashSet::new();
    for &id in &s.selection {
        selected.insert(id);
        selected.extend(dm.descendants(id));
    }
    let mut vertices = Vec::new();
    for part in sentez_render::extract(&dm).parts {
        if !selected.is_empty() && !selected.contains(&part.id) {
            continue;
        }
        let m = sentez_render::mesh::unit_mesh(part.shape);
        for f in &m.faces {
            for i in 2..f.len() {
                let mut tri = [f[0], f[i - 1], f[i]]
                    .map(|idx| part.cframe.rotation * (m.verts[idx] * part.size.to_glam()));
                if (tri[1] - tri[0]).cross(tri[2] - tri[0]).dot(tri[0]) < 0. {
                    tri.swap(1, 2);
                }
                vertices.extend(tri.map(|v| v + part.cframe.position.to_glam()));
            }
        }
    }
    vertices
}
fn encode(s: &EditorSession, gltf: bool) -> Result<String, String> {
    let v = triangles(s);
    if v.is_empty() || v.iter().any(|p| !p.is_finite()) {
        return Err("Select renderable geometry with finite coordinates".into());
    }
    if !gltf {
        let mut out = String::new();
        for p in &v {
            writeln!(out, "v {} {} {}", p.x, p.y, p.z).unwrap();
        }
        for i in (1..=v.len()).step_by(3) {
            writeln!(out, "f {} {} {}", i, i + 1, i + 2).unwrap();
        }
        return Ok(out);
    }
    let min = v.iter().copied().reduce(Vec3::min).unwrap().to_array();
    let max = v.iter().copied().reduce(Vec3::max).unwrap().to_array();
    let data: Vec<u8> = v
        .iter()
        .flat_map(|p| p.to_array())
        .flat_map(f32::to_le_bytes)
        .collect();
    let len = data.len();
    let uri = format!(
        "data:application/octet-stream;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(data)
    );
    Ok(json!({"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"buffers":[{"byteLength":len,"uri":uri}],"bufferViews":[{"buffer":0,"byteLength":len,"target":34962}],"accessors":[{"bufferView":0,"componentType":5126,"count":v.len(),"type":"VEC3","min":min,"max":max}]}).to_string())
}
pub fn save(s: &EditorSession, ext: &str) {
    if let Some(p) = rfd::FileDialog::new()
        .add_filter(ext, [ext].as_slice())
        .set_file_name(format!("scene.{ext}"))
        .save_file()
    {
        match encode(s, ext == "gltf")
            .and_then(|data| std::fs::write(&p, data).map_err(|e| e.to_string()))
        {
            Ok(()) => s.info(format!("Exported {}", p.display())),
            Err(e) => s.error(e),
        }
    }
}
#[test]
fn meshes_roundtrip() {
    let s = EditorSession::new();
    let obj = encode(&s, false).unwrap();
    let faces = obj.lines().filter(|x| x.starts_with("f ")).count();
    assert!(faces > 0);
    let g: serde_json::Value = serde_json::from_str(&encode(&s, true).unwrap()).unwrap();
    assert_eq!(g["accessors"][0]["count"], faces * 3);
    assert_eq!(g["buffers"][0]["byteLength"], faces * 36);
}
