//! What two posts share, by Gauss's rule and the trapezoids, cut where their
//! walls cross.

use std::f64::consts::{PI, TAU};

use super::{HEIGHT, Post};

/// The nodes and weights of Gauss–Legendre's rule of `count` points on
/// `[0, 1]`, each node found by Newton from Tricomi's guess.
pub fn gauss(count: usize) -> Vec<(f64, f64)> {
    let legendre = |x: f64| {
        let (mut before, mut now) = (1.0, x);
        for degree in 2..=count {
            let degree = degree as f64;
            (before, now) = (
                now,
                ((2.0 * degree - 1.0) * x * now - (degree - 1.0) * before) / degree,
            );
        }
        (now, count as f64 * (x * now - before) / (x * x - 1.0))
    };
    (1..=count)
        .map(|index| {
            let mut x = (PI * (index as f64 - 0.25) / (count as f64 + 0.5)).cos();
            for _ in 0..20 {
                let (value, slope) = legendre(x);
                x -= value / slope;
            }
            let (_, slope) = legendre(x);
            ((x + 1.0) / 2.0, 1.0 / ((1.0 - x * x) * slope * slope))
        })
        .collect()
}

/// `∫ f` from `low` to `high`, cut wherever `gap` changes sign: `f` is
/// smooth between two such places and has a corner at each.
fn between_crossings(
    (low, high): (f64, f64),
    gap: impl Fn(f64) -> f64,
    f: impl Fn(f64) -> f64,
) -> f64 {
    const PROBES: usize = 64;
    let probe = |rank: usize| low + (high - low) * rank as f64 / PROBES as f64;
    let mut cuts = vec![low];
    for rank in 0..PROBES {
        let (mut from, mut to) = (probe(rank), probe(rank + 1));
        let outside = gap(from) > 0.0;
        if (gap(to) > 0.0) != outside {
            for _ in 0..60 {
                let middle = (from + to) / 2.0;
                if (gap(middle) > 0.0) == outside {
                    from = middle;
                } else {
                    to = middle;
                }
            }
            cuts.push((from + to) / 2.0);
        }
    }
    cuts.push(high);
    let nodes = gauss(16);
    cuts.windows(2)
        .map(|ends| {
            let long = ends[1] - ends[0];
            nodes
                .iter()
                .map(|(share, weight)| weight * long * f(ends[0] + long * share))
                .sum::<f64>()
        })
        .sum()
}

/// Which way the curves two walls meet along run, so that the quadrature
/// crosses each the same number of times on every line it takes.
#[derive(Clone, Copy)]
pub enum Meeting {
    /// Up the walls, from one end to the other.
    Upwards,
    /// Once round them.
    Round,
}

/// What two posts share over the height: half the square of the nearer
/// wall's distance from the Z axis, over the turn and the height.
pub fn shared(
    one: &Post<impl Fn(f64, f64) -> f64>,
    other: &Post<impl Fn(f64, f64) -> f64>,
    meeting: Meeting,
) -> f64 {
    let gap = |turn: f64, height: f64| (one.out)(turn, height) - (other.out)(turn, height);
    let held = |turn: f64, height: f64| {
        (one.out)(turn, height)
            .min((other.out)(turn, height))
            .powi(2)
            / 2.0
    };
    match meeting {
        Meeting::Upwards => gauss(16)
            .into_iter()
            .map(|(share, weight)| {
                let height = share * HEIGHT;
                let round = between_crossings(
                    (0.0, TAU),
                    |turn| gap(turn, height),
                    |turn| held(turn, height),
                );
                weight * HEIGHT * round
            })
            .sum(),
        Meeting::Round => {
            const TURNS: usize = 64;
            (0..TURNS)
                .map(|step| {
                    let turn = TAU * step as f64 / TURNS as f64;
                    let up = between_crossings(
                        (0.0, HEIGHT),
                        |height| gap(turn, height),
                        |height| held(turn, height),
                    );
                    up * TAU / TURNS as f64
                })
                .sum()
        }
    }
}
