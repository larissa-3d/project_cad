//! A circle a hair from an elliptic wall's own circle of curvature, their axes
//! parallel (#871). The wall runs along that circle at the end of its major
//! axis, and shares three normals there with one a hair from it, two or all
//! three of them standing within the tolerance: one can have a crossing on one
//! side only, or none on either while the others do. The two crossings stand
//! far apart all the same, and are told as two.

use std::f64::consts::{PI, TAU};

use glam::DVec2;

use super::*;
use crate::brep::surface::EllipticCylinder;

/// The centres and radii of circles a hair from the one of radius ½ about
/// `(1½, 0)`, which an ellipse of half-axes 2 and 1 about the origin curves
/// along at the end of its major axis. Each runs inside the ellipse but for
/// one stretch, beside the axis for the first two and across it for the rest.
const CURVED_ALIKE: [(DVec2, f64); 4] = [
    (
        DVec2::new(1.49987263909212, 2.0738920539540536e-7),
        0.5001273440931646,
    ),
    (DVec2::new(1.49985, -1e-6), 0.50014998),
    (DVec2::new(1.4999, 4e-7), 0.50010001),
    (DVec2::new(1.4998, 2e-6), 0.50020003),
];

/// The steps of a circle's turn, a ten-thousandth of a radian long, that
/// start on one side of an elliptic wall and end on the other.
fn parted(circle: &Circle, wall: &EllipticCylinder) -> Vec<[f64; 2]> {
    const STEPS: usize = 1 << 16;
    let outside = |theta: f64| {
        let from = circle.point(theta) - wall.origin;
        let (x, y) = (from.dot(wall.u) / wall.major, from.dot(wall.v) / wall.minor);
        x * x + y * y > 1.0
    };
    let at = |step: usize| TAU * step as f64 / STEPS as f64 - PI;
    (0..STEPS)
        .map(|step| [step, step + 1].map(at))
        .filter(|[from, to]| outside(*from) != outside(*to))
        .collect()
}

#[test]
fn a_circle_a_hair_from_an_elliptic_wall_s_circle_of_curvature_crosses_it_twice_and_touches_it_nowhere()
 {
    let wall = EllipticCylinder::about(DVec3::ZERO, DVec3::Z, DVec3::X * 2.0, 1.0);
    let read = CURVED_ALIKE.map(|(centre, radius)| {
        let circle = Circle::about(centre.extend(0.0), DVec3::Z, radius);
        let parted = parted(&circle, &wall);
        assert_eq!(parted.len(), 2, "{centre} {radius}: {parted:?}");
        let (rim, wall) = (Curve::Circle(circle), Surface::Elliptic(wall));
        (found(&rim, &wall, scale().eps()), parted)
    });
    assert_eq!(
        read.each_ref().map(|(crossed, _)| tangents(crossed)),
        [[false, false]; 4],
        "{read:?}"
    );
    for (crossing, [from, to]) in read
        .into_iter()
        .flat_map(|(crossed, parted)| crossed.into_iter().zip(parted))
    {
        assert!(
            (from..=to).contains(&crossing.parameter),
            "{crossing:?} for {from}..{to}"
        );
    }
}
