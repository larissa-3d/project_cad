//! A B-spline edge read onto the kernel's own curve of the two surfaces it
//! runs between, as `between.rs` reads one — their meet, or a conic whose
//! centre stands too far for an entity of its own — never onto the
//! B-spline: its points, two in each knot span, say which component the
//! edge follows and which way. A rational one, which a file writes as a
//! complex instance of its records, weighs each pole by its weight.

use glam::{DVec3, DVec4};

use super::geometry::Bounding;
use super::text::Value;
use super::{Entity, Exchange};
use crate::brep::Curve;
use crate::step::Unread;

/// A B-spline curve as a file writes it: the record it is named by, its
/// degree, its poles, its distinct knots and how many times each is
/// repeated, and the weight of each pole where it is rational.
pub(super) struct Spline<'a> {
    named: Entity<'a>,
    degree: f64,
    poles: Vec<usize>,
    multiplicities: &'a [Value],
    knots: &'a [Value],
    weights: Option<&'a [Value]>,
}

impl<'a> Spline<'a> {
    /// A B-spline written as one record, which holds every attribute.
    pub(super) fn written(curve: Entity<'a>) -> Result<Spline<'a>, Unread> {
        Ok(Spline {
            degree: curve.number(1)?,
            poles: curve.references(2)?,
            multiplicities: curve.list(6)?,
            knots: curve.list(7)?,
            weights: None,
            named: curve,
        })
    }
}

impl Exchange {
    /// The rational B-spline curve `number` is, a complex instance whose
    /// records each hold their own attributes and no name: none where it is
    /// not one.
    pub(super) fn rational(&self, number: usize) -> Result<Option<Spline<'_>>, Unread> {
        let records = [
            "B_SPLINE_CURVE",
            "B_SPLINE_CURVE_WITH_KNOTS",
            "RATIONAL_B_SPLINE_CURVE",
        ]
        .map(|keyword| self.part(number, keyword));
        let [Some(curve), Some(knotted), Some(rational)] = records else {
            return Ok(None);
        };
        Ok(Some(Spline {
            degree: curve.number(0)?,
            poles: curve.references(1)?,
            multiplicities: knotted.list(0)?,
            knots: knotted.list(1)?,
            weights: Some(rational.list(0)?),
            named: rational,
        }))
    }

    pub(super) fn fitted(
        &self,
        spline: &Spline,
        along: &Bounding,
    ) -> Result<(Curve, bool), Unread> {
        let samples = self.samples(spline)?;
        self.between(&spline.named, along, &samples)
    }

    /// Points of a B-spline, two in each of its knot spans, in the order its
    /// parameter runs. A weight that is not a positive number, or a count of
    /// weights that is not the count of poles, is malformed.
    fn samples(&self, spline: &Spline) -> Result<Vec<DVec3>, Unread> {
        let malformed = || spline.named.malformed();
        let poles = (spline.poles.iter())
            .map(|&pole| self.point(pole))
            .collect::<Result<Vec<_>, _>>()?;
        if !counts(spline.degree, 1, poles.len().saturating_sub(1)) {
            return Err(malformed());
        }
        let weights = match spline.weights {
            None => vec![1.0; poles.len()],
            Some(weights) => (weights.iter())
                .map(|weight| match weight {
                    Value::Number(weight) if weight.is_finite() && *weight > 0.0 => Ok(*weight),
                    _ => Err(malformed()),
                })
                .collect::<Result<Vec<_>, _>>()?,
        };
        if weights.len() != poles.len() {
            return Err(malformed());
        }
        let weighted: Vec<DVec4> = (poles.iter().zip(weights))
            .map(|(pole, weight)| pole.extend(1.0) * weight)
            .collect();
        let order = spline.degree as usize + 1;
        let (multiplicities, values) = (spline.multiplicities, spline.knots);
        let mut knots = Vec::new();
        for (multiplicity, knot) in multiplicities.iter().zip(values) {
            let (Value::Number(multiplicity), Value::Number(knot)) = (multiplicity, knot) else {
                return Err(malformed());
            };
            if !counts(*multiplicity, 1, poles.len() + order - knots.len()) {
                return Err(malformed());
            }
            knots.extend(std::iter::repeat_n(*knot, *multiplicity as usize));
        }
        if multiplicities.len() != values.len() || knots.len() != poles.len() + order {
            return Err(malformed());
        }
        Ok((order - 1..poles.len())
            .filter(|&span| knots[span] < knots[span + 1])
            .flat_map(|span| {
                let (low, high) = (knots[span], knots[span + 1]);
                [1.0, 2.0].map(|third| {
                    let u = low + (high - low) * third / 3.0;
                    let point = de_boor(&knots, &weighted, order - 1, span, u);
                    point.truncate() / point.w
                })
            })
            .collect())
    }
}

/// Whether a number read is a whole count from `least` to `most`: checked
/// before it is cast, which would saturate a number past any count and
/// overflow what is added to it.
fn counts(number: f64, least: usize, most: usize) -> bool {
    number.fract() == 0.0 && number >= least as f64 && number <= most as f64
}

/// The point of a B-spline of `degree` at `u`, within the knot span
/// starting at `knots[span]`, its poles weighted in homogeneous coordinates.
fn de_boor(knots: &[f64], poles: &[DVec4], degree: usize, span: usize, u: f64) -> DVec4 {
    let mut points: Vec<DVec4> = poles[span - degree..=span].to_vec();
    for round in 1..=degree {
        for rank in (round..=degree).rev() {
            let at = rank + span - degree;
            let share = (u - knots[at]) / (knots[at + 1 + degree - round] - knots[at]);
            points[rank] = points[rank - 1] * (1.0 - share) + points[rank] * share;
        }
    }
    points[degree]
}
