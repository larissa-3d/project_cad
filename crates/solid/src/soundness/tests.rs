//! The pieces every rule is tried on: solids built by hand, sound or broken on
//! purpose, as triangles.
//!
//! Closes #448.
//! - replaying twice gives the same result, bit for bit, caught out by an
//!   answer broken on purpose — `a_corner_one_bit_away_is_not_the_same_answer`,
//!   `an_answer_with_a_triangle_more_is_not_the_same_answer`

use glam::{DVec2, DVec3};

use super::*;
use crate::Body;
use crate::Loop;
use crate::profile::{Contour, Frame, Profile};
use crate::turning::{Axis, Turn};

/// The six faces of a box between two corners, as twelve triangles facing
/// out.
pub(crate) fn cube(low: DVec3, high: DVec3) -> Vec<Triangle> {
    let corner = |x: bool, y: bool, z: bool| {
        DVec3::new(
            if x { high.x } else { low.x },
            if y { high.y } else { low.y },
            if z { high.z } else { low.z },
        )
    };
    let faces = [
        [(0, 0, 0), (0, 1, 0), (1, 1, 0), (1, 0, 0)],
        [(0, 0, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1)],
        [(0, 0, 0), (1, 0, 0), (1, 0, 1), (0, 0, 1)],
        [(0, 1, 0), (0, 1, 1), (1, 1, 1), (1, 1, 0)],
        [(0, 0, 0), (0, 0, 1), (0, 1, 1), (0, 1, 0)],
        [(1, 0, 0), (1, 1, 0), (1, 1, 1), (1, 0, 1)],
    ];
    faces
        .iter()
        .flat_map(|face| {
            let [a, b, c, d] = face.map(|(x, y, z)| corner(x == 1, y == 1, z == 1));
            [[a, b, c], [a, c, d]]
        })
        .collect()
}

pub(crate) fn unit_cube() -> Vec<Triangle> {
    cube(DVec3::ZERO, DVec3::ONE)
}

/// A polygon laid on a plane by `place`, pushed along `push`, as triangles
/// facing out when the polygon turns anticlockwise about `push`: two to a
/// wall, and each cap fanned from its first corner. A solid built by hand,
/// of as many sides as a timed test wants.
pub(crate) fn prism_of(
    outline: &[DVec2],
    place: impl Fn(DVec2) -> DVec3,
    push: DVec3,
) -> Vec<Triangle> {
    let corners: Vec<DVec3> = outline.iter().map(|&point| place(point)).collect();
    let count = corners.len();
    let walls = (0..count).flat_map(|index| {
        let (here, next) = (corners[index], corners[(index + 1) % count]);
        [[here, next, next + push], [here, next + push, here + push]]
    });
    let caps = (1..count - 1).flat_map(|index| {
        let (first, one, other) = (corners[0], corners[index], corners[index + 1]);
        [
            [first, other, one],
            [first + push, one + push, other + push],
        ]
    });
    walls.chain(caps).collect()
}

/// A polygon of the plane z = 0 standing off the axis Y, turned whole about
/// that axis in `steps` steps, as triangles facing out when the polygon
/// turns anticlockwise: a solid built by hand, its walls alone, of as many
/// triangles as a timed test wants.
pub(crate) fn turned_whole(outline: &[DVec2], steps: usize) -> Vec<Triangle> {
    let at = |point: DVec2, step: usize| {
        let (sine, cosine) = (std::f64::consts::TAU * step as f64 / steps as f64).sin_cos();
        DVec3::new(point.x * cosine, point.y, -point.x * sine)
    };
    let count = outline.len();
    (0..steps)
        .flat_map(|step| {
            (0..count).flat_map(move |index| {
                let (one, other) = (outline[index], outline[(index + 1) % count]);
                let (here, there) = (at(one, step), at(other, step));
                let (here_on, there_on) = (at(one, step + 1), at(other, step + 1));
                [[here, here_on, there_on], [here, there_on, there]]
            })
        })
        .collect()
}

