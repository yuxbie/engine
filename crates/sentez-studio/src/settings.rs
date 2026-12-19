//! Render settings the editor persists between sessions: quality level, MSAA clamp, shadow map
//! size, render scale, vsync, FPS limit and the wgpu backend choice. Defaults come from
//! `data/config/render_quality.toml` (quality levels) and `data/config/adapters.toml` (backend
//! preference), so nothing here hard-codes a look.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct RenderSettings {
    /// Quality level name (`Low` / `Medium` / `High` / `Ultra`).
    pub quality: String,
    /// `Auto` or one of the level names; `Auto` keeps the adapter's maximum.
    pub msaa: String,
    /// `Auto` or 1024 / 2048 / 4096.
    pub shadow_map: String,
    pub render_scale: f32,
    pub dynamic_resolution: bool,
    pub vsync: bool,
    /// 0 = uncapped.
    pub max_fps: u32,
    /// `Auto`, `Dx12`, `Vulkan`, `Metal` or `Gl`; read at start-up.
    pub backend: String,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            quality: "Auto".into(),
            msaa: "Auto".into(),
            shadow_map: "Auto".into(),
            render_scale: 1.0,
            dynamic_resolution: true,
            vsync: true,
            max_fps: 0,
            backend: "Auto".into(),
        }
    }
}

impl RenderSettings {
    pub fn path() -> Option<PathBuf> {
        let base = std::env::var_os("SENTEZ_CONFIG_DIR")
            .map(PathBuf::from)
            .or_else(dirs_config);
        base.map(|d| d.join("render.toml"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::path() else {
            return Self::default();
        };
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let Some(path) = Self::path() else {
            return Ok(());
        };
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, toml::to_string_pretty(self).unwrap_or_default())
    }

    /// Level name to hand to the renderer; `Auto` picks by adapter class.
    pub fn level_name(&self, software: bool) -> &str {
        if self.quality != "Auto" {
            return &self.quality;
        }
        if software {
            "Low"
        } else {
            "High"
        }
    }

    /// The quality level with this session's shadow-map and MSAA choices applied.
    pub fn level(
        &self,
        base: &sentez_render::gpu::QualityLevel,
        software: bool,
    ) -> sentez_render::gpu::QualityLevel {
        let mut level = sentez_render::gpu::level(self.level_name(software))
            .unwrap_or(base)
            .clone();
        match self.shadow_map.as_str() {
            "512" => level.shadow_map = 512,
            "1024" => level.shadow_map = 1024,
            "2048" => level.shadow_map = 2048,
            "4096" => level.shadow_map = 4096,
            _ => {}
        }
        match self.msaa.as_str() {
            "Off" | "1" => level.msaa = 1,
            "4x" => level.msaa = 4,
            _ => {}
        }
        level
    }

    /// Backend bitmask for the wgpu instance; `Auto` lets wgpu rank them.
    pub fn backends(&self) -> Option<wgpu::Backends> {
        match self.backend.as_str() {
            "Dx12" => Some(wgpu::Backends::DX12),
            "Vulkan" => Some(wgpu::Backends::VULKAN),
            "Metal" => Some(wgpu::Backends::METAL),
            "Gl" => Some(wgpu::Backends::GL),
            _ => None,
        }
    }

    pub fn frame_interval(&self) -> Option<std::time::Duration> {
        (self.max_fps > 0)
            .then(|| std::time::Duration::from_nanos(1_000_000_000 / u64::from(self.max_fps)))
    }
}

fn dirs_config() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    let base = PathBuf::from(home);
    Some(if cfg!(windows) {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or(base)
            .join("Sentez")
    } else if cfg!(target_os = "macos") {
        base.join("Library/Application Support/Sentez")
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| base.join(".config"))
            .join("sentez")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_follow_the_adapter() {
        let s = RenderSettings::default();
        assert_eq!(s.level_name(false), "High");
        assert_eq!(s.level_name(true), "Low");
        assert_eq!(
            s.level(sentez_render::gpu::default_level(), true),
            *sentez_render::gpu::level("Low").unwrap()
        );
        let explicit = RenderSettings {
            quality: "Ultra".into(),
            ..RenderSettings::default()
        };
        assert_eq!(explicit.level_name(true), "Ultra");
    }

    #[test]
    fn overrides_replace_the_level_values() {
        let base = sentez_render::gpu::default_level();
        let s = RenderSettings {
            shadow_map: "4096".into(),
            msaa: "Off".into(),
            ..RenderSettings::default()
        };
        let level = s.level(base, false);
        assert_eq!(level.shadow_map, 4096);
        assert_eq!(level.msaa, 1);
        let auto = RenderSettings::default().level(base, false);
        assert_eq!(auto.shadow_map, base.shadow_map);
        assert_eq!(auto.msaa, base.msaa);
    }

    #[test]
    fn settings_round_trip_through_toml() {
        let s = RenderSettings {
            quality: "Medium".into(),
            max_fps: 60,
            vsync: false,
            ..RenderSettings::default()
        };
        let text = toml::to_string_pretty(&s).unwrap();
        let back: RenderSettings = toml::from_str(&text).unwrap();
        assert_eq!(s, back);
    }

    #[test]
    fn fps_limit_becomes_a_frame_interval() {
        let s = RenderSettings {
            max_fps: 30,
            ..RenderSettings::default()
        };
        assert_eq!(
            s.frame_interval(),
            Some(std::time::Duration::from_nanos(33_333_333))
        );
        let s = RenderSettings {
            max_fps: 60,
            ..RenderSettings::default()
        };
        assert_eq!(
            s.frame_interval(),
            Some(std::time::Duration::from_nanos(16_666_666))
        );
        assert_eq!(RenderSettings::default().frame_interval(), None);
    }

    #[test]
    fn backend_choice_maps_to_a_mask() {
        let b = |v: &str| {
            RenderSettings {
                backend: v.into(),
                ..RenderSettings::default()
            }
            .backends()
        };
        assert_eq!(b("Auto"), None);
        assert_eq!(b("Dx12"), Some(wgpu::Backends::DX12));
        assert_eq!(b("Vulkan"), Some(wgpu::Backends::VULKAN));
    }
}
