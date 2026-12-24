//! The stretch of its curve an edge runs along (#1197): how long it is, its
//! point nearest a point, and how near it comes to another stretch — what a
//! measure reads on the true curve rather than the points it is drawn
//! through.
//!
//! In closed form where there is one: a line's and a circle's length and
//! point nearest a point, and how near two lines come. Any other length is
//! read by the quadrature the volume reads a flux by, in the panels it lays
//! along a curve two walls meet along. Any other nearness is searched: a
//! stretch sampled, then closed in on about its nearest sample by golden
//! sections, down to the rounding of the parameter; for two stretches, the
//! one searched along is the one whose nearest point to a point costs most,
//! the other read at each of its samples.

use std::collections::BTreeMap;
use std::f64::consts::TAU;

use glam::DVec3;

use super::curve::{Circle, Curve, Line};
use super::topology::{Body, EdgeId, FaceId};
use super::volume::{gauss, panels};

/// How many equal pieces a stretch is sampled in before what is searched
/// along it is closed in on: enough that no bulge of the kernel's curves
/// towards a point or another curve hides between two samples.
const SAMPLES: usize = 512;

/// How many golden sections close in on it: each keeps 0.618 of the bracket,
/// two samples wide at first, which sixty bring far below the rounding of
/// the parameter.
const SECTIONS: usize = 60;

/// How many equal pieces a stretch is walked in for the places it comes low
/// at one after the other, each closed in on: a kernel curve bends towards
/// another and away again over far more than one of them.
const STEPS: usize = 32;

/// `(√5 − 1) / 2`, the share of its bracket a golden section keeps.
const GOLDEN: f64 = 0.618_033_988_749_894_8;

/// A curve from parameter `from` up to `to`; `whole` when it runs over one
/// period of a closed curve, as an edge with no ends does, and goes on past
/// `to` where it started.
#[derive(Clone, Copy, Debug)]
pub struct Stretch {
    curve: Curve,
    from: f64,
    to: f64,
    whole: bool,
}

impl Body {
    /// How far round `faces` run together: the length of every edge their
    /// loops use once. An edge used twice lies inside them rather than round
    /// them — a seam a face runs along both ways, or the edge two pieces of one
    /// face share. Nothing when no edge runs round them, as round a whole ball.
    pub fn perimeter(&self, faces: &[FaceId]) -> Option<f64> {
        let mut uses: BTreeMap<EdgeId, u32> = BTreeMap::new();
        let coedges = faces
            .iter()
            .flat_map(|&face| self.face(face).loops.iter().flatten());
        for coedge in coedges {
            *uses.entry(coedge.edge).or_default() += 1;
        }
        let round: Vec<EdgeId> = (uses.into_iter())
            .filter_map(|(edge, used)| (used == 1).then_some(edge))
            .collect();
        (!round.is_empty()).then(|| {
            round
                .into_iter()
                .map(|edge| self.stretch(edge).length())
                .sum()
        })
    }

    pub fn stretch(&self, edge: EdgeId) -> Stretch {
        let edge = self.edge(edge);
        Stretch {
            curve: *self.curve(edge.curve),
            from: edge.from,
            to: edge.to,
            whole: edge.ends.is_none(),
        }
    }
}

impl Stretch {
    /// How long the stretch runs along its curve: a line's parameter is a
    /// length and a circle's an angle; an ellipse's arc is an elliptic
    /// integral, and the curve two walls meet along has none, so theirs are
    /// read by quadrature.
    pub fn length(&self) -> f64 {
        match &self.curve {
            Curve::Line(_) => self.to - self.from,
            Curve::Circle(circle) => circle.radius * (self.to - self.from),
            Curve::Meet(_) | Curve::Conic(_) => {
                gauss(panels(&self.curve, self.from, self.to), |t| {
                    self.curve.derivative(t).length()
                })
            }
        }
    }

    /// The point of the stretch nearest `point`.
    pub fn nearest(&self, point: DVec3) -> DVec3 {
        let t = match &self.curve {
            Curve::Line(line) => line.parameter(point).clamp(self.from, self.to),
            Curve::Circle(circle) => self.round(circle, point),
            Curve::Meet(_) | Curve::Conic(_) => {
                self.least(|t| self.curve.point(t).distance_squared(point))
            }
        };
        self.curve.point(t)
    }

    /// The two points, one on each stretch, nearest each other: this one's
    /// first.
    pub fn nearest_to(&self, other: &Stretch) -> (DVec3, DVec3) {
        if let (Curve::Line(one), Curve::Line(two)) = (&self.curve, &other.curve) {
            return self.lines(one, other, two);
        }
        let (along, read, swapped) = self.dearer_first(other);
        let apart = |t: f64| {
            let point = along.curve.point(t);
            point.distance_squared(read.nearest(point))
        };
        let point = along.curve.point(along.least(apart));
        let near = read.nearest(point);
        if swapped {
            (near, point)
        } else {
            (point, near)
        }
    }

