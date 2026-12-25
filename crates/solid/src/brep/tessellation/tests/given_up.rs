//! A body whose folds use up what may be looked at for them (#1335): how much
//! that is, what a cut given up is worth, and what the body is handed back with.
//!
//! The half ball hollowed by a cone is the one of
//! `crates/solid/tests/a_half_ball_cut_a_hair_under_its_radius_is_drawn_or_declined_quickly_whatever_its_axis.rs`
//! that a file writes with its rim through its pole: the kernel reads the ball
//! about the rim's own axis, which is how it is built here.

use std::f64::consts::TAU;

use glam::{DVec2, DVec3};

use super::super::sampling::Samples;
use super::super::{Cut, Cutting, LOOKED_AT, LOOKED_AT_EACH};
use super::fixtures;
use crate::brep::VIEWED;
use crate::brep::surface::{Cylinder, Sphere, Surface};
use crate::brep::topology::{Body, Coedge};
use crate::brep::turned::tests::round::{ring, turned};
use crate::profile::{Contour, Frame};
use crate::turning::{Axis, Straight, Turn};

/// The body cut once, `left` being what its folds may still have looked at.
fn cut_once(body: &Body, tolerance: f64, left: &mut Option<usize>) -> Cut {
    let cutting = Cutting::from(tolerance);
    body.cut_on(Samples::of(body, cutting), cutting, left)
}

#[test]
fn what_may_be_looked_at_for_the_folds_of_a_body_grows_with_the_triangles_it_is_drawn_with() {
    let ring = turned(&ring(), 360.0);
    let allowed = |tolerance: f64| {
        let mut left = None;
        let cut = cut_once(&ring, tolerance, &mut left);
        (cut.triangles.len(), left.expect("a first cut sets it"))
    };

    let (few, small) = allowed(0.1);
    assert!(few * LOOKED_AT_EACH < LOOKED_AT, "{few} triangles");
    assert_eq!(small, LOOKED_AT, "a body of {few} triangles");

    let (many, large) = allowed(1e-4);
    assert!(many * LOOKED_AT_EACH > LOOKED_AT, "{many} triangles");
    assert_eq!(large, many * LOOKED_AT_EACH, "a body of {many} triangles");
}

#[test]
fn a_cut_whose_folds_are_given_up_is_not_right_and_does_not_stand_in_for_the_first() {
    let beside_a_grid_angle = 3.0 * TAU / 16.0 + 5e-5;
    let body = fixtures::stock_with_a_hole_tangent_at(beside_a_grid_angle);
    let tolerance = 0.1;
    let undone = cut_once(&body, tolerance, &mut None);
    assert!(
        undone.is_right() && undone.stands_in_for(&undone),
        "its folds undone, the body is cut right",
    );

    let given_up = cut_once(&body, tolerance, &mut Some(0));

    assert_eq!(
        given_up.uncut.len(),
        1,
        "the face the folds are given up on"
    );
    assert!(!given_up.is_right());
    assert!(!given_up.stands_in_for(&undone));
}

/// Half the ball of radius 5 about the origin, on the side of Y, its sphere read
/// about Y and its rim one arc from X round to it.
fn half_ball() -> Body {
    let mut build = fixtures::Build::new();
    let about_y = Cylinder::about(DVec3::ZERO, DVec3::Y, 5.0);
    let corner = build.vertex(DVec3::X * 5.0);
    let rim = build.circle_about(about_y, 0.0, corner);
    let (flat, flipped) = build.plane(DVec3::ZERO, DVec3::NEG_Y);
    let ball = build.surface(Surface::Sphere(Sphere::through(
        DVec3::ZERO,
        DVec3::Y,
        0.0,
        5.0,
    )));
    build.face(
        flat,
        flipped,
        vec![vec![Coedge {
            edge: rim,
            forward: false,
        }]],
    );
    build.face(
        ball,
        false,
        vec![vec![Coedge {
            edge: rim,
            forward: true,
        }]],
    );
    build.finish(5.0)
}

/// A cone about Z of `radius` on the ground, its apex at `apex`.
fn cone(radius: f64, apex: f64) -> Body {
    let upright = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Z,
    };
    let section = Contour::straight(vec![DVec2::Y * apex, DVec2::X * radius, DVec2::ZERO]);
    let turn = Turn {
        axis: Axis {
            origin: DVec2::ZERO,
            direction: DVec2::Y,
        },
        angle: TAU,
        resolution: 0.0,
        on_the_axis: 1e-9,
    };
    let section =
        Straight::of(&section, &[], upright, &turn, 0.0).expect("the section is straight");
    Body::turned(&section, upright, &turn).expect("the cone turns")
}

#[test]
fn a_body_whose_first_cut_settles_and_a_later_one_is_given_up_is_handed_back_with_a_face_uncut() {
    let body = half_ball()
        .cut_by(&cone(5.0 - 1e-5, 1000.0))
        .expect("the cone is cut out");
    let tolerance = VIEWED * body.reach_of_its_own();
    let mut left = None;
    let first = cut_once(&body, tolerance, &mut left);
    assert!(
        first.uncut.is_empty() && left > Some(0) && !first.is_right(),
        "the first cut settles crossed: {:?} uncut, {left:?} left",
        first.uncut,
    );
    let next = cut_once(&body, 0.9 * tolerance, &mut left);
    assert_eq!(left, Some(0), "the next way uses up what is left");
    assert!(!next.uncut.is_empty(), "the next way is given up");

    let drawn = body.triangles_by_face(tolerance);

    assert!(
        !drawn.uncut.is_empty(),
        "no way draws it right, and one is given up, yet it is handed back whole",
    );
}
