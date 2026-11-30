//! Tabler Icons (MIT, see data/fonts/TABLER-LICENSE) drawn by name. Every ribbon, menu and Explorer
//! icon comes from this one family. A `-filled` suffix selects the filled font.

use egui::{Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Painter, Rect};
use std::collections::HashMap;
use std::sync::OnceLock;

const OUTLINE_FONT: &[u8] = include_bytes!("../../../data/fonts/tabler-icons.ttf");
const FILLED_FONT: &[u8] = include_bytes!("../../../data/fonts/tabler-icons-filled.ttf");
const FILLED_SUFFIX: &str = "-filled";

fn outline_family() -> FontFamily {
    FontFamily::Name("tabler".into())
}

fn filled_family() -> FontFamily {
    FontFamily::Name("tabler-filled".into())
}

fn table(text: &'static str) -> HashMap<&'static str, char> {
    text.lines()
        .filter_map(|l| {
            let (name, code) = l.split_once(' ')?;
            Some((
                name,
                char::from_u32(u32::from_str_radix(code.trim(), 16).ok()?)?,
            ))
        })
        .collect()
}

fn outline() -> &'static HashMap<&'static str, char> {
    static T: OnceLock<HashMap<&'static str, char>> = OnceLock::new();
    T.get_or_init(|| table(include_str!("../../../data/fonts/tabler-codepoints.txt")))
}

fn filled() -> &'static HashMap<&'static str, char> {
    static T: OnceLock<HashMap<&'static str, char>> = OnceLock::new();
    T.get_or_init(|| {
        table(include_str!(
            "../../../data/fonts/tabler-filled-codepoints.txt"
        ))
    })
}

pub fn install(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();
    defs.font_data
        .insert("tabler".into(), FontData::from_static(OUTLINE_FONT));
    defs.font_data
        .insert("tabler-filled".into(), FontData::from_static(FILLED_FONT));
    defs.families
        .insert(outline_family(), vec!["tabler".into()]);
    defs.families
        .insert(filled_family(), vec!["tabler-filled".into()]);
    ctx.set_fonts(defs);
}

pub fn glyph(name: &str) -> Option<(char, FontFamily)> {
    match name.strip_suffix(FILLED_SUFFIX) {
        Some(base) => filled().get(base).map(|c| (*c, filled_family())),
        None => outline().get(name).map(|c| (*c, outline_family())),
    }
}

pub fn paint(painter: &Painter, rect: Rect, name: &str, color: Color32) {
    if let Some((ch, family)) = glyph(name) {
        let size = rect.width().min(rect.height());
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            ch,
            FontId::new(size, family),
            color,
        );
    }
}
