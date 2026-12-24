//! How the places the faces along a rim ask for are gathered into one list,
//! read without a body.

use std::f64::consts::{PI, TAU};

use glam::DVec3;

use super::merged;
use crate::brep::curve::Circle;
use crate::brep::topology::{CurveId, Edge, VertexId};

const EPS: f64 = 1e-4;

fn unit_circle() -> Circle {
    Circle {
        center: DVec3::ZERO,
        axis: DVec3::Z,
        radius: 1.0,
        u: DVec3::X,
        v: DVec3::Y,
    }
}

fn at(angle: f64) -> DVec3 {
    DVec3::new(angle.cos(), angle.sin(), 0.0)
}

fn whole(from: f64, to: f64) -> Edge {
    Edge {
        curve: CurveId(0),
        ends: None,
        from,
        to,
    }
}

fn arc(from: f64, to: f64) -> Edge {
    Edge {
        curve: CurveId(0),
        ends: Some([VertexId(0), VertexId(1)]),
        from,
        to,
    }
}

fn gathered(edge: &Edge, places: &[DVec3]) -> Vec<DVec3> {
    merged(&unit_circle(), edge, places, EPS)
}

#[test]
fn two_places_within_the_tolerance_are_one_and_the_first_rounds_is_kept() {
    let edge = arc(0.0, PI);
    let places = [at(1.0), at(1.0 + 0.4 * EPS)];
    let swapped = [places[1], places[0]];

    assert_eq!(gathered(&edge, &places), vec![places[0]]);
    assert_eq!(gathered(&edge, &swapped), vec![swapped[0]]);
}

#[test]
fn two_places_further_apart_than_the_tolerance_both_stay() {
    let places = [at(1.0), at(1.0 + 2.0 * EPS)];

    assert_eq!(gathered(&arc(0.0, PI), &places), places.to_vec());
}

#[test]
fn a_third_place_is_measured_from_the_one_kept_and_not_from_the_one_it_joined() {
    let places = [at(1.0), at(1.0 + 0.7 * EPS), at(1.0 + 1.4 * EPS)];

    assert_eq!(gathered(&arc(0.0, PI), &places), vec![places[0], places[2]]);
}

#[test]
fn the_places_come_in_the_way_the_edge_runs() {
    let places = [at(2.0), at(0.5), at(1.0)];

    assert_eq!(
        gathered(&arc(0.0, PI), &places),
        vec![places[1], places[2], places[0]]
    );
    assert_eq!(
        gathered(&arc(PI, 0.0), &places),
        vec![places[0], places[2], places[1]]
    );
}

#[test]
fn on_a_whole_circle_the_last_place_and_the_first_either_side_of_the_break_are_one() {
    let (after, before, far) = (at(0.3 * EPS), at(-0.3 * EPS), at(PI));
    let edge = whole(0.0, TAU);

    assert_eq!(
        gathered(&edge, &[after, before, far]),
        vec![after, far],
        "the first place is the first round's"
    );
    assert_eq!(
        gathered(&edge, &[before, after, far]),
        vec![far, before],
        "the last place is the first round's"
    );
}

#[test]
fn the_break_of_a_whole_circle_is_where_the_edge_starts_wherever_that_is() {
    let edge = whole(1.0, 1.0 + TAU);
    let places = [at(1.0 + 0.3 * EPS), at(1.0 - 0.3 * EPS), at(1.0 + PI)];

    assert_eq!(gathered(&edge, &places), vec![places[0], places[2]]);
}

#[test]
fn two_places_either_side_of_half_a_turn_are_one_whatever_the_break() {
    let places = [at(PI - 0.3 * EPS), at(PI + 0.3 * EPS)];

    for edge in [whole(0.0, TAU), whole(1.0, 1.0 + TAU), whole(TAU, 0.0)] {
        assert_eq!(gathered(&edge, &places), vec![places[0]], "{edge:?}");
    }
}

#[test]
fn a_whole_circle_run_backwards_is_wrapped_and_then_reversed() {
    let places = [at(0.3 * EPS), at(-0.3 * EPS), at(PI)];

    assert_eq!(
        gathered(&whole(TAU, 0.0), &places),
        vec![places[2], places[0]]
    );
}

#[test]
fn an_open_arc_does_not_wrap() {
    let (start, far, end) = (at(0.0), at(PI), at(-0.4 * EPS));
    let places = [start, far, end];

    assert_eq!(gathered(&whole(0.0, TAU), &places), vec![start, far]);
    assert_eq!(
        gathered(&arc(0.0, TAU - 0.4 * EPS), &places),
        vec![start, far, end]
    );
}
