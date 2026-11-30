/// Chrome selections that live outside the editor session: ribbon tab and run type.
#[derive(Default)]
pub struct UiState {
    pub tab: usize,
    pub run_type: usize,
}
