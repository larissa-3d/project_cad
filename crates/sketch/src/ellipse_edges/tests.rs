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
