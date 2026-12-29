//! The home screen, drawn, and what is asked of it carried out.

use super::CaoApp;
use crate::adapters::files::DiskFiles;
use crate::screens;
use crate::screens::start_menu::StartMenuAction;

impl CaoApp {
    pub(super) fn show_start_menu(&mut self, ui: &mut egui::Ui) {
        // Always here: choosing a part is the whole of what this screen is for.
        if self.show_the_library(ui) {
            return;
        }
        let settings = self.remembered.lang().t("app.settings");
        let about = self.remembered.lang().t("app.about");
        egui::Panel::bottom("start_menu_settings").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button(settings).clicked() {
                    self.settings_open = true;
                }
                if ui.button(about).clicked() {
                    self.about_open = !self.about_open;
                }
            });
        });
        let action = screens::start_menu::show(
            ui,
            &mut self.start_menu,
            self.remembered.recents(),
            &self.explorer,
            self.remembered.lang(),
            &DiskFiles,
        );

        match action {
            StartMenuAction::CreateNew { name, folder } => self.create_new_part(name, folder),
            StartMenuAction::Open(path) => self.open_part(path),
            StartMenuAction::Import => self.import(),
            StartMenuAction::None => {}
        }
    }
}
