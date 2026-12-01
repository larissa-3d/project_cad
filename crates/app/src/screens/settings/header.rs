//! The head of the preferences, over the navigation and the page: their title
//! on the left; on the right the profile in use, chosen from a list, what can
//! be done with it, and the cross that closes them.

use cao_prefs::{PROFILE_EXTENSION, Profiles};
use egui::{Align, Layout};

use crate::lang::Catalogue;
use crate::ports::file_dialogs::FileDialogs;
use crate::ui::close_button::close_button;
use crate::ui::drop_down::drop_down;
use crate::ui::icon;
use crate::ui::secondary_button::secondary_button;
use crate::ui::window_title::window_title;
use crate::wording::settings::profile;

use super::SettingsEditor;
use super::profiles::{duplicate_active, export_active, import, removable, remove_active};

/// Draws the header. Returns true when the profiles changed; `open` turns
/// false when the cross is pressed. A profile is exported to the place
/// `dialogs` names, and imported from the file it names.
pub(super) fn header(
    ui: &mut egui::Ui,
    profiles: &mut Profiles,
    editor: &mut SettingsEditor,
    lang: &Catalogue,
    open: &mut bool,
    dialogs: &dyn FileDialogs,
) -> bool {
    let mut touched = false;
    ui.horizontal_centered(|ui| {
        window_title(ui, icon::PREFERENCES, &lang.t("app.settings_window"));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if close_button(ui, &lang.t("panel.close")).clicked() {
                *open = false;
            }
            if secondary_button(ui, removable(profiles), &lang.t("settings.header.remove"))
                .clicked()
            {
                touched |= remove_active(profiles);
            }
            if secondary_button(ui, true, &lang.t("settings.header.import")).clicked()
                && let Some(path) = dialogs.open_from(PROFILE_EXTENSION)
            {
                touched |= import(profiles, editor, lang, &path);
            }
            if secondary_button(ui, true, &lang.t("settings.header.export")).clicked() {
                let suggested = profile(lang, profiles.active_name());
                if let Some(path) = dialogs.save_to(&suggested, PROFILE_EXTENSION) {
                    export_active(profiles, editor, lang, &path);
                }
            }
            if secondary_button(ui, true, &lang.t("settings.header.duplicate")).clicked() {
                touched |= duplicate_active(profiles, editor, lang);
            }

            let names: Vec<String> = profiles.names().map(str::to_owned).collect();
            let shown: Vec<String> = names.iter().map(|name| profile(lang, name)).collect();
            let chosen = names
                .iter()
                .position(|name| name == profiles.active_name())
                .unwrap_or(0);
            let label = lang.t("settings.header.profile");
            if let Some(picked) = drop_down(ui, &label, &shown, chosen) {
                touched |= profiles.switch_to(&names[picked]);
            }
        });
    });
    touched
}
