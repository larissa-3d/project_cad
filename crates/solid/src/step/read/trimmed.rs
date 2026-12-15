//! An edge's curve written trimmed — the curve it trims, run its way or
//! against it, between two trims, each a point, a parameter along that curve,
//! or both — or written as a polyline of two points, which is a line. Each
//! trim the reader can place, and each end of a polyline, stands on the
//! edge's vertex at its end, as near as the edge's points stand to its faces:
//! a parameter is placed along a line as that many times its vector's
//! length, in the file's unit, and round a circle or an ellipse as an angle
//! in the file's unit of plane angle; along any other curve it is not placed.

use glam::DVec3;

use super::analytic::Analytic;
use super::geometry::Bounding;
use super::text::Value;
use super::units::PLANE_ANGLE;
use super::{Entity, Exchange};
use crate::brep::{Curve, Line, Scale};
use crate::step::Unread;

/// A trim as the file gives it: a point, a parameter as written, or both.
type Trim = (Option<DVec3>, Option<f64>);

impl Exchange {
    /// The kernel's curve of the curve a trimmed curve trims, and whether its
    /// parameter grows the way the trimmed curve runs, from its first trim
    /// to its second. A trimmed curve of a trimmed curve or of a curve on
    /// surfaces is not taken, which keeps a file naming them round in a loop
    /// from being followed for ever.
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
        let analytic = self.analytic(basis)?;
        for (rank, first) in [(2, true), (3, false)] {
            let (point, parameter) = self.trim(curve, rank)?;
            if let Some(point) = point {
                self.on_its_vertex(point, first, along)?;
            }
            if let (Some(analytic), Some(parameter)) = (&analytic, parameter) {
                let placed = analytic.at(self.along(analytic, parameter)?).0;
                self.on_its_vertex(placed, first, along)?;
            }
        }
        Ok((read, agrees == sense))
    }

    /// The parameter halfway along the stretch a trimmed curve keeps of
    /// `analytic`, the curve it trims, from its first trim to its second the
    /// way its sense agreement says, and whether it runs up the parameter.
    /// Nothing checks such a stretch afterwards, so the trimmed curve is
    /// malformed where a trim's parameter lands off its point, or where a
    /// conic's stretch is no stretch of one turn.
    pub(super) fn stretch(
        &self,
        curve: &Entity,
        analytic: &Analytic,
    ) -> Result<(f64, bool), Unread> {
        let forward = curve.flag(4)?;
        let allowance = self.allowance(Scale::of(analytic.reach()));
        let mut ends = [0.0; 2];
        for (end, rank) in ends.iter_mut().zip([2, 3]) {
            *end = match self.trim(curve, rank)? {
                (point, Some(parameter)) => {
                    let along = self.along(analytic, parameter)?;
                    let gap = point.map_or(0.0, |point| analytic.at(along).0.distance(point));
                    if gap.is_nan() || gap > allowance {
                        return Err(curve.malformed());
                    }
                    along
                }
                (Some(point), None) => analytic.parameter(point),
                (None, None) => return Err(curve.malformed()),
            };
        }
        let middle =
            (analytic.middle(ends[0], ends[1], forward)).ok_or_else(|| curve.malformed())?;
        Ok((middle, forward))
    }

    /// The line a polyline of two points is, and whether its parameter grows
    /// from the first to the second, each standing on the edge's vertex at
    /// its end. A polyline of more points is several edges' curves, which no
    /// one edge runs along.
    pub(super) fn polyline(
        &self,
        curve: &Entity,
        along: &Bounding,
    ) -> Result<(Curve, bool), Unread> {
        let [from, to] = match curve.references(1)?[..] {
            [from, to] => [self.point(from)?, self.point(to)?],
            [_, _, _, ..] => return Err(curve.unheld()),
            _ => return Err(curve.malformed()),
        };
        self.on_its_vertex(from, true, along)?;
        self.on_its_vertex(to, false, along)?;
        let direction = (to - from)
            .try_normalize()
            .ok_or_else(|| curve.malformed())?;
        let line = Line::through(from, direction);
        Ok((Curve::Line(line), line.direction.dot(direction) > 0.0))
    }

    /// The point and the parameter of the trim at `rank`, as written.
    fn trim(&self, curve: &Entity, rank: usize) -> Result<Trim, Unread> {
        let (mut point, mut parameter) = (None, None);
        for trim in curve.list(rank)? {
            match trim {
                Value::Reference(at) => point = Some(self.point(*at)?),
                Value::Typed(keyword, values) if keyword == "PARAMETER_VALUE" => match values[..] {
                    [Value::Number(written)] => parameter = Some(written),
                    _ => return Err(curve.malformed()),
                },
                _ => return Err(curve.malformed()),
            }
        }
        Ok((point, parameter))
    }

    /// A parameter as written along `analytic`, read as [`Analytic::at`]
    /// takes it.
    fn along(&self, analytic: &Analytic, parameter: f64) -> Result<f64, Unread> {
        Ok(match analytic {
            Analytic::Line { step, .. } => parameter * step,
            Analytic::Conic { .. } => parameter * self.unit(&PLANE_ANGLE)?,
        })
    }

    /// Whether `point`, at the first end of the curve the file runs the edge
    /// along or at its last, stands on the edge's vertex there; the edge is
    /// declined by its number where it does not.
    fn on_its_vertex(&self, point: DVec3, first: bool, along: &Bounding) -> Result<(), Unread> {
        let [start, end] = along.through;
        let vertex = if first == along.same_sense {
            start
        } else {
            end
        };
        let gap = point.distance(vertex);
        if gap.is_nan() || gap > self.allowance(along.scale) {
            return Err(Unread::TrimOffItsVertex { edge: along.edge });
        }
        Ok(())
    }
}
