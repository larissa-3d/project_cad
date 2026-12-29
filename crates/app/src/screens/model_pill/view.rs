use crate::screens::sketch_pill;
use crate::ui::pill::{floating_pill, note};
use crate::ui::primary_button::HEIGHT;
use crate::ui::secondary_button::secondary_button;
use crate::ui::theme::tokens::TEXT_BUTTON;

use super::state::{ModelPill, beside};

/// Draws the pill at the top centre of `view`, beside the one of a sketch when
/// `a_sketch_is_open`, and says whether its button was clicked.
pub fn show(
    ctx: &egui::Context,
    (view, a_sketch_is_open): (egui::Rect, bool),
    pill: &ModelPill,
) -> bool {
    let id = egui::Id::new("model_pill");
    let width = egui::AreaState::load(ctx, id).and_then(|pill| pill.size);
    let width = width.map_or(0.0, |size| size.x);
    let around = match sketch_pill::where_it_stands(ctx).filter(|_| a_sketch_is_open) {
        Some(another) => beside(another, width, view),
        None => view,
    };
    floating_pill(ctx, id, around, HEIGHT, |ui| {
        note(ui, &pill.says, TEXT_BUTTON);
        secondary_button(ui, true, &pill.button).clicked()
    })
}
