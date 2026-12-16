//! Window chrome composition; controls live in `ui::widgets`.

mod top_row;

pub use crate::ui::widgets::{menu_bar, ribbon, RibbonControls};
pub use top_row::top_row;

pub type StateFn<'a> = crate::ui::widgets::ActionStateFn<'a>;
