//! The key a command answers to, written as C14 of
//! `docs/redesign/components.md` writes a key, on a button that is pressed to
//! change it.

use egui::{Button, Response, RichText, Ui};

use crate::ui::theme::tokens::TYPOGRAPHY_SIZES_MONO_VALUE;

/// `said` in monospace on a button, standing selected while `waiting` for the
/// next key. A click on it is handed back.
pub fn key_button(ui: &mut Ui, said: &str, waiting: bool) -> Response {
    let said = RichText::new(said)
        .monospace()
        .size(TYPOGRAPHY_SIZES_MONO_VALUE);
    ui.add(Button::new(said).selected(waiting))
}
