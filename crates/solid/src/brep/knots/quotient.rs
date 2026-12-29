//! What a search over a free form halves its boxes by: a quotient of two
//! polynomials, bounded over a box by their poles.

use glam::DVec2;

use super::Net;

/// How many steps Newton's method takes in a box at most.
const STEPS: usize = 24;

/// One polynomial over a positive one, over a box: the numerator and the
/// denominator, with their first derivatives and their second `[uu, uv, vv]`.
pub(super) struct Quotient {
    net: Net<DVec2>,
    runs: [Net<DVec2>; 2],
    bends: [Net<DVec2>; 3],
}

/// The numerator less `limit` times the denominator: above nought where the
/// quotient is above `limit`.
fn less(value: DVec2, limit: f64) -> f64 {
    value.x - limit * value.y
}

impl Quotient {
    pub(super) fn of(net: Net<DVec2>) -> Quotient {
        let runs = [net.run(0), net.run(1)];
        let bends = [runs[0].run(0), runs[0].run(1), runs[1].run(1)];
        Quotient { net, runs, bends }
    }

    pub(super) fn is_past(&self, limit: f64) -> bool {
        limit.is_finite() && self.net.poles.iter().all(|&pole| less(pole, limit) >= 0.0)
    }

    /// The side of the box the quotient falls to all over, where it only grows or
    /// only shrinks one way or the other: that way, and whether it is the last of
    /// its two sides. It is least on that side.
    pub(super) fn falls_to(&self) -> Option<(usize, usize)> {
        (0..2).find_map(|way| {
            let run = &self.runs[way];
            if run.poles.is_empty() {
                return None;
            }
            let slope = run.times(&self.net, |run, here| run.x * here.y - run.y * here.x);
            let poles = &slope.poles;
            if poles.iter().all(|&pole| pole > 0.0) {
                Some((way, 0))
            } else if poles.iter().all(|&pole| pole < 0.0) {
                Some((way, 1))
            } else {
                None
            }
        })
    }

    /// Whether the slope at `low` and the least bend of the box hold all of it
    /// past `limit`.
    pub(super) fn rises_past(&self, limit: f64, low: [f64; 2]) -> bool {
        let slopes = [0, 1].map(|way| {
            let slope = less(self.runs[way].at(low), limit);
            (-slope * low[way]).min(slope * (1.0 - low[way]))
        });
        let least = |net: &Net<DVec2>| {
            (net.poles.iter().map(|&pole| less(pole, limit)))
                .reduce(f64::min)
                .unwrap_or(0.0)
        };
        let [first, second] = [least(&self.bends[0]), least(&self.bends[2])];
        let across = largest(&self.bends[1], limit);
        let bend = (first + second) / 2.0 - ((first - second) / 2.0).hypot(across);
        less(self.net.at(low), limit) + slopes[0] + slopes[1] + bend.min(0.0) >= 0.0
    }

    /// The way halving the box tells most about it.
    pub(super) fn most_bent(&self, limit: f64) -> usize {
        let [first, second] = [0, 2].map(|bend| largest(&self.bends[bend], limit));
        usize::from(second > first)
    }

    /// The way the quotient runs most over the box: halved so, a box with no
    /// bend is halved both ways in turn.
    pub(super) fn steepest(&self, limit: f64) -> usize {
        let [first, second] = [0, 1].map(|way| largest(&self.runs[way], limit));
        usize::from(second > first)
    }

    /// Where Newton's method finds the least of the box, from its middle and
    /// kept inside it. Nothing rests on its finding it: a box it fails in is
    /// halved.
    pub(super) fn lowest(&self) -> [f64; 2] {
        let mut low = [0.5; 2];
        for _ in 0..STEPS {
            let here = self.net.at(low);
            let told = |net: &Net<DVec2>| {
                let value = net.at(low);
                value.x - here.x / here.y * value.y
            };
            let slopes = [0, 1].map(|way| told(&self.runs[way]));
            let [first, across, second] = [0, 1, 2].map(|bend| told(&self.bends[bend]));
            let held = [0, 1].map(|way| {
                low[way] == 0.0 && slopes[way] >= 0.0 || low[way] == 1.0 && slopes[way] <= 0.0
            });
            let turn = first * second - across * across;
            let step = if held == [false; 2] && first > 0.0 && turn > 0.0 {
                [
                    (across * slopes[1] - second * slopes[0]) / turn,
                    (across * slopes[0] - first * slopes[1]) / turn,
                ]
            } else {
                [0, 1].map(|way| {
                    let bend = [first, second][way];
                    if held[way] || slopes[way] == 0.0 {
                        0.0
                    } else if bend > 0.0 {
                        -slopes[way] / bend
                    } else {
                        -slopes[way].signum()
                    }
                })
            };
            let next = [0, 1].map(|way| (low[way] + step[way]).clamp(0.0, 1.0));
            let moved = [0, 1].map(|way| (next[way] - low[way]).abs());
            low = next;
            if moved[0].max(moved[1]) < 1e-15 {
                break;
            }
        }
        low
    }
}

fn largest(net: &Net<DVec2>, limit: f64) -> f64 {
    (net.poles.iter()).fold(0.0, |most, &pole| less(pole, limit).abs().max(most))
}
