use crate::ui::over_the_view;
use crate::ui::pill::{FLOATING_SIDES, note_within, pill_from};
use crate::ui::primary_button::HEIGHT;
use crate::ui::secondary_button::{secondary_button, secondary_button_width};
use crate::ui::theme::tokens::{SPACING_XXL, TEXT_BUTTON};

use super::state::{Asks, ModelPill, room_for, widest_in};

/// Draws the pills one under the other from the top centre of `view`, clear of
/// the orientation `cube` and of what floats there already, and says which
/// button was clicked. A view with no room left for one goes without it and
/// those after it, which matter less.
pub fn show(
    ctx: &egui::Context,
    (view, cube): (egui::Rect, egui::Rect),
    pills: &[ModelPill],
) -> Option<Asks> {
    let style = ctx.global_style();
    let mut taken = over_the_view::all(ctx);
    taken.push(cube);
    let (mut above, mut asked) = (None, None);
    for (rank, pill) in pills.iter().enumerate() {
        let id = egui::Id::new(("model_pill", rank));
        // The size it had the frame before, as every pill is laid by.
        let size = egui::AreaState::load(ctx, id).and_then(|pill| pill.size);
        let Some(room) = room_for(size.unwrap_or_default(), above, view, &taken) else {
            break;
        };
        let labels = pill.buttons.iter();
        let buttons =
            labels.map(|(label, _)| SPACING_XXL + secondary_button_width(ctx, &style, label));
        let widest = widest_in(view) - FLOATING_SIDES - buttons.sum::<f32>();
        let says = note_within(ctx, &pill.says, TEXT_BUTTON, widest);
        let height = says.size().y.max(HEIGHT);
        let (at, ()) = pill_from(ctx, id, (room.center_top(), view), height, |ui| {
            ui.label(says);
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
