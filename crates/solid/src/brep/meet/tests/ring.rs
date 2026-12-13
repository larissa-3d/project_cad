//! The curves a ring torus meets a cylinder through its tube and a plane at a
//! slant through its centre along (#624), read in closed form: the parameter
//! of a point, the angle they stand at round the cylinder, the box of a
//! stretch, and which walls they run round.

use std::f64::consts::TAU;

use glam::{DVec2, DVec3};

use super::super::*;
use super::{around, scale};
use crate::brep::curve::Wall;
use crate::brep::surface::{Cylinder, Plane, Torus};

/// A circle of radius 1.5 centred 5 from Z, turned whole about Z.
fn ring() -> Torus {
    Torus::through(
        DVec3::ZERO,
        DVec3::Z,
        DVec2::new(0.0, 5.0),
        1.5,
        DVec2::new(0.0, 6.5),
    )
}

/// A cylinder of radius 0.5 about the line x = 5, z = 0: square to the
/// ring's axis, through its tube, tangent to its core circle.
fn bore() -> Cylinder {
    Cylinder::about(DVec3::new(5.0, 0.0, 0.0), DVec3::Y, 0.5)
}

/// The plane through the ring's centre leaning 30° from Z towards X.
fn slant() -> Plane {
    let (sin, cos) = 30f64.to_radians().sin_cos();
    Plane::through(DVec3::ZERO, DVec3::new(sin, 0.0, cos)).0
}

/// The two loops `wall` meets the ring along.
fn loops(wall: Wall) -> Vec<Meet> {
    let meeting = Meeting::of(&wall, &Wall::Torus(ring()), scale());
    assert_eq!(meeting.configuration, Configuration::TwoLoops, "{wall:?}");
    meeting.components
}

/// The loops of the bore, then the plane's ovals, each with what it is.
fn every_loop() -> Vec<(&'static str, Meet)> {
    let tube = loops(Wall::Cylinder(bore()))
        .into_iter()
        .map(|meet| ("a loop of the bore", meet));
    let ovals = loops(Wall::Plane(slant()))
        .into_iter()
        .map(|meet| ("an oval of the slant", meet));
    tube.chain(ovals).collect()
}

/// Even parameters round a loop, the ends of its period left out.
fn round_the_loop(count: usize) -> impl Iterator<Item = f64> {
    (1..count).map(move |step| TAU * step as f64 / count as f64)
}

#[test]
fn a_ring_s_loop_gives_back_the_parameter_of_each_of_its_points() {
    for (what, meet) in every_loop() {
        for t in round_the_loop(97) {
            let found = meet.parameter(meet.point(t));
            assert!(
                around(found - t).abs() < 1e-9,
                "{what}: the point at {t} is read back at {found}"
            );
        }
    }
}

#[test]
fn a_ring_s_loop_through_a_cylinder_stands_once_at_each_angle_of_the_cylinder_and_a_plane_s_oval_at_none()
 {
    for (what, meet) in every_loop() {
        for angle in [0.3, 1.7, 2.9, 4.4, 6.0, -0.8, 7.5] {
            let found = meet.at_angle(true, angle);
            let on_the_torus = meet.at_angle(false, angle);
            if what == "an oval of the slant" {
                assert!(found.is_empty(), "{what} at {angle}: {found:?}");
            } else {
                let [t] = found[..] else {
                    panic!("{what} at {angle}: {found:?}, where once was expected")
                };
                let seen = bore().parameters(meet.point(t)).x;
                assert!(
                    around(seen - angle).abs() < 1e-9,
                    "{what} at {angle}: the point at {t} stands at {seen} round the bore"
                );
            }
            assert!(
                on_the_torus.is_empty(),
                "{what} at {angle} on the torus: {on_the_torus:?}"
            );
        }
    }
}

/// How far a box may reach past the furthest of the points a stretch is
/// sampled at: over the rounding room `reading.rs` leaves and the turn the
/// samples step over, far under the size of a loop.
const TIGHT: f64 = 1e-6;

