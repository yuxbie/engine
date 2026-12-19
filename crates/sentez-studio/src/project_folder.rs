use sentez_dom::DataModel;
use std::{
    fs, io,
    path::{Path, PathBuf},
};
const META: &str = "project.sentez";
const PLACE: &str = "game.snplace";
const DIRS: [&str; 3] = ["assets", "scripts", ".sentez"];
#[derive(serde::Serialize, serde::Deserialize)]
struct Manifest {
    version: u32,
    name: String,
}
pub fn resolve(root: &Path) -> io::Result<PathBuf> {
    if !root.is_dir() && root.extension().is_some_and(|e| e == "snplace") && root.is_file() {
        return Ok(root.into());
    }
    let meta: Manifest = serde_json::from_slice(
        &fs::read(root.join(META)).map_err(|e| io::Error::other(format!("{META}: {e}")))?,
    )?;
    let place = root.join(PLACE);
    if meta.version != 1
        || meta.name.trim().is_empty()
        || !place.is_file()
        || place.is_symlink()
        || DIRS
            .iter()
            .any(|d| !root.join(d).is_dir() || root.join(d).is_symlink())
    {
        return Err(io::Error::other("Incomplete or unsupported Sentez project"));
    }
    Ok(place)
}
fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    for item in fs::read_dir(from)? {
        let item = item?;
        let new = to.join(item.file_name());
        let ty = item.file_type()?;
        if ty.is_dir() {
            fs::create_dir(&new)?;
            copy_tree(&item.path(), &new)?;
        } else if ty.is_file() {
            fs::copy(item.path(), new)?;
        } else {
            return Err(io::Error::other("Unsupported link in project"));
        }
    }
    Ok(())
}
pub fn create(
    parent: &Path,
    name: &str,
    dm: &DataModel,
    source: Option<&Path>,
) -> io::Result<PathBuf> {
    let name = name.trim();
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.contains(['/', '\\', ':'])
        || !parent.is_dir()
    {
        return Err(io::Error::other(
            "Choose a parent folder and a valid project name",
        ));
    }
    let root = parent.canonicalize()?.join(name);
    let from = source
        .and_then(Path::parent)
        .filter(|p| resolve(p).ok().as_deref() == source);
    if let Some(p) = from {
        let base = p.canonicalize()?;
        if DIRS.iter().any(|d| root.starts_with(base.join(d))) {
            return Err(io::Error::other(
                "Choose a location outside the source data folders",
            ));
        }
    }
    fs::create_dir(&root)?;
    let result = (|| {
        for d in DIRS {
            fs::create_dir(root.join(d))?;
            if let Some(p) = from {
                if d != ".sentez" {
                    copy_tree(&p.join(d), &root.join(d))?;
                }
            }
        }
        sentez_project::place::save(dm, &root.join(PLACE))
            .map_err(|e| io::Error::other(e.to_string()))?;
        fs::write(
            root.join(META),
            serde_json::to_vec_pretty(&Manifest {
                name: name.into(),
                version: 1,
            })?,
        )?;
        Ok(root.clone())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&root);
    }
    result
}
pub fn recent(file: &Path) -> Vec<PathBuf> {
    fs::read(file)
        .ok()
        .and_then(|v| serde_json::from_slice(&v).ok())
        .unwrap_or_default()
}
pub fn remember(file: &Path, path: PathBuf) -> io::Result<()> {
    let mut list = recent(file);
    list.retain(|v| *v != path);
    list.insert(0, path);
    list.truncate(15);
    if let Some(p) = file.parent() {
        fs::create_dir_all(p)?;
    }
    fs::write(file, serde_json::to_vec(&list)?)
}
#[test]
fn folder_round_trip() -> io::Result<()> {
    let parent = std::env::temp_dir().join(format!("sentez-project-{}", std::process::id()));
    fs::create_dir(&parent)?;
    let db = sentez_reflection::embedded();
    let dm = DataModel::new(db.clone());
    let root = create(&parent, "Test", &dm, None)?;
    assert!(create(&parent, "Test", &dm, None).is_err());
    assert!(create(&parent, "../escape", &dm, None).is_err());
    let place = resolve(&root)?;
    assert_eq!(resolve(&place)?, place);
    let (opened, _) = sentez_project::place::load(db, &place).unwrap();
    fs::write(root.join("assets/sample"), "example")?;
    let copied = create(&parent, "Copy", &opened, Some(&place))?;
    assert!(copied.join("assets/sample").is_file());
    let history = parent.join("recent.json");
    for v in [&root, &copied, &root] {
        remember(&history, v.clone())?;
    }
    assert_eq!(recent(&history), [root.clone(), copied]);
    fs::remove_file(place)?;
    assert!(resolve(&root).is_err());
    fs::write(root.join(META), "bad")?;
    assert!(resolve(&root).is_err());
    fs::remove_dir_all(parent)
}
