use crate::lang::Catalogue;
use crate::screens::sketch_pill::BOTTOM_BELOW_THE_EDGE;
use crate::ui::theme::tokens::SPACING_L;

/// Whether the user stopped the models that work here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    AtWork,
    Stopped,
}

/// What the pill reads, and its one button, which is the way to the other
/// standing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelPill {
    pub says: String,
    pub button: String,
}

impl ModelPill {
    pub fn of(stands: Standing, lang: &Catalogue) -> Self {
        let (says, button) = match stands {
            Standing::AtWork => ("model_pill.at_work", "model_pill.stop"),
            Standing::Stopped => ("model_pill.stopped", "model_pill.let_go_on"),
        };
        Self {
            says: lang.t(says),
            button: lang.t(button),
        }
    }
}

/// The part of `view` whose top centre a pill that wide stands at: to the left
/// of `another`, or under it when the view is too narrow for the two.
pub fn beside(another: egui::Rect, width: f32, view: egui::Rect) -> egui::Rect {
    let middle = another.left() - SPACING_L - width / 2.0;
    if middle - width / 2.0 < view.left() {
        let mut under = view;
        under.min.y += BOTTOM_BELOW_THE_EDGE;
        return under;
    }
    let half = middle - view.left();
    egui::Rect::from_x_y_ranges(middle - half..=middle + half, view.y_range())
}
