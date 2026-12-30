//! The B-spline surface of ISO 10303-42, simple or with weights, summed over
//! Cox and de Boor's basis functions in the coordinates the file gives: slow,
//! plain, and sharing nothing with the kernel's own evaluation.

use glam::DVec3;

use super::geometry::{Local, at, list, number_of, reference};
use super::text::{Exchange, Value};

/// How many places each way a point is first looked for near.
const PLACES: usize = 24;

#[derive(Clone, Debug)]
pub struct Patch {
    pub degrees: [usize; 2],
    /// Rows of poles, the first way from row to row.
    pub poles: Vec<Vec<DVec3>>,
    pub weights: Option<Vec<Vec<f64>>>,
    /// Each knot with how many times it counts, the way the file writes them.
    pub knots: [Vec<(f64, usize)>; 2],
    flat: [Vec<f64>; 2],
    places: Vec<(f64, f64, DVec3)>,
}

impl Exchange {
    pub(super) fn patch(&self, number: usize) -> Result<Patch, String> {
        let wrong = |what: &str| format!("#{number}: {what}");
        let knotted = (self.part(number, "B_SPLINE_SURFACE_WITH_KNOTS"))
            .ok_or_else(|| wrong("no surface with knots"))?;
        let (surface, offset, knots) = match self.part(number, "B_SPLINE_SURFACE") {
            Some(surface) => (surface, 0, knotted.values.as_slice()),
            None => (knotted, 1, knotted.values.get(8..).unwrap_or_default()),
        };
        let degree = |index| Ok::<_, String>(number_of(at(surface, index)?)? as usize);
        let degrees = [degree(offset)?, degree(offset + 1)?];
        let poles = rows(at(surface, offset + 2)?, |pole| {
            self.point(reference(pole)?)
        })?;
        let weights = match self.part(number, "RATIONAL_B_SPLINE_SURFACE") {
            Some(rational) => Some(rows(at(rational, 0)?, number_of)?),
            None => None,
        };
        let across = poles.first().map_or(0, Vec::len);
        let same = |lengths: Vec<usize>| {
            lengths.len() == poles.len() && lengths.iter().all(|&length| length == across)
        };
        if !same(poles.iter().map(Vec::len).collect())
            || (weights.as_ref())
                .is_some_and(|weights| !same(weights.iter().map(Vec::len).collect()))
        {
            return Err(wrong("its poles, or its weights, are no full grid"));
        }
        if (weights.iter().flatten().flatten()).any(|weight| *weight <= 0.0) {
            return Err(wrong("a weight is not positive"));
        }
        let [first_counts, second_counts, first, second, ..] = knots else {
            return Err(wrong("a surface without its knots"));
        };
        let counted = |counts: &Value, knots: &Value| -> Result<Vec<(f64, usize)>, String> {
            let (counts, knots) = (list(counts)?, list(knots)?);
            if counts.len() != knots.len() {
                return Err(wrong("as many multiplicities as knots are needed"));
            }
            (knots.iter().zip(counts))
                .map(|(knot, count)| Ok((number_of(knot)?, number_of(count)? as usize)))
                .collect()
        };
        let knots = [
            counted(first_counts, first)?,
            counted(second_counts, second)?,
        ];
        let flat = [0, 1].map(|way| -> Vec<f64> {
            (knots[way].iter())
                .flat_map(|&(knot, count)| std::iter::repeat_n(knot, count))
                .collect()
        });
        for (way, count) in [poles.len(), across].into_iter().enumerate() {
            if flat[way].len() != count + degrees[way] + 1
                || knots[way].windows(2).any(|pair| pair[1].0 <= pair[0].0)
            {
                return Err(wrong("its knots do not go with its poles"));
            }
        }
        let mut patch = Patch {
            degrees,
            poles,
            weights,
            knots,
            flat,
            places: Vec::new(),
        };
        let [us, vs] = [0, 1].map(|way| {
            let (low, high) = patch.range(way);
            (0..=PLACES).map(move |step| low + (high - low) * step as f64 / PLACES as f64)
        });
        patch.places = us
            .flat_map(|u| vs.clone().map(move |v| (u, v)))
            .map(|(u, v)| (u, v, patch.at(u, v).point))
            .collect();
        Ok(patch)
    }
}

fn rows<T>(
    value: &Value,
    read: impl Fn(&Value) -> Result<T, String>,
) -> Result<Vec<Vec<T>>, String> {
    list(value)?
        .iter()
        .map(|row| list(row)?.iter().map(&read).collect())
        .collect()
}

