//! What sketch · ellipse_edges.rs is held to.

use super::*;
use crate::plane::WorkPlane;
use crate::precision::{SAME, drawing_size};

/// The place at a turn, in radians, of an ellipse two wide and one high about
/// the origin, its first axis along x.
fn on_the_wide_ellipse(turn: f64) -> DVec2 {
    DVec2::new(2.0 * turn.cos(), turn.sin())
}

#[test]
fn an_ellipse_crossed_four_times_keeps_a_turn_at_each_crossing_when_one_lies_halfway_between_two_others()
 {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let centre = sketch.add_point(DVec2::ZERO);
    let ends = [DVec2::new(-2.0, 0.0), DVec2::new(2.0, 0.0)].map(|at| sketch.add_point(at));
    let across = [DVec2::new(0.0, -1.0), DVec2::new(0.0, 1.0)].map(|at| sketch.add_point(at));
    sketch.add_ellipse(centre, ends, across);

    let middle = DVec2::new(-0.474_351_173_680_612_64, 0.3);
    let along = DVec2::from_angle(0.4);
    let centre = sketch.add_point(middle);
    let ends = [middle - along * 1.6, middle + along * 1.6].map(|at| sketch.add_point(at));
    let across =
        [middle - along.perp() * 0.9, middle + along.perp() * 0.9].map(|at| sketch.add_point(at));
    sketch.add_ellipse(centre, ends, across);

    let crossings = [
        1.034_852_931_373_685_6,
        2.576_983_517_092_489,
        3.246_195_437_773_758_7,
        3.915_407_358_455_031,
    ]
    .map(on_the_wide_ellipse);
    let start = sketch.add_point(crossings[3]);
    let end = sketch.add_point(crossings[3] * 3.0);
    sketch.add_segment(start, end);

    let touch = SAME * drawing_size(&sketch);
    let ovals = sketch.ovals(touch, &PulledEnds::default());
    const TOLERANCE: f64 = 1e-6;
    let missing: Vec<String> = ovals
        .iter()
        .enumerate()
        .flat_map(|(rank, oval)| {
            crossings
                .iter()
                .filter(|crossing| {
                    !oval
                        .turns
                        .iter()
                        .any(|turn| oval.place_at(*turn).distance(**crossing) < TOLERANCE)
                })
                .map(move |crossing| format!("ellipse {rank} has no turn at {crossing}"))
        })
        .collect();
    assert!(
        ovals.len() == 2 && missing.is_empty(),
        "both ellipses are broken at each of their four crossings:\n{}",
        missing.join("\n")
    );
}

const FLAT_AT: f64 = 0.3;

/// An ellipse five wide and one and a half high about the origin, and the same
/// shrunk by a thousandth towards its place at `FLAT_AT` of a turn: the two
/// touch there alone, bending nearly alike, and lie flat against each other
/// round it.
fn an_ellipse_and_one_flat_against_it() -> (Oval, Oval) {
    let oval = |drawn: EllipseDraft| Oval {
        id: EllipseId(0),
        drawn,
        turns: Vec::new(),
        run: None,
    };
    let near = EllipseDraft {
        centre: DVec2::ZERO,
        first: DVec2::new(2.5, 0.0),
        second: 0.75,
    };
    let touch = near.at(FLAT_AT * std::f64::consts::TAU);
    let shrink = 0.999;
    let far = EllipseDraft {
        centre: touch * (1.0 - shrink),
        first: near.first * shrink,
        second: near.second * shrink,
    };
    (oval(near), oval(far))
}

/// How far apart the two stand `by` a fraction of a turn either side of where
/// they touch, the nearer of the two: within it is the stretch they lie flat
/// along.
fn flat_for(near: &Oval, far: &Oval, by: f64) -> f64 {
    [FLAT_AT - by, FLAT_AT + by]
        .map(|turn| far.drawn.distance(near.place_at(turn)))
        .into_iter()
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn a_meeting_found_where_two_ellipses_lie_flat_against_each_other_is_the_turn_already_standing_there()
 {
    let (near, far) = an_ellipse_and_one_flat_against_it();
    let flat = 0.002;
    let touch = flat_for(&near, &far, flat);
    let (found, known) = (FLAT_AT - 0.9 * flat, FLAT_AT + 0.6 * flat);
    assert!(
        near.one_meeting(&far, found, known, touch),
        "a meeting found at {found} and a turn standing at {known}, both inside the stretch \
         round {FLAT_AT} where the two lie within {touch:e} of each other, are one meeting"
    );
}

#[test]
fn a_meeting_found_past_the_stretch_two_ellipses_lie_flat_along_is_a_turn_of_its_own() {
    let (near, far) = an_ellipse_and_one_flat_against_it();
    let flat = 0.0005;
    let touch = flat_for(&near, &far, flat);
    let (found, known) = (FLAT_AT - 6.0 * flat, FLAT_AT);
    assert!(
        !near.one_meeting(&far, found, known, touch),
        "a meeting found at {found}, halfway to the turn at {known} the two already stand \
         farther apart than {touch:e}, is a meeting of its own"
    );
}
