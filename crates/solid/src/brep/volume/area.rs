//! The area of a face (#1197), read as its flux is: by Green's theorem,
//! along its loops and the floors closing them, of a 1-form whose derivative
//! is the area element in its surface's parameters, never off the triangles
//! it is drawn with. A plane's is `½(s dt − t ds)`; a cylinder's `−h r dθ`; a
//! cone's `−Q(l) dθ`, `Q` the integral of `ρ` from the anchor `cone.rs`
//! reads; a sphere's or a torus's `−A(φ) dθ`, read in `round.rs`; an
//! elliptic wall's `−h s(θ) dθ`, `s` the speed of its section, an elliptic
//! integral off a ruling, which is left to the quadrature. Each is defined
//! all the way round, so a band with no seam needs none.

use glam::{DVec2, DVec3};

use super::round::Meridian;
use super::{Integrand, cone, integrated, swept};
use crate::brep::curve::Curve;
use crate::brep::surface::Surface;
use crate::brep::topology::{Body, FaceId};
use crate::brep::trace::Trace;

impl Body {
    /// The area of a face: what its loops read, turned round on a flipped
    /// face, whose loops run clockwise in its surface's parameters.
    pub fn area(&self, face: FaceId) -> f64 {
        let area: f64 = self.integrals(face, Integrand::Area).sum();
        if self.face(face).flipped { -area } else { area }
    }
}

/// What a trace adds to the area in closed form: along a plane's lines and
/// circles, and along a ruling or a level circle of a cylinder, a cone, a
/// sphere or a torus; along a ruling of an elliptic wall, nothing.
pub(super) fn closed(surface: &Surface, anchor: f64, trace: Trace) -> Option<f64> {
    match (surface, trace) {
        (Surface::Plane(_), trace) => swept(&trace),
        (Surface::Cylinder(cylinder), Trace::Segment { from, to }) => {
            level(from, to, |h| h * cylinder.radius)
        }
        (Surface::Cone(wall), Trace::Segment { from, to }) => {
            level(from, to, |l| cone::swept(wall, anchor, l))
        }
        (Surface::Elliptic(_), Trace::Segment { from, to }) => (from.x == to.x).then_some(0.0),
        (Surface::Sphere(_) | Surface::Torus(_), Trace::Segment { from, to }) => {
            Meridian::of(surface)?
                .integrating(Integrand::Area)
                .straight(anchor, from, to)
        }
        _ => None,
    }
}

/// What a straight trace in `(θ, v)` adds to the 1-form `−F(v) dθ`, its
/// `primitive`: nothing along a ruling, `−F(v)` times the turn along a level
/// circle, and none for anything else.
fn level(from: DVec2, to: DVec2, primitive: impl Fn(f64) -> f64) -> Option<f64> {
    if from.x == to.x {
        return Some(0.0);
    }
    (from.y == to.y).then(|| -primitive(from.y) * (to.x - from.x))
}

/// What a stretch of any curve adds to the area, by the quadrature the flux
/// is read by.
pub(super) fn along(curve: &Curve, from: f64, to: f64, surface: &Surface, anchor: f64) -> f64 {
    integrated(curve, from, to, surface, |point, speed| {
        density(surface, anchor, point, speed)
    })
}

/// The 1-form read along a curve passing through `point` at `speed`.
pub(super) fn density(surface: &Surface, anchor: f64, point: DVec3, speed: DVec3) -> f64 {
    match surface {
        Surface::Plane(plane) => {
            let pace = DVec2::new(speed.dot(plane.u), speed.dot(plane.v));
            plane.parameters(point).perp_dot(pace) / 2.0
        }
        Surface::Cylinder(cylinder) => {
            let height = cylinder.parameters(point).y;
            -height * cylinder.radius * turning(cylinder.origin, cylinder.axis, point, speed)
        }
        Surface::Cone(wall) => {
            let l = wall.parameters(point).y;
            -cone::swept(wall, anchor, l) * turning(wall.origin, wall.axis, point, speed)
        }
        Surface::Elliptic(wall) => {
            let from = point - wall.origin;
            let (major, minor) = (wall.major, wall.minor);
            let [x, y] = [from.dot(wall.u) / major, from.dot(wall.v) / minor];
            let [run_x, run_y] = [speed.dot(wall.u) / major, speed.dot(wall.v) / minor];
            let at = wall.parameters(point);
            -at.y * wall.speed(at.x) * (x * run_y - y * run_x) / (x * x + y * y)
        }
        Surface::Sphere(_) | Surface::Torus(_) => Meridian::of(surface).map_or(0.0, |round| {
            round
                .integrating(Integrand::Area)
                .density(anchor, point, speed)
        }),
    }
}

/// How fast the angle about the axis through `origin` along `axis` turns,
/// for a curve passing through `point` at `speed`: nought on the axis.
fn turning(origin: DVec3, axis: DVec3, point: DVec3, speed: DVec3) -> f64 {
    let from = point - origin;
    let radial = from - axis * from.dot(axis);
    let squared = radial.length_squared();
    if squared == 0.0 {
        return 0.0;
    }
    speed.dot(axis.cross(radial)) / squared
}
