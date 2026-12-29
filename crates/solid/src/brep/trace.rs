//! A curve seen in a surface's parameters: `(s, t)` on a plane, `(θ, h)` on a
//! cylinder, `(θ, l)` on a cone, with `θ` unwrapped along the trace so that it
//! never jumps by a turn in the middle of one.

use std::sync::Arc;

use glam::DVec2;

use super::conic::{Conic, On};
use super::curve::{Circle, Meet};
use super::surface::{Cylinder, Sphere};
pub use cast::{Cast, PLACES, Run};

mod cast;

// A trace is cloned as a loop is closed; boxing the curve two cylinders meet
// along would allocate at each clone.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq)]
pub enum Trace {
    /// Straight from `from` to `to`: a line on a plane, a ruling or a circle of
    /// a cylinder on that cylinder.
    Segment { from: DVec2, to: DVec2 },
    /// Round `center` at `radius`, from the angle `start` turning by `sweep`,
    /// signed as the turn goes: a circle on a plane square to its axis.
    Round {
        center: DVec2,
        radius: f64,
        start: f64,
        sweep: f64,
    },
    /// The curve two perpendicular cylinders meet along, seen on the first of
    /// them or on the second, between two of its parameters — or on a
    /// cylinder `beside` one of them, a hair off it, whose arc it was taken
    /// for; or the curve a cylinder meets a sphere along seen on the sphere
    /// (#805).
    Graph {
        meet: Meet,
        on_first: bool,
        beside: Option<Cylinder>,
        from: f64,
        to: f64,
    },
    /// The conic a plane cuts a wall along, seen on its own plane or on its
    /// own wall, between two of its parameters.
    Conic {
        conic: Conic,
        on: On,
        from: f64,
        to: f64,
    },
    /// A circle a sphere carries neither as a latitude nor as a meridian,
    /// seen on that sphere between two of the circle's parameters (#805).
    Tilted {
        circle: Circle,
        sphere: Sphere,
        from: f64,
        to: f64,
    },
    /// An edge read by its shadow: a line, a circle or a free-form curve on a
    /// free form, or a free-form curve on a plane or a wall (#1415). A conic or
    /// the curve two walls meet along on a free form is not traced.
    Cast(Arc<Cast>),
}

impl Trace {
    /// The point at `u`, from nought at the trace's start to one at its end,
    /// with its first and second derivatives with respect to `u`.
    pub fn at(&self, u: f64) -> [DVec2; 3] {
        match *self {
            Trace::Segment { from, to } => [from + (to - from) * u, to - from, DVec2::ZERO],
            Trace::Round {
                center,
                radius,
                start,
                sweep,
            } => {
                let angle = start + sweep * u;
                let radial = DVec2::from_angle(angle);
                [
                    center + radial * radius,
                    radial.perp() * radius * sweep,
                    -radial * radius * sweep * sweep,
                ]
            }
            Trace::Graph {
                meet,
                on_first,
                beside,
                from,
                to,
            } => {
                let span = to - from;
                let at = from + span * u;
                let [point, first, second] = match beside {
                    Some(cylinder) => meet.seen_beside(on_first, &cylinder, at),
                    None => meet.seen_on(on_first, at),
                };
                [point, first * span, second * span * span]
            }
            Trace::Conic {
                conic,
                on,
                from,
                to,
            } => {
                let span = to - from;
                let [point, first, second] = conic.seen_on(on, from + span * u);
                [point, first * span, second * span * span]
            }
            Trace::Tilted {
                circle,
                sphere,
                from,
                to,
            } => {
                let span = to - from;
                let [point, first, second] = sphere.seen_along(&circle, from + span * u);
                [point, first * span, second * span * span]
            }
            Trace::Cast(ref cast) => cast.at(u),
        }
    }

    /// The point alone that [`Trace::at`] gives, to the bit.
    pub fn place(&self, u: f64) -> DVec2 {
        match *self {
            Trace::Graph {
                meet,
                on_first,
                beside: None,
                from,
                to,
            } => meet.place_on(on_first, from + (to - from) * u),
            Trace::Segment { .. }
            | Trace::Round { .. }
            | Trace::Tilted { .. }
            | Trace::Graph { .. }
            | Trace::Conic { .. }
            | Trace::Cast(_) => self.at(u)[0],
        }
    }

    pub fn start(&self) -> DVec2 {
        self.place(0.0)
    }

    pub fn end(&self) -> DVec2 {
        self.place(1.0)
    }

    /// The same trace run the other way.
    pub fn reversed(&self) -> Trace {
        match *self {
            Trace::Segment { from, to } => Trace::Segment { from: to, to: from },
            Trace::Round {
                center,
                radius,
                start,
                sweep,
            } => Trace::Round {
                center,
                radius,
                start: start + sweep,
                sweep: -sweep,
            },
            Trace::Graph {
                meet,
                on_first,
                beside,
                from,
                to,
            } => Trace::Graph {
                meet,
                on_first,
                beside,
                from: to,
                to: from,
            },
            Trace::Conic {
                conic,
                on,
                from,
                to,
            } => Trace::Conic {
                conic,
                on,
                from: to,
                to: from,
            },
            Trace::Tilted {
                circle,
                sphere,
                from,
                to,
            } => Trace::Tilted {
                circle,
                sphere,
                from: to,
                to: from,
            },
            Trace::Cast(ref cast) => Trace::Cast(Arc::new(cast.reversed())),
        }
    }
}

#[cfg(test)]
mod tests;
