//! Patches and curves from polynomials and from weighted poles, written over
//! whatever knots are asked for.

use glam::{DVec2, DVec3, DVec4};

use crate::brep::curve::{Curve, SplineCurve, WrittenCurve};
use crate::brep::knots::tests::{blossom, clamped, inserted, windows};
use crate::brep::surface::{SplineSurface, Surface, WrittenSurface};

/// A term of a polynomial: its factor, and its powers of `u` and of `v`.
pub(crate) type Term = (f64, usize, usize);

/// The knots of a spline, each with how many times it counts.
pub(crate) type Knots = Vec<(f64, usize)>;

/// How a patch is written: knots besides those at its ends, both over
/// `[0, 1]`, then stretched to run over `range`, and whether its two ways
/// change places. None of it moves a point.
#[derive(Clone, Debug)]
pub(crate) struct Chart {
    pub inner: [Knots; 2],
    pub range: [[f64; 2]; 2],
    pub across: bool,
}

impl Chart {
    pub fn plain() -> Chart {
        Chart {
            inner: [Vec::new(), Vec::new()],
            range: [[0.0, 1.0]; 2],
            across: false,
        }
    }

    /// Every way of writing one: no wider than a unit, with uneven knots, over
    /// more than a turn, over next to nothing far from nought, and read across.
    pub fn every() -> Vec<Chart> {
        let uneven = [
            vec![(0.1, 1), (0.13, 1), (0.8, 1)],
            vec![(0.4, 2), (0.45, 1)],
        ];
        let unit = [[0.0, 1.0]; 2];
        let turns = [[0.0, 7.0], [-3.0, 97.0]];
        let sliver = [[-20.0, 80.0], [2.0, 2.001]];
        [
            (false, unit, false),
            (true, unit, false),
            (true, turns, true),
            (false, sliver, false),
            (true, sliver, true),
        ]
        .map(|(knotted, range, across)| Chart {
            inner: if knotted {
                uneven.clone()
            } else {
                Default::default()
            },
            range,
            across,
        })
        .to_vec()
    }

    /// Where the patch reads what stands at `u` and `v` before it is written.
    pub fn at(&self, at: DVec2) -> DVec2 {
        let [u, v] = [0, 1].map(|way| {
            let [from, to] = self.range[way];
            from + (to - from) * at[way]
        });
        if self.across {
            DVec2::new(v, u)
        } else {
            DVec2::new(u, v)
        }
    }

    fn stretched(&self, way: usize, knots: Knots) -> Knots {
        let [from, to] = self.range[way];
        (knots.into_iter())
            .map(|(knot, times)| (from + (to - from) * knot, times))
            .collect()
    }

    /// The patch of those weighted poles, row by row, over `knots`, which run
    /// over `[0, 1]`.
    fn laid(
        &self,
        degrees: [usize; 2],
        knots: [Knots; 2],
        poles: &[DVec4],
        origin: DVec3,
    ) -> WrittenSurface {
        let [rows, columns] = [0, 1]
            .map(|way| knots[way].iter().map(|knot| knot.1).sum::<usize>() - degrees[way] - 1);
        let [first, second] = knots;
        let knots = [self.stretched(0, first), self.stretched(1, second)];
        let written = WrittenSurface {
            degrees,
            counts: [rows, columns],
            poles: (poles.iter())
                .map(|pole| pole.truncate() / pole.w + origin)
                .collect(),
            weights: Some(poles.iter().map(|pole| pole.w).collect()),
            knots,
        };
        if !self.across {
            return written;
        }
        let ranks: Vec<usize> = (0..columns)
            .flat_map(|column| (0..rows).map(move |row| row * columns + column))
            .collect();
        let [first, second] = written.knots;
        WrittenSurface {
            degrees: [degrees[1], degrees[0]],
            counts: [columns, rows],
            poles: ranks.iter().map(|&rank| written.poles[rank]).collect(),
            weights: (written.weights)
                .map(|weights| ranks.iter().map(|&rank| weights[rank]).collect()),
            knots: [second, first],
        }
    }

    /// The patch whose weighted place is those polynomials of `u` and `v`.
    pub fn polynomial(
        &self,
        degrees: [usize; 2],
        terms: &[Vec<Term>; 4],
        origin: DVec3,
    ) -> Surface {
        let knots = [0, 1].map(|way| clamped(degrees[way], &self.inner[way]));
        let [rows, columns] = [0, 1].map(|way| windows(degrees[way], &knots[way]));
        let poles: Vec<DVec4> = (rows.iter())
            .flat_map(|row| columns.iter().map(move |column| (row, column)))
            .map(|(row, column)| {
                DVec4::from_array(terms.each_ref().map(|terms| {
                    (terms.iter())
                        .map(|&(factor, i, j)| factor * blossom(i, row) * blossom(j, column))
                        .sum()
                }))
            })
            .collect();
        held(self.laid(degrees, knots, &poles, origin))
    }

    /// The patch a curve sweeps by `travel`: the curve along `u`, over knots
    /// from nought to one, and the travel along `v`.
    pub fn swept(&self, curve: &Weighted, travel: DVec3, origin: DVec3) -> Surface {
        let mut poles = curve.poles.clone();
        let mut along = curve.knots.clone();
        for &(knot, times) in &self.inner[0] {
            for _ in 0..times {
                (poles, along) = inserted(&poles, curve.degree, &along, knot);
            }
        }
        let up = clamped(1, &[]);
        let poles: Vec<DVec4> = (poles.iter())
            .flat_map(|&pole| [pole, pole + (travel * pole.w).extend(0.0)])
            .collect();
        held(self.laid([curve.degree, 1], [along, up], &poles, origin))
    }
}

fn held(written: WrittenSurface) -> Surface {
    Surface::Spline(SplineSurface::try_from(written).expect("the patch is held"))
}

/// A curve by its weighted poles, told from the origin.
#[derive(Clone)]
pub(crate) struct Weighted {
    pub degree: usize,
    pub poles: Vec<DVec4>,
    pub knots: Knots,
}

impl Weighted {
    pub fn along(degree: usize, terms: [Vec<(f64, usize)>; 3], inner: &[(f64, usize)]) -> Weighted {
        let knots = clamped(degree, inner);
        let poles = (windows(degree, &knots).iter())
            .map(|window| {
                DVec3::from_array(terms.each_ref().map(|terms| {
                    (terms.iter())
                        .map(|&(factor, power)| factor * blossom(power, window))
                        .sum()
                }))
                .extend(1.0)
            })
            .collect();
        Weighted {
            degree,
            poles,
            knots,
        }
    }

    pub fn curve(&self, origin: DVec3) -> Curve {
        let written = WrittenCurve {
            degree: self.degree,
            poles: (self.poles.iter())
                .map(|pole| pole.truncate() / pole.w + origin)
                .collect(),
            weights: Some(self.poles.iter().map(|pole| pole.w).collect()),
            knots: self.knots.clone(),
        };
        Curve::Spline(SplineCurve::try_from(written).expect("the curve is held"))
    }
}
