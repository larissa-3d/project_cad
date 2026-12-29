//! A point well inside a face, for whatever must ask on which side of another
//! body the face lies: the middle of a vertical chord of its domain, at the
//! middle of a strip between the abscissae where its boundary has a vertex or
//! turns back, chosen as the one standing farthest from every edge — or some
//! other share of the way across the strips and up the chords, for whoever
//! cannot trust the middle.

use std::f64::consts::TAU;

use glam::DVec2;

use super::crossing::{heights, stretches};
use super::distance::{Unrolling, distance};
use crate::brep::trace::Trace;

/// The point `across` its strip and `up` its chord, a half each for the middle
/// of both, in no strip narrower there than `narrowest`.
pub(super) fn point_inside(
    loops: &[Vec<Trace>],
    unrolling: &Unrolling,
    [across, up]: [f64; 2],
    narrowest: f64,
) -> Option<DVec2> {
    let periodic = unrolling.periodic();
    let mut abscissae: Vec<f64> = loops
        .iter()
        .flatten()
        .flat_map(|trace| stretches(trace, false))
        .flat_map(|stretch| [stretch.start(), stretch.end()])
        .map(|x| if periodic { x.rem_euclid(TAU) } else { x })
        .collect();
    abscissae.sort_by(f64::total_cmp);
    abscissae.dedup();
    let mut strips: Vec<[f64; 3]> = abscissae
        .windows(2)
        .map(|ends| [ends[0], ends[1], 0.0])
        .collect();
    if periodic && let (Some(first), Some(last)) = (abscissae.first(), abscissae.last()) {
        strips.push([*last, *first, TAU]);
    }
    let mut best: Option<(f64, DVec2)> = None;
    for [start, end, turn] in strips {
        let x = between(start, end, across) + turn * across;
        let width = end + turn - start;
        for &[low, high] in heights(loops, x, periodic).as_chunks::<2>().0 {
            let candidate = DVec2::new(x, between(low, high, up));
            if unrolling.across(width, candidate) < narrowest {
                continue;
            }
            let clearance = loops
                .iter()
                .flatten()
                .map(|trace| distance(trace, candidate, unrolling))
                .fold(f64::INFINITY, f64::min);
            if best.is_none_or(|(most, _)| clearance > most) {
                best = Some((clearance, candidate));
            }
        }
    }
    best.map(|(_, point)| point)
}

/// The place a `share` of the way from one number to another. The weights, and
/// what they weigh, are exact at a half: the middle is `(from + to) / 2` to the
/// last bit, which `from + (to - from) * share` is not.
fn between(from: f64, to: f64, share: f64) -> f64 {
    from * (1.0 - share) + to * share
}
