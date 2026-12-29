use crate::screens::sketch_pill;
use crate::ui::pill::{floating_pill, note};
use crate::ui::primary_button::HEIGHT;
use crate::ui::secondary_button::secondary_button;
use crate::ui::theme::tokens::TEXT_BUTTON;

use super::state::{Asks, ModelPill, beside, under};

/// Draws the pills one under the other from the top centre of `view`, beside
/// the one of a sketch when `a_sketch_is_open`, and says which button was
/// clicked.
pub fn show(
    ctx: &egui::Context,
    (view, a_sketch_is_open): (egui::Rect, bool),
    pills: &[ModelPill],
) -> Option<Asks> {
    let id = |rank: usize| egui::Id::new(("model_pill", rank));
    let width = |rank: usize| {
        let size = egui::AreaState::load(ctx, id(rank)).and_then(|pill| pill.size);
        size.map_or(0.0, |size| size.x)
    };
    let another = sketch_pill::where_it_stands(ctx).filter(|_| a_sketch_is_open);
    let widest = (0..pills.len()).map(width).fold(0.0, f32::max);
    let around = another.map_or(view, |another| beside(another, widest, view));
    let mut asked = None;
    for (rank, pill) in pills.iter().enumerate() {
        floating_pill(ctx, id(rank), under(around, rank), HEIGHT, |ui| {
            note(ui, &pill.says, TEXT_BUTTON);
            for (button, asks) in &pill.buttons {
                if secondary_button(ui, true, button).clicked() {
                    asked = Some(*asks);
                }
            }
        });
    }
    asked
}
