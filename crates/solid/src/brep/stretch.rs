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
//! the other read at each of its samples. Every place it comes near, rather
//! than the nearest alone, is found by walking the stretch in steps, halving
//! one where the distance could come to nothing in it, and closing in on each
//! place the walk reads no higher at than either side.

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
/// at one after the other, each closed in on.
const STEPS: usize = 32;

/// How many times a piece of that walk is halved where the distance could
/// come to nothing in it, which brings it to one of the `SAMPLES` a search
/// reads. Two places it comes low at nearer one another than such a piece is
/// long, or a little further, are read as one, not always the lower: two
/// passes 8 apart along a circle wider than about 450. A piece left whole,
/// where the distance cannot come to nothing, hides no two places it holds
/// that stand further apart along the curve than their two distances added.
const HALVINGS: usize = 4;

/// How much longer the way along a step may be than its two ends say, run at
/// the greater of their speeds: the curve two walls meet along swings about
/// an axis fastest between them, by up to 1.057 times.
const SWING: f64 = 1.1;

/// `(√5 − 1) / 2`, the share of its bracket a golden section keeps.
const GOLDEN: f64 = 0.618_033_988_749_894_8;

/// A curve from parameter `from` up to `to`; `whole` when it runs over one
/// period of a closed curve, as an edge with no ends does, and goes on past
/// `to` where it started.
#[derive(Clone, Debug)]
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
            curve: self.curve(edge.curve).clone(),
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
            Curve::Meet(_) | Curve::Conic(_) | Curve::Spline(_) => {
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
            Curve::Meet(_) | Curve::Conic(_) | Curve::Spline(_) => {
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
    /// higher at than a step away either way. `f` is taken to change no
    /// faster than the curve is run along. Where it is infinite, as the
    /// distance to a face off its rim is, the stretch is walked by whole
    /// steps: a face narrower than one, between two of its places, is missed.
    pub(in crate::brep) fn lows<'a>(
        &'a self,
        f: impl Fn(DVec3) -> f64 + 'a,
    ) -> impl Iterator<Item = f64> + 'a {
        let f = move |t: f64| f(self.curve.point(t));
        let width = (self.to - self.from) / STEPS as f64;
        let mut read = vec![(self.from, f(self.from))];
        for step in 1..=STEPS {
            let last = read[read.len() - 1];
            let at = if step == STEPS {
                self.to
            } else {
                self.from + width * step as f64
            };
            let next = (at, f(at));
            self.halved(last, next, HALVINGS, &f, &mut read);
            read.push(next);
        }
        if self.whole {
            let (at, value) = read[read.len() - 2];
            read.insert(0, (at - (self.to - self.from), value));
        } else {
            read.insert(0, (self.from, f64::INFINITY));
            read.push((self.to, f64::INFINITY));
        }
        let lows: Vec<[f64; 3]> = (read.windows(3))
            .filter(|w| w[1].1.is_finite() && w[1].1 <= w[0].1 && w[1].1 <= w[2].1)
            .map(|w| [w[1].0, w[0].0, w[2].0])
            .collect();
        (lows.into_iter()).map(move |[at, low, high]| f(self.closed_in(at, (low, high), &f)))
    }

    /// The samples between `one` and `two`, each a parameter and what `f`
    /// reads there, pushed in order onto `read`: the middle of them, and of
    /// each half in turn up to `halvings` times, where `f` could come to
    /// nothing between them.
    fn halved(
        &self,
        one: (f64, f64),
        two: (f64, f64),
        halvings: usize,
        f: &impl Fn(f64) -> f64,
        read: &mut Vec<(f64, f64)>,
    ) {
        let speed = |t: f64| self.curve.derivative(t).length();
        let way = SWING * (two.0 - one.0) * speed(one.0).max(speed(two.0));
        if halvings > 0 && one.1 + two.1 <= way {
            let at = (one.0 + two.0) / 2.0;
            let middle = (at, f(at));
            self.halved(one, middle, halvings - 1, f, read);
            read.push(middle);
            self.halved(middle, two, halvings - 1, f, read);
        }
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
            Curve::Meet(_) | Curve::Conic(_) | Curve::Spline(_) => 2,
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
        self.closed_in(sampled, (sampled - width, sampled + width), &f)
    }

    /// The parameter at which `f` is least between `low` and `high`, by
    /// golden sections: `sampled` itself where they come no lower.
    fn closed_in(&self, sampled: f64, (low, high): (f64, f64), f: impl Fn(f64) -> f64) -> f64 {
        let f = |t: f64| f(self.into(t));
        let (mut low, mut high) = match self.whole {
            true => (low, high),
            false => (low.max(self.from), high.min(self.to)),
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
