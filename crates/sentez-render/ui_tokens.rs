use std::{fmt::Write, path::PathBuf};

pub fn generate() {
    let path = "../../data/config/ui_tokens.toml";
    println!("cargo:rerun-if-changed={path}");
    let spec: toml::Table = std::fs::read_to_string(path).unwrap().parse().unwrap();
    let mut out = String::new();
    for (category, entries) in spec {
        if category == "aliases" {
            out.push_str("#[cfg(feature=\"egui\")] pub const ALIASES:&[(&str,egui::Key)]=&[");
            for (label, value) in entries.as_table().unwrap() {
                let key = value.as_str().unwrap();
                assert!(key.bytes().all(|c| c.is_ascii_alphanumeric()));
                writeln!(out, "({label:?},egui::Key::{key}),").unwrap();
            }
            out.push_str("];\n");
            continue;
        }
        for (name, value) in entries.as_table().unwrap() {
            assert!(name
                .bytes()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_'));
            if category != "images" {
                out.push_str("#[cfg(feature=\"egui\")]\n");
            }
            let declaration = match category.as_str() {
                "keys" => {
                    let key = value.as_str().unwrap();
                    assert!(key.bytes().all(|c| c.is_ascii_alphanumeric()));
                    format!("egui::Key=egui::Key::{key}")
                }
                "metrics" => format!("f32={:?}", value.as_float().unwrap() as f32),
                "colors" => {
                    let a = value.as_array().unwrap();
                    let bytes: Vec<_> = a
                        .iter()
                        .map(|v| u8::try_from(v.as_integer().unwrap()).unwrap())
                        .collect();
                    match bytes.as_slice() {
                        [r, g, b] => format!("egui::Color32=egui::Color32::from_rgb({r},{g},{b})"),
                        [r, g, b, a] => format!(
                            "egui::Color32=egui::Color32::from_rgba_premultiplied({},{},{},{a})",
                            u16::from(*r) * u16::from(*a) / 255,
                            u16::from(*g) * u16::from(*a) / 255,
                            u16::from(*b) * u16::from(*a) / 255
                        ),
                        _ => panic!("invalid color"),
                    }
                }
                "images" => {
                    let asset = PathBuf::from("../../data")
                        .join(value.as_str().unwrap())
                        .canonicalize()
                        .unwrap();
                    assert!(asset.starts_with(PathBuf::from("../../data").canonicalize().unwrap()));
                    format!("&[u8]=include_bytes!({asset:?})")
                }
                _ => panic!("unknown token category"),
            };
            writeln!(out, "pub const {name}:{declaration};").unwrap();
        }
    }
    std::fs::write(
        PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("ui_tokens.rs"),
        out,
    )
    .unwrap();
}
