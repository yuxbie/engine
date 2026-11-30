//! Window chrome: menu bar, top row (test controls and ribbon tabs) and the ribbon.

mod menu_bar;
mod menu_row;
mod ribbon;
mod ribbon_button;
mod snap_widget;
mod top_row;

pub use menu_bar::menu_bar;
pub use ribbon::ribbon;
pub use snap_widget::RibbonControls;
pub use top_row::top_row;

use crate::actions::ActionState;

pub type StateFn<'a> = &'a dyn Fn(&str) -> ActionState;
