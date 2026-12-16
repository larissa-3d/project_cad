//! The stretch of its curve an edge runs along, and its point nearest a
//! point (#1197): what a measure between a vertex and an edge reads, on the
//! true curve rather than the points it is drawn through. A line's and a
//! circle's in closed form; the curve two walls meet along and a conic have
//! none, and theirs is searched: the stretch sampled, then closed in on about
//! its nearest sample by golden sections, down to the rounding of the
//! parameter.

use std::f64::consts::TAU;

use glam::DVec3;

use super::curve::{Circle, Curve};
use super::topology::{Body, EdgeId};

/// How many equal pieces a stretch with no closed form is sampled in before
/// its nearest point is closed in on: enough that no bulge of the kernel's
/// curves towards a point hides between two samples.
const SAMPLES: usize = 512;

/// How many golden sections close in on it: each keeps 0.618 of the bracket,
/// two samples wide at first, which sixty bring far below the rounding of
/// the parameter.
const SECTIONS: usize = 60;

/// `(√5 − 1) / 2`, the share of its bracket a golden section keeps.
const GOLDEN: f64 = 0.618_033_988_749_894_8;

/// A curve from parameter `from` up to `to`.
#[derive(Clone, Copy, Debug)]
pub struct Stretch {
    curve: Curve,
    from: f64,
    to: f64,
}

impl Body {
    pub fn stretch(&self, edge: EdgeId) -> Stretch {
        let edge = self.edge(edge);
        Stretch {
            curve: *self.curve(edge.curve),
            from: edge.from,
            to: edge.to,
        }
    }
}

impl Stretch {
    /// The point of the stretch nearest `point`.
    pub fn nearest(&self, point: DVec3) -> DVec3 {
        let t = match &self.curve {
            Curve::Line(line) => line.parameter(point).clamp(self.from, self.to),
            Curve::Circle(circle) => self.round(circle, point),
            Curve::Meet(_) | Curve::Conic(_) => self.searched(point),
        };
        self.curve.point(t)
    }

    /// Round a circle the distance to `point` falls from the angle opposite
    /// its own to its own and rises again past it: that angle, read within a
    /// turn of where the stretch starts, where the stretch reaches it, and
    /// the nearer end otherwise.
    fn round(&self, circle: &Circle, point: DVec3) -> f64 {
        let own = self.from + (circle.parameter(point) - self.from).rem_euclid(TAU);
        if own <= self.to {
            own
        } else {
            self.nearest_of([self.from, self.to], point)
        }
    }

    /// The nearest of the stretch's samples, and the golden sections about
    /// it if they come nearer still.
    fn searched(&self, point: DVec3) -> f64 {
        let width = (self.to - self.from) / SAMPLES as f64;
        let sampled = self.nearest_of(
            (0..=SAMPLES).map(|sample| self.from + width * sample as f64),
            point,
        );
        let distance = |t: f64| self.curve.point(t).distance_squared(point);
        let (mut low, mut high) = (
            (sampled - width).max(self.from),
            (sampled + width).min(self.to),
        );
        let (mut left, mut right) = (high - GOLDEN * (high - low), low + GOLDEN * (high - low));
        let (mut at_left, mut at_right) = (distance(left), distance(right));
        for _ in 0..SECTIONS {
            if at_left <= at_right {
                (high, right, at_right) = (right, left, at_left);
                left = high - GOLDEN * (high - low);
                at_left = distance(left);
            } else {
                (low, left, at_left) = (left, right, at_right);
                right = low + GOLDEN * (high - low);
                at_right = distance(right);
            }
        }
        self.nearest_of([sampled, (low + high) / 2.0], point)
    }

    /// The parameter among `places` whose point stands nearest `point`.
    fn nearest_of(&self, places: impl IntoIterator<Item = f64>, point: DVec3) -> f64 {
        places
            .into_iter()
            .map(|t| (t, self.curve.point(t).distance_squared(point)))
            .min_by(|one, other| one.1.total_cmp(&other.1))
            .map_or(self.from, |(t, _)| t)
    }
}
