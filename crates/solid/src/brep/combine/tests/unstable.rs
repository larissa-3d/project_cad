//! A step the kernel builds though it reads it unstably (#552): a plane of
//! one operand leaning off square to, or along, the axis of a wall of the
//! other, by more than decision 11 lays exactly and less than a thousandth
//! of a radian, their faces near enough to meet. Built, and noted.
//!
//! Not noted where the kernel itself reads the lean as none (#1422): under
//! half a billionth, `relation.rs` takes the two for exactly square or along
//! and cuts no curve that divides by it. Decision 11 lays no such lean where
//! the opposite face stands exact, as on a part whose sketch the solver left
//! a rounding off: every plate below has one face leaning and the others
//! exact.

use glam::DQuat;

use super::doubt::conical;
use super::round::{ball_of, ring_of};
use super::*;
use crate::brep::{Lean, Unstable};

/// The body turned by `degrees` about `axis`, about the middle of its box.
fn leaning(body: Body, axis: DVec3, degrees: f64) -> Body {
    let (low, high) = body.bounds().expect("a body has a box");
    let turn = DQuat::from_axis_angle(axis, degrees.to_radians());
    body.rotated((low + high) / 2.0, turn, DVec3::ZERO, &[], 0.0)
        .expect("a small turn is made")
}

/// A shaft of radius five about Z, from 0 to 30.
fn shaft() -> Body {
    standing([0.0, 0.0], 5.0, 0.0, 30.0)
}

fn noted(unstable: Option<Unstable>, lean: Lean, degrees: f64) {
    let Some(unstable) = unstable else {
        panic!("a lean of {degrees}° is noted");
    };
    assert_eq!(unstable.lean, lean);
    assert!(
        (unstable.degrees - degrees).abs() <= 1e-6 * degrees,
        "the lean noted is {}°, against {degrees}°",
        unstable.degrees,
    );
}

#[test]
fn a_cut_leaning_a_ten_thousandth_of_a_degree_off_square_to_a_shaft_is_built_and_noted_unstable() {
    let tool = leaning(
        block([-10.0, -10.0, 20.0], [10.0, 10.0, 40.0]),
        DVec3::X,
        1e-4,
    );

    let cut = shaft().cut_by(&tool).expect("the kernel builds it");

    noted(cut.unstable(), Lean::Square, 1e-4);
}

#[test]
fn a_side_leaning_a_ten_thousandth_of_a_degree_off_along_a_bore_is_built_and_noted_unstable() {
    let bored = block([-20.0, -20.0, 0.0], [20.0, 20.0, 30.0])
        .cut_by(&shaft())
        .expect("the block is bored");
    let tool = leaning(
        block([2.0, -30.0, -10.0], [30.0, 30.0, 40.0]),
        DVec3::Y,
        1e-4,
    );

    let cut = bored.cut_by(&tool).expect("the kernel builds it");

    noted(cut.unstable(), Lean::Along, 1e-4);
}

#[test]
fn a_lean_decision_11_lays_exactly_is_not_noted() {
    let tool = leaning(
        block([-10.0, -10.0, 20.0], [10.0, 10.0, 40.0]),
        DVec3::X,
        1e-7,
    );

    let cut = shaft().cut_by(&tool).expect("the kernel builds it");

    assert_eq!(cut.unstable(), None);
}

#[test]
fn a_plane_at_a_real_slant_is_not_noted() {
    let tool = leaning(
        block([-10.0, -10.0, 20.0], [10.0, 10.0, 40.0]),
        DVec3::X,
        30.0,
    );

    let cut = shaft().cut_by(&tool).expect("the kernel builds it");

    assert_eq!(cut.unstable(), None);
}

