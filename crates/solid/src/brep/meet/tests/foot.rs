//! The curve a cone meets a wall along, read along the cone's rulings, where
//! it turns back on the cone's foot, the point of each ruling its length is
//! measured from (#707). The length is a double root there and the root is
//! nought, so that `B` and `C` are nought too and what is computed of them is
//! rounding: a length that is one of them over the other may be any.
//!
//! A pin opening at 45° to a rim of radius 2 stands beside a disc of radius
//! 6.5, their axes √46.25 apart. A line touching the disc from the pin's axis
//! is then 2 long, and the two rulings the curve turns back on touch the disc
//! on the rim. The rim stands 2 off the pin's axis and 2 along it from the
//! level of the world's origin, which on a ruling at 45° is the foot. The two
//! corners there are written in closed form.
//!
//! The pair is the one 122431270514586, shrunk and turned half a turn about Y,
//! was refused for. It is read turned further about Y as well: which end of the
//! curve the rounding shows at, and by how much, changes with the angle.

use std::f64::consts::{PI, TAU};

use glam::{DQuat, DVec2, DVec3};

use super::super::*;
use super::scale;
use crate::brep::curve::Wall;
use crate::brep::surface::{Cone, Cylinder};

const RIM: f64 = 2.0;
const DISC: f64 = 6.5;
const TURNED: [f64; 6] = [0.0, 37.0, 90.0, 143.0, 180.0, 251.0];
const ENDS: [f64; 3] = [0.0, PI, TAU];
const HAIRS: [f64; 8] = [1e-15, 1e-14, 1e-12, 1e-10, 1e-8, 1e-6, 1e-5, 1e-3];

struct Beside {
    pin: Cone,
    disc: Cylinder,
    meet: Meet,
    corners: [DVec3; 2],
}

fn a_pin_beside_a_disc(degrees: f64) -> Beside {
    let turned = DQuat::from_rotation_y(degrees.to_radians());
    let on_the_pin = turned * DVec3::new(-14.5, 0.0, RIM);
    let on_the_disc = turned * DVec3::new(-8.0, 0.0, 0.0);
    let pin = Cone::through(
        on_the_pin,
        -DVec3::Y,
        [DVec2::new(-2.5, 1.5), DVec2::new(-2.0, RIM)],
    );
    let disc = Cylinder::about(on_the_disc, DVec3::Y, DISC);
    let towards = on_the_disc - on_the_pin;
    let across = towards.cross(DVec3::Y);
    let corners = [DISC, -DISC].map(|side| {
        on_the_pin
            + DVec3::Y * RIM
            + (towards * RIM + across * side) * RIM / towards.length_squared()
    });
    for corner in corners {
        assert!(
            [
                pin.distance(corner),
                disc.distance(corner),
                pin.parameters(corner).y
            ]
            .iter()
            .all(|off| off.abs() < 1e-13),
            "{corner} is no corner on the pin's foot at {degrees}°"
        );
    }
    let meet = Meet {
        first: Wall::Cone(pin),
        second: Wall::Cylinder(disc),
        component: 0,
    };
    assert_eq!(meet.period(), Some(TAU), "one loop at {degrees}°");
    Beside {
        pin,
        disc,
        meet,
        corners,
    }
}

fn at_and_a_hair_either_side_of(end: f64) -> impl Iterator<Item = f64> {
    let beside = HAIRS
        .into_iter()
        .flat_map(move |hair| [end + hair, end - hair]);
    std::iter::once(end).chain(beside)
}

fn at_and_a_hair_off(corner: DVec3) -> impl Iterator<Item = DVec3> {
    let off = [1e-14, 1e-12, 1e-9].into_iter().flat_map(move |hair| {
        DVec3::AXES
            .into_iter()
            .flat_map(move |axis| [corner + axis * hair, corner - axis * hair])
    });
    std::iter::once(corner).chain(off)
}

#[test]
fn a_curve_turning_back_on_a_cone_s_foot_stands_on_both_walls_there() {
    let mut astray = Vec::new();
    for degrees in TURNED {
        let Beside {
            pin, disc, meet, ..
        } = a_pin_beside_a_disc(degrees);
        for end in ENDS {
            for t in at_and_a_hair_either_side_of(end) {
                let point = meet.point(t);
                let off = pin.distance(point).abs().max(disc.distance(point).abs());
                if off > scale().eps() {
                    astray.push(format!(
                        "{off:.1e} at {:+.1e} from {end:.2}, {degrees}°",
                        t - end
                    ));
                }
            }
        }
    }
    assert!(
        astray.is_empty(),
        "the curve leaves its walls:\n{}",
        astray.join("\n")
    );
}

#[test]
fn a_curve_turning_back_on_a_cone_s_foot_runs_there_at_the_speed_of_its_point() {
    const STEP: f64 = 1e-6;
    let mut astray = Vec::new();
    for degrees in TURNED {
        let Beside { meet, .. } = a_pin_beside_a_disc(degrees);
        for end in ENDS {
            for t in at_and_a_hair_either_side_of(end) {
                let speed = meet.derivative(t);
                let measured = (meet.point(t + STEP) - meet.point(t - STEP)) / (2.0 * STEP);
                let off = (measured - speed).length();
                if off > 1e-6 * (1.0 + speed.length()) {
                    astray.push(format!(
                        "{off:.1e} at {:+.1e} from {end:.2}, {degrees}°",
                        t - end
                    ));
                }
            }
        }
    }
    assert!(
        astray.is_empty(),
        "the curve does not run at its derivative:\n{}",
        astray.join("\n")
    );
}

#[test]
fn a_corner_where_a_curve_turns_back_on_a_cone_s_foot_is_read_back_where_it_stands() {
    let mut astray = Vec::new();
    for degrees in TURNED {
        let Beside { meet, corners, .. } = a_pin_beside_a_disc(degrees);
        for corner in corners {
            for place in at_and_a_hair_off(corner) {
                let off = meet.point(meet.parameter(place)).distance(place);
                if off > scale().eps() {
                    let moved = (place - corner).to_array();
                    astray.push(format!(
                        "{off:.1e} from {corner:.3} moved {moved:?}, {degrees}°"
                    ));
                }
            }
        }
    }
    assert!(
        astray.is_empty(),
        "a corner is read back elsewhere:\n{}",
        astray.join("\n")
    );
}
