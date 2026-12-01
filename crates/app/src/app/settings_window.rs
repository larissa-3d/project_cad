use super::CaoApp;
use crate::ports::file_dialogs::FileDialogs;
use crate::screens;

impl CaoApp {
    /// The preferences, in a window over whatever is open. Kept out of the
    /// screen routing on purpose: settings apply to the whole application, and
    /// closing them must not close the part being drawn.
    pub(super) fn show_settings(&mut self, ui: &mut egui::Ui) {
        if !self.settings_open {
            return;
        }
        let mut open = true;
        let mut touched = false;

        // The header stands in for egui's title bar, and with the navigation
        // and the page keeps margins of its own, flush to the window's edges.
        let frame = egui::Frame::window(&ui.ctx().global_style()).inner_margin(0);
        egui::Window::new(self.remembered.lang().t("app.settings_window"))
            .title_bar(false)
            .default_size([1120.0, 760.0])
            .frame(frame)
            .show(ui.ctx(), |ui| {
                let (profiles, lang) = self.remembered.profiles_and_lang();
                let editor = &mut self.settings_editor;
                let dialogs = self.file_dialogs.as_ref();
                touched = screens::settings::show(ui, profiles, editor, lang, &mut open, dialogs);
            });

        self.settings_open = open;
        if touched {
            self.save_settings();
        }
    }

    /// The same application, sharing its profiles through `dialogs` rather
    /// than through the platform's own.
    pub fn with_file_dialogs(mut self, dialogs: impl FileDialogs + 'static) -> Self {
        self.file_dialogs = Box::new(dialogs);
        self
    }
}
