use std::collections::BTreeMap;

use egui::{Rect, Vec2, pos2, vec2};
use larissa_part::{Hold, Holder, PartDocument};

use crate::lang::Catalogue;
use crate::ui::theme::tokens::{SPACING_L, SPACING_M, SPACING_XXL};
use crate::wording::{hold, refused};

/// How much nearer than its gap a pill may stand by the rounding of a place.
const TOUCHING: f32 = 0.01;

/// Whether the user stopped the models that work here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    AtWork,
    Stopped,
}

/// What there is to say of the models on the part.
pub struct AtWork<'a> {
    pub stands: Option<Standing>,
    /// Why each is, as it was said on the part it was refused on.
    pub blocked: &'a BTreeMap<Holder, String>,
    /// What one asked to do again, by the number of what the user undid.
    pub wants_again: Option<u32>,
    pub broken: &'a [u32],
}

/// What a button of a pill asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asks {
    Stop,
    LetGoOn,
    /// Let one that is blocked go on.
    LetOneGoOn(Holder),
    /// Let what the operation of that number did be done again.
    Allow(u32),
    /// Say no more what a model wants to do again.
    PutAside,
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
/// for all of them, with the way to stop them on the first; then why each blocked
/// one is, what one wants to do again, and what they left `broken`, whose button
/// shows the first.
pub fn pills(
    AtWork {
        stands,
        blocked,
        wants_again,
        broken,
    }: &AtWork<'_>,
    part: &PartDocument,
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
    pills.extend(blocked.iter().map(|(by, why)| ModelPill {
        says: refused::blocked(lang, why),
        buttons: vec![(lang.t("model_pill.let_go_on"), Asks::LetOneGoOn(*by))],
    }));
    pills.extend(wants_again.map(|number| ModelPill {
        says: refused::wants_again(lang, part, number),
        buttons: vec![
            (lang.t("model_pill.allow"), Asks::Allow(number)),
            (lang.t("model_pill.put_aside"), Asks::PutAside),
        ],
    }));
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

/// How wide a pill is at most: its buttons are never cut, its sentence is.
pub fn widest_in(view: Rect) -> f32 {
    view.shrink(SPACING_M).width()
}

/// Where a pill of that size stands, or nothing with no room for it: as high as
/// it can from the bottom of `above` down, the pill before it, clear of what is
/// `taken`, and there as close as it can to the middle of that one, or of the
/// view for the first.
pub fn room_for(size: Vec2, above: Option<Rect>, view: Rect, taken: &[Rect]) -> Option<Rect> {
    // The view may be narrower than it was when the pill was that wide.
    let size = vec2(size.x.min(widest_in(view)), size.y);
    let middle = above.unwrap_or(view).center().x;
    let first = above.map_or(view.top(), |above| above.bottom()) + SPACING_XXL;
    let under = taken.iter().map(|other| other.bottom() + SPACING_M);
    let mut tops: Vec<f32> = under.filter(|top| *top > first).collect();
    tops.sort_by(f32::total_cmp);
    tops.insert(0, first);
    let standing = |left: f32, top: f32| Rect::from_min_size(pos2(left, top), size);
    let inside = view.shrink(SPACING_M);
    let beside = |top: f32| {
        let beside = taken
            .iter()
            .flat_map(|other| [other.left() - SPACING_L - size.x, other.right() + SPACING_L]);
        let mut free: Vec<Rect> = [middle - size.x / 2.0]
            .into_iter()
            .chain([inside.left(), inside.right() - size.x])
            .chain(beside)
            .map(|left| standing(left, top))
            .filter(|pill| {
                let around = pill.expand2(vec2(SPACING_L, SPACING_M) - Vec2::splat(TOUCHING));
                inside.contains_rect(*pill) && !taken.iter().any(|other| around.intersects(*other))
            })
            .collect();
        let away = |pill: &Rect| (pill.center().x - middle).abs().round();
        free.sort_by(|one, other| away(one).total_cmp(&away(other)));
        free.first().copied()
    };
    tops.into_iter().find_map(beside)
}
