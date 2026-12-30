//! A B-spline patch as a file writes one, and the same patch written otherwise.

use glam::DVec3;

/// Rows of poles, the first way from row to row, each knot with how many
/// times it counts, and weights where it is rational.
#[derive(Clone)]
pub struct Patch {
    pub degrees: [usize; 2],
    pub poles: Vec<Vec<DVec3>>,
    pub weights: Option<Vec<Vec<f64>>>,
    pub knots: [Vec<(f64, usize)>; 2],
}

impl Patch {
    /// One polynomial piece over the unit square.
    pub fn bezier(poles: Vec<Vec<DVec3>>) -> Patch {
        let degrees = [poles.len() - 1, poles[0].len() - 1];
        Patch {
            degrees,
            poles,
            weights: None,
            knots: degrees.map(|degree| vec![(0.0, degree + 1), (1.0, degree + 1)]),
        }
    }

    pub fn weighing(self, weights: Vec<Vec<f64>>) -> Patch {
        Patch {
            weights: Some(weights),
            ..self
        }
    }

    pub fn mapped(mut self, move_to: impl Fn(DVec3) -> DVec3) -> Patch {
        for pole in self.poles.iter_mut().flatten() {
            *pole = move_to(*pole);
        }
        self
    }

    /// The same places, the first way run as the second.
    pub fn transposed(self) -> Patch {
        let [first, second] = self.knots;
        Patch {
            degrees: [self.degrees[1], self.degrees[0]],
            poles: turned(&self.poles),
            weights: self.weights.as_deref().map(turned),
            knots: [second, first],
        }
    }

    /// The same places, the first way run from its end.
    pub fn reversed(mut self) -> Patch {
        self.poles.reverse();
        if let Some(weights) = &mut self.weights {
            weights.reverse();
        }
        let knots = &mut self.knots[0];
        let (low, high) = (knots[0].0, knots[knots.len() - 1].0);
        knots.reverse();
        for (knot, _) in knots {
            *knot = low + high - *knot;
        }
        self
    }

    /// The same places of a piece of degree two by one over the unit square,
    /// each way's knots written once each and running on past both its ends.
    pub fn unclamped(self) -> Patch {
        assert_eq!(self.degrees, [2, 1], "one piece of degree two by one");
        let weights = self.weights.expect("a rational piece");
        let row = |rank: usize| -> Vec<(DVec3, f64)> {
            (self.poles[rank].iter().copied())
                .zip(weights[rank].iter().copied())
                .collect()
        };
        let rows = [row(0), row(1), row(2)];
        // The pole of a quadratic between two knots is its blossom there.
        let blossom = |s: f64, t: f64| -> Vec<(DVec3, f64)> {
            let shares = [(1.0 - s) * (1.0 - t), s * (1.0 - t) + t * (1.0 - s), s * t];
            (0..rows[0].len())
                .map(|at| {
                    let (mut place, mut weight) = (DVec3::ZERO, 0.0);
                    for (row, share) in rows.iter().zip(shares) {
                        place += row[at].0 * row[at].1 * share;
                        weight += row[at].1 * share;
                    }
                    (place / weight, weight)
                })
                .collect()
        };
        let written = [blossom(-1.0, 0.0), blossom(0.0, 1.0), blossom(1.0, 2.5)];
        let once = |knots: &[f64]| knots.iter().map(|&knot| (knot, 1)).collect();
        Patch {
            degrees: [2, 1],
            poles: (written.iter())
                .map(|row| row.iter().map(|pole| pole.0).collect())
                .collect(),
            weights: Some(
                (written.iter())
                    .map(|row| row.iter().map(|pole| pole.1).collect())
                    .collect(),
            ),
            knots: [
                once(&[-2.0, -1.0, 0.0, 1.0, 2.5, 3.0]),
                once(&[-1.0, 0.0, 1.0, 2.5]),
            ],
        }
    }

    /// Which way the patch faces at its first corner.
    pub fn facing(&self) -> DVec3 {
        let corner = self.poles[0][0];
        (self.poles[1][0] - corner).cross(self.poles[0][1] - corner)
    }
}

fn turned<T: Copy>(rows: &[Vec<T>]) -> Vec<Vec<T>> {
    (0..rows[0].len())
        .map(|column| rows.iter().map(|row| row[column]).collect())
        .collect()
}
