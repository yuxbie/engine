use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
pub struct Button {
    pub icon: String,
    pub label: String,
    pub action: String,
    #[serde(default)]
    pub planned: bool,
    pub active: Option<String>,
    pub classes: Option<Vec<String>>,
}

#[derive(Deserialize)]
pub struct RibbonTab {
    pub name: String,
    pub groups: Vec<Vec<Button>>,
}

#[derive(Deserialize)]
pub struct RunTypeEntry {
    pub label: String,
    pub action: String,
    pub key: Option<String>,
    #[serde(default)]
    pub planned: bool,
}

#[derive(Deserialize)]
pub struct RunTypes {
    pub items: Vec<RunTypeEntry>,
}

pub struct Ribbon {
    pub run_types: Vec<RunTypeEntry>,
    pub tabs: Vec<RibbonTab>,
}

#[derive(Deserialize)]
struct File {
    run_types: RunTypes,
    tab: Vec<RibbonTab>,
}

pub fn ribbon() -> &'static Ribbon {
    static C: OnceLock<Ribbon> = OnceLock::new();
    C.get_or_init(|| {
        let f: File = super::parse(
            include_str!("../../../../data/ui/ribbon.toml"),
            "data/ui/ribbon.toml",
        );
        Ribbon {
            run_types: f.run_types.items,
            tabs: f.tab,
        }
    })
}
