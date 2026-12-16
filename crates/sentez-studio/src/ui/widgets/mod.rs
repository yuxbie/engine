//! Shared editor controls. Panels and chrome compose these instead of painting controls.

mod bitset;
mod brick_color;
mod cell;
mod checkbox;
mod class_row;
mod context_menu;
mod dropdown;
mod icon_button;
mod log_view;
mod menu;
mod property_row;
mod reference_picker;
mod ribbon_bar;
mod ribbon_button;
mod search;
mod section_header;
mod sequence_editor;
mod slider;
mod snap;
mod splitter;
mod status_bar;
mod swatch;
mod tabs;
mod tree_drag;
mod tree_row;

use crate::actions::ActionState;

pub type ActionStateFn<'a> = &'a dyn Fn(&str) -> ActionState;

pub use bitset::bitset_editor;
pub use brick_color::brick_color_editor;
pub use cell::{cell, CellEvent};
pub use checkbox::{checkbox, CheckState};
pub use class_row::class_row;
pub use context_menu::{context_menu_entry, dock_tab_context, DockTabAction};
pub use dropdown::dropdown;
pub use icon_button::{icon_button, tinted_icon_button};
pub use log_view::log_lines;
pub use menu::{menu_bar, menu_row, text_width, RowStyle};
pub use property_row::{property_row, property_text};
pub use reference_picker::{reference_picker, ReferenceChoice};
pub use ribbon_bar::ribbon;
pub use ribbon_button::{ribbon_button, ButtonSpec};
pub use search::search_clear;
pub use section_header::section_header;
pub use sequence_editor::{color_sequence_editor, number_sequence_editor};
pub use slider::number_slider;
pub use snap::{snap_widget, RibbonControls};
pub use splitter::column_splitter;
pub use status_bar::{status_bar, StatusBarState};
pub use swatch::swatch_picker;
pub use tabs::ribbon_tabs;
pub use tree_drag::{drag_label, drop_marker, zone, Zone};
pub use tree_row::{tree_row, TreeRowSpec};
