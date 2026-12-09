//! A conic edge read onto the kernel's own curve of the two surfaces it runs
//! between, as `between.rs` reads one: the file's ellipse, hyperbola or
//! parabola, sampled along the edge's stretch of it, says which component
//! that is and which way it runs. A plane need not be one of the two: two
//! pipes mitred together meet along an ellipse their walls alone bound.

use std::f64::consts::TAU;

use glam::DVec3;

use super::geometry::Bounding;
use super::{Entity, Exchange};
use crate::brep::Curve;
use crate::step::Unread;

/// How many pieces the edge's stretch of the file's conic is sampled in.
const PIECES: usize = 8;

enum Kind {
    Ellipse { major: f64, minor: f64 },
    Hyperbola { real: f64, imaginary: f64 },
    Parabola { focal: f64 },
}

/// A conic as ISO 10303-42 writes it: about `center`, along `first` and
/// `second`, square to each other.
struct Written {
    center: DVec3,
    first: DVec3,
    second: DVec3,
    kind: Kind,
}

impl Written {
    fn point(&self, t: f64) -> DVec3 {
        let (along, across) = match self.kind {
            Kind::Ellipse { major, minor } => (major * t.cos(), minor * t.sin()),
            Kind::Hyperbola { real, imaginary } => (real * t.cosh(), imaginary * t.sinh()),
            Kind::Parabola { focal } => (focal * t * t, 2.0 * focal * t),
        };
        self.center + self.first * along + self.second * across
    }

    fn parameter(&self, point: DVec3) -> f64 {
        let from = point - self.center;
        let (along, across) = (from.dot(self.first), from.dot(self.second));
        match self.kind {
            Kind::Ellipse { major, minor } => (across / minor).atan2(along / major),
            Kind::Hyperbola { imaginary, .. } => (across / imaginary).asinh(),
            Kind::Parabola { focal } => across / (2.0 * focal),
        }
    }
}

impl Exchange {
    /// The kernel's conic or meet the edge runs along, and whether its
    /// parameter grows the way the file's conic does.
    pub(super) fn conic(&self, curve: &Entity, along: &Bounding) -> Result<(Curve, bool), Unread> {
        let (center, axis, first) = self.axes(curve.reference(1)?)?;
        let kind = match curve.keyword {
            "ELLIPSE" => Kind::Ellipse {
                major: self.radius(curve, 2)?,
                minor: self.radius(curve, 3)?,
            },
            "HYPERBOLA" => Kind::Hyperbola {
                real: self.radius(curve, 2)?,
                imaginary: self.radius(curve, 3)?,
            },
            _ => Kind::Parabola {
                focal: self.radius(curve, 2)?,
            },
        };
        let written = Written {
            center,
            first,
            second: axis.cross(first),
            kind,
        };
        let [start, end] = along.through.map(|end| written.parameter(end));
        let (low, mut high) = if along.same_sense {
            (start, end)
        } else {
            (end, start)
        };
        if matches!(written.kind, Kind::Ellipse { .. }) && high <= low {
            high += TAU;
        }
        let samples: Vec<DVec3> = (1..PIECES)
            .map(|piece| written.point(low + (high - low) * piece as f64 / PIECES as f64))
            .collect();
        self.between(curve, along, &samples)
    }
}
