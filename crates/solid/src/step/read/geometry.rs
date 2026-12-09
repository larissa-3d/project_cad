//! The entities of ISO 10303-42 a solid stands on, read onto the kernel's
//! surfaces and curves in their canonical form, each with whether it runs the
//! way the file's does: a plane's or a cone's normal, a line's or a circle's
//! parameter, may come out the other way round.

use glam::{DVec2, DVec3};

use super::text::Value;
use super::units::PLANE_ANGLE;
use super::{Entity, Exchange};
use crate::brep::{Circle, Cone, Curve, Cylinder, Line, Plane, Surface};
use crate::step::Unread;

impl Exchange {
    /// The surface, and whether its normal is the file's.
    pub(super) fn surface(&self, number: usize) -> Result<(Surface, bool), Unread> {
        let surface = self.entity(number)?;
        match surface.keyword {
            "PLANE" => {
                let (origin, normal) = self.placement(surface.reference(1)?)?;
                let (plane, turned) = Plane::through(origin, normal);
                Ok((Surface::Plane(plane), !turned))
            }
            "CYLINDRICAL_SURFACE" => {
                let (origin, axis) = self.placement(surface.reference(1)?)?;
                let radius = self.radius(&surface, 2)?;
                Ok((
                    Surface::Cylinder(Cylinder::about(origin, axis, radius)),
                    true,
                ))
            }
            "CONICAL_SURFACE" => {
                let (origin, axis) = self.placement(surface.reference(1)?)?;
                let radius = self.length(surface.number(2)?);
                let angle = surface.number(3)? * self.unit(&PLANE_ANGLE)?;
                if !(radius >= 0.0 && angle > 0.0 && angle < std::f64::consts::FRAC_PI_2) {
                    return Err(surface.malformed());
                }
                let (sin, cos) = angle.sin_cos();
                let meridian = [DVec2::new(0.0, radius), DVec2::new(cos, radius + sin)];
                let cone = Cone::through(origin, axis, meridian);
                Ok((Surface::Cone(cone), cone.ruling.x > 0.0))
            }
            _ => Err(surface.unheld()),
        }
    }

    /// The curve, and whether its parameter grows the way the file's does. A
    /// curve on surfaces, a seam's among them, is the curve in space it
    /// carries: the kernel reads its own curve on each surface.
    pub(super) fn curve(&self, number: usize) -> Result<(Curve, bool), Unread> {
        let curve = self.entity(number)?;
        match curve.keyword {
            "SURFACE_CURVE" | "SEAM_CURVE" => self.curve(curve.reference(1)?),
            "LINE" => {
                let origin = self.point(curve.reference(1)?)?;
                let vector = self.expect(curve.reference(2)?, "VECTOR")?;
                let direction = self.direction(vector.reference(1)?)?;
                let line = Line::through(origin, direction);
                Ok((Curve::Line(line), line.direction.dot(direction) > 0.0))
            }
            "CIRCLE" => {
                let (center, axis) = self.placement(curve.reference(1)?)?;
                let circle = Circle::about(center, axis, self.radius(&curve, 2)?);
                Ok((Curve::Circle(circle), circle.axis.dot(axis) > 0.0))
            }
            _ => Err(curve.unheld()),
        }
    }

    pub(super) fn point(&self, number: usize) -> Result<DVec3, Unread> {
        let point = self.expect(number, "CARTESIAN_POINT")?;
        let at = point.triple()?.map(|coordinate| self.length(coordinate));
        Ok(DVec3::from_array(at))
    }

    fn direction(&self, number: usize) -> Result<DVec3, Unread> {
        let direction = self.expect(number, "DIRECTION")?;
        DVec3::from_array(direction.triple()?)
            .try_normalize()
            .ok_or_else(|| direction.malformed())
    }

    /// Where a placement stands, and the way its axis runs: the kernel reads
    /// its angles from a reference of its own.
    fn placement(&self, number: usize) -> Result<(DVec3, DVec3), Unread> {
        let placement = self.expect(number, "AXIS2_PLACEMENT_3D")?;
        let origin = self.point(placement.reference(1)?)?;
        Ok((origin, self.direction(placement.reference(2)?)?))
    }

    fn radius(&self, entity: &Entity, rank: usize) -> Result<f64, Unread> {
        let radius = self.length(entity.number(rank)?);
        if radius > 0.0 {
            Ok(radius)
        } else {
            Err(entity.malformed())
        }
    }
}

impl Entity<'_> {
    /// The three coordinates a point or a direction is given by.
    fn triple(&self) -> Result<[f64; 3], Unread> {
        match self.list(1)? {
            [Value::Number(x), Value::Number(y), Value::Number(z)] => Ok([*x, *y, *z]),
            _ => Err(self.malformed()),
        }
    }
}
