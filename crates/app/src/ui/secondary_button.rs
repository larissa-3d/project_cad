use egui::{Button, Response, TextStyle, TextWrapMode, Ui, WidgetText};

/// An action beside the main one, as C15 of `docs/redesign/components.md`
/// draws its secondary button: transparent within a border, which the theme
/// gives every button at rest. Greyed, and deaf to a click, while it would do
/// nothing.
pub fn secondary_button(ui: &mut Ui, enabled: bool, label: &str) -> Response {
    ui.add_enabled(enabled, Button::new(label))
}

/// How wide that button is laid, for a bar to keep free what it needs.
pub fn secondary_button_width(ui: &Ui, label: &str) -> f32 {
    let laid = WidgetText::from(label).into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Button,
    );
    laid.size().x + 2.0 * ui.spacing().button_padding.x
}
