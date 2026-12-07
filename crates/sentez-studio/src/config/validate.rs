//! Every `data/**/*.toml` parses, and every class it names exists in the API dump.
//! Failures name the file and the key so a broken data edit is obvious.

use sentez_reflection::ClassDb;
use std::path::{Path, PathBuf};

/// Keys whose string value (or array of strings) is a class name, per file.
const CLASS_KEYS: &[(&str, &[&str])] = &[
    ("default_services.toml", &["class", "children"]),
    ("script_containers.toml", &["script_class", "containers"]),
    ("insertables.toml", &["class", "parent"]),
    ("class_icons.toml", &["class"]),
    (
        "physics.toml",
        &["terrain_class", "wedge_classes", "no_collision_classes"],
    ),
];

fn toml_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            toml_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "toml") {
            out.push(path);
        }
    }
    out.sort();
}

fn class_names<'a>(value: &'a toml::Value, keys: &[&str], out: &mut Vec<(String, &'a str)>) {
    match value {
        toml::Value::Table(t) => {
            for (k, v) in t {
                if keys.contains(&k.as_str()) {
                    match v {
                        toml::Value::String(s) => out.push((k.clone(), s)),
                        toml::Value::Array(a) => {
                            out.extend(a.iter().filter_map(|x| x.as_str()).map(|s| (k.clone(), s)))
                        }
                        _ => {}
                    }
                }
                class_names(v, keys, out);
            }
        }
        toml::Value::Array(a) => a.iter().for_each(|v| class_names(v, keys, out)),
        _ => {}
    }
}

/// Parses `text` as the data file `name` and checks its class references against `db`.
pub fn validate_text(name: &str, text: &str, db: &ClassDb) -> Result<(), String> {
    let value: toml::Value = toml::from_str(text).map_err(|e| format!("{name}: {e}"))?;
    let file = Path::new(name).file_name().and_then(|f| f.to_str());
    let Some((_, keys)) = CLASS_KEYS.iter().find(|(f, _)| Some(*f) == file) else {
        return Ok(());
    };
    let mut names = Vec::new();
    class_names(&value, keys, &mut names);
    let unknown: Vec<String> = names
        .into_iter()
        .filter(|(_, class)| db.class(class).is_none())
        .map(|(key, class)| format!("{name}: `{key}` names unknown class `{class}`"))
        .collect();
    if unknown.is_empty() {
        Ok(())
    } else {
        Err(unknown.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_data_file_parses_and_its_class_names_exist() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let db = sentez_reflection::embedded();
        let mut files = Vec::new();
        toml_files(&root, &mut files);
        assert!(files.len() >= 10, "found only {} data files", files.len());
        let errors: Vec<String> = files
            .iter()
            .filter_map(|path| {
                let name = path
                    .strip_prefix(&root)
                    .unwrap_or(path)
                    .display()
                    .to_string();
                let text = std::fs::read_to_string(path).map_err(|e| format!("{name}: {e}"));
                text.and_then(|t| validate_text(&name, &t, &db)).err()
            })
            .collect();
        assert!(errors.is_empty(), "{}", errors.join("\n"));
    }

    #[test]
    fn broken_toml_is_reported_with_the_file_name() {
        let db = sentez_reflection::embedded();
        let err = validate_text("config/x.toml", "a = ", &db).unwrap_err();
        assert!(err.starts_with("config/x.toml:"), "{err}");
    }

    #[test]
    fn an_unknown_class_reference_is_reported() {
        let db = sentez_reflection::embedded();
        let text = "[[service]]\nclass = \"NoSuchService\"\n";
        let err = validate_text("config/default_services.toml", text, &db).unwrap_err();
        assert!(err.contains("NoSuchService"), "{err}");
        let ok = "[[service]]\nclass = \"Workspace\"\n";
        assert!(validate_text("config/default_services.toml", ok, &db).is_ok());
    }
}
