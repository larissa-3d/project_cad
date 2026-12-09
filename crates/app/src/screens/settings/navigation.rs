use larissa_prefs::Profiles;
use larissa_prefs::config::{NavigationPreset, TrackpadGesture};

use crate::lang::Catalogue;
use crate::ui::slider::slider;
use crate::ui::switch::switch;

use super::labelled_choice;

pub(super) fn section(ui: &mut egui::Ui, profiles: &mut Profiles, lang: &Catalogue) -> bool {
    let before = profiles.active().viewport;
    let config = &mut profiles.active_mut().viewport;

    ui.heading(lang.t("settings.navigation.mouse"));
    labelled_choice(
        ui,
        &lang.t("settings.navigation.preset"),
        &mut config.navigation,
        &[
            (
                lang.t("settings.navigation.preset.fusion360"),
                NavigationPreset::Fusion360,
            ),
            (
                lang.t("settings.navigation.preset.solidworks"),
                NavigationPreset::SolidWorks,
            ),
            (
                lang.t("settings.navigation.preset.blender"),
                NavigationPreset::Blender,
            ),
        ],
    );
    slider(
        ui,
        &mut config.orbit_sensitivity,
        0.001..=0.05,
        &lang.t("settings.navigation.orbit_speed"),
    );
    slider(
        ui,
        &mut config.wheel_zoom_sensitivity,
        0.01..=1.0,
        &lang.t("settings.navigation.wheel_zoom"),
    );

    ui.add_space(10.0);
    ui.heading(lang.t("settings.navigation.trackpad"));
    gesture_picker(
        ui,
        &lang.t("settings.navigation.scroll"),
        &mut config.trackpad.scroll,
        lang,
    );
    gesture_picker(
        ui,
        &lang.t("settings.navigation.shift_scroll"),
        &mut config.trackpad.shift_scroll,
        lang,
    );
    switch(
        ui,
        &mut config.trackpad.pinch_zooms,
        &lang.t("settings.navigation.pinch_zooms"),
    );
    slider(
        ui,
        &mut config.trackpad.scroll_sensitivity,
        0.1..=4.0,
        &lang.t("settings.navigation.scroll_sensitivity"),
    );
    slider(
        ui,
        &mut config.zoom_sensitivity,
        0.0001..=0.01,
        &lang.t("settings.navigation.scroll_zoom"),
    );

    before != profiles.active().viewport
}

fn gesture_picker(ui: &mut egui::Ui, label: &str, gesture: &mut TrackpadGesture, lang: &Catalogue) {
    let named = |key: &str, value| (lang.t(key), value);
    labelled_choice(
        ui,
        label,
        gesture,
        &[
            named("settings.navigation.gesture.pan", TrackpadGesture::Pan),
            named("settings.navigation.gesture.orbit", TrackpadGesture::Orbit),
            named("settings.navigation.gesture.zoom", TrackpadGesture::Zoom),
            named(
                "settings.navigation.gesture.ignore",
                TrackpadGesture::Ignore,
            ),
        ],
    );
}
