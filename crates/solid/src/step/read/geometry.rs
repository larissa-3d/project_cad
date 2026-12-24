//! The entities of ISO 10303-42 a solid stands on, read onto the kernel's
//! surfaces and curves in their canonical form, each with whether it runs the
//! way the file's does: a plane's, a cone's or a torus's normal, a line's or
//! a circle's parameter, may come out the other way round.

use glam::{DVec2, DVec3};

use super::fitted::Spline;
use super::text::Value;
use super::units::PLANE_ANGLE;
use super::{Entity, Exchange};
use crate::brep::{Circle, Cone, Curve, Cylinder, Line, Plane, Scale, Sphere, Surface, Torus};
use crate::step::Unread;

/// What an edge's curve is read against: the surfaces of the faces it
/// bounds, its two ends, whether it runs from the first to the second the
/// way its curve does, the scale the kernel cuts a curve of two surfaces at,
/// and the edge's number in the file.
pub(super) struct Bounding<'a> {
    pub on: &'a [Surface],
    pub through: [DVec3; 2],
    pub same_sense: bool,
    pub scale: Scale,
    pub edge: usize,
}

/// The kernel's curve an edge follows, whether its parameter grows the way
/// the file's does, and the points of the file's curve it was found through:
/// none where the file writes the curve itself. Where the kernel's curve only
/// stands in for the file's, on an edge that goes away once the shell is
/// tidied, what the file is declined as if that edge does not go.
pub(super) struct Followed {
    pub curve: Curve,
    pub agrees: bool,
    pub points: Vec<DVec3>,
    pub unless_gone: Option<Unread>,
}

impl Followed {
    pub(super) fn written(curve: Curve, agrees: bool) -> Followed {
        Followed {
            curve,
            agrees,
            points: Vec::new(),
            unless_gone: None,
        }
    }
}

/// What the face lying on a surface tells of it, which a surface swept twice
/// needs to know which part of it the face is on: the points of the face's
/// vertices, and whether it faces the way the file's surface does as its
/// own closed shell writes it, before a void turns it round.
pub(super) struct Lying<'a> {
    pub corners: &'a [DVec3],
    pub same_sense: bool,
}

impl Exchange {
    /// The surface, and whether its normal is the file's.
    pub(super) fn surface(&self, number: usize, lying: &Lying) -> Result<(Surface, bool), Unread> {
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
            "SPHERICAL_SURFACE" => {
                let (center, axis) = self.placement(surface.reference(1)?)?;
                let sphere = Sphere::through(center, axis, 0.0, self.radius(&surface, 2)?);
                Ok((Surface::Sphere(sphere), true))
            }
            "TOROIDAL_SURFACE" | "DEGENERATE_TOROIDAL_SURFACE" => {
                let (center, axis) = self.placement(surface.reference(1)?)?;
                let (major, minor) = (self.radius(&surface, 2)?, self.radius(&surface, 3)?);
                let outer = surface.keyword == "TOROIDAL_SURFACE" || surface.flag(4)?;
                let meridian = DVec2::new(0.0, if outer { major } else { -major });
                // The file holds no seam: the chart is centred on the crest, about
                // which a spindle's own lobe lies, and the kernel closes a ring's
                // face reaching across the cut along it.
                let crest = meridian + DVec2::new(0.0, minor);
                let torus = Torus::through(center, axis, meridian, minor, crest);
                Ok((Surface::Torus(torus), outer))
            }
            "SURFACE_OF_REVOLUTION" => self.revolved(&surface, lying),
            "SURFACE_OF_LINEAR_EXTRUSION" => self.extruded(&surface),
            "OFFSET_SURFACE" => self.offset(&surface, lying),
            _ => Err(surface.unheld()),
        }
    }

    /// The curve of an edge. A curve on surfaces, a seam's among them, is the
    /// curve in space it carries: the kernel reads its own curve on each
    /// surface. One carrying another curve on surfaces is malformed, which is
    /// what keeps a file naming them round in a loop from being followed for
    /// ever. A rational B-spline is read as any B-spline is, its poles
    /// weighed.
    pub(super) fn curve(&self, number: usize, along: &Bounding) -> Result<Followed, Unread> {
        if let Some(spline) = self.rational(number)? {
            return self.fitted(&spline, along);
        }
        let curve = self.entity(number)?;
        match curve.keyword {
            "SURFACE_CURVE" | "SEAM_CURVE" => {
                let carried = curve.reference(1)?;
                if matches!(
                    self.entity(carried).map(|carried| carried.keyword),
                    Ok("SURFACE_CURVE" | "SEAM_CURVE")
                ) {
                    return Err(curve.malformed());
                }
                self.curve(carried, along)
            }
            "LINE" => {
                let origin = self.point(curve.reference(1)?)?;
                let vector = self.expect(curve.reference(2)?, "VECTOR")?;
                let direction = self.direction(vector.reference(1)?)?;
                let line = Line::through(origin, direction);
                let agrees = line.direction.dot(direction) > 0.0;
                Ok(Followed::written(Curve::Line(line), agrees))
            }
            "CIRCLE" => {
                let (center, axis) = self.placement(curve.reference(1)?)?;
                let circle = Circle::about(center, axis, self.radius(&curve, 2)?);
                let agrees = circle.axis.dot(axis) > 0.0;
                Ok(Followed::written(Curve::Circle(circle), agrees))
            }
            "ELLIPSE" | "HYPERBOLA" | "PARABOLA" => self.conic(&curve, along),
            "TRIMMED_CURVE" => self.trimmed(&curve, along),
            "POLYLINE" => self.polyline(&curve, along),
            "B_SPLINE_CURVE_WITH_KNOTS" => self.fitted(&Spline::written(curve)?, along),
            _ => Err(curve.unheld()),
        }
    }

    pub(super) fn point(&self, number: usize) -> Result<DVec3, Unread> {
        let point = self.expect(number, "CARTESIAN_POINT")?;
        let at = point.triple()?.map(|coordinate| self.length(coordinate));
        Ok(self.placed.transform_point3(DVec3::from_array(at)))
    }

    pub(super) fn direction(&self, number: usize) -> Result<DVec3, Unread> {
        let direction = self.expect(number, "DIRECTION")?;
        DVec3::from_array(direction.triple()?)
            .try_normalize()
            .map(|along| self.placed.transform_vector3(along))
            .ok_or_else(|| direction.malformed())
    }

    /// Where a placement stands, and the way its axis runs: the kernel reads
    /// its angles from a reference of its own.
    fn placement(&self, number: usize) -> Result<(DVec3, DVec3), Unread> {
        let placement = self.expect(number, "AXIS2_PLACEMENT_3D")?;
        let origin = self.point(placement.reference(1)?)?;
        Ok((origin, self.direction(placement.reference(2)?)?))
    }

    /// Where a placement stands, its axis, and its reference direction made
    /// square to the axis: where an ellipse's first half-axis lies.
    pub(super) fn axes(&self, number: usize) -> Result<(DVec3, DVec3, DVec3), Unread> {
        let (origin, axis) = self.placement(number)?;
        let placement = self.expect(number, "AXIS2_PLACEMENT_3D")?;
        let reference = self.direction(placement.reference(3)?)?;
        let across = (reference - axis * axis.dot(reference))
            .try_normalize()
            .ok_or_else(|| placement.malformed())?;
        Ok((origin, axis, across))
    }

    pub(super) fn radius(&self, entity: &Entity, rank: usize) -> Result<f64, Unread> {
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
