//! A surface written as another moved along its normal, ISO 10303-42's
//! offset surface, read onto the kernel's surface of the same kind: a plane
//! moved, a cylinder, a sphere or a torus made wider or narrower, a cone
//! shifted with its slope kept. An offset of any other surface, of an offset
//! among them, or one that closes a radius down to nothing, is no surface
//! the kernel holds.

use super::geometry::Lying;
use super::{Entity, Exchange};
use crate::brep::{Cone, Cylinder, Plane, Sphere, Surface, Torus};
use crate::step::Unread;

impl Exchange {
    /// The surface an offset surface is, and whether its normal is the
    /// file's: it keeps the normal of the surface it is offset from, and is
    /// moved along it by the distance, a length in the file's unit.
    pub(super) fn offset(
        &self,
        surface: &Entity,
        lying: &Lying,
    ) -> Result<(Surface, bool), Unread> {
        let basis = surface.reference(1)?;
        if matches!(
            self.entity(basis).map(|basis| basis.keyword),
            Ok("OFFSET_SURFACE")
        ) {
            return Err(surface.unheld());
        }
        let (basis, agrees) = match self.surface(basis, lying) {
            Err(Unread::Unheld { .. }) => return Err(surface.unheld()),
            read => read?,
        };
        let distance = self.length(surface.number(2)?);
        let by = if agrees { distance } else { -distance };
        let widened = |radius: f64| {
            let widened = radius + by;
            if widened > 0.0 {
                Ok(widened)
            } else {
                Err(surface.unheld())
            }
        };
        let moved = match basis {
            Surface::Plane(plane) => {
                let (moved, turned) =
                    Plane::through(plane.origin + plane.normal * by, plane.normal);
                return Ok((Surface::Plane(moved), agrees != turned));
            }
            Surface::Cylinder(wall) => Surface::Cylinder(Cylinder::about(
                wall.origin,
                wall.axis,
                widened(wall.radius)?,
            )),
            Surface::Cone(cone) => {
                let foot = cone.foot + cone.ruling.perp() * by;
                Surface::Cone(Cone::through(
                    cone.origin,
                    cone.axis,
                    [foot, foot + cone.ruling],
                ))
            }
            Surface::Sphere(ball) => Surface::Sphere(Sphere::through(
                ball.origin,
                ball.axis,
                ball.center,
                widened(ball.radius)?,
            )),
            Surface::Torus(ring) => Surface::Torus(Torus::through(
                ring.origin,
                ring.axis,
                ring.center,
                widened(ring.radius)?,
                ring.middle(),
            )),
            Surface::Elliptic(_) | Surface::Spline(_) => return Err(surface.unheld()),
        };
        Ok((moved, agrees))
    }
}
