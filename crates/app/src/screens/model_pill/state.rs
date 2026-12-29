use larissa_part::{Hold, Holder, PartDocument};

use crate::lang::Catalogue;
use crate::screens::sketch_pill::BOTTOM_BELOW_THE_EDGE;
use crate::ui::theme::tokens::SPACING_L;
use crate::wording::hold;

/// Whether the user stopped the models that work here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    AtWork,
    Stopped,
}

/// What a button of a pill asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asks {
    Stop,
    LetGoOn,
    /// Give back to the user what that model holds.
    TakeBack(Holder),
    /// Show the step opened by the operation of that number.
    Show(u32),
}

/// What a pill reads, and its buttons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelPill {
    pub says: String,
    pub buttons: Vec<(String, Asks)>,
}

/// The pills from the top down: one for each model that holds something, or one
/// for all of them, with the way to stop them on the first; then what they left
/// `broken`, whose button shows the first. None with no model there and nothing
/// broken.
pub fn pills(
    stands: Option<Standing>,
    part: &PartDocument,
    broken: &[u32],
    lang: &Catalogue,
) -> Vec<ModelPill> {
    let mut pills: Vec<ModelPill> = part
        .holders()
        .into_iter()
        .filter_map(|by| Some(held(lang, part, by, part.held_by(by)?)))
        .collect();
    let of_them_all = stands.map(|stands| match stands {
        Standing::AtWork => ("model_pill.at_work", "model_pill.stop", Asks::Stop),
        Standing::Stopped => ("model_pill.stopped", "model_pill.let_go_on", Asks::LetGoOn),
    });
    if let Some((says, button, asks)) = of_them_all {
        if pills.is_empty() {
            pills.push(ModelPill {
                says: lang.t(says),
                buttons: Vec::new(),
            });
        }
        pills[0].buttons.push((lang.t(button), asks));
    }
    pills.extend(broken.first().map(|first| ModelPill {
        says: hold::broke(lang, part, broken),
        buttons: vec![(lang.t("hold.show"), Asks::Show(*first))],
    }));
    pills
}

fn held(lang: &Catalogue, part: &PartDocument, by: Holder, held: Hold) -> ModelPill {
    ModelPill {
        says: hold::works_on(lang, part, held),
        buttons: vec![(lang.t("hold.take_back"), Asks::TakeBack(by))],
    }
}

/// The part of `view` whose top centre a pill that wide stands at: to the left
/// of `another`, or under it when the view is too narrow for the two.
pub fn beside(another: egui::Rect, width: f32, view: egui::Rect) -> egui::Rect {
    let middle = another.left() - SPACING_L - width / 2.0;
    if middle - width / 2.0 < view.left() {
        return under(view, 1);
    }
    let half = middle - view.left();
    egui::Rect::from_x_y_ranges(middle - half..=middle + half, view.y_range())
}

/// What is left of `view` under that many rows of pills.
pub fn under(view: egui::Rect, rows: usize) -> egui::Rect {
    let mut under = view;
    under.min.y += rows as f32 * BOTTOM_BELOW_THE_EDGE;
    under
}
