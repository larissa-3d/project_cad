//! How far a line runs from a place of a face before it may meet a face, the
//! places of a face something of the body crowds, and where a line enters and
//! leaves the box of a face.

use std::f64::consts::TAU;

use glam::{DVec2, DVec3};

use super::{EPS, block, ground, lying, sixteen, standing, whole_point};
use crate::brep::ray::Boxes;
use crate::brep::topology::{Body, FaceId};
use crate::brep::turned::tests::about_y;
use crate::brep::turned::tests::round::{ball, bent, ring, turned};
use crate::profile::{Contour, Frame, Run};
use crate::soundness::Lines;
use crate::turning::Straight;

const CLOSE: f64 = 1e-6;
const ROOM: f64 = 1e-3;

fn both(one: Body, other: Body) -> Body {
    one.joined(&other).expect("the two are one body")
}

fn risen(straight: &Straight, height: f64) -> Body {
    let frame = Frame {
        origin: DVec3::Y * height,
        ..ground(0.0)
    };
    Body::turned(straight, frame, &about_y(360.0)).expect("the profile turns")
}

fn in_either_order(body: Body) -> [Body; 2] {
    let mut backwards = body.clone();
    backwards.faces.reverse();
    [body, backwards]
}

fn face_facing(body: &Body, place: DVec3, outward: DVec3) -> FaceId {
    body.face_ids()
        .find(|&face| {
            let lying = body.face(face);
            let surface = body.surface(lying.surface);
            let normal = surface.normal(surface.parameters(place));
            let out = if lying.flipped { -normal } else { normal };
            surface.distance(place).abs() <= 1e-9 && out.dot(outward) > 0.999
        })
        .unwrap_or_else(|| panic!("no face faces {outward} at {place}"))
}

fn clear(body: &Body, [place, outward]: [DVec3; 2], direction: DVec3) -> Option<f64> {
    let face = face_facing(body, place, outward);
    body.rays(EPS).clear_from(face, place, direction, ROOM)
}

fn assert_clear_for(found: Option<f64>, expected: f64, what: &str) {
    assert!(
        found.is_some_and(|clear| (clear - expected).abs() <= CLOSE),
        "{what}: clear for {found:?}, not for {expected}"
    );
}

#[test]
fn a_line_into_a_block_is_clear_up_to_its_far_face_and_one_meeting_nothing_is_clear_for_ever() {
    let slab = block([-20.0, -20.0, 0.0], [20.0, 20.0, 10.0]);
    let beside = both(slab.clone(), block([30.0, -20.0, 20.0], [40.0, 20.0, 30.0]));
    let top = [DVec3::new(3.0, 4.0, 10.0), DVec3::Z];
    for body in [slab, beside] {
        assert_clear_for(clear(&body, top, DVec3::NEG_Z), 10.0, "into the block");
        assert_eq!(clear(&body, top, DVec3::Z), Some(f64::INFINITY));
    }
}

#[test]
fn a_line_through_a_round_face_is_clear_up_to_the_nearer_of_the_two_places_it_meets_it() {
    let flat = block([-20.0, -10.0, -20.0], [20.0, 0.0, 20.0]);
    let level = block([-20.0, -20.0, -10.0], [20.0, 20.0, 0.0]);
    let cases = [
        ("a ball", both(flat, risen(&ball(), 15.0)), DVec3::Y),
        (
            "a round bar",
            both(level, lying([0.0, 15.0], 5.0, -10.0, 10.0)),
            DVec3::Z,
        ),
    ];
    for (what, body, outward) in cases {
        for body in in_either_order(body) {
            for (aside, expected) in [(0.0, 10.0), (3.0, 11.0), (-3.0, 11.0)] {
                let from = [DVec3::X * aside, outward];
                assert_clear_for(clear(&body, from, outward), expected, what);
            }
        }
    }
}

