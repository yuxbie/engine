use crate::session::EditorSession;
use sentez_types::{InstanceId, Variant};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
pub fn root(s: &EditorSession) -> Option<PathBuf> {
    let root = s.path.as_ref()?.parent()?;
    let dir = root.join("assets");
    (root.join("project.sentez").is_file() && dir.is_dir() && !dir.is_symlink()).then_some(dir)
}
pub fn entries(s: &EditorSession) -> Vec<String> {
    let mut ids: Vec<_> = sentez_render::BUILTINS
        .iter()
        .map(|a| a.0.to_owned())
        .collect();
    if let Some(p) = root(s) {
        scan(&p, &p, &mut ids);
    }
    ids.sort();
    ids
}
fn scan(root: &Path, dir: &Path, ids: &mut Vec<String>) {
    if let Ok(list) = fs::read_dir(dir) {
        for e in list.flatten() {
            let p = e.path();
            if p.is_symlink() {
                continue;
            }
            if p.is_dir() {
                scan(root, &p, ids);
            } else if p.is_file() {
                if let Ok(rel) = p.strip_prefix(root) {
                    ids.push(format!(
                        "project://{}",
                        rel.to_string_lossy().replace('\\', "/")
                    ));
                }
            }
        }
    }
}
pub fn path(root: &Path, id: &str) -> Option<PathBuf> {
    let rel = id.strip_prefix("project://")?;
    let mut p = root.to_owned();
    for part in rel.split('/') {
        if !valid_name(part) {
            return None;
        }
        p.push(part);
        if p.is_symlink() {
            return None;
        }
    }
    p.is_file().then_some(p)
}
fn valid_name(n: &str) -> bool {
    !n.is_empty() && n != ".." && n != "." && !n.contains(['/', '\\', ':'])
}
fn validate(name: &str, b: &[u8]) -> bool {
    let lower = name.to_ascii_lowercase();
    match lower.rsplit('.').next() {
        Some("png" | "jpg" | "jpeg") => {
            let fmt = if lower.ends_with(".png") {
                image::ImageFormat::Png
            } else {
                image::ImageFormat::Jpeg
            };
            image::guess_format(b).ok() == Some(fmt) && image::load_from_memory(b).is_ok()
        }
        Some("wav") => {
            b.len() > 44
                && b.starts_with(b"RIFF")
                && &b[8..12] == b"WAVE"
                && b.windows(4).any(|x| x == b"fmt ")
                && b.windows(4).any(|x| x == b"data")
        }
        Some("obj") => std::str::from_utf8(b).is_ok_and(|text| {
            let mut v = 0;
            let mut faces = 0;
            for line in text.lines() {
                let mut t = line.split_whitespace();
                match t.next() {
                    Some("v") => {
                        if !(0..3).all(|_| {
                            t.next()
                                .and_then(|n| n.parse::<f32>().ok())
                                .is_some_and(f32::is_finite)
                        }) {
                            return false;
                        }
                        v += 1;
                    }
                    Some("f") => {
                        let mut count = 0;
                        for word in t {
                            if !word
                                .split('/')
                                .next()
                                .and_then(|x| x.parse::<usize>().ok())
                                .is_some_and(|i| i > 0 && i <= v)
                            {
                                return false;
                            }
                            count += 1;
                        }
                        if count < 3 {
                            return false;
                        }
                        faces += 1;
                    }
                    _ => (),
                }
            }
            faces > 0
        }),
        _ => false,
    }
}
pub fn import(dir: &Path, name: &str, b: &[u8]) -> io::Result<()> {
    if !valid_name(name) || !validate(name, b) {
        return Err(io::Error::other(
            "Invalid asset: expected PNG, JPEG, WAV or OBJ",
        ));
    }
    let target = dir.join(name);
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&target)?;
    if let Err(e) = f.write_all(b) {
        drop(f);
        let _ = fs::remove_file(target);
        return Err(e);
    }
    Ok(())
}
pub fn uses(s: &EditorSession, id: &str) -> Vec<(InstanceId, String)> {
    let dm = s.dm.borrow();
    let mut found = vec![];
    for obj in dm.descendants(dm.root()) {
        let Some(class) = dm.class(obj) else {
            continue;
        };
        for m in dm.db().properties(class) {
            if let sentez_reflection::MemberKind::Property { ty, .. } = &m.kind {
                if matches!(ty.name.as_str(), sentez_types::names::ContentId | "Content")
                    && matches!(dm.property(obj,&m.name),Some(Variant::Content(x)|Variant::String(x)) if x==id)
                {
                    found.push((obj, m.name.clone()));
                }
            }
        }
    }
    found
}
#[test]
fn asset_round_trip() {
    let mut s = EditorSession::new();
    let tmp = std::env::temp_dir();
    let root = crate::project_folder::create(
        &tmp,
        &format!("assets-{}", std::process::id()),
        &s.dm.borrow(),
        None,
    )
    .unwrap();
    let dir = root.join("assets");
    let bytes = sentez_render::BUILTINS
        .iter()
        .find(|a| a.1 == "moon.png")
        .unwrap()
        .2;
    assert!(import(&dir, "../bad.png", bytes).is_err());
    assert!(import(&dir, "bad.png", b"invalid").is_err());
    import(&dir, "face.png", bytes).unwrap();
    assert!(import(&dir, "face.png", bytes).is_err());
    let k = &*sentez_render::sky::FIELDS;
    let id = {
        let mut dm = s.dm.borrow_mut();
        let l = dm.get_service(&k.service).unwrap();
        let id = dm.create(&k.class).unwrap();
        dm.set_parent(id, Some(l)).unwrap();
        id
    };
    let key = "project://face.png";
    s.set_property(id, &k.images[0], Variant::Content(key.into()));
    let file = root.join("game.snplace");
    s.save_to(file.clone());
    s.open(file);
    assert_eq!(uses(&s, key).len(), 1);
    assert!(entries(&s).contains(&key.to_string()));
    fs::remove_file(path(&dir, key).unwrap()).unwrap();
    assert!(path(&dir, key).is_none());
    fs::remove_dir_all(root).unwrap();
}
