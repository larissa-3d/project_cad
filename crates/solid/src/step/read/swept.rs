//! The surfaces ISO 10303-42 writes as a curve swept, turned about an axis or
//! raised along a vector, read onto the kernel's own where the sweep is one
//! of them: a line turned into a cylinder, a cone or a plane, a circle into a
//! sphere or a torus; a line raised into a plane, a circle into a cylinder or
//! an elliptic wall, an ellipse into an elliptic wall. The curve may be a
//! stretch of one of them, trimmed however many times over. Any other sweep is
//! no surface the kernel holds. The sweep's own normal, which the kernel's is
//! held to at a point of the curve, is `(V × (C − A)) × C′` turned about the
//! axis through `A` along `V`, and `C′ × V` raised along `V`.
//!
//! A curve crossing the axis sweeps the same points twice, once each way.
//! A cone's face lies on the nappe its corners stand on, and faces the way
//! the curve runs there; any other face, or one whose corners all stand at
//! the apex, lies where the middle of the stretch a trimmed curve keeps
//! does, and faces the way the curve runs there. A whole circle about a
//! point of the axis faces out of its ball, as OpenCascade reads it — the
//! reader files are written for — which turns it into the half circle the
//! axis's reverse starts, from 0 to π; and so does a stretch of one that
//! crosses the axis, which sweeps part of the ball twice. A whole circle
//! reaching across the axis, with no corner off it to tell its lobe, lies on
//! the lobe its face faces out of. A whole line square to the axis sweeps
//! its plane twice over with nothing to tell the two apart, and is not read.
//!
//! A point tells a side only past the uncertainty the file declares, and past
//! the kernel's tolerance: nearer, its side is a rounding. A corner is held to
//! it by how far it rises along the axis from a cone's apex, or stands off the
//! axis on any other face, and a stretch's middle by how far it stands off the
//! axis. One whose middle alone would tell, and does not, is not read.

use glam::{DVec2, DVec3};

use super::analytic::{Analytic, Stretch};
use super::geometry::Lying;
use super::{Entity, Exchange};
use crate::brep::{Cone, Cylinder, EllipticCylinder, Plane, Scale, Sphere, Surface, Torus};
use crate::step::Unread;

/// A swept curve, and the stretch a trimmed one keeps of it.
struct Swept {
    curve: Analytic,
    stretch: Option<Stretch>,
}

impl Swept {
    /// The point of the curve `at`, and the way the swept curve runs there.
    fn at(&self, at: f64) -> (DVec3, DVec3) {
        let (point, running) = self.curve.at(at);
        match self.stretch {
            Some(Stretch { forward: false, .. }) => (point, -running),
            _ => (point, running),
        }
    }
}

/// The axis a surface is turned about, the kernel's tolerance there, how far
/// off the axis, or along it from a cone's apex, a point must stand to tell a
/// side of it — past that tolerance and past the uncertainty the file declares
/// — and how far the file lets a point stray, which its trims were read within.
struct Turn {
    origin: DVec3,
    axis: DVec3,
    eps: f64,
    sided: f64,
    allowance: f64,
}

impl Turn {
    /// How far, and which way, `point` stands from the axis.
    fn off(&self, point: DVec3) -> DVec3 {
        (point - self.origin).reject_from_normalized(self.axis)
    }
}