#[test]
fn the_box_of_a_stretch_of_a_ring_s_loop_holds_every_point_of_it_and_reaches_no_further() {
    let stretches = [
        (0.0, TAU),
        (0.5, 1.5),
        (2.0, 2.4),
        (4.0, 5.5),
        (5.9, 3.1),
        (1.0, 1.1),
    ];
    for (what, meet) in every_loop() {
        for (from, to) in stretches {
            let [low, high] = meet.bounds(from, to);
            let count = 1 << 16;
            let [least, most] = (0..=count)
                .map(|step| meet.point(from + (to - from) * f64::from(step) / f64::from(count)))
                .fold(
                    [DVec3::INFINITY, DVec3::NEG_INFINITY],
                    |[least, most], point| [least.min(point), most.max(point)],
                );
            assert!(
                low.cmple(least).all() && most.cmple(high).all(),
                "{what} from {from} to {to}: its points span {least} to {most}, outside the \
                 box from {low} to {high}"
            );
            assert!(
                (least - low).max_element() <= TIGHT && (high - most).max_element() <= TIGHT,
                "{what} from {from} to {to}: the box from {low} to {high} reaches past its \
                 points, from {least} to {most}"
            );
        }
    }
}

#[test]
fn a_ring_s_loop_knows_its_own_walls_and_no_other() {
    let eps = scale().eps();
    let hair = 3.0 * eps;
    let (bore, ring, slant) = (bore(), ring(), slant());
    let [tube, oval] = [Wall::Cylinder(bore), Wall::Plane(slant)].map(|wall| loops(wall)[0]);
    let tilted = DVec3::new(0.0, 1.0, 0.1).normalize();

    assert_eq!(tube.own(&Wall::Cylinder(bore), eps), Some(true));
    assert_eq!(tube.own(&Wall::Torus(ring), eps), Some(false));
    assert_eq!(oval.own(&Wall::Plane(slant), eps), Some(true));
    assert_eq!(oval.own(&Wall::Torus(ring), eps), Some(false));
    let along_its_axis = Cylinder {
        origin: bore.origin + bore.axis * 3.0,
        ..bore
    };
    assert_eq!(
        tube.own(&Wall::Cylinder(along_its_axis), eps),
        Some(true),
        "the bore named from another point of its axis"
    );
    for (beside, what) in [
        (
            Cylinder::about(bore.origin + DVec3::Z * hair, bore.axis, bore.radius),
            "the bore moved off its axis",
        ),
        (
            Cylinder::about(bore.origin, bore.axis, bore.radius + hair),
            "a bore wider",
        ),
        (
            Cylinder::about(bore.origin, tilted, bore.radius),
            "a bore of another axis",
        ),
    ] {
        assert_eq!(tube.own(&Wall::Cylinder(beside), eps), None, "{what}");
    }
    for (beside, what) in [
        (
            Torus {
                origin: ring.origin + ring.axis * hair,
                ..ring
            },
            "the ring moved along its axis",
        ),
        (
            Torus {
                center: ring.center + DVec2::Y * hair,
                ..ring
            },
            "a ring of another major radius",
        ),
        (
            Torus {
                radius: ring.radius + hair,
                ..ring
            },
            "a ring of another minor radius",
        ),
        (
            Torus {
                axis: tilted,
                ..ring
            },
            "a ring of another axis",
        ),
    ] {
        assert_eq!(tube.own(&Wall::Torus(beside), eps), None, "{what}");
    }
    for (beside, what) in [
        (
            Plane::through(slant.normal * hair, slant.normal).0,
            "the slant moved along its normal",
        ),
        (
            Plane::through(DVec3::ZERO, DVec3::new(0.6, 0.0, 0.8)).0,
            "a plane through the centre at another slant",
        ),
    ] {
        assert_eq!(oval.own(&Wall::Plane(beside), eps), None, "{what}");
    }
}
