//! Drawings where two curves lie along each other, held to every rule an area
//! keeps — laid as drawn, laid again in another order, moved and turned.
//!
//! Two curves lying along each other between the same two vertices are one
//! border (#493). These are the drawings that rule has to hold for whatever
//! the arithmetic does to them: turned by an odd angle, a stretch that lay
//! exactly along another one lies along it only to the last digit or two.
//!
//! A third curve grazing such a stretch is where that shows first. Whether a
//! graze is seen is a matter of rounding, and turned it is often seen on one
//! of the two curves and not on the other; cut on one only, they end on
//! different vertices there and are two borders again.

// The drawing and the rules are the campaign's; this file only lays drawings
// and holds them.
#[allow(dead_code, unused_imports)]
mod random_sketches;

use std::f64::consts::SQRT_2;

use glam::DVec2;
use larissa_sketch::{Sketch, WorkPlane};
use random_sketches::Gesture;

fn rectangle(corner: [f64; 2], opposite: [f64; 2]) -> Gesture {
    Gesture::Rectangle {
        corner,
        opposite,
        construction: false,
    }
}

fn chain(through: &[[f64; 2]]) -> Gesture {
    Gesture::Chain {
        through: through.to_vec(),
        closed: false,
        construction: false,
    }
}

#[test]
fn an_arc_grazing_a_stretch_two_traits_lie_along_cuts_both_alike() {
    random_sketches::holds(&[
        rectangle([0.0, -3.0], [6.0, 0.0]),
        chain(&[[1.0, 0.0], [5.0, 0.0]]),
        Gesture::Arc {
            centre: [4.5, 1.0],
            start: [3.5, 1.0],
            degrees: 180.0,
            construction: false,
        },
    ]);
}

#[test]
fn a_trait_grazing_two_arcs_of_one_circle_where_they_overlap_cuts_both_alike() {
    random_sketches::holds(&[
        Gesture::Arc {
            centre: [0.0, 0.0],
            start: [3.0, 0.0],
            degrees: 120.0,
            construction: false,
        },
        Gesture::Arc {
            centre: [0.0, 0.0],
            start: [1.4999999999999996, 2.598076211353316],
            degrees: 120.0,
            construction: false,
        },
        chain(&[[-3.0, 0.0], [3.0, 0.0]]),
        chain(&[[-1.5, 3.0], [0.25, 3.0]]),
    ]);
}

fn closed(through: &[[f64; 2]]) -> Gesture {
    Gesture::Chain {
        through: through.to_vec(),
        closed: true,
        construction: false,
    }
}

fn circle(centre: [f64; 2], radius: f64) -> Gesture {
    Gesture::Circle {
        centre,
        radius,
        construction: false,
    }
}

fn arc(centre: [f64; 2], start: [f64; 2], degrees: f64) -> Gesture {
    Gesture::Arc {
        centre,
        start,
        degrees,
        construction: false,
    }
}

fn ellipse(centre: [f64; 2], reach: [f64; 2], across: f64) -> Gesture {
    Gesture::Ellipse {
        centre,
        reach,
        across,
        construction: false,
    }
}

#[test]
fn two_rectangles_whose_sides_lie_along_each_other_over_part_of_their_length_keep_every_rule() {
    random_sketches::holds(&[
        rectangle([0.0, 0.0], [1.0, 2.0]),
        rectangle([1.0, 1.0], [2.0, 3.0]),
    ]);
}

#[test]
fn a_short_side_lying_wholly_along_a_longer_one_keeps_every_rule() {
    random_sketches::holds(&[
        rectangle([0.0, 0.0], [1.0, 3.0]),
        rectangle([1.0, 1.0], [2.0, 2.0]),
    ]);
}

#[test]
fn a_rectangle_overhanging_another_s_top_keeps_every_rule() {
    random_sketches::holds(&[
        rectangle([0.0, 0.0], [2.0, 2.0]),
        rectangle([1.0, 2.0], [3.0, 3.0]),
    ]);
}

#[test]
fn two_rectangles_overlapping_on_one_baseline_keep_every_rule() {
    random_sketches::holds(&[
        rectangle([0.0, 0.0], [2.0, 1.0]),
        rectangle([1.0, 0.0], [3.0, 2.0]),
    ]);
}

#[test]
fn a_side_drawn_once_twice_and_three_times_keeps_every_rule() {
    random_sketches::holds(&[
        closed(&[[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]]),
        chain(&[[2.0, 0.0], [2.0, 2.0]]),
        chain(&[[2.0, 2.0], [2.0, 0.0]]),
    ]);
}

#[test]
fn a_trait_laid_along_part_of_a_side_keeps_every_rule() {
    random_sketches::holds(&[
        rectangle([0.0, 0.0], [2.0, 2.0]),
        chain(&[[2.0, 1.0], [2.0, 3.0]]),
    ]);
}

#[test]
fn traits_overlapping_one_another_along_a_side_with_no_end_in_common_keep_every_rule() {
    random_sketches::holds(&[
        rectangle([10.0, -2.0], [16.0, 0.0]),
        chain(&[[11.0, 0.0], [13.0, 0.0]]),
        chain(&[[12.0, 0.0], [17.0, 0.0]]),
        chain(&[[9.0, 0.0], [12.5, 0.0]]),
    ]);
}

