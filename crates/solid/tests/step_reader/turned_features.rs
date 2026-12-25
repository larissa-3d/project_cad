//! A block with something turned standing on its top or let into it — a ball, a
//! ring, a sleeve, a pointed hole — far from the corner another program leaves
//! off its edges, and the tools that go through the round face it gives the
//! block: as thin, or as near its crest, its flank or another round face, as a
//! few hundredths of a millimetre.

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Declined, Loop};

use super::thin_features::{block, cuboid, leaning, post, raised};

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
            block: block().union(&ball(MIDDLE, 6.0)),
            tools: over_a_ball,
        },
        Turned {
            what: "a ball let into its top",
            block: block().difference(&ball(MIDDLE, 6.0)),
            tools: bores(),
        },
        Turned {
            what: "a ring standing on its top",
            block: block().union(&ring(MIDDLE, 6.0, 2.0)),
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
            block: block().difference(&ring(MIDDLE + DVec3::Z, 6.0, 2.0)),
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

/// Two round faces a hair apart, or one that an earlier cut ends a hair from
/// where a later one crosses it.
pub fn crossed() -> [Turned; 3] {
    let level_bore = |origin, radius, length| {
        let across = Frame {
            origin,
            u: DVec3::Y,
            v: DVec3::Z,
        };
        raised(Contour::circle(DVec2::ZERO, radius), across, length)
    };
    let through_the_sleeve = |radius| level_bore(DVec3::new(9.0, 12.0, 25.5), radius, 12.0);
    let inside = DVec3::new(12.0, 12.0, 10.0);
    [
        Turned {
            what: "a sleeve 0.02 thin standing on its top, its bore leaning by a thousandth",
            block: sleeve(0.02, 1e-3),
            tools: vec![
                ("a bore 0.1 across its side", through_the_sleeve(0.05)),
                ("a bore 0.16 across its side", through_the_sleeve(0.08)),
            ],
        },
        Turned {
            what: "a pointed hole leaning by 60° into its top",
            block: block().difference(&pointed(DVec3::new(20.0, 12.0, 20.0), 60.0)),
            tools: vec![(
                "a level bore touching its top from below",
                level_bore(DVec3::new(1.0, 12.0, 15.0), 5.0, 30.0),
            )],
        },
        Turned {
            what: "a ring hollowed out inside it, notched down to 0.05 over its middle",
            block: block()
                .difference(&ring(inside, 6.0, 2.0))
                .and_then(|hollow| hollow.difference(&sector(inside + DVec3::Z * 0.05))),
            tools: vec![(
                "a slant cut through the middle of the ring",
                raised(
                    Contour::rectangle(DVec2::splat(-40.0), DVec2::splat(40.0)),
                    leaning(inside, 45.0),
                    40.0,
                ),
            )],
        },
    ]
}

/// The block and a post of radius 5 on it, bored so that `thin` is left all
/// round at mid-height, where the bore's axis crosses the post's at `lean`
/// radians.
fn sleeve(thin: f64, lean: f64) -> Result<Body, Declined> {
    let middle = DVec3::new(12.0, 12.0, 24.0);
    let along = leaning(middle, lean.to_degrees());
    let foot = Frame {
        origin: middle - along.u.cross(along.v) * 3.0,
        ..along
    };
    (block().union(&post([12.0, 12.0], 5.0, 19.0, 28.0))?).difference(&raised(
        Contour::circle(DVec2::ZERO, 5.0 - thin),
        foot,
        10.0,
    ))
}

/// A cone whose axis goes through `through`, 8 from its point, and leans from
/// upright towards x: 14 long and 1 in radius at its wide end.
fn pointed(through: DVec3, degrees: f64) -> Body {
    let across = leaning(through, degrees);
    let along = across.u.cross(across.v);
    let corners = vec![DVec2::ZERO, DVec2::new(1.0, 14.0), DVec2::new(0.0, 14.0)];
    let frame = Frame {
        origin: through - along * 8.0,
        u: across.u,
        v: along,
    };
    let outline = Contour {
        corners: corners.clone(),
        runs: vec![Run::Straight; 3],
    };
    turned_about(frame, outline, &corners)
}

/// What stands over `tip` up to past the block's top, 20° either way of x and
/// 9 along each side.
fn sector(tip: DVec3) -> Body {
    let side = |degrees: f64| tip.truncate() + DVec2::from_angle(degrees.to_radians()) * 9.0;
    let outline = Contour {
        corners: vec![tip.truncate(), side(-20.0), side(20.0)],
        runs: vec![Run::Straight; 3],
    };
    let level = Frame {
        origin: DVec3::Z * tip.z,
        u: DVec3::X,
        v: DVec3::Y,
    };
    raised(outline, level, 12.0)
}

pub fn ball(middle: DVec3, radius: f64) -> Body {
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
    let along = shares().map(|share| DVec2::from_angle(PI * (share - 0.5)) * radius);
    turned_about(upright(middle), half, &along.collect::<Vec<_>>())
}

/// The ring whose tube of `radius` runs `around` its upright axis.
pub fn ring(middle: DVec3, around: f64, radius: f64) -> Body {
    let center = DVec2::X * around;
    let tube = Contour {
        corners: vec![center + DVec2::X * radius],
        runs: vec![Run::Round { center, turn: TAU }],
    };
    let along = shares().map(|share| center + DVec2::from_angle(TAU * share) * radius);
    turned_about(upright(middle), tube, &along.collect::<Vec<_>>())
}

fn shares() -> impl Iterator<Item = f64> {
    (0..32).map(|rank| f64::from(rank) / 31.0)
}

fn upright(middle: DVec3) -> Frame {
    Frame {
        origin: middle,
        u: DVec3::X,
        v: DVec3::Z,
    }
}

/// The outline turned about the `v` of its frame, `sampled` being points along
/// it.
pub fn turned_about(frame: Frame, outline: Contour, sampled: &[DVec2]) -> Body {
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(sampled),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let axis = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    Body::default()
        .tool_turned(&profile, frame, &Turn::of(axis, TAU, 0.0, &profile))
        .expect("the exact kernel turns the tool")
}