impl Patch {
    fn range(&self, way: usize) -> (f64, f64) {
        let (knots, degree) = (&self.flat[way], self.degrees[way]);
        (knots[degree], knots[knots.len() - degree - 1])
    }

    pub fn low_v(&self) -> f64 {
        self.range(1).0
    }

    /// From `from` to `to`, cut at each knot between and each stretch in four.
    pub fn cuts_of_v(&self, from: f64, to: f64) -> Vec<f64> {
        let (low, high) = (from.min(to), from.max(to));
        let mut stops = vec![from, to];
        let between = |knot: &f64| *knot > low && *knot < high;
        stops.extend(self.knots[1].iter().map(|knot| knot.0).filter(between));
        stops.sort_by(f64::total_cmp);
        if to < from {
            stops.reverse();
        }
        let mut cuts = vec![from];
        for pair in stops.windows(2) {
            cuts.extend((1..=4).map(|step| pair[0] + (pair[1] - pair[0]) * f64::from(step) / 4.0));
        }
        cuts
    }

    /// The first pole that weighs at `t`, and what each from it on weighs
    /// there, with how fast that changes.
    fn basis(&self, way: usize, t: f64) -> (usize, Vec<(f64, f64)>) {
        let (knots, degree) = (&self.flat[way], self.degrees[way]);
        let last = knots.len() - degree - 2;
        let span = (degree..=last)
            .filter(|&span| knots[span] < knots[span + 1])
            .take_while(|&span| span == degree || knots[span] <= t)
            .last()
            .unwrap_or(degree);
        let share = |index: usize, of: usize| {
            let (low, high) = (knots[index], knots[index + of]);
            if high > low { 1.0 / (high - low) } else { 0.0 }
        };
        // `weights[k]` is the function of `span - reached + k`.
        let mut weights = vec![1.0];
        let mut slopes = vec![0.0];
        for reached in 1..=degree {
            let mut raised = vec![0.0; reached + 1];
            slopes = vec![0.0; reached + 1];
            for (k, weight) in weights.iter().enumerate() {
                let index = span + 1 - reached + k;
                let over = share(index, reached);
                raised[k] += (knots[index + reached] - t) * over * weight;
                raised[k + 1] += (t - knots[index]) * over * weight;
                slopes[k] -= reached as f64 * over * weight;
                slopes[k + 1] += reached as f64 * over * weight;
            }
            weights = raised;
        }
        (span - degree, weights.into_iter().zip(slopes).collect())
    }

    pub fn at(&self, u: f64, v: f64) -> Local {
        let ((row, over), (column, across)) = (self.basis(0, u), self.basis(1, v));
        let mut sums = [(DVec3::ZERO, 0.0); 3];
        for (i, (f, df)) in over.iter().enumerate() {
            for (j, (g, dg)) in across.iter().enumerate() {
                let weight =
                    (self.weights.as_ref()).map_or(1.0, |weights| weights[row + i][column + j]);
                let pole = self.poles[row + i][column + j];
                for (sum, share) in sums.iter_mut().zip([f * g, df * g, f * dg]) {
                    sum.0 += pole * weight * share;
                    sum.1 += weight * share;
                }
            }
        }
        let [(place, weight), along_u, along_v] = sums;
        let point = place / weight;
        let along = |(place, slope): (DVec3, f64)| (place - point * slope) / weight;
        Local {
            point,
            along_u: along(along_u),
            along_v: along(along_v),
        }
    }

    /// The parameters of the place nearest `point`, which stands on the patch
    /// or a hair off it: past a side, those of the patch carried on there.
    pub fn nearest(&self, point: DVec3) -> (f64, f64) {
        let &(mut u, mut v, _) = (self.places.iter())
            .min_by(|one, other| one.2.distance(point).total_cmp(&other.2.distance(point)))
            .expect("the patch has places");
        for _ in 0..40 {
            let here = self.at(u, v);
            let off = point - here.point;
            let (a, b, c) = (
                here.along_u.length_squared(),
                here.along_u.dot(here.along_v),
                here.along_v.length_squared(),
            );
            let (p, q) = (off.dot(here.along_u), off.dot(here.along_v));
            let sine = a * c - b * b;
            let (du, dv) = ((p * c - q * b) / sine, (q * a - p * b) / sine);
            (u, v) = (u + du, v + dv);
            if du.abs() * a.sqrt() + dv.abs() * c.sqrt() <= 1e-14 * (1.0 + point.length()) {
                break;
            }
        }
        (u, v)
    }
}