#[test]
fn a_face_the_line_runs_along_or_grazes_past_a_nearer_one_does_not_hide_the_nearer_one() {
    let above = || block([-20.0, -20.0, 20.0], [20.0, 20.0, 30.0]);
    let beyond = || block([-20.0, 14.0, -20.0], [20.0, 20.0, 20.0]);
    let down = [DVec3::new(5.0, 0.0, 30.0), DVec3::Z];
    let back = |x: f64| [DVec3::new(x, 20.0, 0.0), DVec3::Y];
    let cases = [
        (
            "along a flat",
            both(above(), block([5.0, -20.0, 0.0], [20.0, 20.0, 10.0])),
            down,
            10.0,
        ),
        (
            "along a ruling of a round wall",
            both(above(), standing([8.0, 0.0], 3.0, 0.0, 10.0)),
            down,
            10.0,
        ),
        (
            "through the point of a cone",
            both(beyond(), whole_point()),
            back(0.0),
            6.0,
        ),
        (
            "grazing a round wall",
            both(above(), lying([0.0, 0.0], 5.0, -10.0, 10.0)),
            down,
            10.0,
        ),
        (
            "grazing a ball",
            both(beyond(), turned(&ball(), 360.0)),
            back(5.0),
            6.0,
        ),
    ];
    for (what, body, from, expected) in cases {
        for body in in_either_order(body) {
            assert_clear_for(clear(&body, from, -from[1]), expected, what);
        }
    }
}

#[test]
fn a_line_running_along_the_end_of_an_arch_between_its_feet_is_clear_only_up_to_its_feet() {
    let arch = Contour::straight(
        [
            [0.0, 10.0],
            [5.0, 10.0],
            [5.0, 25.0],
            [15.0, 25.0],
            [15.0, 10.0],
            [20.0, 10.0],
            [20.0, 30.0],
            [0.0, 30.0],
        ]
        .map(DVec2::from)
        .to_vec(),
    );
    let upright = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Z,
    };
    let arch = Body::raised(&arch, &[], upright, DVec3::Y * 5.0).expect("the arch raises");
    let body = both(block([-5.0, -5.0, -10.0], [25.0, 10.0, 0.0]), arch);
    for body in in_either_order(body) {
        for (y, expected) in [(0.0, 10.0), (2.0, 25.0)] {
            let from = [DVec3::new(10.0, y, 0.0), DVec3::Z];
            assert_clear_for(
                clear(&body, from, DVec3::Z),
                expected,
                &format!("{y} from the end of the arch"),
            );
        }
    }
}

#[test]
fn a_place_something_touches_is_crowded_from_both_sides_and_one_beside_it_is_not() {
    let point_down = bent(&[&[([0.0, 0.0], None), ([10.0, 0.0], None), ([10.0, 5.0], None)]]);
    let flat = || block([-20.0, -10.0, -20.0], [20.0, 0.0, 20.0]);
    let level = || block([-20.0, -20.0, -10.0], [20.0, 20.0, 0.0]);
    let cases = [
        ("a ball", flat(), risen(&ball(), 5.0), DVec3::ZERO, DVec3::Y),
        (
            "the point of a cone",
            flat(),
            risen(&point_down, 0.0),
            DVec3::ZERO,
            DVec3::Y,
        ),
        (
            "a ring",
            flat(),
            risen(&ring(), -1.0),
            DVec3::X * 6.0,
            DVec3::Y,
        ),
        (
            "a round bar",
            level(),
            lying([0.0, 5.0], 5.0, -10.0, 10.0),
            DVec3::ZERO,
            DVec3::Z,
        ),
    ];
    for (what, slab, touching, place, outward) in cases {
        for body in in_either_order(both(slab, touching)) {
            for direction in [outward, -outward] {
                assert_eq!(
                    clear(&body, [place, outward], direction),
                    None,
                    "{what} touches the place, asked along {direction}"
                );
            }
            let beside = [place + DVec3::X * 12.0, outward];
            assert_clear_for(clear(&body, beside, -outward), 10.0, what);
            assert_eq!(clear(&body, beside, outward), Some(f64::INFINITY), "{what}");
        }
    }
}