/// A polygon of the plane z = 0 handed to the exact kernel as its runs.
fn drawn(outline: &[DVec2]) -> Profile<'static> {
    Profile {
        exact: Some((Contour::straight(outline.to_vec()), Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

/// A polygon laid on a plane by `frame`, raised along `push` by the exact
/// kernel.
pub(crate) fn raised(outline: &[DVec2], frame: Frame, push: DVec3) -> Body {
    Body::default()
        .tool_raised(&drawn(outline), frame, push)
        .expect("the exact kernel raises a polygon")
}

/// A square box `size` wide and `height` high, its lowest corner at `at`,
/// raised by the exact kernel.
pub(crate) fn box_of(size: f64, height: f64, at: DVec3) -> Body {
    let frame = Frame {
        origin: at,
        u: DVec3::X,
        v: DVec3::Y,
    };
    raised(
        &Contour::rectangle(DVec2::ZERO, DVec2::splat(size)).corners,
        frame,
        DVec3::Z * height,
    )
}

/// A polygon of the plane z = 0 standing off the axis Y, turned about that
/// axis by `turn` radians by the exact kernel.
pub(crate) fn turned(outline: &[DVec2], turn: f64) -> Body {
    let profile = drawn(outline);
    let axis = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    let frame = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Y,
    };
    Body::default()
        .tool_turned(&profile, frame, &Turn::of(axis, turn, 0.0, &profile))
        .expect("the exact kernel turns a polygon off its axis")
}

/// What the exact kernel makes of two solids, added or cut, for the tests
/// that hold its answers to a rule.
pub(crate) trait Combined {
    fn plus(&self, other: &Body) -> Body;
    fn less(&self, other: &Body) -> Body;
}

impl Combined for Body {
    fn plus(&self, other: &Body) -> Body {
        self.union(other).expect("the exact kernel joins them")
    }

    fn less(&self, other: &Body) -> Body {
        self.difference(other).expect("the exact kernel cuts them")
    }
}

#[test]
fn the_solids_built_by_hand_face_out_and_close() {
    let square = Contour::rectangle(DVec2::new(1.0, 0.0), DVec2::new(3.0, 2.0)).corners;
    let place = |point: DVec2| point.extend(0.0);
    for (solid, volume, room) in [
        (prism_of(&square, place, DVec3::Z * 5.0), 20.0, 1e-9),
        (
            turned_whole(&square, 256),
            std::f64::consts::PI * (9.0 - 1.0) * 2.0,
            1e-3,
        ),
    ] {
        assert_eq!(closed(&solid), Ok(()));
        assert_eq!(uncrossed(&solid), Ok(()));
        let enclosed = enclosed(&solid);
        assert!(
            (enclosed - volume).abs() <= room * volume,
            "{enclosed} against {volume}"
        );
    }
}

#[test]
fn the_box_every_rule_is_tried_on_faces_out() {
    let volume: f64 = unit_cube()
        .iter()
        .map(|[a, b, c]| a.dot(b.cross(*c)) / 6.0)
        .sum();
    assert!((volume - 1.0).abs() < 1e-12, "{volume}");
}

#[test]
fn the_same_triangles_twice_are_repeatable() {
    assert_eq!(repeatable(&unit_cube(), &unit_cube()), Ok(()));
}

#[test]
fn a_corner_one_bit_away_is_not_the_same_answer() {
    let mut nudged = unit_cube();
    nudged[5][1].x = f64::from_bits(nudged[5][1].x.to_bits() + 1);
    assert_eq!(
        repeatable(&unit_cube(), &nudged),
        Err(Flaw::Unrepeatable { at: 5 })
    );
}

#[test]
fn an_answer_with_a_triangle_more_is_not_the_same_answer() {
    let mut longer = unit_cube();
    longer.push(longer[0]);
    assert_eq!(
        repeatable(&unit_cube(), &longer),
        Err(Flaw::Unrepeatable { at: 12 })
    );
}

#[test]
fn a_solid_reaches_as_far_as_its_furthest_corner_and_never_under_one() {
    assert_eq!(reach(&cube(DVec3::splat(-30.0), DVec3::splat(2.0))), 30.0);
    assert_eq!(reach(&cube(DVec3::ZERO, DVec3::splat(0.25))), 1.0);
}