    /// How far apart the two stretches are at each place they come nearer one
    /// another than a step away along the dearer of them either way: every
    /// place they touch or pass close by, where [`Stretch::nearest_to`] reads
    /// the closest alone.
    pub(in crate::brep) fn approaches<'a>(
        &'a self,
        other: &'a Stretch,
    ) -> impl Iterator<Item = f64> + 'a {
        let (along, read, _) = self.dearer_first(other);
        along.lows(|point| point.distance(read.nearest(point)))
    }

    /// The least `f` reads about each place along the stretch it reads no
    /// higher at than a step away either way.
    pub(in crate::brep) fn lows<'a>(
        &'a self,
        f: impl Fn(DVec3) -> f64 + 'a,
    ) -> impl Iterator<Item = f64> + 'a {
        let width = (self.to - self.from) / STEPS as f64;
        let f = move |t: f64| f(self.curve.point(t));
        let read: Vec<f64> = (0..=STEPS)
            .map(|step| f(self.from + width * step as f64))
            .collect();
        let low = move |step: usize| {
            let before = match step.checked_sub(1) {
                Some(before) => read[before],
                None if self.whole => read[STEPS - 1],
                None => f64::INFINITY,
            };
            let after = read.get(step + 1).copied().unwrap_or(f64::INFINITY);
            read[step].is_finite() && read[step] <= before && read[step] <= after
        };
        (0..=STEPS)
            .filter(move |&step| low(step))
            .map(move |step| f(self.closed_in(self.from + width * step as f64, width, &f)))
    }

    /// The point halfway along the stretch's parameter: halfway along a line
    /// or round a circle.
    pub fn middle(&self) -> DVec3 {
        self.curve.point((self.from + self.to) / 2.0)
    }

    /// The two stretches, the one to search along first, whose point nearest
    /// a point is the dearer to read, and whether that is `other`.
    fn dearer_first<'a>(&'a self, other: &'a Stretch) -> (&'a Stretch, &'a Stretch, bool) {
        if other.cost() > self.cost() {
            (other, self, true)
        } else {
            (self, other, false)
        }
    }

    /// How dear the point nearest a point is to read: a line's and a
    /// circle's in closed form, the line's the cheaper; any other's searched.
    fn cost(&self) -> u8 {
        match self.curve {
            Curve::Line(_) => 0,
            Curve::Circle(_) => 1,
            Curve::Meet(_) | Curve::Conic(_) => 2,
        }
    }

    /// The points of the stretches of two lines nearest each other: the
    /// distance between their points is convex in both parameters, so they
    /// are where the lines come nearest, if both stretches reach there, and
    /// otherwise at an end of one of them and its nearest point on the other.
    fn lines(&self, one: &Line, other: &Stretch, two: &Line) -> (DVec3, DVec3) {
        let across = one.direction.dot(two.direction);
        let between = one.origin - two.origin;
        let (on_one, on_two) = (one.direction.dot(between), two.direction.dot(between));
        let square = 1.0 - across * across;
        let (s, t) = (
            (across * on_two - on_one) / square,
            (on_two - across * on_one) / square,
        );
        let inside = (self.from..=self.to).contains(&s) && (other.from..=other.to).contains(&t);
        let nearest = inside.then(|| (one.point(s), two.point(t)));
        let ends_of = |this: &Stretch, that: &Stretch| {
            [this.from, this.to].map(|at| {
                let point = this.curve.point(at);
                (point, that.nearest(point))
            })
        };
        let theirs = ends_of(other, self).map(|(point, near)| (near, point));
        nearest
            .into_iter()
            .chain(ends_of(self, other))
            .chain(theirs)
            .min_by(|(a, b), (c, d)| a.distance(*b).total_cmp(&c.distance(*d)))
            .unwrap_or((one.point(self.from), two.point(other.from)))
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
            lowest([self.from, self.to], |t| {
                self.curve.point(t).distance_squared(point)
            })
        }
    }

    /// The parameter at which `f` is least: of the stretch's samples, and
    /// the golden sections about the least of them if they come lower still.
    fn least(&self, f: impl Fn(f64) -> f64) -> f64 {
        let width = (self.to - self.from) / SAMPLES as f64;
        let sampled = lowest(
            (0..=SAMPLES).map(|sample| self.from + width * sample as f64),
            |t| f(self.into(t)),
        );
        self.closed_in(sampled, width, &f)
    }

    /// The parameter at which `f` is least within `width` of `sampled`, by
    /// golden sections: `sampled` itself where they come no lower.
    fn closed_in(&self, sampled: f64, width: f64, f: impl Fn(f64) -> f64) -> f64 {
        let f = |t: f64| f(self.into(t));
        let (mut low, mut high) = match self.whole {
            true => (sampled - width, sampled + width),
            false => (
                (sampled - width).max(self.from),
                (sampled + width).min(self.to),
            ),
        };
        let (mut left, mut right) = (high - GOLDEN * (high - low), low + GOLDEN * (high - low));
        let (mut at_left, mut at_right) = (f(left), f(right));
        for _ in 0..SECTIONS {
            if at_left <= at_right {
                (high, right, at_right) = (right, left, at_left);
                left = high - GOLDEN * (high - low);
                at_left = f(left);
            } else {
                (low, left, at_left) = (left, right, at_right);
                right = low + GOLDEN * (high - low);
                at_right = f(right);
            }
        }
        self.into(lowest([sampled, (low + high) / 2.0], f))
    }

    /// The parameter read within the stretch: round a whole closed curve a
    /// bracket may cross where it starts, and every place is read a turn back
    /// into it.
    fn into(&self, t: f64) -> f64 {
        match self.whole {
            true => self.from + (t - self.from).rem_euclid(self.to - self.from),
            false => t,
        }
    }
}

/// The place among `places` at which `f` is least.
fn lowest(places: impl IntoIterator<Item = f64>, f: impl Fn(f64) -> f64) -> f64 {
    places
        .into_iter()
        .map(|t| (t, f(t)))
        .min_by(|one, other| one.1.total_cmp(&other.1))
        .map_or(f64::NAN, |(t, _)| t)
}

#[cfg(test)]
mod tests;
