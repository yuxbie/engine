use super::Panel;
use crate::session::EditorSession;
use crate::viewport::Viewport;

#[derive(Default)]
pub struct ViewportPanel {
    viewport: Viewport,
}

impl Panel for ViewportPanel {
    fn ui(&mut self, ui: &mut egui::Ui, session: &mut EditorSession) {
        self.viewport.show(ui, session);
    }
}
