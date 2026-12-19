use std::{collections::BTreeSet, fmt::Write, path::PathBuf};
fn main() {
    let path = "../../data/api/api-dump.json";
    println!("cargo:rerun-if-changed={path}");
    let api: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut names = BTreeSet::new();
    for class in api["Classes"].as_array().unwrap() {
        names.insert(class["Name"].as_str().unwrap());
        for m in class["Members"].as_array().unwrap() {
            if m["MemberType"] == "Property" {
                names.insert(m["Name"].as_str().unwrap());
            }
        }
    }
    let mut code = String::new();
    for n in names {
        if n.starts_with(|c: char| c.is_ascii_uppercase())
            && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && n != "Self"
        {
            writeln!(&mut code, "pub const {n}: &str = {n:?};").unwrap();
        }
    }
    std::fs::write(
        PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("names.rs"),
        code,
    )
    .unwrap();
}
