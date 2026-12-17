//! A row of a measure's palette: a thin bar in the row's own colour, its label
//! and, at its right, its value in the monospace face the measure's pills are
//! written in. A row stands one height whatever it says, a blank one included,
//! so that a palette made of a set number of them never changes size.

use egui::{Align, Color32, Layout, RichText, Sense, Ui, vec2};

use crate::ui::theme::tokens::{RADIUS_BUTTON, SPACING_L, TYPOGRAPHY_SIZES_BODY};

/// How tall a row stands, whatever it holds: one line of text and its air.
const ROW_HEIGHT: f32 = 22.0;

/// How wide and how tall the bar in the row's colour is drawn.
const BAR_WIDTH: f32 = 3.0;
const BAR_HEIGHT: f32 = 14.0;

/// What a row says and how: its label and its value, the colour of its bar,
/// and the inks of its label and its value.
pub struct Row<'a> {
    pub label: &'a str,
    pub value: &'a str,
    pub bar: Color32,
    pub label_ink: Color32,
    pub value_ink: Color32,
}

/// One row, across the width the palette gives it.
pub fn measure_row(ui: &mut Ui, row: &Row<'_>) {
    let size = vec2(ui.available_width(), ROW_HEIGHT);
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_size(size);
        let (bar, _) = ui.allocate_exact_size(vec2(BAR_WIDTH, BAR_HEIGHT), Sense::hover());
        ui.painter().rect_filled(bar, RADIUS_BUTTON / 2, row.bar);
        ui.add_space(SPACING_L);
        let label = RichText::new(row.label)
            .size(TYPOGRAPHY_SIZES_BODY)
            .color(row.label_ink);
        ui.label(label);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let value = RichText::new(row.value)
                .monospace()
                .size(TYPOGRAPHY_SIZES_BODY)
                .color(row.value_ink);
            ui.label(value);
        });
    });
}

/// A row with nothing in it, as tall as one that says something.
pub fn blank_row(ui: &mut Ui) {
    ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::hover());
}
