//! What brep/stretch.rs is held to, where one stretch comes near another.
//!
//! Closes #1290 — the whole transcription is in
//! `crates/solid/tests/a_step_part_whose_corners_stand_off_its_edges.rs`; this
//! is how near two edges come by themselves, which says whether the slack a
//! body asks for would take two places of it for one.
//! - Two edges are read where they come nearest, whichever is asked first, and
//!   no nearer than their ends reach —
//!   `two_stretches_come_nearest_at_the_same_two_points_whichever_is_asked_first`
//! - Every place an edge passes close by is read, not the closest alone, for a
//!   thin place hides behind a closer one that is no thin place at all —
//!   `an_open_arc_comes_low_at_an_end_as_well_as_where_it_bulges`,
//!   `a_whole_circle_comes_low_across_the_place_it_starts_at`,
//!   `a_stretch_comes_low_only_where_there_is_a_distance_to_read`,
//!   `a_line_that_crosses_over_an_arc_twice_is_near_it_twice` and
//!   `a_long_line_over_a_small_hole_is_near_its_rim_twice`
//!
//! What is expected is plain geometry. A place a distance is least at is
//! flat, so the points are held to a millionth where their distance is held to
//! a billionth.

use std::f64::consts::PI;

use super::*;
use crate::brep::conic::{Conic, Round};
use crate::brep::scale::Scale;
use crate::brep::surface::{Cylinder, Plane};

fn segment(start: [f64; 3], end: [f64; 3]) -> Stretch {
    let [start, end] = [start, end].map(DVec3::from);
    let line = Line::through(start, end - start);
    let ends = [line.parameter(start), line.parameter(end)];
    Stretch {
        curve: Curve::Line(line),
        from: ends[0].min(ends[1]),
        to: ends[0].max(ends[1]),
        whole: false,
    }
}

/// Of the circle round `center` in a level plane, its angles from X towards Y.
fn arc(center: [f64; 3], radius: f64, from: f64, to: f64) -> Stretch {
    Stretch {
        curve: Curve::Circle(Circle::about(DVec3::from(center), DVec3::Z, radius)),
        from,
        to,
        whole: false,
    }
}

fn whole_circle(center: [f64; 3], radius: f64, start: f64) -> Stretch {
    Stretch {
        whole: true,
        ..arc(center, radius, start, start + TAU)
    }
}

/// The whole ellipse the plane `z = x` cuts the cylinder of radius 3 round Z
/// along.
fn whole_ellipse(start: f64) -> Stretch {
    let plane = Plane::through(DVec3::ZERO, DVec3::new(-1.0, 0.0, 1.0)).0;
    let cylinder = Cylinder::about(DVec3::ZERO, DVec3::Z, 3.0);
    let cut = Conic::cut(&plane, &Round::Cylinder(cylinder), Scale::of(10.0));
    let [ellipse] = cut[..] else {
        panic!("the plane cuts the cylinder along {} curves", cut.len());
    };
    let period = ellipse.period().expect("an ellipse closes");
    Stretch {
        curve: Curve::Conic(ellipse),
        from: start,
        to: start + period,
        whole: true,
    }
}

fn assert_all_read(case: &str, read: &[f64], expected: &[f64]) {
    let same = read.len() == expected.len()
        && (read.iter().zip(expected)).all(|(read, expected)| (read - expected).abs() < 1e-9);
    assert!(same, "{case}: read {read:?}, not {expected:?}");
}

