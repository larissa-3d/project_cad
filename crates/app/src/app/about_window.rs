use super::CaoApp;
use crate::ui::close_button::close_button;

impl CaoApp {
    /// The about box, in a window over whatever is open, as the preferences
    /// are.
    pub(super) fn show_about(&mut self, ui: &mut egui::Ui) {
        if !self.about_open {
            return;
        }
        let lang = self.remembered.lang();
        egui::Window::new(lang.t("app.about_window"))
            .collapsible(false)
            .resizable(false)
            .show(ui.ctx(), |ui| {
                if close_button(ui, &lang.t("panel.close")).clicked() {
                    self.about_open = false;
                }
            });
    }
}

/// The version the about box reads: the release tag without its leading `v`,
/// or the package's own version when the build was given no tag.
pub fn version_shown<'a>(tag: Option<&'a str>, package: &'a str) -> &'a str {
    tag.map(|tag| tag.strip_prefix('v').unwrap_or(tag))
        .filter(|version| !version.is_empty())
        .unwrap_or(package)
}
