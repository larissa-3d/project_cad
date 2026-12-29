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
//!   `a_whole_circle_comes_low_across_the_place_it_starts_at` and
//!   `a_stretch_comes_low_only_where_there_is_a_distance_to_read`
//! - A line that crosses over an arc, or over the rim of a small hole, twice is
//!   near it at both places, whichever is asked first —
//!   `a_line_that_crosses_over_an_arc_twice_is_near_it_twice` and
//!   `a_long_line_over_a_small_hole_is_near_its_rim_twice`, which hold what a
//!   campaign of mutants left alive, not the correction below
//! - Whichever of two edges is asked first, no close pass of an edge is lost on
//!   the edges the test holds, up to a radius of 200. Two passes nearer along
//!   an edge than a 512th of its length are read as one, and so are some a
//!   little further apart: the test's two, 8 apart, at some starts of a circle
//!   from a radius of 480 and at every start from 520, where a 512th of the
//!   circle is 6.4 (it is 8 at about 650). The one kept is not always the
//!   lower: from a radius of 550 it is mostly the higher —
//!   `no_close_pass_is_lost_whichever_of_two_edges_is_asked_first`
//! - On the curve two walls meet along, whose speed peaks between the two ends
//!   of a step of the walk, a line that passes close by at two places is read
//!   at both, the closer included —
//!   `a_line_passing_twice_close_to_the_curve_two_walls_meet_along_is_read_at_both_places`,
//!   and on a part ten or a hundred times larger as well —
//!   `both_passes_close_to_the_curve_two_walls_meet_along_are_read_on_a_far_larger_part_as_well`
//! - A closed edge starts somewhere, and is low there only where it would be
//!   had it started anywhere else —
//!   `a_closed_edge_comes_low_once_at_each_low_and_nowhere_else_wherever_it_starts`
//! - What passes close by a closed edge just before the place it starts at, or
//!   just past it, is read as near as it comes, not as near as the place the
//!   edge starts at stands —
//!   `a_rod_reaching_near_a_ring_beside_the_place_it_starts_at_is_read_as_near_as_it_comes`
//!
//! What is expected is plain geometry. A place a distance is least at is
//! flat, so the points are held to a millionth where their distance is held to
//! a billionth. Two edges passing one over the other are told apart by a
//! hundredth, and held to a ten-thousandth, which is far more than how they
//! lean moves the place they are nearest at. The places a curve two walls meet
//! along comes close to a line at are worked out another way than by the
//! stretch: its distance read at a million places, and closed in on about each
//! place no higher than the two beside it, held to ten billionths. On a part so
//! many times larger, they are the same distances as many times larger.

use std::f64::consts::PI;

use super::*;
use crate::brep::conic::{Conic, Round};
use crate::brep::curve::Wall;
use crate::brep::meet::Meeting;
use crate::brep::scale::Scale;
use crate::brep::surface::{Cylinder, EllipticCylinder, Plane};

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
    ellipse_round(3.0, start)
}

