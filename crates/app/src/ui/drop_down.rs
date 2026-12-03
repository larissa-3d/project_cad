//! A field showing one of its choices, which drops the list of all of them
//! under it when clicked.

use egui::{ComboBox, RichText, Ui};

use crate::ui::theme::tokens::{TEXT_SUBDUED, TYPOGRAPHY_SIZES_BUTTON};

/// How wide the field stands at least, as
/// `docs/redesign/source/preferences.html` draws the « Profil » list.
const WIDTH: f32 = 160.0;

/// The field showing `choices[chosen]`, `label` beside it and naming it for
/// whoever cannot see it: after it in a row laid left to right, before it in
/// one laid right to left, as egui lays a labelled list. Hands back the choice
/// picked in the list, if one was.
pub fn drop_down(ui: &mut Ui, label: &str, choices: &[String], chosen: usize) -> Option<usize> {
    let mut picked = None;
    let label = RichText::new(label)
        .size(TYPOGRAPHY_SIZES_BUTTON)
        .color(TEXT_SUBDUED);
    let shown = choices.get(chosen).cloned().unwrap_or_default();
    ComboBox::from_label(label)
        .selected_text(shown)
        .width(WIDTH)
        .show_ui(ui, |ui| {
            for (at, choice) in choices.iter().enumerate() {
                if ui.selectable_label(at == chosen, choice).clicked() {
                    picked = Some(at);
                }
            }
        });
    picked
}
