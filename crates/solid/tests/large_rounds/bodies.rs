use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::Body;
use larissa_solid::profile::{Contour, Frame, Run};

use super::arithmetic::sag;
use super::kernel::{cut, raised, turned, upright};

pub const FOOT: f64 = 5.3;
pub const BASE: f64 = 2.1;

/// How far off the axis the arc of a dimpled dome is at its highest, and how
/// high its wall is: over the dome's own wall, a thousand away and on a tube of
/// 200 000, what rounding costs is close to what the issue allows.
pub const CREST: f64 = 3.5;
pub const DIMPLED_BASE: f64 = 8.0;

/// The half ring cuts the dome from `POCKET` under its wall's top, from the
/// radius `INNER` out to a radius past the foot.
pub const POCKET: f64 = 1.0;
pub const INNER: f64 = 3.0;
pub const OUTER: f64 = 9.0;

/// The slab left of the dome stands from `NEAR` to `FURTHER` off its axis, on
/// one side of it.
pub const NEAR: f64 = 1.0;
pub const FURTHER: f64 = 4.5;

/// The ring turned from a rectangle from `RING_FROM` to `RING_TO` out and
/// `RING_HIGH` high, its top an arc of the tube's radius.
pub const RING_FROM: f64 = 10.0;
pub const RING_TO: f64 = 15.0;
pub const RING_HIGH: f64 = 4.0;

/// Half the width of the box a body of ordinary size is cut in two by: past the
/// largest of them, a ring of one circle of radius 200, on every side.
const PAST: f64 = 300.0;

/// The plate turned from a rectangle `PLATE` out and `THICK` thick, its edge
/// an arc of the tube's radius.
pub const PLATE: f64 = 20.0;
pub const THICK: f64 = 4.0;

/// Whether an arc stands out of the rectangle it is drawn on or into it.
#[derive(Clone, Copy, Debug)]
pub enum Arc {
    Crowned,
    Hollowed,
}

impl Arc {
    pub fn out(self) -> f64 {
        match self {
            Arc::Crowned => 1.0,
            Arc::Hollowed => -1.0,
        }
    }

    /// How far past the chord, on the side away from the arc, the circle of
    /// radius `tube` the arc is of is centred, and how far the arc turns, from
    /// `half` on one side of its middle to as much on the other.
    fn of(self, tube: f64, half: f64) -> (f64, f64) {
        (
            self.out() * (tube - sag(tube, half)),
            self.out() * 2.0 * (half / tube).asin(),
        )
    }
}

/// A foot of radius `FOOT` on the plane of the frame's origin and a wall `high`,
/// turned by `angle`, and over it the arc of the circle of radius `tube` centred
/// `out` from the axis, from the wall's top to the axis.
fn topped(high: f64, tube: f64, out: f64, frame: Frame, angle: f64) -> Body {
    let below = |across: f64| (tube * tube - across * across).sqrt();
    let center = DVec2::new(out, high - below(FOOT - out));
    let outline = Contour {
        corners: vec![
            DVec2::ZERO,
            DVec2::X * FOOT,
            DVec2::new(FOOT, high),
            DVec2::new(0.0, center.y + below(out)),
        ],
        runs: vec![
            Run::Straight,
            Run::Straight,
            Run::Round {
                center,
                turn: ((FOOT - out) / tube).asin() + (out / tube).asin(),
            },
            Run::Straight,
        ],
    };
    turned(outline, frame, angle)
}

/// The dome, its top a cap of the sphere of radius `sphere`.
pub fn dome(sphere: f64, frame: Frame, angle: f64) -> Body {
    topped(BASE, sphere, 0.0, frame, angle)
}

