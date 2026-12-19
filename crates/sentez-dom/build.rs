//! Resolve data tokens before scripts become editable Instance.Source strings.
use std::{env, fs, path::PathBuf};
fn main() {
    let root = PathBuf::from("../../data/gameplay");
    println!("cargo:rerun-if-changed={}", root.display());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let names: toml::Table = fs::read_to_string(root.join("symbols.toml"))
        .unwrap()
        .parse()
        .unwrap();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if !path.extension().is_some_and(|x| x == "luau") {
            continue;
        }
        let mut script = fs::read_to_string(&path).unwrap();
        for (k, v) in &names {
            let word = v.as_str().unwrap();
            assert!(word.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'));
            script = script.replace(&format!("@{{{k}}}"), word);
        }
        assert!(
            !script.contains("@{"),
            "unknown symbol in {}",
            path.display()
        );
        fs::write(out.join(path.file_name().unwrap()), script).unwrap();
    }
}
