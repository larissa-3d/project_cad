use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Loop};

use super::arithmetic::sag;

pub const FOOT: f64 = 5.3;
pub const BASE: f64 = 2.1;

/// The half ring cuts the dome from `POCKET` under its wall's top, from the
/// radius `INNER` out to a radius past the foot.
pub const POCKET: f64 = 1.0;
pub const INNER: f64 = 3.0;
pub const OUTER: f64 = 9.0;

/// The ring turned from a rectangle from `RING_FROM` to `RING_TO` out and
/// `RING_HIGH` high, its top crowned by an arc of the tube's radius.
pub const RING_FROM: f64 = 10.0;
pub const RING_TO: f64 = 15.0;
pub const RING_HIGH: f64 = 4.0;

/// The plate turned from a rectangle `PLATE` out and `THICK` thick, its edge
/// crowned by an arc of the tube's radius.
pub const PLATE: f64 = 20.0;
pub const THICK: f64 = 4.0;

/// `outline` turned by `angle` about the axis of `frame`'s second direction
/// through its origin, sampled at its corners and the middle of each arc.
pub fn turned(outline: Contour, frame: Frame, angle: f64) -> Body {
    let mut points = outline.corners.clone();
    points.extend(outline.runs.iter().zip(&outline.corners).filter_map(
        |(run, corner)| match run {
            Run::Round { center, turn } => {
                Some(*center + DVec2::from_angle(turn / 2.0).rotate(*corner - *center))
            }
            _ => None,
        },
    ));
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&points),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let axis = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    let turn = Turn::of(axis, angle, 0.0, &profile);
    Body::default()
        .tool_turned(&profile, frame, &turn)
        .unwrap_or_else(|declined| panic!("the exact kernel turns the profile: {declined:?}"))
}

/// Upright about the vertical axis through `by`, the seam of the turn off the
/// axes.
fn upright(by: DVec3) -> Frame {
    let start: f64 = 0.3;
    Frame {
        origin: by,
        u: DVec3::new(start.cos(), start.sin(), 0.0),
        v: DVec3::Z,
    }
}

fn raised(outline: Contour, origin: DVec3, height: f64) -> Body {
    let frame = Frame {
        origin,
        u: DVec3::X,
        v: DVec3::Y,
    };
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    Body::default()
        .tool_raised(&profile, frame, DVec3::Z * height)
        .expect("the exact kernel raises the outline")
}

/// The dome turned whole about the vertical axis through `by`: a foot of radius
/// `FOOT` on the plane of `by`, a wall `BASE` high, and over it the arc of the
/// sphere of radius `sphere`, from the wall's top to the axis.
pub fn dome(sphere: f64, by: DVec3) -> Body {
    let centre = DVec2::Y * (BASE - (sphere * sphere - FOOT * FOOT).sqrt());
    let outline = Contour {
        corners: vec![
            DVec2::ZERO,
            DVec2::X * FOOT,
            DVec2::new(FOOT, BASE),
            centre + DVec2::Y * sphere,
        ],
        runs: vec![
            Run::Straight,
            Run::Straight,
            Run::Round {
                center: centre,
                turn: (FOOT / sphere).asin(),
            },
            Run::Straight,
        ],
    };
    turned(outline, upright(by), TAU)
}

/// The half of the plane on one side of the axis, between two radii.
fn half_ring(inner: f64, outer: f64) -> Contour {
    Contour {
        corners: vec![
            DVec2::X * outer,
            DVec2::X * -outer,
            DVec2::X * -inner,
            DVec2::X * inner,
        ],
        runs: vec![
            Run::Round {
                center: DVec2::ZERO,
                turn: PI,
            },
            Run::Straight,
            Run::Round {
                center: DVec2::ZERO,
                turn: -PI,
            },
            Run::Straight,
        ],
    }
}

pub fn cut_dome(sphere: f64, by: DVec3) -> Body {
    let floor = by + DVec3::Z * (BASE - POCKET);
    let pocket = raised(half_ring(INNER, OUTER), floor, 5.0);
    dome(sphere, by)
        .difference(&pocket)
        .unwrap_or_else(|declined| panic!("the half ring cuts the dome: {declined:?}"))
}

/// The ring turned whole about the vertical axis through `by`, its top the arc
/// of the circle of radius `tube` through the two top corners, centred above
/// the middle of the ring's width: a slice of a torus of that tube about a
/// circle of the middle's radius.
pub fn crowned_ring(tube: f64, by: DVec3) -> Body {
    let half = (RING_TO - RING_FROM) / 2.0;
    let centre = DVec2::new(
        (RING_FROM + RING_TO) / 2.0,
        RING_HIGH - (tube * tube - half * half).sqrt(),
    );
    let outline = Contour {
        corners: vec![
            DVec2::new(RING_FROM, 0.0),
            DVec2::new(RING_TO, 0.0),
            DVec2::new(RING_TO, RING_HIGH),
            DVec2::new(RING_FROM, RING_HIGH),
        ],
        runs: vec![
            Run::Straight,
            Run::Straight,
            Run::Round {
                center: centre,
                turn: 2.0 * (half / tube).asin(),
            },
            Run::Straight,
        ],
    };
    turned(outline, upright(by), TAU)
}

/// The plate turned whole about the vertical axis through `by`, its edge the
/// arc of the circle of radius `tube` through the two corners at the edge,
/// bulging out: a slice of a torus whose tube's centre lies across the axis.
pub fn crowned_plate(tube: f64, by: DVec3) -> Body {
    let half = THICK / 2.0;
    let centre = DVec2::new(PLATE + sag(tube, half) - tube, half);
    let outline = Contour {
        corners: vec![
            DVec2::ZERO,
            DVec2::new(PLATE, 0.0),
            DVec2::new(PLATE, THICK),
            DVec2::new(0.0, THICK),
        ],
        runs: vec![
            Run::Straight,
            Run::Round {
                center: centre,
                turn: 2.0 * (half / tube).asin(),
            },
            Run::Straight,
            Run::Straight,
        ],
    };
    turned(outline, upright(by), TAU)
}