#[test]
fn a_trait_standing_on_a_stretch_two_traits_lie_along_keeps_every_rule() {
    random_sketches::holds(&[
        rectangle([0.0, 0.0], [4.0, 2.0]),
        chain(&[[1.0, 0.0], [3.0, 0.0]]),
        chain(&[[2.0, 0.0], [2.0, -2.0], [5.0, -2.0], [3.5, 0.0]]),
    ]);
}

#[test]
fn a_triangle_whose_tip_touches_a_side_keeps_every_rule() {
    random_sketches::holds(&[
        rectangle([0.0, 0.0], [4.0, 2.0]),
        closed(&[[2.0, 2.0], [3.0, 4.0], [1.0, 4.0]]),
    ]);
}

#[test]
fn an_arc_drawn_along_part_of_its_circle_keeps_every_rule() {
    random_sketches::holds(&[circle([0.0, 0.0], 2.0), arc([0.0, 0.0], [2.0, 0.0], 90.0)]);
}

#[test]
fn two_arcs_of_one_circle_overlapping_past_its_start_keep_every_rule() {
    random_sketches::holds(&[
        arc([0.0, 0.0], [0.0, -2.0], 135.0),
        arc([0.0, 0.0], [SQRT_2, -SQRT_2], 225.0),
        chain(&[[-2.0, 0.0], [2.0, 0.0]]),
    ]);
}

#[test]
fn an_arc_along_its_circle_and_a_trait_across_both_keep_every_rule() {
    random_sketches::holds(&[
        circle([0.0, 0.0], 2.0),
        arc([0.0, 0.0], [2.0, 0.0], 90.0),
        chain(&[[-3.0, 1.0], [3.0, 1.0]]),
    ]);
}

#[test]
fn a_circle_drawn_twice_and_a_trait_across_it_keep_every_rule() {
    random_sketches::holds(&[
        circle([0.0, 0.0], 2.0),
        circle([0.0, 0.0], 2.0),
        chain(&[[-3.0, 0.5], [3.0, 0.5]]),
        circle([0.0, 0.0], 1.0),
    ]);
}

#[test]
fn an_ellipse_drawn_twice_and_a_trait_across_it_keep_every_rule() {
    random_sketches::holds(&[
        ellipse([0.0, 0.0], [3.0, 0.0], 1.0),
        ellipse([0.0, 0.0], [3.0, 0.0], 1.0),
        chain(&[[0.5, -2.0], [0.5, 2.0]]),
    ]);
}

#[test]
fn a_round_ellipse_laid_on_a_circle_keeps_every_rule() {
    random_sketches::holds(&[
        circle([4.25, 4.25], 1.25),
        ellipse([4.25, 4.25], [5.5, 4.25], 1.25),
        chain(&[[4.0, 2.0], [4.0, 6.0]]),
    ]);
}

#[test]
fn an_arc_drawn_along_a_round_ellipse_keeps_every_rule() {
    random_sketches::holds(&[
        ellipse([0.0, 0.0], [2.0, 0.0], 2.0),
        arc([0.0, 0.0], [SQRT_2, -SQRT_2], 180.0),
    ]);
}

fn three_traits_two_a_hair_off_parallel_beside_two_ellipses(
    first_drawn_from_the_origin: bool,
) -> Sketch {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let mut point = |x: f64, y: f64| sketch.add_point(DVec2::new(x, y));
    let reaching_the_origin = point(7.199066868744332, 5.880411681797874);
    let start = point(4.7742536545152605, 3.8997522142420262);
    let short_end = point(7.225218991459977, 5.901773512539603);
    let long_end = point(10.38426965403854, 8.48217993997902);
    let crossing = [
        point(8.0, 6.0),
        point(8.0, 7.5),
        point(8.0, 4.5),
        point(5.0, 6.0),
        point(11.0, 6.0),
    ];
    let grazing = [
        point(4.850830326175952, 6.9111377658174735),
        point(4.270184772067486, 6.743019905765697),
        point(5.431475880257571, 7.07925562588872),
        point(5.53759029551069, 4.539205820143878),
        point(4.16407035685962, 9.28306971150462),
    ];
    match first_drawn_from_the_origin {
        true => sketch.add_segment(Sketch::ORIGIN, reaching_the_origin),
        false => sketch.add_segment(reaching_the_origin, Sketch::ORIGIN),
    };
    sketch.add_segment(short_end, start);
    sketch.add_segment(start, long_end);
    for [centre, first, first_end, second, second_end] in [crossing, grazing] {
        sketch.add_ellipse(centre, [first, first_end], [second, second_end]);
    }
    sketch
}

#[test]
fn two_traits_a_hair_off_parallel_crossing_beside_two_ellipses_keep_the_loop_they_border_whichever_end_one_is_drawn_from()
 {
    let measures = |first_drawn_from_the_origin: bool| {
        let mut measures: Vec<f64> =
            three_traits_two_a_hair_off_parallel_beside_two_ellipses(first_drawn_from_the_origin)
                .regions()
                .iter()
                .map(|area| area.area())
                .collect();
        measures.sort_by(f64::total_cmp);
        measures
    };
    let (towards, from) = (measures(false), measures(true));
    const TOLERANCE: f64 = 1e-9;
    assert!(
        towards.len() == 5
            && from.len() == 5
            && towards
                .iter()
                .zip(&from)
                .all(|(towards, from)| (towards - from).abs() < TOLERANCE),
        "the traits and the two ellipses close five areas, the loop where two traits cross a \
         hair off parallel among them, measured alike whichever end the first trait is drawn \
         from: drawn towards the origin {towards:?}, drawn from it {from:?}"
    );
}
