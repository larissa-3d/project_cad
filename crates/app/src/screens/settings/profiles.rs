use std::path::{Path, PathBuf};

use cao_prefs::Profiles;
use cao_prefs::settings::{DEFAULT_PROFILE, PROFILE_EXTENSION, Profile};

use crate::adapters::files::DiskFiles;
use crate::lang::Catalogue;
use crate::ui::text_edit::text_edit;
use crate::wording::settings::profile;

use super::{SettingsEditor, choice};

pub(super) fn section(
    ui: &mut egui::Ui,
    profiles: &mut Profiles,
    editor: &mut SettingsEditor,
    lang: &Catalogue,
) -> bool {
    let mut touched = false;

    ui.label(lang.t("settings.profiles.intro"));
    ui.add_space(6.0);

    let names: Vec<String> = profiles.names().map(str::to_string).collect();
    let active = profiles.active_name().to_string();
    let shown: Vec<(String, usize)> = names
        .iter()
        .enumerate()
        .map(|(at, key)| (profile(lang, key), at))
        .collect();
    let mut chosen = names
        .iter()
        .position(|key| *key == active)
        .unwrap_or(usize::MAX);
    if choice(ui, &mut chosen, &shown) {
        touched |= profiles.switch_to(&names[chosen]);
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        text_edit(
            ui,
            &mut editor.new_profile_name,
            160.0,
            &lang.t("settings.profiles.name_hint"),
        );
        if ui.button(lang.t("settings.profiles.duplicate")).clicked() {
            touched |= duplicate_active(profiles, editor, lang);
        }
        ui.add_enabled_ui(removable(profiles), |ui| {
            if ui.button(lang.t("settings.profiles.remove")).clicked() {
                touched |= remove_active(profiles);
            }
        });
    });

    ui.add_space(12.0);
    ui.heading(lang.t("settings.profiles.share"));
    ui.horizontal(|ui| {
        text_edit(
            ui,
            &mut editor.profile_path,
            320.0,
            &lang.t_with(
                "settings.profiles.path_hint",
                &[("extension", PROFILE_EXTENSION)],
            ),
        );
        if ui.button(lang.t("settings.profiles.export")).clicked() {
            let path = PathBuf::from(editor.profile_path.trim());
            export_active(profiles, editor, lang, &path);
        }
        if ui.button(lang.t("settings.profiles.import")).clicked() {
            let path = PathBuf::from(editor.profile_path.trim());
            touched |= import(profiles, editor, lang, &path);
        }
    });

    ui.add_space(12.0);
    ui.separator();
    if ui
        .button(lang.t("settings.profiles.reset"))
        .on_hover_text(lang.t("settings.profiles.reset_hint"))
        .clicked()
    {
        profiles.reset_active();
        let named = profile(lang, &active);
        editor.notice = Some(lang.t_with("settings.profiles.reset_done", &[("name", &named)]));
        touched = true;
    }

    touched
}

/// Copies the profile in use under the name typed on the « Profils » page, or
/// « {name} (copie) » when none was, and puts the copy in use. The page's
/// button and the header's both do it.
pub(super) fn duplicate_active(
    profiles: &mut Profiles,
    editor: &mut SettingsEditor,
    lang: &Catalogue,
) -> bool {
    let name = if editor.new_profile_name.trim().is_empty() {
        lang.t_with(
            "settings.profiles.copy_of",
            &[("name", &profile(lang, profiles.active_name()))],
        )
    } else {
        editor.new_profile_name.trim().to_string()
    };
    let created = profiles.duplicate_active(&name);
    editor.notice = Some(lang.t_with(
        "settings.profiles.created",
        &[("name", &profile(lang, &created))],
    ));
    editor.new_profile_name.clear();
    true
}

/// Whether the profile in use may be deleted: every one but the default.
pub(super) fn removable(profiles: &Profiles) -> bool {
    profiles.active_name() != DEFAULT_PROFILE
}

pub(super) fn remove_active(profiles: &mut Profiles) -> bool {
    let active = profiles.active_name().to_owned();
    profiles.remove(&active)
}

/// Writes the profile in use to `path`, and says where, or what went wrong.
pub(super) fn export_active(
    profiles: &Profiles,
    editor: &mut SettingsEditor,
    lang: &Catalogue,
    path: &Path,
) {
    editor.notice = Some(match profiles.active_profile().export(&DiskFiles, path) {
        Ok(()) => lang.t_with(
            "settings.profiles.written",
            &[("path", &path.display().to_string())],
        ),
        Err(err) => crate::wording::storage::say(lang, &err),
    });
}

/// Adds the profile written at `path` and puts it in use, and says which, or
/// what went wrong. Returns whether one was added.
pub(super) fn import(
    profiles: &mut Profiles,
    editor: &mut SettingsEditor,
    lang: &Catalogue,
    path: &Path,
) -> bool {
    let (notice, added) = match Profile::import(&DiskFiles, path) {
        Ok(profile) => {
            let name = profiles.add(profile);
            let said = lang.t_with("settings.profiles.imported", &[("name", &name)]);
            (said, true)
        }
        Err(err) => (crate::wording::storage::say(lang, &err), false),
    };
    editor.notice = Some(notice);
    added
}
