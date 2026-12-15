//! The surfaces ISO 10303-42 writes as a curve swept, turned about an axis or
//! raised along a vector, read onto the kernel's own where the sweep is one
//! of them: a line turned into a cylinder, a cone or a plane, a circle into a
//! sphere or a torus; a line raised into a plane, a circle into a cylinder or
//! an elliptic wall, an ellipse into an elliptic wall. Any other sweep is no
//! surface the kernel holds. The sweep's own normal, which the kernel's is
//! held to at a point of the curve, is `(V × (C − A)) × C′` turned about the
//! axis through `A` along `V`, and `C′ × V` raised along `V`. A curve
//! crossing the axis sweeps its surface twice, once each way: the sweep faces
//! the way of the part of the curve its start runs along — the nappe a line's
//! point stands on, the half of a circle its first point opens.

use std::f64::consts::FRAC_PI_2;

use glam::{DVec2, DVec3};

use super::{Entity, Exchange};
use crate::brep::{Cone, Cylinder, EllipticCylinder, Plane, Scale, Sphere, Surface, Torus};
use crate::step::Unread;

/// A curve the reader places points on, to sweep it or to trim it: a line
/// through a point along a direction of unit length, `step` along it for
/// each unit of its parameter, or a circle or an ellipse about its centre, in
/// the plane square to `normal`, its first half-axis along `first`.
pub(super) enum Analytic {
    Line {
        point: DVec3,
        direction: DVec3,
        step: f64,
    },
    Conic {
        center: DVec3,
        normal: DVec3,
        first: DVec3,
        major: f64,
        minor: f64,
    },
}

impl Analytic {
    /// The point of the curve `at` along it, a length on a line and an angle
    /// on a conic, and the way the curve runs there.
    pub(super) fn at(&self, at: f64) -> (DVec3, DVec3) {
        match *self {
            Analytic::Line {
                point, direction, ..
            } => (point + direction * at, direction),
            Analytic::Conic {
                center,
                normal,
                first,
                major,
                minor,
            } => {
                let (sin, cos) = at.sin_cos();
                let second = normal.cross(first);
                (
                    center + first * (major * cos) + second * (minor * sin),
                    second * (minor * cos) - first * (major * sin),
                )
            }
        }
    }

    fn reach(&self) -> f64 {
        match *self {
            Analytic::Line { point, .. } => point.abs().max_element(),
            Analytic::Conic { center, major, .. } => center.abs().max_element() + major,
        }
    }
}

impl Exchange {
    /// The surface a line or a circle turns into about the axis of a
    /// surface of revolution, and whether its normal is the file's: a line
    /// along the axis, a cylinder; one crossing it, a cone, the nappe its
    /// point stands on, or a plane where it crosses square; a circle in a
    /// plane holding the axis, a sphere where its centre stands on the
    /// axis, and a torus where it stands off it.
    pub(super) fn revolved(&self, surface: &Entity) -> Result<(Surface, bool), Unread> {
        let swept = self.swept(surface)?;
        let placement = self.expect(surface.reference(2)?, "AXIS1_PLACEMENT")?;
        let origin = self.point(placement.reference(1)?)?;
        let axis = self.direction(placement.reference(2)?)?;
        let eps = Scale::of(origin.abs().max_element().max(swept.reach())).eps();
        let off = |point: DVec3| (point - origin).reject_from_normalized(axis);
        let (turned, at) = match swept {
            Analytic::Line {
                point, direction, ..
            } => {
                let across = direction.cross(axis);
                let at = if off(point).length() > eps { 0.0 } else { 1.0 };
                if across.length() <= Scale::RELATIVE {
                    let radius = off(point).length();
                    if radius <= eps {
                        return Err(surface.unheld());
                    }
                    (
                        Surface::Cylinder(Cylinder::about(origin, axis, radius)),
                        0.0,
                    )
                } else if (point - origin).dot(across.normalize()).abs() > eps {
                    return Err(surface.unheld());
                } else if direction.dot(axis).abs() <= Scale::RELATIVE {
                    (Surface::Plane(Plane::through(point, axis).0), at)
                } else {
                    let toward = off(point + direction * at).normalize();
                    let corners = [at, at + 1.0].map(|along| {
                        let corner = point + direction * along;
                        DVec2::new((corner - origin).dot(axis), off(corner).dot(toward))
                    });
                    (Surface::Cone(Cone::through(origin, axis, corners)), at)
                }
            }
            Analytic::Conic {
                center,
                normal,
                major,
                minor,
                ..
            } if major == minor => {
                if normal.dot(axis).abs() > Scale::RELATIVE
                    || (center - origin).dot(normal).abs() > eps
                {
                    return Err(surface.unheld());
                }
                let meridian = DVec2::new((center - origin).dot(axis), off(center).length());
                let turned = if meridian.y <= eps {
                    Surface::Sphere(Sphere::through(origin, axis, meridian.x, major))
                } else {
                    let crest = meridian + DVec2::new(0.0, major);
                    Surface::Torus(Torus::through(origin, axis, meridian, major, crest))
                };
                let at = if off(swept.at(0.0).0).length() > eps {
                    0.0
                } else {
                    FRAC_PI_2
                };
                (turned, at)
            }
            Analytic::Conic { .. } => return Err(surface.unheld()),
        };
        let (point, running) = swept.at(at);
        let normal = axis.cross(point - origin).cross(running);
        Ok((turned, agrees(&turned, point, normal)))
    }