#[test]
fn a_lean_whose_faces_stand_clear_of_the_wall_is_not_noted() {
    let along = DVec3::new(1.0, 1.0, 0.0).normalize();
    let across = DVec3::new(-1.0, 1.0, 0.0).normalize();
    let frame = |origin: DVec3| Frame {
        origin,
        u: DVec3::Z,
        v: across,
    };
    let disc = Contour {
        corners: vec![DVec2::X * 5.0],
        runs: vec![Run::Round {
            center: DVec2::ZERO,
            turn: TAU,
        }],
    };
    let slanted_shaft = Body::raised(
        &disc,
        &[],
        frame(DVec3::ZERO),
        -frame(DVec3::ZERO).normal() * 30.0,
    )
    .expect("a shaft along a diagonal raises");
    let square = Contour::rectangle(DVec2::splat(-10.0), DVec2::splat(10.0));
    let beyond = Body::raised(&square, &[], frame(along * 31.0), along * 10.0)
        .expect("a block beyond its end raises");
    let tool = leaning(beyond, DVec3::Z, 1e-4);

    let cut = slanted_shaft.cut_by(&tool).expect("the kernel builds it");

    assert_eq!(cut.unstable(), None);
}

#[test]
fn the_least_lean_of_a_step_is_the_one_noted() {
    let tool = leaning(
        leaning(
            block([2.0, -30.0, 20.0], [30.0, 30.0, 50.0]),
            DVec3::Y,
            1e-4,
        ),
        DVec3::X,
        3e-4,
    );

    let cut = shaft().cut_by(&tool).expect("the kernel builds it");

    noted(cut.unstable(), Lean::Along, 1e-4);
}

#[test]
fn a_body_cut_again_after_an_unstable_step_carries_no_note_of_it() {
    let tool = leaning(
        block([-10.0, -10.0, 20.0], [10.0, 10.0, 40.0]),
        DVec3::X,
        1e-4,
    );
    let cut = shaft().cut_by(&tool).expect("the kernel builds it");
    assert!(cut.unstable().is_some(), "the first cut is noted");

    let again = cut
        .cut_by(&block([-10.0, 2.0, -10.0], [10.0, 10.0, 10.0]))
        .expect("the kernel cuts it again");

    assert_eq!(again.unstable(), None);
}

/// Leans the kernel's relation reads as none: the rounding of a solver, and
/// just under the bound.
const READ_AS_NONE: [f64; 2] = [1e-12, 4e-10];

/// Just past the bound, where a ring and a pair of walls are declined and
/// every other wall is noted.
const JUST_PAST: f64 = 6e-10;

const UP_TO_JUST_PAST: [f64; 3] = [READ_AS_NONE[0], READ_AS_NONE[1], JUST_PAST];

/// Which face of a plate leans.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Leaning {
    Top,
    Side,
}

/// A plate standing along `up` on the origin, `height` high, 40 deep, from
/// `x = -20` to `x = side`, one of its faces leaning by `sine` and every
/// other exact.
fn plate(up: DVec3, side: f64, height: f64, leaning: Leaning, sine: f64) -> Body {
    let (risen, gone) = match leaning {
        Leaning::Top => ((side + 20.0) * sine, 0.0),
        Leaning::Side => (0.0, height * sine),
    };
    let outline = Contour::straight(vec![
        DVec2::new(-20.0, 0.0),
        DVec2::new(side, 0.0),
        DVec2::new(side + gone, height + risen),
        DVec2::new(-20.0, height),
    ]);
    let deep = DVec3::X.cross(up);
    let frame = Frame {
        origin: -deep * 20.0,
        u: DVec3::X,
        v: up,
    };
    Body::raised(&outline, &[], frame, deep * 40.0).expect("a plate raises")
}

/// An elliptic shaft about Z, 6 by 4 across.
fn elliptic(from: f64, to: f64) -> Body {
    let outline = Contour {
        corners: vec![DVec2::X * 6.0],
        runs: vec![Run::Oval {
            center: DVec2::ZERO,
            first: DVec2::X * 6.0,
            second: 4.0,
            turn: TAU,
        }],
    };
    Body::raised(&outline, &[], ground(from), DVec3::Z * (to - from))
        .expect("an elliptic shaft raises")
}

