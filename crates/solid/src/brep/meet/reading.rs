//! The curves a ring torus meets another surface along that are read in
//! closed form along one parameter (#624): a cylinder through its tube along
//! the cylinder's own angle (`tube.rs`), a plane at a slant through its
//! centre along the ring's meridian (`spiric.rs`). Each component is a
//! whole loop, period a turn, through no node.

use std::f64::consts::TAU;

use glam::{DVec2, DVec3};

use super::ruled::halved;
use super::spiric::Spiric;
use super::tube::Tube;
use crate::brep::curve::{Meet, Wall};

/// Even steps of a stretch between which each coordinate's turns are found.
const STEPS: usize = 64;

/// Below this, relative to the size of the pair, a box is rounding.
const ROUNDING: f64 = 256.0 * f64::EPSILON;

pub(super) enum Reading {
    Tube(Tube),
    Spiric(Spiric),
}

impl Meet {
    /// The component read in closed form along one parameter; none for any
    /// other pair.
    pub(super) fn reading(&self) -> Option<Reading> {
        match (self.first, self.second) {
            (Wall::Cylinder(cylinder), Wall::Torus(torus)) => {
                Some(Reading::Tube(Tube::of(&cylinder, &torus, self.component)))
            }
            (Wall::Plane(plane), Wall::Torus(torus)) => {
                Some(Reading::Spiric(Spiric::of(&plane, &torus, self.component)))
            }
            _ => None,
        }
    }

    /// The parameters within a period where the component runs most steeply
    /// as `reading.rs` reads it; none for any other pair.
    pub(in crate::brep) fn steep(&self) -> Vec<f64> {
        self.reading()
            .map_or_else(Vec::new, |reading| reading.steep())
    }
}

impl Reading {
    /// The point at `t`, with its first and second derivatives.
    pub fn local(&self, t: f64) -> [DVec3; 3] {
        match self {
            Reading::Tube(tube) => tube.local(t),
            Reading::Spiric(spiric) => spiric.local(t),
        }
    }

    pub fn parameter(&self, point: DVec3) -> f64 {
        match self {
            Reading::Tube(tube) => tube.parameter(point),
            Reading::Spiric(spiric) => spiric.parameter(point),
        }
    }

    /// The point at `t` in the parameters of the first wall or of the
    /// second, with its first and second derivatives.
    pub fn seen_on(&self, on_first: bool, t: f64) -> [DVec2; 3] {
        match (self, on_first) {
            (Reading::Tube(tube), true) => tube.seen_on_the_cylinder(t),
            (Reading::Tube(tube), false) => tube.seen_on_the_torus(t),
            (Reading::Spiric(spiric), true) => spiric.seen_on_the_plane(t),
            (Reading::Spiric(spiric), false) => spiric.seen_on_the_torus(t),
        }
    }

    /// The parameters within a period where the component runs most steeply,
    /// which the flux along it is cut at: none but on a plane's oval.
    pub fn steep(&self) -> Vec<f64> {
        match self {
            Reading::Tube(_) => Vec::new(),
            Reading::Spiric(spiric) => spiric.steep(),
        }
    }

    /// Every parameter where the component stands at the angle `theta` of
    /// the first wall or of the second: once round a cylinder, at its own
    /// angle; nowhere on a plane or a torus, whose grid no such curve is
    /// sampled on.
    pub fn at_angle(&self, on_first: bool, theta: f64) -> Vec<f64> {
        match (self, on_first) {
            (Reading::Tube(_), true) => {
                let t = theta.rem_euclid(TAU);
                vec![if t < TAU { t } else { 0.0 }]
            }
            (Reading::Tube(_), false) | (Reading::Spiric(_), _) => Vec::new(),
        }
    }

    /// A box holding the stretch from `from` to `to`: its ends and every
    /// place a coordinate turns, found between even steps by halving.
    pub fn bounds(&self, from: f64, to: f64) -> [DVec3; 2] {
        let (from, to) = (from.min(to), from.max(to));
        let step = (to - from) / STEPS as f64;
        let mut places = vec![from, to];
        for axis in 0..3 {
            let speed = |t: f64| self.local(t)[1][axis];
            for rank in 0..STEPS {
                let (low, high) = (from + step * rank as f64, from + step * (rank + 1) as f64);
                if speed(low) * speed(high) < 0.0 {
                    places.push(halved(speed, low, high));
                }
            }
        }
        let size = match self {
            Reading::Tube(tube) => tube.size(),
            Reading::Spiric(spiric) => spiric.size(),
        };
        let room = DVec3::splat(ROUNDING * (1.0 + size));
        let [low, high] = places.into_iter().map(|t| self.local(t)[0]).fold(
            [DVec3::INFINITY, DVec3::NEG_INFINITY],
            |[low, high], point| [low.min(point), high.max(point)],
        );
        [low - room, high + room]
    }
}
