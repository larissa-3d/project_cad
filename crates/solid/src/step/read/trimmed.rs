//! An edge's curve written trimmed — the curve it trims, run its way or
//! against it, between two trims, each a point, a parameter along that curve,
//! or both — or written as a polyline of points in line, which is a line. Each
//! trim the reader can place, and each end of a polyline, stands on the
//! edge's vertex at its end, as near as the edge's points stand to its faces:
//! a parameter is placed along a line as that many times its vector's
//! length, in the file's unit, and round a circle or an ellipse as an angle
//! in the file's unit of plane angle; along any other curve it is not placed.
//!
//! The curve trimmed may be a trimmed curve itself. It is unwound down to the
//! first curve that is none: a parameter `s` along a trimmed curve stands at
//! `t + s` along the curve it trims, `t` its first trim there, or at `t − s`
//! where it runs against it. A trim given as a point stands on them all. A
//! first trim broken in itself is declined whether or not a parameter is
//! counted from it; one whose own parameter lands off its point, only where
//! one is.
//!
//! ISO 10303-42 is also read as counting that parameter along the curve
//! underneath. The trims of an edge's curve are only checked against its
//! vertices, the curve underneath being one either way: they stand where both
//! land on them counted from the first trims, or both along the curve
//! underneath, no first trim then being counted from. Nothing on a swept
//! surface says which was meant, so the outermost trims of a trimmed curve of
//! a trimmed curve must carry points there, and a parameter beside one is
//! counted from the first trims.
//!
//! A polyline's points are the file's own, not fitted: they are held in line
//! within the uncertainty the file declares, or the kernel's own tolerance
//! where that is the larger.

use glam::DVec3;

use super::analytic::{Analytic, Stretch};
use super::geometry::{Bounding, Followed};
use super::text::Value;
use super::units::PLANE_ANGLE;
use super::{Entity, Exchange};
use crate::brep::{Curve, Line, Scale};
use crate::step::Unread;

/// A trim as the file gives it: a point, a parameter as written, or both.
type Trim = (Option<DVec3>, Option<f64>);

/// Where along the curve underneath a trim stands, or why nothing is counted
/// from there: a decline only of what counts from it.
type Start = Result<f64, Unread>;

/// How many trimmed curves deep a trimmed curve is unwound: far past what a
/// program nests, and what keeps one trimming itself round in a loop from
/// being followed for ever.
const DEEPEST: usize = 16;

/// What a trimmed curve trims, unwound of every trimmed curve among it: the
/// number of the curve underneath, that curve where the reader places points
/// on it, and how what is trimmed runs along it — where on it its own
/// parameter is nought, or why nothing is counted from there, and whether
/// that parameter grows the way of the curve's.
struct Unwound {
    basis: usize,
    analytic: Option<Analytic>,
    starts: Start,
    forward: bool,
}

impl Exchange {
    /// The kernel's curve of the curve a trimmed curve trims, and whether its
    /// parameter grows the way the trimmed curve runs, from its first trim
    /// to its second.
    pub(super) fn trimmed(&self, curve: &Entity, along: &Bounding) -> Result<Followed, Unread> {
        let unwound = self.unwound(curve)?;
        let sense = curve.flag(4)? == unwound.forward;
        let on_basis = Bounding {
            same_sense: along.same_sense == sense,
            ..*along
        };
        let read = self.curve(unwound.basis, &on_basis)?;
        let land = |reached: &dyn Fn(f64) -> Result<f64, Unread>| {
            for (rank, first) in [(2, true), (3, false)] {
                let (point, parameter) = self.trim(curve, rank)?;
                if let Some(point) = point {
                    self.on_its_vertex(point, first, along)?;
                }
                if let (Some(analytic), Some(parameter)) = (&unwound.analytic, parameter) {
                    let at = reached(self.along(analytic, parameter)?)?;
                    self.on_its_vertex(analytic.at(at).0, first, along)?;
                }
            }
            Ok(())
        };
        land(&|at| unwound.reached(at)).or_else(|_| land(&Ok))?;
        Ok(Followed {
            agrees: read.agrees == sense,
            ..read
        })
    }