/// The dome whose arc is at its highest `CREST` off the axis, and falls from
/// there to the axis as it does to the wall: its top is a slice of a torus of
/// the tube `tube`, reaching the axis at one of its poles.
pub fn dimpled_dome(tube: f64, frame: Frame, angle: f64) -> Body {
    topped(DIMPLED_BASE, tube, CREST, frame, angle)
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

/// Level at `height` over `by`, along the first two axes.
fn level(by: DVec3, height: f64) -> Frame {
    Frame {
        origin: by + DVec3::Z * height,
        u: DVec3::X,
        v: DVec3::Y,
    }
}

pub fn cut_dome(sphere: f64, by: DVec3) -> Body {
    let pocket = raised(half_ring(INNER, OUTER), level(by, BASE - POCKET), 5.0);
    cut(&dome(sphere, upright(by), TAU), &pocket)
}

/// What is left of the dome between two upright planes on one side of its axis:
/// a slab whose top is a piece of the cap that reaches no pole of the sphere.
pub fn slab_of_dome(sphere: f64, by: DVec3) -> Body {
    let beside = |from: f64, to: f64| {
        let outline = Contour::rectangle(DVec2::new(from, -OUTER), DVec2::new(to, OUTER));
        raised(outline, level(by, -1.0), 9.0)
    };
    let half = cut(&dome(sphere, upright(by), TAU), &beside(-OUTER, NEAR));
    cut(&half, &beside(FURTHER, OUTER))
}

/// The ring turned by `angle`, its top the arc of the circle of radius `tube`
/// through the two top corners, centred on the middle of the ring's width: a
/// slice of a torus of that tube about a circle of the middle's radius.
pub fn ring(shape: Arc, tube: f64, frame: Frame, angle: f64) -> Body {
    let (far, turn) = shape.of(tube, (RING_TO - RING_FROM) / 2.0);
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
                center: DVec2::new((RING_FROM + RING_TO) / 2.0, RING_HIGH - far),
                turn,
            },
            Run::Straight,
        ],
    };
    turned(outline, frame, angle)
}

/// The ring from `from` to `to` out turned by `angle`, its top and its bottom
/// both arcs of the one circle of radius `tube` centred on the middle of its
/// width, level with the frame's origin: two slices of one torus.
pub fn ring_of_one_circle([from, to]: [f64; 2], tube: f64, frame: Frame, angle: f64) -> Body {
    let half = (to - from) / 2.0;
    let high = ((tube - half) * (tube + half)).sqrt();
    let arc = Run::Round {
        center: DVec2::X * (from + half),
        turn: 2.0 * (half / tube).asin(),
    };
    let outline = Contour {
        corners: vec![
            DVec2::new(from, -high),
            DVec2::new(to, -high),
            DVec2::new(to, high),
            DVec2::new(from, high),
        ],
        runs: vec![arc, Run::Straight, arc, Run::Straight],
    };
    turned(outline, frame, angle)
}

/// What is left of a body under the level of the frame's origin.
pub fn lower_half(body: &Body, frame: Frame) -> Body {
    let level = Frame {
        v: frame.v.cross(frame.u),
        ..frame
    };
    past(body, level)
}

/// What is left of a body turned by `angle` past the plane through its axis and
/// the middle of its turn.
pub fn later_half(body: &Body, frame: Frame, angle: f64) -> Body {
    let (sin, cos) = (angle / 2.0).sin_cos();
    let through = Frame {
        u: frame.u * cos + frame.v.cross(frame.u) * sin,
        ..frame
    };
    past(body, through)
}

/// The body less a box standing on the plane of `frame`, on the side its first
/// two directions turn about, wide enough to take all the body has there.
fn past(body: &Body, frame: Frame) -> Body {
    let outline = Contour::rectangle(DVec2::splat(-PAST), DVec2::splat(PAST));
    cut(body, &raised(outline, frame, PAST))
}

/// The plate turned by `angle`, its edge the arc of the circle of radius `tube`
/// through the two corners at the edge: a slice of a torus whose tube's centre
/// lies across the axis where the edge is crowned, and out past the edge where
/// it is hollowed.
pub fn plate(shape: Arc, tube: f64, frame: Frame, angle: f64) -> Body {
    let (far, turn) = shape.of(tube, THICK / 2.0);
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
                center: DVec2::new(PLATE - far, THICK / 2.0),
                turn,
            },
            Run::Straight,
            Run::Straight,
        ],
    };
    turned(outline, frame, angle)
}