#[test]
fn a_sheet_thinner_than_the_room_asked_for_is_crowded_from_both_sides_and_a_thicker_one_is_not() {
    for (thick, into, out_of) in [
        (0.5 * ROOM, None, None),
        (2.0 * ROOM, Some(2.0 * ROOM), Some(f64::INFINITY)),
    ] {
        let sheet = block([-20.0, -20.0, 0.0], [20.0, 20.0, thick]);
        let top = [DVec3::new(3.0, 4.0, thick), DVec3::Z];
        assert_eq!(clear(&sheet, top, DVec3::Z), out_of, "{thick} thick");
        let found = clear(&sheet, top, DVec3::NEG_Z);
        match into {
            Some(into) => assert_clear_for(found, into, "through the sheet"),
            None => assert_eq!(found, None, "{thick} thick"),
        }
    }
}

#[test]
fn a_place_whose_own_face_comes_back_within_the_room_asked_for_is_crowded_from_both_sides() {
    let fin = |half: f64| {
        let first = DVec2::X * 5.0;
        let oval = Contour {
            corners: vec![first],
            runs: vec![Run::Oval {
                center: DVec2::ZERO,
                first,
                second: half,
                turn: TAU,
            }],
        };
        Body::raised(&oval, &[], ground(0.0), DVec3::Z * 10.0).expect("the fin raises")
    };
    let bored = |half: f64| {
        let slab = Contour::rectangle(DVec2::splat(-2.0), DVec2::splat(2.0));
        let bore = Contour::circle(DVec2::ZERO, half);
        Body::raised(&slab, &[bore], ground(0.0), DVec3::Z * 10.0).expect("the slab raises")
    };
    for across in [0.5 * ROOM, 2.0 * ROOM] {
        let half = across / 2.0;
        let place = DVec3::new(0.0, half, 5.0);
        let cases = [
            ("a rod", standing([0.0; 2], half, 0.0, 10.0), DVec3::Y),
            ("a fin", fin(half), DVec3::Y),
            ("a bore", bored(half), DVec3::NEG_Y),
        ];
        for (what, body, outward) in cases {
            let away = if what == "a bore" {
                2.0 - half
            } else {
                f64::INFINITY
            };
            for (direction, thick) in [(DVec3::NEG_Y, across), (DVec3::Y, away)] {
                let found = clear(&body, [place, outward], direction);
                let what = format!("{what} {across} across, along {direction}");
                if across < ROOM {
                    assert_eq!(found, None, "{what}");
                } else if thick.is_finite() {
                    assert_clear_for(found, thick, &what);
                } else {
                    assert_eq!(found, Some(thick), "{what}");
                }
            }
        }
    }
}

const SLACK: f64 = 0.01;

fn slackened(body: Body) -> Body {
    let scale = body.scale.slackened(SLACK);
    Body { scale, ..body }
}

#[test]
fn a_place_within_the_slack_of_an_edge_of_its_own_face_is_crowded_from_both_sides() {
    let body = slackened(block([-20.0, -20.0, 0.0], [20.0, 20.0, 10.0]));
    let at = |inside: f64| [DVec3::new(20.0 - inside, 0.0, 10.0), DVec3::Z];
    for direction in [DVec3::Z, DVec3::NEG_Z] {
        assert_eq!(clear(&body, at(SLACK / 2.0), direction), None);
    }
    assert_clear_for(clear(&body, at(2.0 * SLACK), DVec3::NEG_Z), 10.0, "inside");
    let out = clear(&body, at(2.0 * SLACK), DVec3::Z);
    assert_eq!(out, Some(f64::INFINITY));
}