/// The whole ellipse the plane `z = x` cuts the cylinder of `radius` round Z
/// along.
fn ellipse_round(radius: f64, start: f64) -> Stretch {
    let plane = Plane::through(DVec3::ZERO, DVec3::new(-1.0, 0.0, 1.0)).0;
    let cylinder = Cylinder::about(DVec3::ZERO, DVec3::Z, radius);
    let cut = Conic::cut(&plane, &Round::Cylinder(cylinder), Scale::of(4.0 * radius));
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

/// How far over a wide edge the other of a pair passes 4 before the middle of
/// the stretch between its two passes, and 4 past it.
const PASSES: [f64; 2] = [0.01, 0.03];

/// A line over the wide edge at both passes, `reach` long either side of
/// their middle.
fn line_over(middle: DVec3, along: DVec3, up: DVec3, reach: f64) -> Stretch {
    let [first, last] = PASSES;
    let over = middle + up * (first + last) / 2.0;
    let run = (along + up * (last - first) / 8.0) * reach;
    segment((over - run).to_array(), (over + run).to_array())
}

/// A whole circle of radius 5 over the wide edge at both passes, its center 3
/// further `out` than their middle.
fn circle_over(middle: DVec3, along: DVec3, out: DVec3) -> Stretch {
    let [first, last] = PASSES;
    let up = out.cross(along);
    let center = middle + out * 3.0 + up * (first + last) / 2.0;
    let axis = up - along * (last - first) / 8.0;
    let circle = Circle::about(center, axis.normalize(), 5.0);
    let start = circle.parameter(center + out);
    Stretch {
        curve: Curve::Circle(circle),
        from: start,
        to: start + TAU,
        whole: true,
    }
}

/// The one component of the curve two walls meet along that they make, whole,
/// on a part that reaches `reach`.
fn meet_along(one: Wall, other: Wall, reach: f64) -> Stretch {
    let meeting = Meeting::of(&one, &other, Scale::of(reach));
    let meet = meeting.components[0];
    Stretch {
        curve: Curve::Meet(meet),
        from: 0.0,
        to: meet
            .period()
            .expect("a component of two walls' meeting closes"),
        whole: true,
    }
}

/// Two curves two walls meet along, `times` as large as walls of radius 5 and
/// 3 make them: each with the ends of the middle third of a line that passes
/// close by it at two places, and how near it comes at each, the closer first.
fn curves_passed_twice(times: f64) -> [(&'static str, Stretch, [DVec3; 2], [f64; 2]); 2] {
    let round = |center: DVec3, axis: DVec3, radius: f64| {
        Wall::Cylinder(Cylinder::about(center * times, axis, radius * times))
    };
    let elliptic =
        EllipticCylinder::about(DVec3::ZERO, DVec3::Z, DVec3::X * 5.0 * times, 3.0 * times);
    let ends = |ends: [[f64; 3]; 2]| ends.map(|end| DVec3::from(end) * times);
    [
        (
            "two cylinders of radius 5, their axes a millionth apart",
            meet_along(
                round(DVec3::ZERO, DVec3::Z, 5.0),
                round(DVec3::new(0.0, 1e-6, 0.0), DVec3::X, 5.0),
                100.0 * times,
            ),
            ends([
                [3.2198748726582345, -3.8252324530392436, -3.2198732983437117],
                [0.42806646383709823, -4.981644029810586, 0.4280534810334002],
            ]),
            [7.586e-8, 1.9428e-6].map(|gap| gap * times),
        ),
        (
            "an elliptic wall and a cylinder of radius 3, their axes a ten-thousandth apart",
            meet_along(
                Wall::Elliptic(elliptic),
                round(DVec3::new(0.0, 1e-4, 0.0), DVec3::X, 3.0),
                100.0 * times,
            ),
            ends([
                [-0.9632806494433392, -2.943799376256951, 0.5774584101637996],
                [-2.789098016292566, -2.4898876963591845, -1.6733077879753637],
            ]),
            [4.014e-7, 1.3485e-6].map(|gap| gap * times),
        ),
    ]
}

/// How far `point` is from the segment from `start` to `end`, worked out here
/// rather than by the stretch.
fn gap_to_segment(point: DVec3, start: DVec3, end: DVec3) -> f64 {
    let run = end - start;
    let along = ((point - start).dot(run) / run.length_squared()).clamp(0.0, 1.0);
    point.distance(start + run * along)
}

/// How many places a whole curve is read at, one after the other, by
/// `passes_read_densely`: far more than the stretch reads it at.
const READINGS: usize = 1 << 20;

/// The least `f` comes to between `low` and `high`, by ternary sections.
fn least_between(mut low: f64, mut high: f64, f: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..200 {
        let third = (high - low) / 3.0;
        let (left, right) = (low + third, high - third);
        if f(left) <= f(right) {
            high = right;
        } else {
            low = left;
        }
    }
    f((low + high) / 2.0)
}

/// How near `gap` comes at each place a whole stretch comes nearer than
/// `within`, the lowest first: its curve read at `READINGS` equal steps, each
/// reading no higher than the two beside it closed in on between them.
fn passes_read_densely(stretch: &Stretch, gap: impl Fn(DVec3) -> f64, within: f64) -> Vec<f64> {
    let width = (stretch.to - stretch.from) / READINGS as f64;
    let at = |step: usize| stretch.from + width * step as f64;
    let gap_at = |t: f64| gap(stretch.curve.point(t));
    let gaps: Vec<f64> = (0..READINGS).map(|step| gap_at(at(step))).collect();
    let mut passes: Vec<f64> = (0..READINGS)
        .filter(|&step| {
            let (before, after) = (
                gaps[(step + READINGS - 1) % READINGS],
                gaps[(step + 1) % READINGS],
            );
            gaps[step] < within && gaps[step] <= before && gaps[step] < after
        })
        .map(|step| least_between(at(step) - width, at(step) + width, gap_at))
        .collect();
    passes.sort_by(f64::total_cmp);
    passes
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
            bend.clone(),
            segment([-20.0, 9.0, 0.0], [20.0, 9.0, 0.0]),
            [DVec3::Y * 5.0, DVec3::Y * 9.0],
        ),
        (
            "an arc and a line past where it starts",
            bend.clone(),
            segment([8.0, -20.0, 0.0], [8.0, 20.0, 0.0]),
            [
                DVec3::new(bend_starts[0], bend_starts[1], 0.0),
                DVec3::new(8.0, bend_starts[1], 0.0),
            ],
        ),
        (
            "an arc and a line past where it ends",
            bend.clone(),
            segment([-8.0, -20.0, 0.0], [-8.0, 20.0, 0.0]),
            [
                DVec3::new(bend_ends[0], bend_ends[1], 0.0),
                DVec3::new(-8.0, bend_ends[1], 0.0),
            ],
        ),
        (
            "an arc and a whole circle",
            bend.clone(),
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

#[test]
fn no_close_pass_is_lost_whichever_of_two_edges_is_asked_first() {
    let bound = 0.05;
    let over_the_top = |radius: f64| DVec3::X * (radius * radius - 16.0).sqrt();
    let small_over = |radius: f64| circle_over(over_the_top(radius), DVec3::Y, DVec3::X);
    let short = Stretch {
        from: small_over(200.0).from + PI - 1.5,
        to: small_over(200.0).from + PI + 1.5,
        whole: false,
        ..small_over(200.0)
    };
    let slant = DVec3::new(1.0, 0.0, 1.0).normalize();
    let over_the_side = DVec3::Y * 50.0 * (1.0 - 16.0 / 5000.0_f64).sqrt();
    let mut lost = Vec::new();
    for start in [0.0, 0.05, 0.1, 0.15] {
        let circle = |radius: f64| whole_circle([0.0; 3], radius, start);
        let cases = [
            (
                "a circle of 30 and one of 5",
                circle(30.0),
                small_over(30.0),
            ),
            (
                "a circle of 50 and one of 5",
                circle(50.0),
                small_over(50.0),
            ),
            (
                "a circle of 100 and one of 5",
                circle(100.0),
                small_over(100.0),
            ),
            (
                "a long arc and a short one",
                arc([0.0; 3], 200.0, start - 1.0, start + 1.0),
                short.clone(),
            ),
            (
                "an ellipse and a circle of 5",
                ellipse_round(50.0, start),
                circle_over(over_the_side, slant, DVec3::Y),
            ),
            (
                "a circle of 50 and a long line grazing it",
                circle(50.0),
                line_over(over_the_top(50.0), DVec3::Y, DVec3::Z, 500.0),
            ),
        ];
        for (case, wide, other) in cases {
            for (order, one, two) in [
                ("the wide one first", &wide, &other),
                ("the other first", &other, &wide),
            ] {
                let read: Vec<f64> = (one.approaches(two)).filter(|gap| *gap <= bound).collect();
                let found = |pass: f64| read.iter().any(|gap| (gap - pass).abs() < 1e-4);
                if !PASSES.into_iter().all(found) {
                    lost.push(format!("{case}, from {start}, {order}: {read:?}"));
                }
            }
        }
    }
    assert!(
        lost.is_empty(),
        "each pair passes {PASSES:?} apart, and is read within {bound}\n{}",
        lost.join("\n")
    );
}

#[test]
fn a_line_passing_twice_close_to_the_curve_two_walls_meet_along_is_read_at_both_places() {
    let within = 1e-3;
    let mut wrong = Vec::new();
    for (case, meet, [start, end], worked_out) in curves_passed_twice(1.0) {
        let (from, to) = (start - (end - start), end + (end - start));
        let truth = passes_read_densely(&meet, |point| gap_to_segment(point, from, to), within);
        let agrees = |read: &[f64], expected: &[f64]| {
            read.len() == expected.len()
                && (read.iter().zip(expected))
                    .all(|(read, expected)| (read - expected).abs() < 1e-10)
        };
        if !agrees(&truth, &worked_out) {
            wrong.push(format!(
                "{case}: the dense read finds {truth:?}, not {worked_out:?}"
            ));
        }
        let line = segment(from.to_array(), to.to_array());
        for (order, one, other) in [
            ("the curve first", &meet, &line),
            ("the line first", &line, &meet),
        ] {
            let mut read: Vec<f64> = (one.approaches(other))
                .filter(|gap| *gap < within)
                .collect();
            read.sort_by(f64::total_cmp);
            if !agrees(&read, &truth) {
                wrong.push(format!("{case}, {order}: read {read:?}, not {truth:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn both_passes_close_to_the_curve_two_walls_meet_along_are_read_on_a_far_larger_part_as_well() {
    let mut wrong = Vec::new();
    for times in [10.0, 100.0] {
        for (case, meet, [start, end], expected) in curves_passed_twice(times) {
            let run = end - start;
            let line = segment((start - run).to_array(), (end + run).to_array());
            for (order, one, other) in [
                ("the curve first", &meet, &line),
                ("the line first", &line, &meet),
            ] {
                let mut read: Vec<f64> = (one.approaches(other))
                    .filter(|gap| *gap < 1e-3 * times)
                    .collect();
                read.sort_by(f64::total_cmp);
                let same = read.len() == expected.len()
                    && (read.iter().zip(expected))
                        .all(|(read, expected)| (read - expected).abs() < 1e-10 * times);
                if !same {
                    wrong.push(format!(
                        "{case}, {times} times larger, {order}: read {read:?}, not {expected:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_rod_reaching_near_a_ring_beside_the_place_it_starts_at_is_read_as_near_as_it_comes() {
    let towards = |angle: f64| DVec3::new(angle.cos(), angle.sin(), 0.0);
    let mut wrong = Vec::new();
    for start in [0.0, 0.4, 1.0, 2.0, 3.0, 4.5, 5.9] {
        let ring = whole_circle([0.0; 3], 5.0, start);
        for beside in [-0.09, -0.05, -0.01, 0.01, 0.05, 0.09] {
            let there = towards(start + beside);
            for (case, near, far) in [
                ("its end 1 away there", there * 4.0, there * -3.0),
                ("its end 2 away there", there * -4.0, there * 3.0),
            ] {
                let rod = segment(near.to_array(), far.to_array());
                for (order, one, other) in [
                    ("the ring first", &ring, &rod),
                    ("the rod first", &rod, &ring),
                ] {
                    let mut read: Vec<f64> = one.approaches(other).collect();
                    read.sort_by(f64::total_cmp);
                    let same = read.len() == 2
                        && (read.iter().zip([1.0, 2.0]))
                            .all(|(read, gap)| (read - gap).abs() < 1e-9);
                    if !same {
                        wrong.push(format!(
                            "{beside} from the start at {start}, {case}, {order}: read {read:?}, \
                             not [1.0, 2.0]"
                        ));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_closed_edge_comes_low_once_at_each_low_and_nowhere_else_wherever_it_starts() {
    let beyond_the_circle = DVec3::X * 8.0;
    let beyond_the_ellipse = DVec3::new(1.0, 0.0, 1.0).normalize() * (3.0 * 2.0_f64.sqrt() + 4.0);
    let line = segment([0.0, 3.0, 0.02], [1000.0, 3.0, 0.02]);
    let mut wrong = Vec::new();
    for start in [0.0, 0.1, 0.4, 1.0, 2.0, 3.0, 4.5, 5.9] {
        let circle = whole_circle([0.0; 3], 5.0, start);
        let rim = whole_circle([400.0, 0.0, 0.0], 5.0, start);
        let ellipse = whole_ellipse(start);
        let cases: [(&str, Vec<f64>, &[f64]); 3] = [
            (
                "a circle towards a point",
                circle
                    .lows(|point| point.distance(beyond_the_circle))
                    .collect(),
                &[3.0],
            ),
            (
                "an ellipse towards a point",
                ellipse
                    .lows(|point| point.distance(beyond_the_ellipse))
                    .collect(),
                &[4.0],
            ),
            (
                "a rim under a line",
                rim.approaches(&line).collect(),
                &[0.02, 0.02],
            ),
        ];
        for (case, read, expected) in cases {
            let same = read.len() == expected.len()
                && (read.iter().zip(expected)).all(|(read, low)| (read - low).abs() < 1e-9);
            if !same {
                wrong.push(format!("{case}, from {start}: {read:?}, not {expected:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
