//! Which components the curve a cone meets another wall along has, read off
//! the zeros of `D` round the cone: a span between two simple zeros where
//! `D` is positive and the roots stand on the nappe makes one, a double zero
//! inside it a node, an isolated one a contact, and `D` positive all round
//! two laps winding round the cone, or one where the other wall holds the
//! apex. An apex standing on the other wall is a root of every ruling: a lap
//! that stays there is a point repeated, and is none.
//!
//! A lap is told to stand on the nappe between each node and the next, not
//! at one angle for all of it: where an apex of the pair stands on the other
//! wall, out of the box (`relation/conical.rs`), a lap goes through it from
//! one nappe to the other. Read at one angle, a bore whose wall runs through
//! the apex its shaft points at met the shaft or not according to the side
//! of the axis it stood on (#577).

use std::f64::consts::TAU;

use glam::DVec2;

use super::{Lap, Ruled};
use crate::brep::meet::pair::Configuration;

impl Ruled {
    pub(super) fn configured(&mut self) {
        let inside = self.other.inside(self.cone.apex());
        let positive = |theta: f64| self.discriminant(theta)[0] > 0.0;
        if inside {
            self.laps = vec![Lap {
                span: None,
                sign: 1.0,
                start: 0.0,
                nodes: Vec::new(),
                around: Vec::new(),
            }];
            self.configuration = Configuration::OneLoop;
            return;
        }
        let apex_at = self.cone.apex_at();
        let off_the_apex = apex_at + 1e-9 * (1.0 + apex_at.abs());
        let above = |theta: f64, sign: f64| {
            let l = self.root(theta, sign);
            l > off_the_apex && self.other.holds(self.cone.point(DVec2::new(theta, l)))
        };
        if self.zeros.is_empty() {
            if positive(0.0) || self.doubles.iter().any(|double| positive(double + 0.1)) {
                let clear = match self.doubles.as_slice() {
                    [] => vec![0.0],
                    [first, others @ ..] => middles(*first, others, first + TAU),
                };
                let laps: Vec<Lap> = [1.0, -1.0]
                    .into_iter()
                    .map(|sign| Lap {
                        span: None,
                        sign,
                        start: 0.0,
                        nodes: self.doubles.clone(),
                        around: Vec::new(),
                    })
                    .filter(|lap| {
                        clear
                            .iter()
                            .any(|theta| above(*theta, self.sign(lap, *theta, true)))
                    })
                    .collect();
                self.configuration = match (laps.len(), self.doubles.is_empty()) {
                    (0, _) => Configuration::Apart,
                    (1, _) => Configuration::OneLoop,
                    (_, true) => Configuration::TwoLoops,
                    (_, false) => Configuration::TwoEllipses,
                };
                self.laps = laps;
            } else {
                self.contact = self.doubles.first().copied();
                self.configuration = if self.contact.is_some() {
                    Configuration::Contact
                } else {
                    Configuration::Apart
                };
            }
            return;
        }
        let count = self.zeros.len();
        let mut laps = Vec::new();
        for index in 0..count {
            let from = self.zeros[index];
            let to = self.zeros[(index + 1) % count] + if index + 1 == count { TAU } else { 0.0 };
            let middle = (from + to) / 2.0;
            let nodes: Vec<f64> = self
                .doubles
                .iter()
                .map(|double| double + TAU * ((middle - double) / TAU).round())
                .filter(|double| (from..to).contains(double))
                .collect();
            let clear = middles(from, &nodes, to);
            if !clear.iter().any(|theta| {
                positive(*theta) && [1.0, -1.0].into_iter().any(|sign| above(*theta, sign))
            }) {
                continue;
            }
            laps.push(Lap {
                span: Some([from, to]),
                sign: 1.0,
                start: 0.0,
                nodes,
                around: Vec::new(),
            });
        }
        let nodes = laps.iter().any(|lap| !lap.nodes.is_empty());
        self.configuration = match (laps.len(), nodes) {
            (0, _) => Configuration::Apart,
            (1, false) => Configuration::OneLoop,
            (1, true) => Configuration::FigureOfEight,
            (_, false) => Configuration::TwoLoops,
            (_, true) => Configuration::TwoEllipses,
        };
        self.laps = laps;
    }
}

/// The middle of each stretch the angles `nodes` divide the span `from..to`
/// into.
fn middles(from: f64, nodes: &[f64], to: f64) -> Vec<f64> {
    let mut ends: Vec<f64> = [&[from], nodes, &[to]].concat();
    ends.sort_by(f64::total_cmp);
    ends.windows(2)
        .map(|ends| (ends[0] + ends[1]) / 2.0)
        .collect()
}
