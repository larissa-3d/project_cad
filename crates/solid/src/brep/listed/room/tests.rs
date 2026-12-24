//! What brep/listed/room.rs is held to.
//!
//! Closes #1290 — the whole transcription is in
//! `crates/solid/tests/a_step_part_whose_corners_stand_off_its_edges.rs`; this
//! is what the kernel asks before it takes two places for one, on small bodies
//! drawn true.
//! - A slack never swallows a thin place, whichever two places face one
//!   another across it, and never refuses one it leaves room for —
//!   `two_places_nearer_than_the_bound_crowd_a_body_and_as_far_as_it_leave_room`
//! - What stands beside a face is not near it, however little higher —
//!   `two_pads_side_by_side_at_nearly_one_height_leave_each_other_room`
//!
//! Each pair of the first stands so that no other two places of it are as
//! near: a point has no edge of its own, a ball neither edge nor corner but
//! its poles, and an edge over a round wall is nearest it away from its ends.
//! They stand away from the origin, where a box left empty would pass for one.

use std::f64::consts::{FRAC_1_SQRT_2, TAU};

use glam::DVec2;

use super::*;
use crate::brep::turned::tests::about_y;
use crate::brep::turned::tests::round::{ball, bent};
use crate::profile::{Contour, Frame, Run};

const GAP: f64 = 0.01;

fn level(origin: [f64; 3]) -> Frame {
    Frame {
        origin: DVec3::from(origin),
        u: DVec3::X,
        v: DVec3::Y,
    }
}

fn block(low: [f64; 3], high: [f64; 3]) -> Body {
    let outline = Contour::rectangle(DVec2::new(low[0], low[1]), DVec2::new(high[0], high[1]));
    let frame = level([0.0, 0.0, low[2]]);
    Body::raised(&outline, &[], frame, DVec3::Z * (high[2] - low[2])).expect("a block raises")
}

fn post(center: [f64; 2], radius: f64, low: f64, high: f64) -> Body {
    let center = DVec2::from(center);
    let outline = Contour {
        corners: vec![center + DVec2::X * radius],
        runs: vec![Run::Round { center, turn: TAU }],
    };
    let frame = level([0.0, 0.0, low]);
    Body::raised(&outline, &[], frame, DVec3::Z * (high - low)).expect("a post raises")
}

/// A cone 8 long whose point stands at `point` and looks along Y, or against
/// it for a `length` below nought.
fn pointed(point: [f64; 3], length: f64) -> Body {
    let mut corners = [
        ([-length, 0.0], None),
        ([-length, 4.0], None),
        ([0.0; 2], None),
    ];
    if length < 0.0 {
        corners.reverse();
    }
    Body::turned(&bent(&[&corners]), level(point), &about_y(360.0)).expect("a cone turns")
}

/// A ball of radius 5, its poles along Y.
fn round(center: [f64; 3]) -> Body {
    Body::turned(&ball(), level(center), &about_y(360.0)).expect("a ball turns")
}

/// A square bar 10 long about an axis across the diagonal of X and Y, one of
/// its edges the nearest of it to the upright line at `corner`, by `gap` and
/// halfway up from `middle`.
fn bar_across(corner: [f64; 2], gap: f64, middle: f64) -> Body {
    let away = DVec3::new(FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0);
    let frame = Frame {
        origin: DVec3::new(corner[0], corner[1], middle),
        u: away,
        v: DVec3::Z,
    };
    let along = frame.normal();
    let frame = Frame {
        origin: frame.origin - along * 5.0,
        ..frame
    };
    let outline = Contour::straight(vec![
        DVec2::new(gap, 0.0),
        DVec2::new(gap + 2.0, -2.0),
        DVec2::new(gap + 4.0, 0.0),
        DVec2::new(gap + 2.0, 2.0),
    ]);
    Body::raised(&outline, &[], frame, along * 10.0).expect("a bar raises")
}

#[test]
fn two_places_nearer_than_the_bound_crowd_a_body_and_as_far_as_it_leave_room() {
    let aside = GAP * FRAC_1_SQRT_2;
    let cases = [
        (
            "two points, one looking at the other",
            pointed([20.0, 0.0, 3.0], 8.0),
            pointed([20.0, GAP, 3.0], -8.0),
        ),
        (
            "a point looking past the edge of a block",
            pointed([20.0, 0.0, 3.0], 8.0),
            block([20.0 + aside, aside, -5.0], [30.0, 10.0, 12.0]),
        ),
        (
            "a point looking at a face",
            pointed([20.0, 0.0, 3.0], 8.0),
            block([10.0, GAP, -5.0], [30.0, 10.0, 12.0]),
        ),
        (
            "a ball beside a face",
            round([20.0, 0.0, 3.0]),
            block([25.0 + GAP, -7.0, -6.0], [35.0, 8.0, 12.0]),
        ),
        (
            "two edges, one across the other",
            block([10.0, 10.0, 0.0], [20.0, 20.0, 10.0]),
            bar_across([20.0, 20.0], GAP, 5.0),
        ),
        (
            "an edge across a round wall",
            post([20.0, 20.0], 5.0, 0.0, 10.0),
            block([8.0, 25.0 + GAP, 3.0], [31.0, 30.0, 7.0]),
        ),
    ];
    for (case, one, other) in cases {
        let body = one.joined(&other).expect("two bodies apart are joined");

        assert!(body.crowded(GAP * 1.01), "{case}: not seen a hair past");
        assert!(
            !body.crowded(GAP * 0.99),
            "{case}: seen where there is room"
        );
    }
}

#[test]
fn two_pads_side_by_side_at_nearly_one_height_leave_each_other_room() {
    let low = block([10.0, 10.0, 0.0], [20.0, 20.0, 5.0]);
    let high = block([23.0, 10.0, -1.0], [33.0, 20.0, 5.0 + GAP]);
    let body = low.joined(&high).expect("two pads apart are joined");

    assert!(!body.crowded(GAP * 1.01));
}
