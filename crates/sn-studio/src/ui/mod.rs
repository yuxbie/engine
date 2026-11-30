//! Look and feel shared by every widget: palette, fonts, icons.

mod fonts;
pub mod icons;
mod theme;
pub mod widgets;

pub use theme::{dock_style, rgb};

pub fn install(ctx: &egui::Context) {
    fonts::install(ctx);
    theme::apply(ctx);
}
