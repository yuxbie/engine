use super::{collect, EditorSession};
use serde_json::Value;
use std::collections::BTreeMap;
#[test]
fn gameplay_rows_match_raw_api_including_ancestors() {
    let dump: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/api/api-dump.json"
    )))
    .unwrap();
    let classes = dump["Classes"].as_array().unwrap();
    let session = EditorSession::new();
    let icons: toml::Value = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/theme/class_icons.toml"
    )))
    .unwrap();
    for class in [
        "Players",
        "Player",
        "PlayerScripts",
        "StarterPlayer",
        "StarterPlayerScripts",
        "StarterCharacterScripts",
        "Humanoid",
        "Animator",
        "SpawnLocation",
        "Motor6D",
        "Camera",
    ] {
        let id = session.dm.borrow_mut().create_unchecked(class).unwrap();
        let mut expected = BTreeMap::new();
        let mut parent = class;
        while let Some(desc) = classes.iter().find(|d| d["Name"] == parent) {
            for member in desc["Members"].as_array().unwrap() {
                let name = member["Name"].as_str().unwrap();
                if member["MemberType"] != "Property"
                    || matches!(name, "Parent" | "Source")
                    || !matches!(
                        member["Security"]["Read"].as_str(),
                        Some("None" | "PluginSecurity") | None
                    )
                {
                    continue;
                }
                if member["Tags"].as_array().is_some_and(|tags| {
                    tags.iter().any(|t| {
                        matches!(t.as_str(), Some("Hidden" | "NotBrowsable" | "Deprecated"))
                    })
                }) {
                    continue;
                }
                expected
                    .entry(name.to_string())
                    .or_insert_with(|| member["ValueType"]["Name"].as_str().unwrap().to_string());
            }
            parent = desc["Superclass"].as_str().unwrap_or("");
        }
        let actual = collect::collect(&session, &[id])
            .into_iter()
            .flat_map(|(_, rows)| rows)
            .map(|row| (row.name, row.ty.name))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(actual, expected, "{class}");
        assert!(
            icons["icon"]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["class"].as_str() == Some(class)),
            "{class}"
        );
    }
}
#[test]
fn sky_images_are_editable() {
    let s = EditorSession::new();
    let k = &*sentez_render::sky::FIELDS;
    let id = s.dm.borrow_mut().create(&k.class).unwrap();
    let groups = collect::collect(&s, &[id]);
    let rows: Vec<_> = groups.iter().flat_map(|(_, v)| v).collect();
    for key in k.images.iter().chain([&k.shown, &k.stars, &k.sun, &k.moon]) {
        let row = rows
            .iter()
            .find(|r| r.name == *key)
            .unwrap_or_else(|| panic!("missing {key}"));
        assert!(!row.read_only);
        if k.images.contains(key) {
            assert!(
                matches!(row.first(),sentez_types::Variant::Content(v) if v.starts_with("builtin://"))
            );
        }
    }
}
