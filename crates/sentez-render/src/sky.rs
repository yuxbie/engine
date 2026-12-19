use sentez_dom::DataModel;
use sentez_types::{Variant, Vector3};
#[derive(serde::Deserialize)]
pub struct Fields {
    pub service: String,
    pub class: String,
    pub orientation: String,
    pub images: [String; 8],
    pub shown: String,
    pub stars: String,
    pub sun: String,
    pub moon: String,
}
pub static FIELDS: std::sync::LazyLock<Fields> = std::sync::LazyLock::new(|| {
    toml::from_str(include_str!("../../../data/skies/fields.toml")).expect("sky keys")
});
#[derive(Clone, Debug, Default)]
pub struct Settings {
    pub lighting: crate::lighting::Lighting,
    pub images: [String; 8],
    pub assets: Option<std::path::PathBuf>,
    pub celestial: [f32; 4],
}
pub fn read(dm: &DataModel) -> (Option<Vector3>, Settings) {
    let k = &*FIELDS;
    let Some(id) = dm
        .find_service(&k.service)
        .and_then(|l| dm.find_first_child_which_is_a(l, &k.class, false))
    else {
        return Default::default();
    };
    let n = |key: &str| {
        dm.property(id, key)
            .and_then(|x| x.as_f64())
            .unwrap_or_default() as f32
    };
    let images = std::array::from_fn(|i| match dm.property(id, &k.images[i]) {
        Some(Variant::Content(v) | Variant::String(v)) => v,
        _ => String::new(),
    });
    let celestial = [
        f32::from(
            dm.property(id, &k.shown)
                .and_then(|x| x.as_bool())
                .unwrap_or(false),
        ),
        n(&k.stars),
        n(&k.sun),
        n(&k.moon),
    ];
    (
        Some(
            dm.property(id, &k.orientation)
                .and_then(|x| x.as_vector3())
                .unwrap_or(Vector3::ZERO),
        ),
        Settings {
            images,
            celestial,
            assets: None,
            lighting: Default::default(),
        },
    )
}
