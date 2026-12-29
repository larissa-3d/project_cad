//! The place of a free form nearest a point that stands beside it, from a place
//! near that one.

use glam::{DVec2, DVec3};

use super::Pieces;

/// How many steps Newton's method takes at most.
const STEPS: usize = 32;

/// Under what share of the reach of the poles a step may be a rounding.
const ROUNDED: f64 = 1e-13;

/// What moves of the two parameters make a move `by`, or come nearest to it.
pub fn solved([first, second]: [DVec3; 2], by: DVec3) -> DVec2 {
    let [long, across, wide] = [
        first.length_squared(),
        first.dot(second),
        second.length_squared(),
    ];
    let [along, up] = [first.dot(by), second.dot(by)];
    DVec2::new(wide * along - across * up, long * up - across * along)
        / (long * wide - across * across)
}

impl Pieces {
    /// Where Newton's method goes from `at` down to a foot of `point`, along the
    /// border where it would leave by it. Nothing is proven of it: the caller
    /// measures how far it stands.
    pub fn near(&self, point: DVec3, mut at: DVec2) -> DVec2 {
        let ends = self
            .ends
            .each_ref()
            .map(|ends| [ends[0], ends[ends.len() - 1]]);
        let mut last = f64::INFINITY;
        for _ in 0..STEPS {
            let [here, first, second] = self.at(at.to_array());
            let off = point - here;
            let mut step = solved([first, second], off);
            for (way, run) in [(0, second), (1, first)] {
                let stopped = at[way] == ends[way][0] && step[way] < 0.0
                    || at[way] == ends[way][1] && step[way] > 0.0;
                if stopped {
                    step[way] = 0.0;
                    step[1 - way] = run.dot(off) / run.length_squared();
                }
            }
            let next = DVec2::from(
                [0, 1].map(|way| (at[way] + step[way]).clamp(ends[way][0], ends[way][1])),
            );
            let moved = next - at;
            at = next;
            let length = (first * moved.x + second * moved.y).length();
            // Past a few roundings a step no longer shrinks, and tells nothing.
            if length <= ROUNDED * self.reach && length >= last / 2.0 || length == 0.0 {
                break;
            }
            last = length;
        }
        at
    }
}
