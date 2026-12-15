//! WGSL has no includes, so each module is the concatenation of its building blocks.

const GLOBALS: &str = include_str!("shaders/globals.wgsl");
const INSTANCE: &str = include_str!("shaders/instance.wgsl");
const SHADOW: &str = include_str!("shaders/shadow.wgsl");
const ATMOSPHERE: &str = include_str!("shaders/atmosphere.wgsl");
const BINDINGS: &str = include_str!("shaders/bindings.wgsl");
const SKY: &str = include_str!("shaders/sky.wgsl");
const LIGHTING: &str = include_str!("shaders/lighting.wgsl");
const PART: &str = include_str!("shaders/part.wgsl");
const POST: &str = include_str!("shaders/post.wgsl");
const OUTLINE: &str = include_str!("shaders/outline.wgsl");

pub fn shadow_source() -> String {
    [GLOBALS, INSTANCE, SHADOW].join("\n")
}

pub fn scene_source() -> String {
    [
        GLOBALS, INSTANCE, ATMOSPHERE, BINDINGS, SKY, LIGHTING, PART, OUTLINE,
    ]
    .join("\n")
}

pub fn post_source() -> String {
    [GLOBALS, POST].join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn validate(name: &str, source: &str) {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(source)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("{name}: {e:?}"));
    }

    #[test]
    fn shadow_module_validates() {
        validate("shadow", &shadow_source());
    }

    #[test]
    fn scene_module_validates() {
        validate("scene", &scene_source());
    }

    #[test]
    fn post_module_validates() {
        validate("post", &post_source());
    }

    #[test]
    fn no_function_returns_an_array() {
        for (name, source) in [
            ("shadow", shadow_source()),
            ("scene", scene_source()),
            ("post", post_source()),
        ] {
            let module = naga::front::wgsl::parse_str(&source).unwrap();
            for f in module.functions.iter().map(|(_, f)| f) {
                if let Some(r) = &f.result {
                    assert!(
                        !matches!(module.types[r.ty].inner, naga::TypeInner::Array { .. }),
                        "{name}: {:?} returns an array, which the DX12 HLSL path rejects",
                        f.name
                    );
                }
            }
        }
    }

    #[test]
    fn entry_points_exist() {
        let scene = naga::front::wgsl::parse_str(&scene_source()).unwrap();
        let names: Vec<&str> = scene.entry_points.iter().map(|e| e.name.as_str()).collect();
        for n in ["vs_part", "fs_part", "vs_sky", "fs_sky"] {
            assert!(names.contains(&n), "{n}");
        }
    }
}