/// What is wrong with the notes of a plate and a wall about `up` standing
/// through it, the plate's top, then its side at `side`, leaning by each
/// of `sines`: cut one from the other, both ways.
fn misread(
    what: &str,
    (up, height, side): (DVec3, f64, f64),
    sines: &[f64],
    wall: &Body,
) -> Vec<String> {
    let mut wrong = Vec::new();
    for (leaning, side, lean) in [
        (Leaning::Top, 20.0, Lean::Square),
        (Leaning::Side, side, Lean::Along),
    ] {
        for &sine in sines {
            let plate = plate(up, side, height, leaning, sine);
            for (order, cut) in [
                ("the plate cut by it", plate.cut_by(wall)),
                ("it cut by the plate", wall.cut_by(&plate)),
            ] {
                let case = format!("{what}, {leaning:?} leaning by {sine:e}, {order}");
                let noted = match cut {
                    Ok(cut) => cut.unstable(),
                    Err(declined) => {
                        wrong.push(format!("{case}: declined, {declined:?}"));
                        continue;
                    }
                };
                let degrees = sine.asin().to_degrees();
                let right = match noted {
                    None => sine != JUST_PAST,
                    Some(noted) => {
                        sine == JUST_PAST
                            && noted.lean == lean
                            && (noted.degrees - degrees).abs() <= 1e-5 * degrees
                    }
                };
                if !right {
                    wrong.push(format!("{case}: {noted:?}"));
                }
            }
        }
    }
    wrong
}

