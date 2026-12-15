//! The curves the reader places points on by their own formula, to sweep them
//! into a surface or to place the ends a file trims them at: a line, a circle
//! and an ellipse, as ISO 10303-42 writes them.

use std::f64::consts::{PI, TAU};

use glam::DVec3;

use super::Exchange;
use crate::brep::Scale;
use crate::step::Unread;

/// A line through a point along a direction of unit length, `step` along it
/// for each unit of its parameter, or a circle or an ellipse about its
/// centre, in the plane square to `normal`, its first half-axis along
/// `first`.
pub(super) enum Analytic {
    Line {
        point: DVec3,
        direction: DVec3,
        step: f64,
    },
    Conic {
        center: DVec3,
        normal: DVec3,
        first: DVec3,
        major: f64,
        minor: f64,
    },
}

impl Analytic {
    /// The point of the curve `at` along it, a length on a line and an angle
    /// on a conic, and the way the curve runs there.
    pub(super) fn at(&self, at: f64) -> (DVec3, DVec3) {
        match *self {
            Analytic::Line {
                point, direction, ..
            } => (point + direction * at, direction),
            Analytic::Conic {
                center,
                normal,
                first,
                major,
                minor,
            } => {
                let (sin, cos) = at.sin_cos();
                let second = normal.cross(first);
                (
                    center + first * (major * cos) + second * (minor * sin),
                    second * (minor * cos) - first * (major * sin),
                )
            }
        }
    }

    /// Where along the curve `point` stands, as [`Analytic::at`] reads it.
    pub(super) fn parameter(&self, point: DVec3) -> f64 {
        match *self {
            Analytic::Line {
                point: origin,
                direction,
                ..
            } => (point - origin).dot(direction),
            Analytic::Conic {
                center,
                normal,
                first,
                major,
                minor,
            } => {
                let from = point - center;
                (from.dot(normal.cross(first)) / minor).atan2(from.dot(first) / major)
            }
        }
    }

    /// The stretch of the curve from `from` to `to`, running up its
    /// parameter where `forward` and down it otherwise: round a conic, the
    /// way it runs, wrapped once where it must be. None for a stretch of a
    /// conic that is then no stretch of one turn, a turn written rounded up
    /// a hair being one.
    pub(super) fn stretch(&self, from: f64, to: f64, forward: bool) -> Option<Stretch> {
        let to = match self {
            Analytic::Line { .. } => to,
            Analytic::Conic { .. } if forward && to <= from => to + TAU,
            Analytic::Conic { .. } if !forward && to >= from => to - TAU,
            Analytic::Conic { .. } => to,
        };
        let half = (to - from).abs() / 2.0;
        let conic = matches!(self, Analytic::Conic { .. });
        (!conic || half <= PI * (1.0 + Scale::RELATIVE)).then_some(Stretch {
            middle: (from + to) / 2.0,
            half,
            forward,
        })
    }

    pub(super) fn reach(&self) -> f64 {
        match *self {
            Analytic::Line { point, .. } => point.abs().max_element(),
            Analytic::Conic { center, major, .. } => center.abs().max_element() + major,
        }
    }
}

/// The stretch of a curve a trimmed curve keeps: the parameter halfway
/// along it, how far it reaches either side of that, and whether it runs up
/// the parameter.
#[derive(Clone, Copy)]
pub(super) struct Stretch {
    pub middle: f64,
    pub half: f64,
    pub forward: bool,
}

impl Stretch {
    /// Whether the stretch of a conic holds the angle `at` strictly inside
    /// it, further than `tolerance` from either end, a turn round where it
    /// must be.
    pub(super) fn holds(&self, at: f64, tolerance: f64) -> bool {
        let from_middle = at - self.middle;
        let from_middle = from_middle - TAU * (from_middle / TAU).round();
        from_middle.abs() < self.half - tolerance
    }
}

impl Exchange {
    /// The line, the circle or the ellipse instance `number` is: none where
    /// it is a curve of another kind, a complex one among them.
    pub(super) fn analytic(&self, number: usize) -> Result<Option<Analytic>, Unread> {
        let curve = match self.entity(number) {
            Err(Unread::Unheld { .. }) => return Ok(None),
            read => read?,
        };
        match curve.keyword {
            "LINE" => {
                let vector = self.expect(curve.reference(2)?, "VECTOR")?;
                Ok(Some(Analytic::Line {
                    point: self.point(curve.reference(1)?)?,
                    direction: self.direction(vector.reference(1)?)?,
                    step: self.length(vector.number(2)?),
                }))
            }
            "CIRCLE" | "ELLIPSE" => {
                let (center, normal, first) = self.axes(curve.reference(1)?)?;
                let major = self.radius(&curve, 2)?;
                let minor = match curve.keyword {
                    "CIRCLE" => major,
                    _ => self.radius(&curve, 3)?,
                };
                Ok(Some(Analytic::Conic {
                    center,
                    normal,
                    first,
                    major,
                    minor,
                }))
            }
            _ => Ok(None),
        }
    }
}
