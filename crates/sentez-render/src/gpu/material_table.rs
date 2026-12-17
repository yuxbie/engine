//! Per-material behaviour from `data/materials/materials.toml`, keyed by Roblox Material enum item name.

use super::texture_pack::TexturePack;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

pub const MAX_MATERIALS: usize = 64;
pub const VEC4_PER_MATERIAL: usize = 3;

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Standard,
    Neon,
    Glass,
    Forcefield,
}

impl Kind {
    fn code(self) -> f32 {
        match self {
            Kind::Standard => 0.0,
            Kind::Neon => 1.0,
            Kind::Glass => 2.0,
            Kind::Forcefield => 3.0,
        }
    }
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TintMode {
    Multiply,
    None,
    Mix,
}

impl TintMode {
    fn code(self) -> f32 {
        match self {
            TintMode::Multiply => 0.0,
            TintMode::None => 1.0,
            TintMode::Mix => 2.0,
        }
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct Entry {
    pub kind: Kind,
    pub tint: TintMode,
    pub tint_strength: f32,
    pub texture_size: u32,
    pub roughness: f32,
    pub metalness: f32,
    pub tile_studs: f32,
    pub normal_strength: f32,
    pub reflectance: f32,
    pub emissive: f32,
    pub roughness_scale: f32,
    pub casts_shadow: bool,
    #[serde(skip)]
    pub name: String,
}

pub struct MaterialTable {
    entries: Vec<Entry>,
    index: HashMap<String, u32>,
    alias: BTreeMap<String, String>,
}

impl MaterialTable {
    pub fn parse(text: &str) -> Result<Self, String> {
        let root: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
        let default = root
            .get("default")
            .and_then(|v| v.as_table())
            .ok_or("missing [default]")?
            .clone();
        let build = |name: &str, over: Option<&toml::Table>| -> Result<Entry, String> {
            let mut t = default.clone();
            if let Some(o) = over {
                t.extend(o.clone());
            }
            let mut e: Entry = toml::Value::Table(t)
                .try_into()
                .map_err(|e: toml::de::Error| format!("{name}: {e}"))?;
            e.name = name.to_string();
            Ok(e)
        };
        let mut entries = vec![build("default", None)?];
        let mut index = HashMap::new();
        if let Some(m) = root.get("material").and_then(|v| v.as_table()) {
            for (name, v) in m {
                index.insert(name.clone(), entries.len() as u32);
                entries.push(build(name, v.as_table())?);
            }
        }
        let alias = root
            .get("alias")
            .and_then(|v| v.as_table())
            .map(|t| {
                t.iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                    .collect()
            })
            .unwrap_or_default();
        if entries.len() > MAX_MATERIALS {
            return Err(format!("more than {MAX_MATERIALS} materials"));
        }
        Ok(Self {
            entries,
            index,
            alias,
        })
    }

    pub fn index_of(&self, name: &str) -> u32 {
        let resolved = self.alias.get(name).map_or(name, String::as_str);
        self.index
            .get(resolved)
            .or_else(|| self.index.get("Plastic"))
            .copied()
            .unwrap_or(0)
    }

    pub fn entry(&self, index: u32) -> &Entry {
        &self.entries[index as usize]
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Uniform data: three vec4 per material, layout documented in `part.wgsl`.
    pub fn uniform_data(&self, pack: &TexturePack) -> Vec<[f32; 4]> {
        let mut out = vec![[0.0; 4]; MAX_MATERIALS * VEC4_PER_MATERIAL];
        for (i, e) in self.entries.iter().enumerate() {
            let layer = if e.tile_studs > 0.0 {
                pack.layer_of(&e.name)
            } else {
                None
            };
            out[i * 3] = [e.roughness, e.metalness, e.tile_studs, e.normal_strength];
            out[i * 3 + 1] = [
                e.kind.code(),
                e.emissive,
                layer.map_or(-1.0, |l| l as f32),
                e.roughness_scale,
            ];
            out[i * 3 + 2] = [e.tint.code(), e.tint_strength, 0.0, e.reflectance];
        }
        out
    }
}

pub fn table() -> &'static MaterialTable {
    static T: OnceLock<MaterialTable> = OnceLock::new();
    T.get_or_init(|| {
        MaterialTable::parse(include_str!("../../../../data/materials/materials.toml"))
            .expect("materials.toml is valid")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn behaviour_kinds_come_from_data() {
        let t = table();
        assert_eq!(t.entry(t.index_of("Neon")).kind, Kind::Neon);
        assert_eq!(t.entry(t.index_of("Glass")).kind, Kind::Glass);
        assert_eq!(t.entry(t.index_of("Brick")).kind, Kind::Standard);
        assert_eq!(t.entry(t.index_of("Brick")).tint, TintMode::Multiply);
        assert_eq!(t.entry(t.index_of("CrackedLava")).tint, TintMode::Mix);
    }

    #[test]
    fn aliases_and_unknown_names_fall_back_to_plastic() {
        let t = table();
        assert_eq!(t.index_of("Air"), t.index_of("Plastic"));
        assert_eq!(t.index_of("NotAMaterial"), t.index_of("Plastic"));
    }

    #[test]
    fn every_enum_material_resolves() {
        let db = sentez_reflection::embedded();
        let items = db
            .enum_info("Material")
            .expect("Material enum")
            .items
            .clone();
        let t = table();
        for item in items {
            let e = t.entry(t.index_of(&item.name));
            assert!(e.roughness > 0.0, "{}", item.name);
        }
    }

    #[test]
    fn every_textured_entry_has_a_packed_texture() {
        let pack_names: Vec<&str> = super::super::texture_pack::embedded_names().collect();
        for e in table()
            .entries()
            .iter()
            .filter(|e| e.tile_studs > 0.0 && e.name != "default")
        {
            assert!(
                pack_names.contains(&e.name.as_str()),
                "no texture for {}",
                e.name
            );
        }
    }
}
