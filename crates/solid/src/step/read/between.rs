//! An edge's curve read as the kernel's own curve of the two surfaces it
//! runs between — their line, circle, meet or conic — as a boolean of the
//! two would build it, never as the file's numbers, which a program fits
//! within its own uncertainty at best: a B-spline standing on two planes is
//! their line. Points of the file's curve say which component the edge
//! follows and which way, once held to both surfaces. An edge between a face
//! and itself, or two faces on one surface, follows a curve the kernel cuts
//! that surface along with a plane: a ruling, a meridian or a parallel. On one
//! plane it may be any curve at all, and needs none: the faces it parts are
//! one once the shell is tidied, and the edge is gone.

use glam::DVec3;

use super::geometry::{Bounding, Followed};
use super::{Entity, Exchange};
use crate::brep::{Curve, Line, Plane, Relation, Scale, Surface, relation};
use crate::step::Unread;

/// How many times the uncertainty a file declares its edges may stray from
/// the surfaces they run between: another program fits a curve more loosely
/// than the distance it declares two points one under.
const LOOSENESS: f64 = 1e3;

impl Exchange {
    /// How far a point the file gives an edge may stand from where the edge
    /// is: its uncertainty, loosened, or the kernel's own where it declares
    /// none.
    pub(super) fn allowance(&self, scale: Scale) -> f64 {
        LOOSENESS * (self.uncertainty()).unwrap_or(Scale::HAIR * scale.eps())
    }

    /// The kernel's curve of the edge's two surfaces through `samples`,
    /// points of the file's curve in the order its parameter runs. An edge
    /// whose ends or samples stand further off either surface than the file's
    /// uncertainty allows is declined by its number; one between surfaces
    /// that meet along no such curve, or along none it follows, is no curve
    /// the kernel holds.
    pub(super) fn between(
        &self,
        curve: &Entity,
        along: &Bounding,
        samples: Vec<DVec3>,
    ) -> Result<Followed, Unread> {
        let &[one, other] = along.on else {
            return Err(curve.unheld());
        };
        let allowed = self.allowance(along.scale);
        let points: Vec<DVec3> = along.through.iter().chain(&samples).copied().collect();
        let off = |point: &DVec3| one.distance(*point).abs().max(other.distance(*point).abs());
        if (points.iter().map(off)).any(|gap| gap.is_nan() || gap > allowed) {
            return Err(Unread::EdgeOffItsFaces { edge: along.edge });
        }
        let candidates = match relation(&one, &other, along.scale) {
            Relation::Same { .. } if matches!(one, Surface::Plane(_)) => {
                return parting(curve, along);
            }
            Relation::Same { .. } => own(&one, &points, along.scale),
            met => curves(met),
        };
        let strays = |candidate: &Curve| {
            (points.iter())
                .map(|point| {
                    let on = candidate.point(candidate.parameter(*point));
                    on.distance(*point)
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
        Ok(Followed {
            curve: found,
            agrees,
            points: samples,
            unless_gone: None,
        })
    }
}

/// What stands in for `curve`, drawn in one plane between two faces lying on
/// it: the line between the edge's two ends, which holds nothing of the curve
/// and is never to be kept. Unheld where the edge ends where it starts, which
/// leaves no line.
fn parting(curve: &Entity, along: &Bounding) -> Result<Followed, Unread> {
    let [start, end] = along.through;
    let way = (end - start)
        .try_normalize()
        .ok_or_else(|| curve.unheld())?;
    let line = Line::through(start, way);
    let forward = line.direction.dot(way) > 0.0;
    Ok(Followed {
        unless_gone: Some(curve.unheld()),
        ..Followed::written(Curve::Line(line), forward == along.same_sense)
    })
}

/// The curves an edge `points` run along may follow on a surface alone — a
/// seam, or the edge between two faces on one surface: those a plane holding
/// the surface's axis cuts it along, a ruling or a meridian, and those a
/// plane square to the axis cuts, a parallel, each plane through the point
/// furthest from the axis. None on a plane, which has no axis, and where
/// [`parting`] answers instead.
fn own(surface: &Surface, points: &[DVec3], scale: Scale) -> Vec<Curve> {
    let (origin, axis) = match surface {
        Surface::Plane(_) => return Vec::new(),
        Surface::Cylinder(cylinder) => (cylinder.origin, cylinder.axis),
        Surface::Cone(cone) => (cone.origin, cone.axis),
        Surface::Elliptic(wall) => (wall.origin, wall.axis),
        Surface::Sphere(sphere) => (sphere.origin, sphere.axis),
        Surface::Torus(torus) => (torus.origin, torus.axis),
    };
    let off = |point: DVec3| (point - origin).reject_from_normalized(axis);
    let Some(&far) = (points.iter())
        .max_by(|one, other| (off(**one).length()).total_cmp(&off(**other).length()))
    else {
        return Vec::new();
    };
    let across = axis.cross(off(far)).try_normalize();
    let planes = [Some(axis), across].into_iter().flatten();
    planes
        .flat_map(|normal| {
            let (plane, _) = Plane::through(far, normal);
            curves(relation(surface, &Surface::Plane(plane), scale))
        })
        .collect()
}

/// Every curve the kernel says two surfaces meet along: a line or two, a
/// circle or several, the components of a meet or of a conic's cut. None
/// where they stand apart, are one, or touch at a point alone.
fn curves(relation: Relation) -> Vec<Curve> {
    match relation {
        Relation::Line(line) | Relation::Tangent(line) | Relation::Ruling { line, .. } => {
            vec![Curve::Line(line)]
        }
        Relation::Lines(lines) | Relation::Rulings { lines, .. } => {
            lines.into_iter().map(Curve::Line).collect()
        }
        Relation::Parallel(rulings) => (rulings.into_iter())
            .map(|ruled| Curve::Line(ruled.line))
            .collect(),
        Relation::Circle(circle) => vec![Curve::Circle(circle)],
        Relation::Rims(rims) => rims
            .into_iter()
            .map(|rim| Curve::Circle(rim.circle))
            .collect(),
        Relation::Meridians { circles, .. } => circles.into_iter().map(Curve::Circle).collect(),
        Relation::Meet(meeting) => meeting.components.into_iter().map(Curve::Meet).collect(),
        Relation::Conic(conics) => conics.into_iter().map(Curve::Conic).collect(),
        Relation::Apart | Relation::Same { .. } | Relation::Apex(_) | Relation::Unsupported => {
            Vec::new()
        }
    }
}
