//! A block with a ball or a ring standing on its top or let into it, far from
//! the corner another program leaves off its edges, and the tools that go
//! through the face the ball or the ring gives it: as thin, or as near its
//! crest or its flank, as a few hundredths of a millimetre.

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Declined, Loop};

use super::thin_features::{block, cuboid, post};

/// Where the ball and the ring are centred, on the block's top or a little
/// over it.
const MIDDLE: DVec3 = DVec3::new(12.0, 12.0, 20.0);

pub struct Turned {
    pub what: &'static str,
    pub block: Result<Body, Declined>,
    /// The tools taken out of the block, by what each does to it.
    pub tools: Vec<(&'static str, Body)>,
}

/// The ball is 6 in radius; the tube of the ring is 2, its middle 6 from the
/// ring's axis.
pub fn turned() -> [Turned; 4] {
    let bore = |radius| post([15.0, 12.0], radius, 10.0, 29.0);
    let bores = || {
        vec![
            ("a bore 0.06 across", bore(0.03)),
            ("a bore 0.08 across", bore(0.04)),
            ("a bore 0.2 across", bore(0.1)),
        ]
    };
    let mut over_a_ball = bores();
    over_a_ball.extend([
        (
            "a cut 0.05 under its crest",
            cuboid([1.0, 1.0, 25.95], [30.0, 28.0, 29.0]),
        ),
        (
            "a cut 0.02 inside its flank",
            cuboid([17.98, 5.0, 10.0], [25.0, 13.0, 29.0]),
        ),
    ]);
    [
        Turned {
            what: "a ball standing on its top",
            block: block().union(&ball(MIDDLE)),
            tools: over_a_ball,
        },
        Turned {
            what: "a ball let into its top",
            block: block().difference(&ball(MIDDLE)),
            tools: bores(),
        },
        Turned {
            what: "a ring standing on its top",
            block: block().union(&ring(MIDDLE)),
            tools: vec![
                (
                    "a cut 0.02 under its crest",
                    cuboid([1.0, 1.0, 21.98], [30.0, 28.0, 29.0]),
                ),
                (
                    "a bore 0.02 short of the flank round its hole",
                    post([13.98, 12.0], 2.0, 10.0, 29.0),
                ),
                (
                    "a bore 0.05 past its middle",
                    post([12.0, 12.0], 6.05, 10.0, 29.0),
                ),
            ],
        },
        Turned {
            what: "a groove turned into its top",
            block: block().difference(&ring(MIDDLE + DVec3::Z)),
            tools: vec![
                (
                    "a cut 0.05 over its foot",
                    cuboid([1.0, 1.0, 19.05], [30.0, 28.0, 29.0]),
                ),
                (
                    "a bore 0.05 past its middle",
                    post([12.0, 12.0], 6.05, 10.0, 29.0),
                ),
            ],
        },
    ]
}

fn ball(middle: DVec3) -> Body {
    let radius = 6.0;
    let half = Contour {
        corners: vec![DVec2::new(0.0, -radius), DVec2::new(0.0, radius)],
        runs: vec![
            Run::Round {
                center: DVec2::ZERO,
                turn: PI,
            },
            Run::Straight,
        ],
    };
    turned_about(middle, half, |share| {
        DVec2::from_angle(PI * (share - 0.5)) * radius
    })
}

fn ring(middle: DVec3) -> Body {
    let (center, radius) = (DVec2::X * 6.0, 2.0);
    let tube = Contour {
        corners: vec![center + DVec2::X * radius],
        runs: vec![Run::Round { center, turn: TAU }],
    };
    turned_about(middle, tube, |share| {
        center + DVec2::from_angle(TAU * share) * radius
    })
}

/// The outline turned about the upright axis through `middle`, `along` giving
/// the point of it so far on its round.
fn turned_about(middle: DVec3, outline: Contour, along: impl Fn(f64) -> DVec2) -> Body {
    let sampled: Vec<DVec2> = (0..32).map(|rank| along(f64::from(rank) / 31.0)).collect();
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&sampled),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let frame = Frame {
        origin: middle,
        u: DVec3::X,
        v: DVec3::Z,
    };
    let axis = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    Body::default()
        .tool_turned(&profile, frame, &Turn::of(axis, TAU, 0.0, &profile))
        .expect("the exact kernel turns the tool")
}
