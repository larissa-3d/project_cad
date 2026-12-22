//! The curve two walls at any angle meet along, asked for the parameter of a
//! point standing beside it: the nearest place of the curve in space, whatever
//! the angle of the frame the curve is computed in (#707). The pairs meet
//! along curves with no node: crossing along one loop, and one wall through the
//! other along two, both round or one elliptic.

use glam::DVec3;

use super::super::*;
use crate::brep::curve::Wall;
use crate::brep::surface::{Cylinder, EllipticCylinder};

fn at_an_angle(degrees: f64) -> Vec<(Wall, Wall)> {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let axis = DVec3::new(sin, 0.0, cos);
    let post = |radius: f64| Wall::Cylinder(Cylinder::about(DVec3::ZERO, DVec3::Z, radius));
    let bar =
        |across: f64, radius: f64| Wall::Cylinder(Cylinder::about(DVec3::Y * across, axis, radius));
    let oval = Wall::Elliptic(EllipticCylinder::about(
        DVec3::Y * 0.5,
        axis,
        DVec3::Y * 3.0,
        1.5,
    ));
    vec![
        (post(5.0), bar(4.0, 3.0)),
        (post(3.0), bar(1.0, 5.0)),
        (post(5.0), bar(0.5, 3.0)),
        (post(5.0), oval),
    ]
}

#[test]
fn a_point_moved_square_off_the_curve_two_leaning_walls_meet_along_is_read_back_where_it_left_it() {
    const MOVED: f64 = 1e-5;
    const SAMPLES: usize = 97;
    let mut astray = Vec::new();
    for degrees in [0.01, 30.0, 75.0, 89.99, 90.01, 105.0, 150.0, 179.99] {
        let mut furthest: f64 = 0.0;
        for (first, second) in at_an_angle(degrees) {
            for component in 0..2 {
                let meet = Meet {
                    first,
                    second,
                    component,
                };
                let Some(period) = meet.period() else {
                    continue;
                };
                for sample in 0..SAMPLES {
                    let t = period * sample as f64 / SAMPLES as f64;
                    let left = meet.point(t);
                    let (one, two) = meet.derivative(t).normalize().any_orthonormal_pair();
                    for square in [one, two, -one, -two] {
                        let back = meet.point(meet.parameter(left + square * MOVED));
                        furthest = furthest.max(back.distance(left));
                    }
                }
            }
        }
        if furthest > 1e-9 {
            astray.push(format!("{furthest:.1e} along the curve at {degrees}°"));
        }
    }
    assert!(
        astray.is_empty(),
        "a point {MOVED:e} square off the curve is read back {}",
        astray.join(", ")
    );
}
