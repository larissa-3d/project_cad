//! An edge's curve written trimmed — the curve it trims, run its way or
//! against it, between two trims, each a point, a parameter along that curve,
//! or both — or written as a polyline of two points, which is a line. Each
//! trim the reader can place stands on the edge's vertex at its end, as near
//! as the edge's points stand to its faces: a parameter is placed along a
//! line as that many times its vector's length, in the file's unit, and
//! round a circle or an ellipse as an angle in the file's unit of plane
//! angle; along any other curve it is not placed.

use glam::DVec3;

use super::geometry::Bounding;
use super::swept::Analytic;
use super::text::Value;
use super::units::PLANE_ANGLE;
use super::{Entity, Exchange};
use crate::brep::{Curve, Line};
use crate::step::Unread;

impl Exchange {
    /// The kernel's curve of the curve a trimmed curve trims, and whether its
    /// parameter grows the way the trimmed curve runs, from its first trim
    /// to its second. A trimmed curve of a trimmed curve or of a curve on
    /// surfaces is not taken, which keeps a file naming them round in a loop
    /// from being followed for ever; a trim off its vertex is declined by
    /// the edge's number.
    pub(super) fn trimmed(
        &self,
        curve: &Entity,
        along: &Bounding,
    ) -> Result<(Curve, bool), Unread> {
        let basis = curve.reference(1)?;
        if matches!(
            self.entity(basis).map(|basis| basis.keyword),
            Ok("TRIMMED_CURVE" | "SURFACE_CURVE" | "SEAM_CURVE")
        ) {
            return Err(curve.unheld());
        }
        let sense = curve.flag(4)?;
        let on_basis = Bounding {
            same_sense: along.same_sense == sense,
            ..*along
        };
        let (read, agrees) = self.curve(basis, &on_basis)?;
        let [start, end] = along.through;
        let ends = if along.same_sense {
            [start, end]
        } else {
            [end, start]
        };
        for (rank, vertex) in [2, 3].into_iter().zip(ends) {
            for trim in curve.list(rank)? {
                let at = match trim {
                    Value::Reference(point) => Some(self.point(*point)?),
                    Value::Typed(keyword, values) if keyword == "PARAMETER_VALUE" => {
                        match values[..] {
                            [Value::Number(parameter)] => self.placed(basis, parameter)?,
                            _ => return Err(curve.malformed()),
                        }
                    }
                    _ => return Err(curve.malformed()),
                };
                let gap = at.map_or(0.0, |at| at.distance(vertex));
                if gap.is_nan() || gap > self.allowance(along.scale) {
                    return Err(Unread::EdgeOffItsFaces { edge: along.edge });
                }
            }
        }
        Ok((read, agrees == sense))
    }

    /// The point at `parameter` along the line or round the conic `basis`
    /// is; none along a curve of another kind.
    fn placed(&self, basis: usize, parameter: f64) -> Result<Option<DVec3>, Unread> {
        let Some(analytic) = self.analytic(basis)? else {
            return Ok(None);
        };
        let at = match analytic {
            Analytic::Line { step, .. } => parameter * step,
            Analytic::Conic { .. } => parameter * self.unit(&PLANE_ANGLE)?,
        };
        Ok(Some(analytic.at(at).0))
    }

    /// The line a polyline of two points is, and whether its parameter grows
    /// from the first to the second. A polyline of more points is several
    /// edges' curves, which no one edge runs along.
    pub(super) fn polyline(&self, curve: &Entity) -> Result<(Curve, bool), Unread> {
        let [from, to] = match curve.references(1)?[..] {
            [from, to] => [self.point(from)?, self.point(to)?],
            [_, _, _, ..] => return Err(curve.unheld()),
            _ => return Err(curve.malformed()),
        };
        let direction = (to - from)
            .try_normalize()
            .ok_or_else(|| curve.malformed())?;
        let line = Line::through(from, direction);
        Ok((Curve::Line(line), line.direction.dot(direction) > 0.0))
    }
}