#[test]
fn two_stretches_come_nearest_at_the_same_two_points_whichever_is_asked_first() {
    let bend = arc([0.0; 3], 5.0, 0.3, 2.5);
    let [bend_starts, bend_ends] = [0.3_f64, 2.5].map(|at| [5.0 * at.cos(), 5.0 * at.sin()]);
    let before_the_start = DVec3::new(0.69_f64.cos(), 0.69_f64.sin(), 0.0);
    let along = DVec3::Z.cross(before_the_start) * 20.0;
    let beside_the_start = before_the_start * 8.0;
    let (long, short) = (3.0 * 2.0_f64.sqrt(), 3.0);
    let (across, level) = (DVec3::new(1.0, 0.0, 1.0).normalize(), DVec3::Y);
    let on_the_ellipse = across * long * 0.4_f64.cos() + level * short * 0.4_f64.sin();
    let run = level * short * 0.4_f64.cos() - across * long * 0.4_f64.sin();
    let outward = across * 0.4_f64.cos() / long + level * 0.4_f64.sin() / short;
    let off_the_ellipse = on_the_ellipse + outward.normalize() * 4.0;
    let cases = [
        (
            "two lines, one crossing over the other",
            segment([-5.0, 0.0, 0.0], [10.0, 0.0, 0.0]),
            segment([3.0, -4.0, 2.0], [3.0, 6.0, 2.0]),
            [DVec3::new(3.0, 0.0, 0.0), DVec3::new(3.0, 0.0, 2.0)],
        ),
        (
            "two lines, one stopping short of the other",
            segment([0.0, 0.0, 0.0], [2.0, 0.0, 0.0]),
            segment([3.0, -4.0, 2.0], [3.0, 6.0, 2.0]),
            [DVec3::new(2.0, 0.0, 0.0), DVec3::new(3.0, 0.0, 2.0)],
        ),
        (
            "an arc and a line past its top",
            bend,
            segment([-20.0, 9.0, 0.0], [20.0, 9.0, 0.0]),
            [DVec3::Y * 5.0, DVec3::Y * 9.0],
        ),
        (
            "an arc and a line past where it starts",
            bend,
            segment([8.0, -20.0, 0.0], [8.0, 20.0, 0.0]),
            [
                DVec3::new(bend_starts[0], bend_starts[1], 0.0),
                DVec3::new(8.0, bend_starts[1], 0.0),
            ],
        ),
        (
            "an arc and a line past where it ends",
            bend,
            segment([-8.0, -20.0, 0.0], [-8.0, 20.0, 0.0]),
            [
                DVec3::new(bend_ends[0], bend_ends[1], 0.0),
                DVec3::new(-8.0, bend_ends[1], 0.0),
            ],
        ),
        (
            "an arc and a whole circle",
            bend,
            whole_circle([6.0, 8.0, 0.0], 2.0, 0.7),
            [DVec3::new(3.0, 4.0, 0.0), DVec3::new(4.8, 6.4, 0.0)],
        ),
        (
            "a whole circle and a line past just before its start",
            whole_circle([0.0; 3], 5.0, 0.7),
            segment(
                (beside_the_start - along).to_array(),
                (beside_the_start + along).to_array(),
            ),
            [before_the_start * 5.0, beside_the_start],
        ),
        (
            "an ellipse and a line past it",
            whole_ellipse(0.7),
            segment(
                (off_the_ellipse - run).to_array(),
                (off_the_ellipse + run * 3.0).to_array(),
            ),
            [on_the_ellipse, off_the_ellipse],
        ),
    ];
    for (case, one, other, [on_one, on_other]) in cases {
        let (forth, back) = (one.nearest_to(&other), other.nearest_to(&one));
        for (order, read, expected) in [
            ("as written", forth, (on_one, on_other)),
            ("the other way round", back, (on_other, on_one)),
        ] {
            assert!(
                read.0.distance(expected.0) < 1e-6 && read.1.distance(expected.1) < 1e-6,
                "{case}, {order}: read {read:?}, not {expected:?}"
            );
        }
    }
}

#[test]
fn an_open_arc_comes_low_at_an_end_as_well_as_where_it_bulges() {
    let arc = arc([0.0; 3], 5.0, PI / 6.0, 11.0 * PI / 6.0);

    let over_the_floor: Vec<f64> = arc.lows(|point| point.y + 6.0).collect();
    let under_the_roof: Vec<f64> = arc.lows(|point| 6.0 - point.y).collect();

    assert_all_read("over a floor", &over_the_floor, &[8.5, 1.0]);
    assert_all_read("under a roof", &under_the_roof, &[1.0, 8.5]);
}

#[test]
fn a_whole_circle_comes_low_across_the_place_it_starts_at() {
    let start = 0.7;
    let circle = whole_circle([0.0; 3], 5.0, start);
    let lows_towards = |angle: f64| -> Vec<f64> {
        let outside = DVec3::new(angle.cos(), angle.sin(), 0.0) * 8.0;
        circle.lows(|point| point.distance(outside)).collect()
    };

    for beside in [-0.05, 0.0, 0.05] {
        let lows = lows_towards(start + beside);
        assert!(
            !lows.is_empty() && lows.iter().all(|low| (low - 3.0).abs() < 1e-9),
            "nearest {beside} from its start, the circle comes low at {lows:?}"
        );
    }
    assert_all_read("well before its start", &lows_towards(start - 1.0), &[3.0]);
}

#[test]
fn a_stretch_comes_low_only_where_there_is_a_distance_to_read() {
    let line = segment([0.0; 3], [32.0, 0.0, 0.0]);
    let far_side_only = |point: DVec3| {
        if point.x < 10.5 {
            f64::INFINITY
        } else {
            point.x
        }
    };

    let over_the_far_side: Vec<f64> = line.lows(far_side_only).collect();
    let over_nothing: Vec<f64> = line.lows(|_| f64::INFINITY).collect();

    assert_all_read("over the far side", &over_the_far_side, &[10.5]);
    assert_all_read("over nothing", &over_nothing, &[]);
}

#[test]
fn a_line_that_crosses_over_an_arc_twice_is_near_it_twice() {
    let arc = arc([0.0; 3], 5.0, 0.3, 2.9);
    let line = segment([-7.0, 3.0, 0.02], [9.0, 3.0, 0.02]);

    for (order, one, other) in [
        ("the arc first", &arc, &line),
        ("the line first", &line, &arc),
    ] {
        let read: Vec<f64> = one.approaches(other).collect();
        assert_all_read(order, &read, &[0.02, 0.02]);
    }
}

#[test]
fn a_long_line_over_a_small_hole_is_near_its_rim_twice() {
    let rim = whole_circle([400.0, 0.0, 0.0], 5.0, 1.2);
    let line = segment([0.0, 3.0, 0.02], [1000.0, 3.0, 0.02]);

    for (order, one, other) in [
        ("the rim first", &rim, &line),
        ("the line first", &line, &rim),
    ] {
        let read: Vec<f64> = one.approaches(other).collect();
        assert_all_read(order, &read, &[0.02, 0.02]);
    }
}
