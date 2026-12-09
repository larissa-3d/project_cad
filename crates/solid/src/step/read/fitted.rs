//! A B-spline edge read onto the kernel's own curve of the two surfaces it
//! runs between, as `between.rs` reads one — their meet, or a conic whose
//! centre stands too far for an entity of its own — never onto the
//! B-spline: its points, two in each knot span, say which component the
//! edge follows and which way.

use glam::DVec3;

use super::geometry::Bounding;
use super::text::Value;
use super::{Entity, Exchange};
use crate::brep::Curve;
use crate::step::Unread;

impl Exchange {
    pub(super) fn fitted(&self, curve: &Entity, along: &Bounding) -> Result<(Curve, bool), Unread> {
        let samples = self.samples(curve)?;
        self.between(curve, along, &samples)
    }

    /// Points of a B-spline, two in each of its knot spans, in the order its
    /// parameter runs.
    fn samples(&self, curve: &Entity) -> Result<Vec<DVec3>, Unread> {
        let degree = curve.number(1)?;
        let poles = (curve.references(2)?.into_iter())
            .map(|pole| self.point(pole))
            .collect::<Result<Vec<_>, _>>()?;
        if !counts(degree, 1, poles.len().saturating_sub(1)) {
            return Err(curve.malformed());
        }
        let order = degree as usize + 1;
        let (multiplicities, values) = (curve.list(6)?, curve.list(7)?);
        let mut knots = Vec::new();
        for (multiplicity, knot) in multiplicities.iter().zip(values) {
            let (Value::Number(multiplicity), Value::Number(knot)) = (multiplicity, knot) else {
                return Err(curve.malformed());
            };
            if !counts(*multiplicity, 1, poles.len() + order - knots.len()) {
                return Err(curve.malformed());
            }
            knots.extend(std::iter::repeat_n(*knot, *multiplicity as usize));
        }
        if multiplicities.len() != values.len() || knots.len() != poles.len() + order {
            return Err(curve.malformed());
        }
        Ok((order - 1..poles.len())
            .filter(|&span| knots[span] < knots[span + 1])
            .flat_map(|span| {
                let (low, high) = (knots[span], knots[span + 1]);
                [1.0, 2.0].map(|third| {
                    de_boor(
                        &knots,
                        &poles,
                        order - 1,
                        span,
                        low + (high - low) * third / 3.0,
                    )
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
/// starting at `knots[span]`.
fn de_boor(knots: &[f64], poles: &[DVec3], degree: usize, span: usize, u: f64) -> DVec3 {
    let mut points: Vec<DVec3> = poles[span - degree..=span].to_vec();
    for round in 1..=degree {
        for rank in (round..=degree).rev() {
            let at = rank + span - degree;
            let share = (u - knots[at]) / (knots[at + 1 + degree - round] - knots[at]);
            points[rank] = points[rank - 1] * (1.0 - share) + points[rank] * share;
        }
    }
    points[degree]
}