impl Exchange {
    /// The surface a line or a circle turns into about the axis of a
    /// surface of revolution, and whether its normal is the file's: a line
    /// along the axis, a cylinder; one crossing it, a cone, or a plane where
    /// it crosses square; a circle in a plane holding the axis, a sphere
    /// where its centre stands on the axis, and a torus where it stands off
    /// it. The face `lying` on it tells which part of a surface swept twice
    /// it is.
    pub(super) fn revolved(
        &self,
        surface: &Entity,
        lying: &Lying,
    ) -> Result<(Surface, bool), Unread> {
        let swept = self.swept(surface)?;
        let placement = self.expect(surface.reference(2)?, "AXIS1_PLACEMENT")?;
        let origin = self.point(placement.reference(1)?)?;
        let eps = Scale::of(origin.abs().max_element().max(swept.curve.reach())).eps();
        let turn = Turn {
            origin,
            axis: self.direction(placement.reference(2)?)?,
            eps,
            sided: self.uncertainty().unwrap_or(0.0).max(eps),
            allowance: self.allowance(Scale::of(swept.curve.reach())),
        };
        let turned = match swept.curve {
            Analytic::Line {
                point, direction, ..
            } => turned_line(&turn, point, direction, swept.stretch, lying.corners),
            Analytic::Conic {
                center,
                normal,
                major,
                minor,
                ..
            } if major == minor => turned_circle(&turn, &swept, lying, (center, normal, major)),
            Analytic::Conic { .. } => None,
        };
        let (turned, at) = match turned.ok_or_else(|| surface.unheld())? {
            Turned::Agreeing(turned) => return Ok((turned, true)),
            Turned::At(turned, at) => (turned, at),
        };
        let (point, running) = swept.at(at);
        if turn.off(point).length() <= turn.eps {
            return Err(surface.unheld());
        }
        let normal = turn.axis.cross(point - turn.origin).cross(running);
        let agrees = agrees(&turned, point, normal);
        Ok((turned, agrees))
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
        let raised = match swept.curve {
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
        let (point, running) = swept.at(swept.stretch.map_or(0.0, |stretch| stretch.middle));
        let agrees = agrees(&raised, point, running.cross(along));
        Ok((raised, agrees))
    }

    /// The curve a swept surface sweeps — a line, a circle or an ellipse, or
    /// a stretch of one a trimmed curve keeps — and that stretch. Any other
    /// is no curve the reader sweeps into a surface the kernel holds.
    fn swept(&self, surface: &Entity) -> Result<Swept, Unread> {
        let number = surface.reference(1)?;
        if let Ok(trimmed) = self.entity(number)
            && trimmed.keyword == "TRIMMED_CURVE"
        {
            return match self.stretch(&trimmed) {
                Err(Unread::Unheld { entity, .. }) if entity == number => Err(surface.unheld()),
                read => read.map(|(curve, stretch)| Swept {
                    curve,
                    stretch: Some(stretch),
                }),
            };
        }
        let curve = (self.analytic(number)?).ok_or_else(|| surface.unheld())?;
        Ok(Swept {
            curve,
            stretch: None,
        })
    }
}

/// What a curve turns into: a surface and the parameter along the curve its
/// facing is read at, or a surface whose own normal is the file's.
enum Turned {
    At(Surface, f64),
    Agreeing(Surface),
}

/// The cylinder a line along the axis turns into; the cone or the plane one
/// crossing it does: a cone on the nappe the face's corner standing furthest
/// along the axis from the apex is on, which a stretch's middle may not be,
/// and a plane, or a cone of a face with no corner clear of its apex, on the
/// side of the axis its stretch's middle stands. None for a line on the axis,
/// skew to it, or square to it whole, or where that middle is on the axis.
fn turned_line(
    turn: &Turn,
    point: DVec3,
    direction: DVec3,
    stretch: Option<Stretch>,
    corners: &[DVec3],
) -> Option<Turned> {
    let (origin, axis, eps) = (turn.origin, turn.axis, turn.eps);
    let across = direction.cross(axis);
    if across.length() <= Scale::RELATIVE {
        let radius = turn.off(point).length();
        let at = stretch.map_or(0.0, |stretch| stretch.middle);
        return (radius > eps)
            .then(|| Turned::At(Surface::Cylinder(Cylinder::about(origin, axis, radius)), at));
    }
    if (point - origin).dot(across.normalize()).abs() > eps {
        return None;
    }
    let radial = direction.reject_from_normalized(axis);
    let crossing = -turn.off(point).dot(radial) / radial.length_squared();
    let apex = point + direction * crossing;
    let rise = direction.dot(axis);
    let height = |corner: &DVec3| (*corner - apex).dot(axis);
    let furthest = (corners.iter())
        .max_by(|one, other| height(one).abs().total_cmp(&height(other).abs()))
        .filter(|corner| rise.abs() > Scale::RELATIVE && height(corner).abs() > turn.sided);
    let at = match (furthest, stretch) {
        (Some(corner), _) => crossing + height(corner) / rise,
        (None, Some(Stretch { middle, .. }))
            if turn.off(point + direction * middle).length() > turn.sided =>
        {
            middle
        }
        (None, _) => return None,
    };
    let on = point + direction * at;
    let toward = turn.off(on).try_normalize()?;
    if rise.abs() <= Scale::RELATIVE {
        return Some(Turned::At(Surface::Plane(Plane::through(on, axis).0), at));
    }
    let meridian = [on, on + (on - apex)]
        .map(|corner| DVec2::new((corner - origin).dot(axis), turn.off(corner).dot(toward)));
    Some(Turned::At(
        Surface::Cone(Cone::through(origin, axis, meridian)),
        at,
    ))
}

/// The sphere or the torus a circle in a plane holding the axis turns into.
/// A sphere where its centre stands on the axis, read at its stretch's
/// middle where the stretch keeps to one side of the axis, and facing out of
/// its ball otherwise. A circle reaching across the axis sweeps two lobes,
/// the one on its centre's side and the one across: the face lies on the
/// lobe its corner furthest from the axis stands on; with none clear of it,
/// on the one its stretch's middle does, or, a whole circle, on the one the
/// face faces out of. The torus is read at that lobe's crest. None for a
/// circle in any other plane, or where that middle is on the axis.
fn turned_circle(
    turn: &Turn,
    swept: &Swept,
    lying: &Lying,
    (center, normal, radius): (DVec3, DVec3, f64),
) -> Option<Turned> {
    let (origin, axis, eps) = (turn.origin, turn.axis, turn.eps);
    if normal.dot(axis).abs() > Scale::RELATIVE || (center - origin).dot(normal).abs() > eps {
        return None;
    }
    let meridian = DVec2::new((center - origin).dot(axis), turn.off(center).length());
    if meridian.y <= eps {
        let ball = Surface::Sphere(Sphere::through(origin, axis, meridian.x, radius));
        let poles = [axis, -axis].map(|way| swept.curve.parameter(center + way * radius));
        let tolerance = turn.allowance / radius;
        return Some(match swept.stretch {
            Some(stretch) if !poles.iter().any(|&pole| stretch.holds(pole, tolerance)) => {
                Turned::At(ball, stretch.middle)
            }
            _ => Turned::Agreeing(ball),
        });
    }
    let toward = turn.off(center) / meridian.y;
    let mirrored = DVec2::new(meridian.x, -meridian.y);
    let seen =
        |corner: &DVec3| DVec2::new((*corner - origin).dot(axis), turn.off(*corner).length());
    let furthest = (lying.corners.iter())
        .map(seen)
        .max_by(|one, other| one.y.total_cmp(&other.y))
        .filter(|corner| corner.y > turn.sided);
    let across = radius > meridian.y
        && match (furthest, swept.stretch) {
            (Some(corner), _) => {
                let off = |about: DVec2| ((corner - about).length() - radius).abs();
                off(mirrored) < off(meridian)
            }
            (None, Some(stretch)) => {
                let side = turn.off(swept.at(stretch.middle).0).dot(toward);
                if side.abs() <= turn.sided {
                    return None;
                }
                side < 0.0
            }
            (None, None) => {
                let (point, running) = swept.at(swept.curve.parameter(center + toward * radius));
                let swept_out = axis.cross(point - origin).cross(running);
                let facing = if lying.same_sense {
                    swept_out
                } else {
                    -swept_out
                };
                facing.dot(toward) < 0.0
            }
        };
    let (lobe, crest) = if across {
        (mirrored, center - toward * radius)
    } else {
        (meridian, center + toward * radius)
    };
    let top = lobe + DVec2::new(0.0, radius);
    let ring = Surface::Torus(Torus::through(origin, axis, lobe, radius, top));
    Some(Turned::At(ring, swept.curve.parameter(crest)))
}

/// Whether the kernel's surface has, at `point`, its own normal the way of
/// `normal`.
fn agrees(surface: &Surface, point: DVec3, normal: DVec3) -> bool {
    surface.normal(surface.parameters(point)).dot(normal) > 0.0
}