#[test]
fn a_line_passing_an_edge_of_a_face_within_the_slack_is_taken_to_meet_that_face() {
    let slab = block([-20.0, -20.0, 0.0], [20.0, 20.0, 10.0]);
    let above = block([5.0, -20.0, 30.0], [20.0, 20.0, 40.0]);
    let body = slackened(both(slab, above));
    let beside = |away: f64| [DVec3::new(5.0 - away, 0.0, 10.0), DVec3::Z];
    for body in in_either_order(body) {
        let past = clear(&body, beside(SLACK / 2.0), DVec3::Z);
        assert_clear_for(past, 20.0, "within the slack of the edge");
        let clear = clear(&body, beside(2.0 * SLACK), DVec3::Z);
        assert_eq!(clear, Some(f64::INFINITY));
    }
}

#[test]
fn a_line_lying_along_the_face_it_starts_on_is_not_clear() {
    let slab = block([-20.0, -20.0, 0.0], [20.0, 20.0, 10.0]);
    let top = [DVec3::new(3.0, 4.0, 10.0), DVec3::Z];
    assert_eq!(clear(&slab, top, DVec3::X), None);
    let post = standing([0.0, 0.0], 5.0, 0.0, 10.0);
    let wall = [DVec3::new(5.0, 0.0, 5.0), DVec3::X];
    assert_eq!(clear(&post, wall, DVec3::Y), None);
}

#[test]
fn the_span_of_a_line_in_the_box_of_a_face_is_the_stretch_no_place_of_which_misses_it() {
    let rounds = [ball(), ring()].map(|round| turned(&round, 360.0));
    let (mut entered, mut missed) = (0, 0);
    for body in sixteen().into_iter().chain(rounds) {
        let boxes = Boxes::of(&body, EPS);
        let reach = DVec3::splat(body.reach() + 1.0);
        let lines = Lines::across(-reach, reach, 12);
        let far = 4.0 * reach.length();
        for index in 0..lines.count() {
            let (origin, direction) = lines.line(index);
            for face in body.face_ids() {
                let misses = |at: f64| boxes.misses(face, origin + direction * at);
                let Some([enters, leaves]) = boxes.span(face, origin, direction) else {
                    missed += 1;
                    for step in -200..=200 {
                        let at = far * f64::from(step) / 200.0;
                        assert!(misses(at), "line {index} meets {face:?} at {at}");
                    }
                    continue;
                };
                entered += 1;
                let stray = 1e-9;
                assert!(
                    misses(enters - stray) && misses(leaves + stray),
                    "line {index} is in the box of {face:?} before {enters} or past {leaves}"
                );
                for share in [0.0, 0.3, 0.5, 1.0] {
                    let within = (leaves - enters - 2.0 * stray).max(0.0);
                    let at = (enters + stray + within * share).min(leaves);
                    assert!(
                        !misses(at),
                        "line {index} is out of the box of {face:?} at {at}, between {enters} and {leaves}"
                    );
                }
            }
        }
    }
    assert!(entered > 1000 && missed > 1000, "{entered}, {missed}");
}

#[test]
fn a_line_square_to_the_axes_spans_the_box_of_a_face_beside_it_and_none_it_passes_outside() {
    let whole = turned(&ball(), 360.0);
    let boxes = Boxes::of(&whole, EPS);
    let face = FaceId(0);
    for axis in DVec3::AXES {
        let aside = axis.any_orthonormal_vector() * 4.9;
        let found = boxes.span(face, aside - axis * 20.0, axis);
        let [enters, leaves] = found.expect("the line passes through the box of the ball");
        assert!(
            (enters - 15.0).abs() <= CLOSE && (leaves - 25.0).abs() <= CLOSE,
            "{axis}: {enters} to {leaves}"
        );
        let past = axis.any_orthonormal_vector() * 5.1;
        assert_eq!(boxes.span(face, past - axis * 20.0, axis), None, "{axis}");
    }
}
