//! A quarter of a turned post: a plate, a fillet up to a round shaft and half a
//! ball on it, the fillet and the shaft each a patch or not.

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

use glam::{DVec2, DVec3, DVec4};

use super::chart::Term;
use super::{Chart, Draft, Weighted};
use crate::brep::curve::{Circle, Curve};
use crate::brep::listing::Listing;
use crate::brep::surface::{Cylinder, Sphere, Surface, Torus};

/// Which faces of the post are patches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Patched {
    pub fillet: bool,
    pub shaft: bool,
}

/// The rank of the fillet, a quarter of a ring of 10 about the axis and 4
/// round, at 7 up; of the shaft, 6 round; and of the ball, 6 round about
/// `(0, 0, 15)`.
pub(crate) const FILLET: usize = 0;
pub(crate) const SHAFT: usize = 1;
pub(crate) const BALL: usize = 2;

/// What the post holds: a plate of 14 by 3, the shaft up to 15, half the ball,
/// and the fillet, whose section is a square of 4 less a quarter of a disc.
pub(crate) fn volume() -> f64 {
    let fillet = 2.0 * PI * (128.0 - 40.0 * PI + 64.0 / 3.0);
    let ball = 2.0 / 3.0 * PI * 216.0;
    (588.0 * PI + 432.0 * PI + fillet + ball) / 4.0
}

/// The quarter of a circle about the axis, as weighted poles from `(1, 0)`.
fn quarter() -> [(DVec2, f64); 3] {
    [
        (DVec2::X, 1.0),
        (DVec2::ONE, FRAC_1_SQRT_2),
        (DVec2::Y, 1.0),
    ]
}

/// The polynomials of the products of two quadratics given by their poles.
fn turned(section: [(DVec2, f64); 3]) -> [Vec<Term>; 4] {
    let around = quarter();
    let mut terms: [Vec<Term>; 4] = Default::default();
    // A quadratic of the poles a, b and c is a + 2 (b - a) t + (a - 2b + c) t².
    let powers = |[a, b, c]: [f64; 3]| [a, 2.0 * (b - a), a - 2.0 * b + c];
    let rows = section.map(|(at, own)| {
        around.map(|(way, weight)| {
            let place = DVec3::new(way.x * at.x, way.y * at.x, at.y);
            (place * own * weight).extend(own * weight)
        })
    });
    for (axis, terms) in terms.iter_mut().enumerate() {
        let read = |poles: [DVec4; 3]| powers(poles.map(|pole| pole[axis]));
        let along = rows.map(read);
        for (j, factors) in (0..3).map(|j| along.map(|row| row[j])).enumerate() {
            let factors = powers(factors).into_iter().enumerate();
            terms.extend(factors.map(|(i, factor)| (factor, i, j)));
        }
    }
    terms
}

pub(crate) fn post(patched: Patched, chart: &Chart, origin: DVec3) -> Listing {
    // Up the section, from the foot of the plate to the ball's equator.
    let section = [
        [14.0, 0.0],
        [14.0, 3.0],
        [10.0, 3.0],
        [6.0, 7.0],
        [6.0, 15.0],
    ];
    let mut corners: Vec<DVec3> = [DVec2::X, DVec2::Y]
        .into_iter()
        .flat_map(|way| section.map(|[r, z]| (way * r).extend(z)))
        .collect();
    corners.extend([DVec3::ZERO, DVec3::Z * 21.0]);
    let corners: Vec<DVec3> = corners.into_iter().map(|corner| corner + origin).collect();
    let mut draft = Draft::of(&corners);
    let mut arc = |ends: [usize; 2], centre: DVec3, axis: DVec3, radius: f64| {
        let circle = Circle::about(centre + origin, axis, radius);
        let from = circle.parameter(corners[ends[0]]);
        // A circle is held turning about the canonical way of its axis.
        let quarter = FRAC_PI_2 * circle.axis.dot(axis).signum();
        draft.curve(ends, Curve::Circle(circle), [from, from + quarter]);
    };
    for (level, [r, z]) in section.into_iter().enumerate() {
        arc([level, level + 5], DVec3::Z * z, DVec3::Z, r);
    }
    // The fillet on either side, then the ball, each a quarter turn about the
    // way that takes the first corner to the second.
    arc([2, 3], DVec3::new(10.0, 0.0, 7.0), DVec3::Y, 4.0);
    arc([7, 8], DVec3::new(0.0, 10.0, 7.0), DVec3::NEG_X, 4.0);
    arc([4, 11], DVec3::Z * 15.0, DVec3::NEG_Y, 6.0);
    arc([9, 11], DVec3::Z * 15.0, DVec3::X, 6.0);
    let hollow = [
        (DVec2::new(10.0, 3.0), 1.0),
        (DVec2::new(6.0, 3.0), FRAC_1_SQRT_2),
        (DVec2::new(6.0, 7.0), 1.0),
    ];
    let (fillet, out) = if patched.fillet {
        let patch = chart.polynomial([2, 2], &turned(hollow), origin);
        (patch, chart.across)
    } else {
        let ring = Torus::through(
            origin + DVec3::Z * 7.0,
            DVec3::Z,
            DVec2::new(0.0, 10.0),
            4.0,
            DVec2::new(0.0, 14.0),
        );
        (Surface::Torus(ring), false)
    };
    draft.face(fillet, out, &[2, 7, 8, 3]);
    let (shaft, out) = if patched.shaft {
        let around = Weighted {
            degree: 2,
            poles: (quarter().into_iter())
                .map(|(at, weight)| (at * 6.0 * weight).extend(7.0 * weight).extend(weight))
                .collect(),
            knots: vec![(0.0, 3), (1.0, 3)],
        };
        (chart.swept(&around, DVec3::Z * 8.0, origin), !chart.across)
    } else {
        let wall = Cylinder::about(origin, DVec3::Z, 6.0);
        (Surface::Cylinder(wall), true)
    };
    draft.face(shaft, out, &[3, 8, 9, 4]);
    let ball = Sphere::through(origin + DVec3::Z * 15.0, DVec3::Z, 0.0, 6.0);
    draft.face(Surface::Sphere(ball), true, &[4, 9, 11]);
    let plate = Cylinder::about(origin, DVec3::Z, 14.0);
    draft.face(Surface::Cylinder(plate), true, &[0, 5, 6, 1]);
    draft.flat(&[1, 6, 7, 2]);
    draft.flat(&[10, 5, 0]);
    draft.flat(&[10, 0, 1, 2, 3, 4, 11]);
    draft.flat(&[10, 11, 9, 8, 7, 6, 5]);
    draft.listing()
}
