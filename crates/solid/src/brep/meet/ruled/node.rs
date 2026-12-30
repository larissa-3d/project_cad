//! The curve about a node, where `D` has a double zero and `√D` is one rounding
//! over another (#1419): `D` is summed from its own slope there, which keeps its
//! digits, and `√D` and its slope come out of the sum in closed form.

use std::f64::consts::TAU;

use super::{Lap, NEAR, NEAR_A_NODE, Ruled, Terms, angle_between};
use crate::brep::volume::GAUSS_LEGENDRE;

/// How far from a node, in radians, `D` is summed from there, at the most: past
/// it what `D` is off by is no more than it is anywhere.
const REACH: f64 = 1e-2;

/// The step `D`'s second and third derivatives at a node are taken over.
const STEP: f64 = 1e-4;

/// A double zero of `D`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Touch {
    at: f64,
    /// What `D` reads there, how far off a touch the walls were laid: nought
    /// where the terms are counted from the ruling's foot.
    residue: f64,
    /// How far the node is felt, no other zero of `D` being that near.
    reach: f64,
}

impl Touch {
    /// How far past the node `theta` stands, where that is within reach.
    fn off(&self, theta: f64) -> Option<f64> {
        let off = theta - self.at;
        let off = off - TAU * (off / TAU).round();
        (off.abs() < self.reach).then_some(off)
    }

    /// Makes `terms` those of walls that touch: all of the residue is taken off
    /// `C` at the node, and nothing out of reach. Laid a hair off, the curve
    /// would jump from one root to the other as it goes through, or stop short.
    pub(super) fn taken_off(&self, terms: &mut Terms, theta: f64) {
        let Some(off) = self.off(theta).filter(|_| self.residue != 0.0) else {
            return;
        };
        let share = off / self.reach;
        let left = 1.0 - share * share;
        let [a, a1] = terms.a;
        let taken = self.residue * left * left / (4.0 * a);
        terms.c[0] += taken;
        terms.c[1] -= self.residue * left * share / (a * self.reach) + taken * a1 / a;
    }
}

impl Ruled {
    /// What is read about each double zero, the zeros being found.
    pub(super) fn touched(&self) -> Vec<Touch> {
        (self.doubles.iter())
            .map(|&at| {
                let nearest = (self.zeros.iter().chain(&self.doubles))
                    .map(|&other| angle_between(at, other))
                    .filter(|&apart| apart > 0.0)
                    .fold(f64::INFINITY, f64::min);
                let residue = match self.base == 0.0 {
                    true => 0.0,
                    false => self.discriminant(at)[0],
                };
                Touch {
                    at,
                    residue,
                    reach: REACH.min(nearest / 2.0),
                }
            })
            .collect()
    }

    /// The node `theta` is within reach of, and how far past it.
    pub(super) fn touch_by(&self, theta: f64) -> Option<(&Touch, f64)> {
        (self.touches.iter()).find_map(|touch| Some((touch, touch.off(theta)?)))
    }

    /// `√D` and its slope `off` a node, signed as `off` is: the root of the
    /// branch that goes straight through.
    pub(super) fn straight_through(&self, touch: &Touch, off: f64) -> [f64; 2] {
        let slope = |off: f64| self.discriminant(touch.at + off)[1];
        // `D` is `off²` times `share`, which `turned` is the slope of.
        let (share, turned) = if off.abs() < NEAR_A_NODE {
            let [ahead, behind] = [slope(STEP), slope(-STEP)];
            let turned = (ahead + behind) / (6.0 * STEP * STEP);
            ((ahead - behind) / (4.0 * STEP) + turned * off, turned)
        } else {
            let mut sum = 0.0;
            for (node, weight) in GAUSS_LEGENDRE {
                for side in [-1.0, 1.0] {
                    sum += weight / 2.0 * slope(off * (1.0 + side * node) / 2.0);
                }
            }
            let share = sum / off;
            (share, (slope(off) / off - 2.0 * share) / off)
        };
        let root = share.max(0.0).sqrt();
        [off * root, root + off * turned / (2.0 * root)]
    }

    /// The slope of the root lap `lap` runs on at `theta`, `off` a node, on the
    /// half `positive` of its span. A lap that turns back there has two at the node
    /// itself, and is given their mean: the arcs round a vertex laid on the node
    /// are ordered by the way each sets off (`overlay/star.rs`), and one read on
    /// the side it does not run on was ordered backwards. Told neither side, they
    /// set off together and are ordered by where they stand further on.
    pub(super) fn slope_by(
        &self,
        lap: &Lap,
        theta: f64,
        (touch, off): (&Touch, f64),
        positive: bool,
    ) -> f64 {
        let [_, slope] = self.straight_through(touch, off);
        let on = |side: f64| side * self.sign(lap, theta - off + side * NEAR, positive);
        if off.abs() < NEAR {
            slope * (on(1.0) + on(-1.0)) / 2.0
        } else {
            slope * on(off.signum())
        }
    }
}