    /// The line, the circle or the ellipse a trimmed curve comes down to, and
    /// the stretch it keeps of it, from its first trim to its second the way
    /// it runs. Unheld where it comes down to another curve, or where it trims
    /// a trimmed curve by a parameter alone, which may be counted two ways.
    /// Nothing checks such a stretch afterwards, so the trimmed curve is
    /// malformed where a trim's parameter lands off its point, or where a
    /// conic's stretch is no stretch of one turn.
    pub(super) fn stretch(&self, curve: &Entity) -> Result<(Analytic, Stretch), Unread> {
        if (self.entity(curve.reference(1)?)).is_ok_and(|basis| basis.keyword == "TRIMMED_CURVE") {
            for rank in [2, 3] {
                if let (None, Some(_)) = self.trim(curve, rank)? {
                    return Err(curve.unheld());
                }
            }
        }
        let unwound = self.unwound(curve)?;
        let from = self.placed(curve, 2, &unwound)??;
        let to = self.placed(curve, 3, &unwound)??;
        let forward = curve.flag(4)? == unwound.forward;
        let analytic = unwound.analytic.ok_or_else(|| curve.unheld())?;
        let stretch = (analytic.stretch(from, to, forward)).ok_or_else(|| curve.malformed())?;
        Ok((analytic, stretch))
    }

    /// The line a polyline of points in line is, and whether its parameter
    /// grows from the first to the last, each of those standing on the edge's
    /// vertex at its end. One bent, or turning back on itself, by more than
    /// the file's uncertainty and the kernel's tolerance is several edges'
    /// curves, which no one edge runs along.
    pub(super) fn polyline(&self, curve: &Entity, along: &Bounding) -> Result<Followed, Unread> {
        let points = (curve.references(1)?.into_iter())
            .map(|point| self.point(point))
            .collect::<Result<Vec<_>, _>>()?;
        let [from, between @ .., to] = &points[..] else {
            return Err(curve.malformed());
        };
        self.on_its_vertex(*from, true, along)?;
        self.on_its_vertex(*to, false, along)?;
        let Some(direction) = (*to - *from).try_normalize() else {
            return Err(if between.is_empty() {
                curve.malformed()
            } else {
                curve.unheld()
            });
        };
        let allowed = (self.uncertainty().unwrap_or(0.0)).max(along.scale.eps());
        let mut reached = 0.0;
        for point in &points[1..] {
            let past = *point - *from;
            let ahead = past.dot(direction);
            let in_line = past.distance(direction * ahead) <= allowed && ahead >= reached - allowed;
            if !in_line {
                return Err(curve.unheld());
            }
            reached = ahead.max(reached);
        }
        let line = Line::through(*from, direction);
        let agrees = line.direction.dot(direction) > 0.0;
        Ok(Followed::written(Curve::Line(line), agrees))
    }

    /// What `curve`, a trimmed curve, trims. One nested deeper than is
    /// followed, or coming down to a curve on surfaces, which may carry a
    /// trimmed curve in turn, is not taken.
    fn unwound(&self, curve: &Entity) -> Result<Unwound, Unread> {
        let mut basis = curve.reference(1)?;
        let mut between = Vec::new();
        while let Ok(trimmed) = self.entity(basis)
            && trimmed.keyword == "TRIMMED_CURVE"
            && between.len() < DEEPEST
        {
            basis = trimmed.reference(1)?;
            between.push(trimmed);
        }
        if matches!(
            self.entity(basis).map(|basis| basis.keyword),
            Ok("TRIMMED_CURVE" | "SURFACE_CURVE" | "SEAM_CURVE")
        ) {
            return Err(curve.unheld());
        }
        let mut unwound = Unwound {
            basis,
            analytic: self.analytic(basis)?,
            starts: Ok(0.0),
            forward: true,
        };
        for trimmed in between.iter().rev() {
            unwound.starts = self.placed(trimmed, 2, &unwound)?;
            unwound.forward = trimmed.flag(4)? == unwound.forward;
        }
        Ok(unwound)
    }

    /// Where the trim at `rank` of `curve`, which has to be one, stands along
    /// the curve under what it trims, or why it stands nowhere on it for what
    /// is counted from there: the reader places nothing on that curve, or the
    /// trim's parameter, or one it is counted from, lands off its point.
    fn placed(&self, curve: &Entity, rank: usize, on: &Unwound) -> Result<Start, Unread> {
        Ok(match (self.trim(curve, rank)?, &on.analytic) {
            ((None, None), _) => return Err(curve.malformed()),
            (_, None) => Err(curve.unheld()),
            ((Some(point), None), Some(analytic)) => Ok(analytic.parameter(point)),
            ((point, Some(parameter)), Some(analytic)) => {
                let along = self.along(analytic, parameter)?;
                on.reached(along).and_then(|at| {
                    let gap = point.map_or(0.0, |point| analytic.at(at).0.distance(point));
                    if gap.is_nan() || gap > self.allowance(Scale::of(analytic.reach())) {
                        return Err(curve.malformed());
                    }
                    Ok(at)
                })
            }
        })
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

impl Unwound {
    /// Where along the curve underneath `along`, a length or an angle along
    /// what is trimmed, stands.
    fn reached(&self, along: f64) -> Result<f64, Unread> {
        let starts = self.starts.clone()?;
        Ok(if self.forward {
            starts + along
        } else {
            starts - along
        })
    }
}
