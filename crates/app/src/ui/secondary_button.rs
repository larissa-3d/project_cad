use egui::{Button, Context, Response, Style, TextStyle, Ui};

use crate::ui::theme::tokens::TEXT_BUTTON;

/// An action beside the main one, as C15 of `docs/redesign/components.md`
/// draws its secondary button: transparent within a border, which the theme
/// gives every button at rest. Greyed, and deaf to a click, while it would do
/// nothing.
pub fn secondary_button(ui: &mut Ui, enabled: bool, label: &str) -> Response {
    ui.add_enabled(enabled, Button::new(label))
}

/// How wide that button is laid in that style, for whoever lays it to keep free
/// what it needs.
pub fn secondary_button_width(ctx: &Context, style: &Style, label: &str) -> f32 {
    let font = TextStyle::Button.resolve(style);
    let laid = ctx.fonts_mut(|fonts| fonts.layout_no_wrap(label.to_string(), font, TEXT_BUTTON));
    laid.size().x + 2.0 * style.spacing.button_padding.x
}
