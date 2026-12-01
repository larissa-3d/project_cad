//! The cross that closes what it stands on.

use egui::{Button, Response, Ui, Vec2};

use crate::ui::icon::{self, IconSize};

/// The side of the square the cross stands in, as
/// `docs/redesign/source/preferences.html` draws it.
const SIDE: f32 = 30.0;

/// The `close` icon alone, framed only under the pointer, called `name` for
/// whoever cannot see it.
pub fn close_button(ui: &mut Ui, name: &str) -> Response {
    let cross = icon::CLOSE.image(IconSize::Small).alt_text(name);
    ui.add(
        Button::new(cross)
            .frame_when_inactive(false)
            .image_tint_follows_text_color(true)
            .min_size(Vec2::splat(SIDE)),
    )
}
