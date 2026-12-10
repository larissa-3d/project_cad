//! An edge's curve read as the kernel's own curve of the two surfaces it
//! runs between — their line, circle, meet or conic — as a boolean of the
//! two would build it, never as the file's numbers, which a program fits
//! within its own uncertainty at best: a B-spline standing on two planes is
//! their line. Points of the file's curve say which component the edge
//! follows and which way, once held to both surfaces.

use glam::DVec3;

use super::geometry::Bounding;
use super::{Entity, Exchange};
use crate::brep::{Curve, Relation, Scale, relation};
use crate::step::Unread;

/// How many times the uncertainty a file declares its edges may stray from
/// the surfaces they run between: another program fits a curve more loosely
/// than the distance it declares two points one under.
const LOOSENESS: f64 = 1e3;

impl Exchange {
    /// The kernel's curve of the edge's two surfaces through `samples`,
    /// points of the file's curve in the order its parameter runs, and
    /// whether the kernel's parameter grows that way too. An edge whose ends
    /// or samples stand further off either surface than the file's
    /// uncertainty allows is declined by its number; one between surfaces
    /// that meet along no such curve, or along none it follows, is no curve
    /// the kernel holds.
    pub(super) fn between(
        &self,
        curve: &Entity,
        along: &Bounding,
        samples: &[DVec3],
    ) -> Result<(Curve, bool), Unread> {
        let &[one, other] = along.on else {
            return Err(curve.unheld());
        };
        let allowed = LOOSENESS * (self.uncertainty()).unwrap_or(Scale::HAIR * along.scale.eps());
        let points: Vec<DVec3> = along.through.iter().chain(samples).copied().collect();
        let off = |point: &DVec3| one.distance(*point).abs().max(other.distance(*point).abs());
        if (points.iter().map(off)).any(|gap| gap.is_nan() || gap > allowed) {
            return Err(Unread::EdgeOffItsFaces { edge: along.edge });
        }
        let candidates = curves(relation(&one, &other, along.scale));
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
        Ok((found, agrees))
    }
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
