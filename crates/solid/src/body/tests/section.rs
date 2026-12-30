//! How far off a cutting plane a place of the body still lies on it: what
//! `Body::on_a_plane` answers, held to what it is for rather than to how it
//! is reckoned; and a cut of a free form that no face can fill.
//!
//! Closes #1469 — the whole transcription is in
//! `crates/solid/tests/the_section_of_a_part_with_a_b_spline_face_is_filled.rs`;
//! this is a drawing no file makes, one with a hole.
//! - a cut that cannot be filled is left open —
//!   `a_cut_of_a_free_form_that_no_face_can_fill_is_left_open`

use super::*;
use crate::body::section::Clipped;

#[path = "../../../tests/patches/mod.rs"]
mod patches;

/// A box over the ground, from `low` to `high` and `height` up, raised by the
/// exact kernel.
fn exact_box(low: DVec2, high: DVec2, height: f64) -> Body {
    let body = block(low, high, height);
    assert!(body.is_exact(), "the exact kernel declined the box");
    body
}

/// A box standing off the origin towards -X and -Y, its farthest coordinate
/// the near corner's x, `size` from the origin, with every other coordinate
/// nearer.
fn off_the_origin(size: f64) -> Body {
    exact_box(
        DVec2::new(-size, -0.6 * size),
        DVec2::new(-0.5 * size, -0.3 * size),
        0.4 * size,
    )
}

/// Where a plane stands no longer enters the answer (#579): the body's own
/// size is all it is read off, the same call after call.
#[test]
fn an_exact_body_lies_on_any_plane_by_its_own_size_twice_as_far_off_it_when_twice_as_large() {
    let small = off_the_origin(100.0);
    let large = off_the_origin(200.0);
    let tolerance = small.on_a_plane();

    assert_eq!(small.on_a_plane(), tolerance, "asked again");
    let twice = large.on_a_plane();
    assert!(
        tolerance > 0.0 && (twice / tolerance - 2.0).abs() < 1e-12,
        "{tolerance} off a plane for the exact box 100 out, {twice} for the one 200 out",
    );
}

#[test]
fn what_lies_on_a_plane_through_a_body_is_far_below_its_size_and_far_above_the_rounding_there() {
    for size in [1.0, 100.0, 5000.0] {
        let body = off_the_origin(size);
        let tolerance = body.on_a_plane();

        assert!(
            tolerance < 1e-6 * size,
            "a box {size} out: {tolerance} off a plane still on it is no hair",
        );
        assert!(
            tolerance > 1e3 * f64::EPSILON * size,
            "a box {size} out: {tolerance} off a plane is within the rounding of the coordinates \
             there",
        );
    }
}

/// How far along `normal`, from the origin, the body reaches.
fn reach_along(body: &Body, normal: DVec3) -> f64 {
    let (low, high) = body.bounds().expect("something is left");
    low.dot(normal).max(high.dot(normal))
}

#[test]
fn a_face_standing_that_far_in_front_of_a_cutting_plane_is_kept_behind_it() {
    let faces = [
        (
            "the top of a box 100 out",
            DVec2::new(-100.0, -60.0),
            DVec2::new(-50.0, -30.0),
            40.0,
            DVec3::Z,
        ),
        (
            "the side towards +X of a box 100 out",
            DVec2::new(-100.0, -60.0),
            DVec2::new(-50.0, -30.0),
            40.0,
            DVec3::X,
        ),
        (
            "the top of a box half a unit about the origin",
            DVec2::splat(-0.5),
            DVec2::splat(0.25),
            0.5,
            DVec3::Z,
        ),
    ];
    for (face, low, high, height, normal) in faces {
        let body = exact_box(low, high, height);
        let at = reach_along(&body, normal);
        let plane = at - 0.9 * body.on_a_plane();
        let tolerance = body.on_a_plane();
        assert!(
            at - plane <= tolerance,
            "{face}: the fixture's face stands {} in front of the plane, beyond \
             the {tolerance} the body says still lies on it",
            at - plane,
        );

        let grazed = body.behind(normal, plane);
        assert!(
            reach_along(&grazed, normal) >= at - tolerance,
            "{face}: a plane {} behind it took it back to {}",
            at - plane,
            reach_along(&grazed, normal),
        );
        assert!(
            (grazed.volume() - body.volume()).abs() < 1e-9 * body.volume(),
            "{face}: a plane {} behind it took matter away: {} of {}",
            at - plane,
            grazed.volume(),
            body.volume(),
        );

        let cut = body.behind(normal, at - 1e3 * tolerance);
        assert!(
            reach_along(&cut, normal) <= at - 5e2 * tolerance,
            "{face}: a plane a thousand times as far behind it left it at {}",
            reach_along(&cut, normal),
        );
    }
}

/// The bulging box drawn with one triangle of its front gone, cut through the
/// hole that leaves: the outline of the cut does not close.
#[test]
fn a_cut_of_a_free_form_that_no_face_can_fill_is_left_open() {
    let whole = (crate::step::read(&patches::bulging_box(), 1.0))
        .expect("the box opens")
        .remove(0);
    let exact = whole.exact().expect("the box is exact");
    let mut drawn = exact.drawn().clone();
    let of_the_front = |corners: &[DVec3; 3]| {
        let sides = corners.map(|corner| corner.z > 5.0);
        corners.iter().all(|corner| corner.y.abs() < 1e-9) && sides != [sides[0]; 3]
    };
    let gone = (drawn.triangles.iter().position(of_the_front)).expect("the front is cut");
    drawn.triangles[gone] = [drawn.triangles[gone][0]; 3];
    let holed = Body {
        matter: Matter::Clipped(Box::new(Clipped {
            whole: exact.clone(),
            drawn,
        })),
    };
    assert!(!holed.is_closed(), "the drawing has its hole");

    let left = holed.behind(DVec3::Z, 5.0);

    assert!(!left.is_closed(), "it says it is closed");
    let level = |corners: &&[DVec3; 3]| corners.iter().all(|at| (at.z - 5.0).abs() < 1e-9);
    let (triangles, drawn_whole) = (left.triangles(), whole.behind(DVec3::Z, 5.0).triangles());
    assert_eq!(triangles.iter().filter(level).count(), 0, "it is filled");
    assert!(
        drawn_whole.iter().filter(level).count() > 0,
        "the box without the hole is filled there"
    );
    let floor = left.ray_hit(DVec3::new(15.0, 10.0, 60.0), DVec3::NEG_Z);
    assert!(
        floor.is_some_and(|hit| (hit.distance - 61.25).abs() < 0.01),
        "looked into, it shows {floor:?}, not its floor"
    );
}
