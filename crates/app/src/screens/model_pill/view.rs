use crate::ui::over_the_view;
use crate::ui::pill::{note, pill_from};
use crate::ui::primary_button::HEIGHT;
use crate::ui::secondary_button::secondary_button;
use crate::ui::theme::tokens::TEXT_BUTTON;

use super::state::{Asks, ModelPill, room_for};

/// Draws the pills one under the other from the top centre of `view`, clear of
/// the orientation `cube` and of what floats there already, and says which
/// button was clicked.
pub fn show(
    ctx: &egui::Context,
    (view, cube): (egui::Rect, egui::Rect),
    pills: &[ModelPill],
) -> Option<Asks> {
    let mut taken = over_the_view::all(ctx);
    taken.push(cube);
    let (mut above, mut asked) = (None, None);
    for (rank, pill) in pills.iter().enumerate() {
        let id = egui::Id::new(("model_pill", rank));
        // The size it had the frame before, as every pill is laid by.
        let size = egui::AreaState::load(ctx, id).and_then(|pill| pill.size);
        let room = room_for(size.unwrap_or_default(), above, view, &taken);
        let (at, ()) = pill_from(ctx, id, (room.center_top(), view), HEIGHT, |ui| {
            note(ui, &pill.says, TEXT_BUTTON);
            for (button, asks) in &pill.buttons {
                if secondary_button(ui, true, button).clicked() {
                    asked = Some(*asks);
                }
            }
        });
        above = Some(at);
    }
    asked
}