#[test]
fn a_lean_the_kernel_reads_as_none_off_a_shaft_is_not_noted_and_one_just_past_is() {
    let shaft = standing([0.0, 0.0], 5.0, -5.0, 35.0);

    let wrong = misread("a shaft", (DVec3::Z, 30.0, 2.0), &UP_TO_JUST_PAST, &shaft);

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_lean_the_kernel_reads_as_none_off_a_cone_or_an_elliptic_shaft_is_not_noted() {
    let through = (DVec3::Z, 30.0, 2.0);
    let cone = conical(7.0, 4.0, -5.0, 35.0);

    let mut wrong = misread("a cone", through, &UP_TO_JUST_PAST, &cone);
    let shaft = elliptic(-5.0, 35.0);
    wrong.extend(misread(
        "an elliptic shaft",
        through,
        &UP_TO_JUST_PAST,
        &shaft,
    ));

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_lean_the_kernel_reads_as_none_off_a_ball_or_a_ring_is_not_noted() {
    let ball = ball_of(2.0, 5.0);
    let ring = ring_of(2.0, 8.0, 3.0);

    let mut wrong = misread("a ball", (DVec3::Y, 4.0, 2.0), &UP_TO_JUST_PAST, &ball);
    wrong.extend(misread(
        "a ring",
        (DVec3::Y, 4.0, 0.0),
        &READ_AS_NONE,
        &ring,
    ));

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A plate bored square to its top, which leans by `sine` while its floor is
/// exact: the bore leans by `sine` off the floor's normal, and no turn lays
/// it.
fn bored_leaning(sine: f64) -> Body {
    let along = DVec3::new(-sine, 0.0, 1.0).normalize();
    let frame = Frame {
        origin: along * -5.0,
        u: DVec3::Y.cross(along),
        v: DVec3::Y,
    };
    let bore = Body::raised(&Contour::circle(DVec2::ZERO, 5.0), &[], frame, along * 40.0)
        .expect("a leaning shaft raises");
    let bored = plate(DVec3::Z, 20.0, 30.0, Leaning::Top, sine)
        .cut_by(&bore)
        .expect("the plate is bored");
    let kept = bored.surfaces.iter().any(|surface| {
        matches!(surface, Surface::Cylinder(cylinder)
            if (cylinder.axis.x.abs() - sine).abs() <= 1e-3 * sine)
    });
    assert!(kept, "the bore leans by {sine:e} still");
    bored
}

#[test]
fn two_walls_whose_lean_the_kernel_reads_as_none_are_not_noted() {
    let mut wrong = Vec::new();
    for (what, hole) in [
        ("a round hole", standing([6.0, 0.0], 5.0, -5.0, 35.0)),
        ("an elliptic hole", elliptic(-5.0, 35.0)),
    ] {
        for sine in READ_AS_NONE {
            let noted = match bored_leaning(sine).cut_by(&hole) {
                Ok(cut) => cut.unstable(),
                Err(declined) => {
                    wrong.push(format!("{what}, by {sine:e}: declined, {declined:?}"));
                    continue;
                }
            };
            if noted.is_some() {
                wrong.push(format!("{what}, by {sine:e}: {noted:?}"));
            }
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The hole of `radius` along X, square to the bore of [`bored_leaning`],
/// halfway up the plate and through both its sides.
fn crossing(radius: f64) -> Body {
    let frame = Frame {
        origin: DVec3::new(-30.0, 0.0, 15.0),
        u: DVec3::Y,
        v: DVec3::Z,
    };
    Body::raised(
        &Contour::circle(DVec2::ZERO, radius),
        &[],
        frame,
        DVec3::X * 60.0,
    )
    .expect("a hole across raises")
}

#[test]
fn two_walls_crossed_a_lean_the_kernel_reads_as_none_off_square_are_not_noted() {
    let mut wrong = Vec::new();
    for radius in [3.0, 5.0] {
        let hole = crossing(radius);
        let square = bored_leaning(0.0)
            .cut_by(&hole)
            .expect("the bore is crossed square")
            .volume();
        for sine in UP_TO_JUST_PAST {
            let case = format!("a hole of {radius} across, by {sine:e}");
            let cut = match bored_leaning(sine).cut_by(&hole) {
                Ok(cut) => cut,
                Err(declined) => {
                    wrong.push(format!("{case}: declined, {declined:?}"));
                    continue;
                }
            };
            let noted = cut.unstable();
            let degrees = sine.asin().to_degrees();
            let right = match noted {
                None => sine != JUST_PAST,
                Some(noted) => {
                    sine == JUST_PAST
                        && noted.lean == Lean::Across
                        && (noted.degrees - degrees).abs() <= 1e-5 * degrees
                }
            };
            if !right {
                wrong.push(format!("{case}: {noted:?}"));
            }
            let raised = 20.0 * sine * (40.0 * 40.0 - TAU / 2.0 * 25.0);
            let off = cut.volume() - square - raised;
            if off.abs() > 1e-12 * square {
                wrong.push(format!("{case}: {off:e} off the volume at zero, {square}"));
            }
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The volume at zero the test above compares with, for equal radii: the
/// plate less two cylinders, what they share given back.
#[test]
fn a_bore_crossed_square_by_its_equal_holds_the_arithmetics_volume() {
    let cut = bored_leaning(0.0)
        .cut_by(&crossing(5.0))
        .expect("the bore is crossed square");

    let shared = 16.0 * 125.0 / 3.0;
    let expected = 48_000.0 - TAU / 2.0 * 25.0 * (30.0 + 40.0) + shared;
    let volume = cut.volume();
    assert!(
        (volume - expected).abs() <= 1e-9 * expected,
        "{volume} against {expected}"
    );
}

/// A body read from a file carries a slack, and is read as loosely: the bound
/// follows it, a hundred times and more past the one of an exact body.
#[test]
fn a_lean_under_the_slack_of_a_body_is_not_noted_and_one_just_past_it_is() {
    const SLACK: f64 = 1e-5;
    let shaft = standing([0.0, 0.0], 5.0, -5.0, 35.0);
    let mut wrong = Vec::new();
    for (leaning, side, lean) in [
        (Leaning::Top, 20.0, Lean::Square),
        (Leaning::Side, 2.0, Lean::Along),
    ] {
        let exact = plate(DVec3::Z, side, 30.0, leaning, 0.0);
        let reach = exact.scale().joined(shaft.scale()).reach();
        let bound = SLACK / (2.0 * reach);
        assert!(bound > 100.0 * JUST_PAST, "{bound:e} tells the slack apart");
        for (share, slack, told) in [(0.9, SLACK, false), (1.1, SLACK, true), (0.9, 0.0, true)] {
            let sine = share * bound;
            let drawn = plate(DVec3::Z, side, 30.0, leaning, sine);
            let scale = drawn.scale().slackened(slack);
            let read = drawn.read_at(scale);
            let case = format!("{leaning:?}, {share} of the bound, a slack of {slack:e}");
            match read.cut_by(&shaft) {
                Ok(cut) => {
                    let noted = cut.unstable();
                    if noted.map(|noted| noted.lean) != told.then_some(lean) {
                        wrong.push(format!("{case}: {noted:?}"));
                    }
                }
                Err(declined) => wrong.push(format!("{case}: declined, {declined:?}")),
            }
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
