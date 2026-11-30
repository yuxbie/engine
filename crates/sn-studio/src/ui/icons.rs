//! Tabler icon glyphs (MIT) drawn by name from the bundled icon fonts.

use super::fonts::{FILLED_FAMILY, OUTLINE_FAMILY};
use egui::{Align2, Color32, FontFamily, FontId, Painter, Rect};
use std::collections::HashMap;
use std::sync::OnceLock;

fn parse(text: &'static str) -> HashMap<&'static str, char> {
    text.lines()
        .filter_map(|l| {
            let (name, hex) = l.split_once(' ')?;
            Some((name, char::from_u32(u32::from_str_radix(hex, 16).ok()?)?))
        })
        .collect()
}

fn outline() -> &'static HashMap<&'static str, char> {
    static T: OnceLock<HashMap<&'static str, char>> = OnceLock::new();
    T.get_or_init(|| parse(include_str!("../../../../data/icons/tabler/codepoints.txt")))
}

fn filled() -> &'static HashMap<&'static str, char> {
    static T: OnceLock<HashMap<&'static str, char>> = OnceLock::new();
    T.get_or_init(|| {
        parse(include_str!(
            "../../../../data/icons/tabler/codepoints-filled.txt"
        ))
    })
}

/// A `-filled` suffix selects the solid icon font.
fn glyph(name: &str) -> Option<(char, &'static str)> {
    if let Some(base) = name.strip_suffix("-filled") {
        return filled().get(base).map(|c| (*c, FILLED_FAMILY));
    }
    outline().get(name).map(|c| (*c, OUTLINE_FAMILY))
}

#[cfg(test)]
pub fn has(name: &str) -> bool {
    glyph(name).is_some()
}

pub fn paint(painter: &Painter, rect: Rect, name: &str, color: Color32) {
    let Some((ch, family)) = glyph(name) else {
        return;
    };
    let size = rect.width().min(rect.height());
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        ch,
        FontId::new(size, FontFamily::Name(family.into())),
        color,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;

    #[test]
    fn every_icon_named_in_data_exists_in_the_bundled_set() {
        let rb = config::ribbon();
        let mut names: Vec<&str> = config::all_icon_names();
        names.push(&rb.snap.mode_icon);
        for tab in &rb.tab {
            names.extend(tab.item.iter().filter_map(|i| i.icon.as_deref()));
        }
        names.extend([
            "player-play-filled",
            "player-pause-filled",
            "player-stop-filled",
            "check",
            "chevron-down",
            "chevron-right",
            "trash",
            "settings",
            "arrows-move",
            "rotate-clockwise-2",
        ]);
        let missing: Vec<&str> = names.into_iter().filter(|n| !has(n)).collect();
        assert!(missing.is_empty(), "not in Tabler: {missing:?}");
    }
}
