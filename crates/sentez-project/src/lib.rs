//! Everything about getting a place on and off disk.
//!
//! * `place`     — the `.snplace` JSON format (stable key order, git-friendly).
//! * `textprops` — human-writable property values (`Size = [4,1,2]`) used by templates and,
//!                 later, Rojo-style folder projects.
//! * `templates` — "New place" templates from `data/templates/*.toml`.
//! * `pack`      — appending a place to a player executable: the "export to .exe" step.

pub mod pack;
pub mod place;
pub mod templates;
pub mod textprops;

use sentez_types::Variant;

#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid place file: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unsupported place format version {0}")]
    Version(u32),
    #[error("{0}")]
    Other(String),
}

/// Convenience used by tests and templates.
pub fn string(s: &str) -> Variant {
    Variant::String(s.to_owned())
}
