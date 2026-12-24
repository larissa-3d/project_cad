use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Run};

/// A body of revolution of radius 5, its volume, and the area every number of
/// its faces answers with, in the order of the numbers. A number answers with
/// every face named under it: the one disc of half a ball is named under the
/// two numbers of its halves, and the one wall of a ring drawn as two arcs of a
/// circle under the numbers of both.
pub struct Ordinary {
    pub name: &'static str,
    pub outline: Contour,
    pub angle: f64,
    pub volume: f64,
    pub areas: Vec<f64>,
}

pub fn ordinary() -> [Ordinary; 5] {
    let radius: f64 = 5.0;
    let ball = Contour {
        corners: vec![DVec2::NEG_Y * radius, DVec2::Y * radius],
        runs: vec![
            Run::Round {
                center: DVec2::ZERO,
                turn: PI,
            },
            Run::Straight,
        ],
    };
    let (below, side, above) = (-3.0, 4.0, 3.0);
    let zone = Contour {
        corners: vec![
            DVec2::new(0.0, below),
            DVec2::new(side, below),
            DVec2::new(side, above),
            DVec2::new(0.0, above),
        ],
        runs: vec![
            Run::Straight,
            Run::Round {
                center: DVec2::ZERO,
                turn: 2.0 * above.atan2(side),
            },
            Run::Straight,
            Run::Straight,
        ],
    };
    let (middle, tube): (f64, f64) = (6.0, 2.0);
    let ring = Contour::circle(DVec2::new(middle, 3.0), tube);
    let whole_ring = 4.0 * PI * PI * middle * tube;
    let disc = PI * tube * tube;
    let high: f64 = above - below;
    [
        Ordinary {
            name: "a ball",
            outline: ball.clone(),
            angle: TAU,
            volume: 4.0 / 3.0 * PI * radius.powi(3),
            areas: vec![4.0 * PI * radius * radius],
        },
        Ordinary {
            name: "half a ball",
            outline: ball,
            angle: PI,
            volume: 2.0 / 3.0 * PI * radius.powi(3),
            areas: vec![
                2.0 * PI * radius * radius,
                PI * radius * radius,
                PI * radius * radius,
            ],
        },
        Ordinary {
            name: "a zone of a ball",
            outline: zone,
            angle: TAU,
            volume: PI * high * (6.0 * side * side + high * high) / 6.0,
            areas: vec![PI * side * side, TAU * radius * high, PI * side * side],
        },
        Ordinary {
            name: "a ring",
            outline: ring.clone(),
            angle: TAU,
            volume: 2.0 * PI * PI * middle * tube * tube,
            areas: vec![whole_ring, whole_ring],
        },
        Ordinary {
            name: "a quarter of a ring",
            outline: ring,
            angle: PI / 2.0,
            volume: PI * PI * middle * tube * tube / 2.0,
            areas: vec![whole_ring / 4.0, whole_ring / 4.0, disc, disc],
        },
    ]
}

/// Resting on the origin, and carried a hundred away, twenty times the size of
/// the bodies, and leaning: where what rounding costs the position times the
/// area stays a hundredth of what the issue allows.
pub fn ordinary_places() -> [(&'static str, Frame); 2] {
    [
        (
            "resting on the origin",
            Frame {
                origin: DVec3::ZERO,
                u: DVec3::X,
                v: DVec3::Z,
            },
        ),
        (
            "carried 100 away, leaning",
            Frame {
                origin: DVec3::new(60.0, 64.0, 48.0),
                u: DVec3::new(2.0, 1.0, -2.0) / 3.0,
                v: DVec3::new(1.0, 2.0, 2.0) / 3.0,
            },
        ),
    ]
}
