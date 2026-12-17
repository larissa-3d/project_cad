use larissa_prefs::Profiles;
use larissa_prefs::config::{LengthUnit, UnitDisplay, ViewportCorner};

use crate::lang::Catalogue;
use crate::ui::slider::{slider, slider_saying};
use crate::ui::switch::switch;
use crate::wording;

use super::labelled_choice;

pub(super) fn section(ui: &mut egui::Ui, profiles: &mut Profiles, lang: &Catalogue) -> bool {
    let before = profiles.active().viewport;
    let config = &mut profiles.active_mut().viewport;

    ui.heading(lang.t("settings.viewport.cube"));
    corner_picker(
        ui,
        &lang.t("settings.viewport.corner"),
        &mut config.cube_corner,
    );
    slider(
        ui,
        &mut config.cube_size,
        40.0..=200.0,
        &lang.t("settings.viewport.cube_size"),
    );
    slider(
        ui,
        &mut config.cube_margin,
        0.0..=64.0,
        &lang.t("settings.viewport.cube_margin"),
    );

    ui.add_space(10.0);
    ui.heading(lang.t("settings.viewport.grid"));
    slider(
        ui,
        &mut config.grid_pixel_spacing,
        12.0..=160.0,
        &lang.t("settings.viewport.grid_spacing"),
    );
    switch(
        ui,
        &mut config.grid_snap,
        &lang.t("settings.viewport.grid_snap"),
    );
    slider(
        ui,
        &mut config.grid_snap_divisions,
        1..=16,
        &lang.t("settings.viewport.grid_divisions"),
    );
    slider(
        ui,
        &mut config.grid_snap_pixels,
        1.0..=48.0,
        &lang.t("settings.viewport.grid_snap_reach"),
    );
    ui.add(
        egui::Slider::new(&mut config.segment_snap_pixels, 1.0..=48.0)
            .text(lang.t("settings.viewport.segment_snap_reach"))
            .clamping(egui::SliderClamping::Never),
    )
    .on_hover_text(lang.t("settings.viewport.segment_snap_hint"));

    ui.add_space(10.0);
    ui.heading(lang.t("settings.viewport.ruler"));
    switch(
        ui,
        &mut config.ruler_visible,
        &lang.t("settings.viewport.ruler_visible"),
    );
    corner_picker(
        ui,
        &lang.t("settings.viewport.corner"),
        &mut config.ruler_corner,
    );
    let fixed = |unit: LengthUnit| (unit.suffix().to_owned(), UnitDisplay::Fixed(unit));
    labelled_choice(
        ui,
        &lang.t("settings.viewport.unit"),
        &mut config.unit,
        &[
            (lang.t("settings.viewport.unit_auto"), UnitDisplay::Auto),
            fixed(LengthUnit::Micrometer),
            fixed(LengthUnit::Millimeter),
            fixed(LengthUnit::Centimeter),
            fixed(LengthUnit::Meter),
            fixed(LengthUnit::Kilometer),
        ],
    );

    slider_saying(
        ui,
        &mut config.measure_figures,
        larissa_prefs::config::FEWEST_FIGURES..=larissa_prefs::config::ALL_FIGURES,
        &lang.t("settings.viewport.measure_figures"),
        |figures| wording::settings::measure_figures(lang, figures as u32),
    );
    switch(
        ui,
        &mut config.measure_components,
        &lang.t("settings.viewport.measure_components"),
    );

    ui.add_space(10.0);
    ui.heading(lang.t("settings.viewport.camera"));
    ui.add(
        egui::Slider::new(&mut config.min_distance, 1e-4..=1.0)
            .logarithmic(true)
            .text(lang.t("settings.viewport.min_distance")),
    );
    ui.add(
        egui::Slider::new(&mut config.max_distance, 1e3..=1e10)
            .logarithmic(true)
            .text(lang.t("settings.viewport.max_distance")),
    );

    before != profiles.active().viewport
}

fn corner_picker(ui: &mut egui::Ui, label: &str, corner: &mut ViewportCorner) {
    labelled_choice(
        ui,
        label,
        corner,
        &[
            ("↖", ViewportCorner::TopLeft),
            ("↗", ViewportCorner::TopRight),
            ("↙", ViewportCorner::BottomLeft),
            ("↘", ViewportCorner::BottomRight),
        ],
    );
}
