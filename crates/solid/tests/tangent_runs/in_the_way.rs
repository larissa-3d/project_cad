//! A rounded block with something else of the part standing near its top run,
//! and what the arithmetic leaves of it once the run is blended: the matter
//! the blend takes off less what the feature had taken of it already, summed
//! over a grid of the plan.

use std::f64::consts::FRAC_PI_4;

use glam::DVec2;
use larissa_solid::profile::Contour;
use larissa_solid::{Declined, EdgeName};

use super::{
    BOTH, Blend, EXACT, Part, box_of, ground, off_the_outline, rounded_rectangle, square, tool,
};

/// The value every blend here is asked, and the block's height.
const VALUE: f64 = 0.8;
const HIGH: f64 = 6.0;

/// How finely the plan is cut, and the share of what it is summed for that
/// such a grid leaves unsaid.
const CELLS: usize = 1500;
const GRID: f64 = 2e-2;

/// What is cut out of the block: an outline of the plan, from a height to
/// another.
pub struct Cut {
    pub outline: Contour,
    pub span: [f64; 2],
}

/// The matter a blend takes off over the plan's box between `low` and `high`,
/// as `depth` says it of a point of the plan and of the side of the square
/// cell about it.
fn summed([low, high]: [DVec2; 2], cells: usize, depth: impl Fn(DVec2, f64) -> f64) -> f64 {
    let span = high - low;
    let cell = span.max_element() / cells as f64;
    let [columns, rows] = [span.x, span.y].map(|side| (side / cell).ceil() as usize);
    let column = |x: usize| {
        let at = |y: usize| low + DVec2::new(x as f64 + 0.5, y as f64 + 0.5) * cell;
        (0..rows).map(|y| depth(at(y), cell)).sum::<f64>()
    };
    (0..columns).map(column).sum::<f64>() * cell * cell
}

/// How far back from the outline a point of the matter's side of it stands,
/// nought on the other, and the share of the cell about it on that side.
fn share_of(outline: &Contour, inside: bool, at: DVec2, cell: f64) -> (f64, f64) {
    let (off, within) = off_the_outline(outline, at);
    let back = if within == inside { off } else { -off };
    (back.max(0.0), (0.5 + back / cell).clamp(0.0, 1.0))
}

/// The matter a blend of `value` takes off the run of `part`, off the grid,
/// each cell of the plan by its own distance from the outline, and by its share
/// on the matter's side where the outline runs through it.
pub fn measured(part: &Part, blend: Blend, value: f64) -> f64 {
    let [low, high] = box_of(&part.outline);
    summed(
        [low - 2.0 * value, high + 2.0 * value],
        CELLS,
        |at, cell| {
            let (back, share) = share_of(&part.outline, part.inside, at, cell);
            share * blend.depth(value, back)
        },
    )
}

/// The block 20 by 16 and 6 high, its corners rounded by 3, less `cuts`.
pub fn block_less(cuts: &[Cut]) -> Part {
    let mut part = Part::block(ground(), rounded_rectangle([20.0, 16.0], 3.0), HIGH);
    for cut in cuts {
        let hollow = tool(&part.body, ground(), cut.outline.clone(), cut.span);
        part.body = (part.body.difference(&hollow)).expect("the feature is cut");
    }
    part.volume = part.body.volume();
    part
}

/// The matter the blend finds already gone, between the cuts, none of them
/// over another, and what it takes off, over a grid of `cells` for each.
fn gone_already((blend, value): (Blend, f64), part: &Part, cuts: &[Cut], cells: usize) -> f64 {
    let each = cuts.iter().map(|cut| {
        summed(box_of(&cut.outline), cells, |at, cell| {
            let (back, share) = share_of(&part.outline, true, at, cell);
            let (_, taken) = share_of(&cut.outline, true, at, cell);
            let under = (part.rim - blend.depth(value, back)).max(cut.span[0]);
            share * taken * (cut.span[1].min(part.rim) - under).max(0.0)
        })
    });
    each.sum()
}

/// Lays both blends on a line and on an arc of the top run of the block less
/// `cuts`, each named alone, and holds each declined `Unsupported` or built
/// sound at the volume the arithmetic leaves.
pub fn declined_or_built_right(what: &str, cuts: &[Cut]) {
    declined_or_reduced_right(what, cuts, [VALUE, VALUE]);
}

/// The same of blends asked for one value and made at another.
pub fn declined_or_reduced_right(what: &str, cuts: &[Cut], [asked, value]: [f64; 2]) {
    let part = block_less(cuts);
    for blend in BOTH {
        let gone = gone_already((blend, value), &part, cuts, CELLS);
        let taken_off = part.taken_off(blend, value);
        for run in [0, 1] {
            let what = format!("{what}, {blend:?} named by run {run}");
            let edge = [part.edge(run)];
            never_wrong(&part, &edge, (blend, asked), [taken_off, gone], &what);
        }
    }
}

/// The matter a blend of `value` of a part upright on the ground finds gone
/// into `cut` already, off a grid coarse enough for a part drawn at random.
pub fn gone_into(cut: &Cut, part: &Part, blend: (Blend, f64)) -> f64 {
    gone_already(blend, part, std::slice::from_ref(cut), 100)
}

/// Holds a blend of `edges` declined `Unsupported`, or built sound and less
/// what it takes off, `gone` of which the grid found taken already.
pub fn never_wrong(
    part: &Part,
    edges: &[EdgeName],
    (blend, value): (Blend, f64),
    [taken_off, gone]: [f64; 2],
    what: &str,
) {
    let body = match blend.on(&part.body, edges, value) {
        Err(declined) => {
            assert_eq!(declined, Declined::Unsupported, "{what}");
            return;
        }
        Ok(laid) => laid.body,
    };
    let (left, expected) = (body.volume(), part.volume - taken_off + gone);
    assert!(
        (left - expected).abs() <= GRID * gone + EXACT * part.volume,
        "{what}: built, holding {left}, where the arithmetic leaves {expected}"
    );
    let around: f64 = (0..part.runs()).map(|run| part.length(run)).sum();
    let built = Part {
        volume: left,
        curved: part.curved + 2.0 * value.min(part.least_corner()) * around,
        outline: part.outline.clone(),
        body,
        ..*part
    };
    built.is_sound(what);
    built.written(what);
}

/// A square of side 1 beside the block's front, its near side `back` from it.
pub fn beside_the_front(back: f64) -> Contour {
    square(DVec2::new(8.3, back + 0.5), 0.5)
}

/// A square of side 1 beside the round corner at the origin, its middle
/// `back + 0.5` from it along the corner's own diagonal.
pub fn beside_the_corner(back: f64) -> Contour {
    square(on_the_diagonal(back + 0.5), 0.5)
}

/// The point `back` from the round corner of 3 at the origin, on its
/// diagonal.
pub fn on_the_diagonal(back: f64) -> DVec2 {
    DVec2::splat(3.0) - DVec2::from_angle(FRAC_PI_4) * (3.0 - back)
}

/// The block with a boss of `outline` raised 2 from its top.
pub fn bossed(outline: Contour) -> Part {
    let mut part = block_less(&[]);
    let boss = tool(&part.body, ground(), outline, [HIGH, HIGH + 2.0]);
    part.body = part.body.union(&boss).expect("the boss is joined");
    part.volume = part.body.volume();
    part
}
