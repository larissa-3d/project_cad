//! A conic edge read onto the kernel's own: the cut of the plane and the wall
//! it runs between, as the kernel cuts it, the component of it through both
//! of the edge's ends — the very curve a boolean of the two would build
//! there. The file's ellipse, hyperbola or parabola says which way it runs.

use super::geometry::Bounding;
use super::{Entity, Exchange};
use crate::brep::{Conic, Curve, Round, Scale, Surface};
use crate::step::Unread;

impl Exchange {
    /// The conic, and whether its parameter grows the way the file's does:
    /// an ellipse turns about its placement's axis, a hyperbola's and a
    /// parabola's parameter grows along the second direction of theirs. One
    /// not between a plane and a cylinder, a cone or an elliptic wall, or
    /// whose cut does not reach both its ends within the kernel's widest
    /// tolerance, is no curve the kernel holds.
    pub(super) fn conic(&self, curve: &Entity, along: &Bounding) -> Result<(Curve, bool), Unread> {
        let Bounding {
            on, through, scale, ..
        } = *along;
        let plane = on.iter().find_map(|surface| match surface {
            Surface::Plane(plane) => Some(*plane),
            _ => None,
        });
        let round = on.iter().find_map(|surface| match surface {
            Surface::Cylinder(cylinder) => Some(Round::Cylinder(*cylinder)),
            Surface::Cone(cone) => Some(Round::Cone(*cone)),
            Surface::Elliptic(wall) => Some(Round::Elliptic(*wall)),
            _ => None,
        });
        let (Some(plane), Some(round)) = (plane, round) else {
            return Err(curve.unheld());
        };
        let off = |conic: &Conic| {
            (through.iter())
                .map(|end| conic.distance(*end))
                .fold(0.0, f64::max)
        };
        let conic = Conic::cut(&plane, &round, scale)
            .into_iter()
            .min_by(|one, other| off(one).total_cmp(&off(other)))
            .filter(|conic| off(conic) <= Scale::HAIR * scale.eps())
            .ok_or_else(|| curve.unheld())?;
        let (center, axis, first) = self.axes(curve.reference(1)?)?;
        let [start, _] = through;
        let way = if curve.keyword == "ELLIPSE" {
            axis.cross(start - center)
        } else {
            axis.cross(first)
        };
        let agrees = conic.derivative(conic.parameter(start)).dot(way) > 0.0;
        Ok((Curve::Conic(conic), agrees))
    }
}