    /// The surface a line or a conic is raised into along the vector of a
    /// surface of linear extrusion, and whether its normal is the file's: a
    /// line, a plane; a conic raised square to its plane, a cylinder or an
    /// elliptic wall, and a circle raised at a slant to it, the elliptic wall
    /// it stands on.
    pub(super) fn extruded(&self, surface: &Entity) -> Result<(Surface, bool), Unread> {
        let swept = self.swept(surface)?;
        let vector = self.expect(surface.reference(2)?, "VECTOR")?;
        let along = self.direction(vector.reference(1)?)?;
        let raised = match swept {
            Analytic::Line {
                point, direction, ..
            } => {
                let normal = direction.cross(along);
                if normal.length() <= Scale::RELATIVE {
                    return Err(surface.unheld());
                }
                Surface::Plane(Plane::through(point, normal).0)
            }
            Analytic::Conic {
                center,
                normal,
                first,
                major,
                minor,
            } => {
                let slant = normal.cross(along);
                let rise = normal.dot(along).abs();
                if slant.length() <= Scale::RELATIVE && major == minor {
                    Surface::Cylinder(Cylinder::about(center, normal, major))
                } else if slant.length() <= Scale::RELATIVE {
                    Surface::Elliptic(EllipticCylinder::about(
                        center,
                        normal,
                        first * major,
                        minor,
                    ))
                } else if major == minor && rise > Scale::RELATIVE {
                    let across = slant.normalize() * major;
                    Surface::Elliptic(EllipticCylinder::about(center, along, across, major * rise))
                } else {
                    return Err(surface.unheld());
                }
            }
        };
        let (point, running) = swept.at(0.0);
        Ok((raised, agrees(&raised, point, running.cross(along))))
    }

    /// The curve a swept surface sweeps: a line, a circle or an ellipse. Any
    /// other is no curve the reader sweeps into a surface the kernel holds.
    fn swept(&self, surface: &Entity) -> Result<Analytic, Unread> {
        (self.analytic(surface.reference(1)?)?).ok_or_else(|| surface.unheld())
    }

    /// The line, the circle or the ellipse instance `number` is: none where
    /// it is a curve of another kind, a complex one among them.
    pub(super) fn analytic(&self, number: usize) -> Result<Option<Analytic>, Unread> {
        let curve = match self.entity(number) {
            Err(Unread::Unheld { .. }) => return Ok(None),
            read => read?,
        };
        match curve.keyword {
            "LINE" => {
                let vector = self.expect(curve.reference(2)?, "VECTOR")?;
                Ok(Some(Analytic::Line {
                    point: self.point(curve.reference(1)?)?,
                    direction: self.direction(vector.reference(1)?)?,
                    step: self.length(vector.number(2)?),
                }))
            }
            "CIRCLE" | "ELLIPSE" => {
                let (center, normal, first) = self.axes(curve.reference(1)?)?;
                let major = self.radius(&curve, 2)?;
                let minor = match curve.keyword {
                    "CIRCLE" => major,
                    _ => self.radius(&curve, 3)?,
                };
                Ok(Some(Analytic::Conic {
                    center,
                    normal,
                    first,
                    major,
                    minor,
                }))
            }
            _ => Ok(None),
        }
    }
}

/// Whether the kernel's surface has, at `point`, its own normal the way of
/// `normal`.
fn agrees(surface: &Surface, point: DVec3, normal: DVec3) -> bool {
    surface.normal(surface.parameters(point)).dot(normal) > 0.0
}
