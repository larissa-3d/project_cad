//! A B-spline edge read onto the kernel's own curve of the two surfaces it
//! runs between — their meet, or a conic whose centre stands too far for an
//! entity of its own — as a boolean of the two would build it, never onto
//! the B-spline, which a file fits within its own uncertainty at best. The
//! B-spline says which component of that curve the edge follows and which
//! way, and is first held to both surfaces.

use glam::DVec3;

use super::geometry::Bounding;
use super::text::Value;
use super::{Entity, Exchange};
use crate::brep::{Curve, Relation, Scale, relation};
use crate::step::Unread;

/// How many times the uncertainty a file declares its B-spline may stray
/// from the surfaces it runs between: another program fits a meet more
/// loosely than the distance it declares two points one under.
const LOOSENESS: f64 = 1e3;

impl Exchange {
    /// The kernel's curve of the edge's two surfaces through the B-spline's
    /// points, and whether its parameter grows the way the B-spline's does.
    /// An edge whose B-spline stands further off either surface than the
    /// file's uncertainty allows is declined by its number; one between
    /// surfaces that meet along no such curve, or along none it follows, is
    /// no curve the kernel holds.
    pub(super) fn fitted(&self, curve: &Entity, along: &Bounding) -> Result<(Curve, bool), Unread> {
        let samples = self.samples(curve)?;
        let &[one, other] = along.on else {
            return Err(curve.unheld());
        };
        let allowed = LOOSENESS * (self.uncertainty()).unwrap_or(Scale::HAIR * along.scale.eps());
        let off = |point: &DVec3| one.distance(*point).abs().max(other.distance(*point).abs());
        if (samples.iter().map(off)).any(|gap| gap.is_nan() || gap > allowed) {
            return Err(Unread::EdgeOffItsFaces { edge: along.edge });
        }
        let candidates: Vec<Curve> = match relation(&one, &other, along.scale) {
            Relation::Meet(meeting) => meeting.components.into_iter().map(Curve::Meet).collect(),
            Relation::Conic(conics) => conics.into_iter().map(Curve::Conic).collect(),
            _ => Vec::new(),
        };
        let strays = |candidate: &Curve| {
            (samples.iter())
                .map(|point| {
                    candidate
                        .point(candidate.parameter(*point))
                        .distance(*point)
                })
                .fold(0.0, f64::max)
        };
        let found = (candidates.into_iter())
            .min_by(|one, other| strays(one).total_cmp(&strays(other)))
            .filter(|candidate| strays(candidate) <= allowed)
            .ok_or_else(|| curve.unheld())?;
        let [first, second, ..] = samples[..] else {
            return Err(curve.malformed());
        };
        let agrees = found.derivative(found.parameter(first)).dot(second - first) > 0.0;
        Ok((found, agrees))
    }

    /// Points of a B-spline, two in each of its knot spans, in the order its
    /// parameter runs.
    fn samples(&self, curve: &Entity) -> Result<Vec<DVec3>, Unread> {
        let degree = curve.number(1)?;
        let poles = (curve.references(2)?.into_iter())
            .map(|pole| self.point(pole))
            .collect::<Result<Vec<_>, _>>()?;
        let (multiplicities, values) = (curve.list(6)?, curve.list(7)?);
        let order = degree as usize + 1;
        let mut knots = Vec::new();
        for (multiplicity, knot) in multiplicities.iter().zip(values) {
            let (Value::Number(multiplicity), Value::Number(knot)) = (multiplicity, knot) else {
                return Err(curve.malformed());
            };
            let count = *multiplicity as usize;
            if knots.len() + count > poles.len() + order {
                return Err(curve.malformed());
            }
            knots.extend(std::iter::repeat_n(*knot, count));
        }
        if degree < 1.0
            || multiplicities.len() != values.len()
            || knots.len() != poles.len() + order
        {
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
