//! The matter a body encloses, from its exact faces: by the divergence
//! theorem, a third of the flux of the position out through its boundary.
//!
//! Each face's flux is turned by Green's theorem into an integral over its
//! loops, which keep the face on their left seen from outside: that is
//! anticlockwise in the surface's parameters when the face is not flipped,
//! so a flipped face gives its flux the right sign by itself.
//!
//! A face's area is read along the same loops, anchors and floors, of the
//! 1-form `area.rs` gives the area element.
//!
//! Both theorems hold for a closed boundary, and an edge ends on its
//! vertices and lies on its faces within the tolerance only: `closing.rs`
//! adds what is left open.

mod area;
mod closing;
mod cone;
mod elliptic;
mod plane;
mod quadrature;
mod round;
mod shares;
mod spline;

use glam::DVec3;

use super::conic::On;
use super::curve::Curve;
use super::domain::traced;
use super::surface::{Cylinder, Plane, Surface};
use super::topology::{Body, Coedge, FaceId};
use super::trace::Trace;
use closing::Reading;
pub(super) use quadrature::{GAUSS_LEGENDRE, gauss, integrated};
#[cfg(test)]
use quadrature::{panels, panels_on};
use round::Meridian;

/// What a face's loops are integrated for: the flux of the position out
/// through it, or its area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Integrand {
    Flux,
    Area,
}

impl Integrand {
    /// The 1-form along a curve passing through `point` at `speed`.
    fn density(self, surface: &Surface, anchor: f64, point: DVec3, speed: DVec3) -> f64 {
        match self {
            Integrand::Flux => density(surface, anchor, point, speed),
            Integrand::Area => area::density(surface, anchor, point, speed),
        }
    }
}

impl Body {
    pub fn volume(&self) -> f64 {
        let flux: f64 = self.face_ids().flat_map(|face| self.fluxes(face)).sum();
        // The sum of no float is -0.0, which adding 0.0 turns to 0.0.
        (flux + 0.0) / 3.0
    }

    fn fluxes(&self, face: FaceId) -> impl Iterator<Item = f64> + '_ {
        self.integrals(face, Integrand::Flux)
    }

    /// What each use of an edge adds to the integral over a face, a face of
    /// a cone anchored where `cone.rs` says, a face of a sphere or a torus
    /// where `round.rs` says, a plane read from where `plane.rs` says, with
    /// the stretches of its floors after them.
    fn integrals(&self, face: FaceId, integrand: Integrand) -> impl Iterator<Item = f64> + '_ {
        let surface = self.read_on(face);
        let anchor = match &surface {
            Surface::Cone(cone) => self.anchor(face, cone, integrand),
            Surface::Sphere(_) | Surface::Torus(_) => self.round_anchor(face, &surface),
            Surface::Plane(_)
            | Surface::Cylinder(_)
            | Surface::Elliptic(_)
            | Surface::Spline(_) => 0.0,
        };
        let floors = Meridian::of(&surface)
            .map(|round| self.round_floors(face, &surface, &round.integrating(integrand), anchor))
            .unwrap_or_default();
        self.face(face)
            .loops
            .iter()
            .flatten()
            .map(move |coedge| self.integral_along(&surface, anchor, *coedge, integrand))
            .chain(floors)
    }

    /// What one use of an edge adds to the integral over its face: in
    /// closed form where `closed` or `area.rs` has one, by quadrature along
    /// the curve for any other where the edge lies on the face, and what
    /// `closing.rs` closes the boundary by. No number where an edge is not read
    /// on a free form: what a face weighs without it is not what it weighs.
    fn integral_along(
        &self,
        surface: &Surface,
        anchor: f64,
        coedge: Coedge,
        integrand: Integrand,
    ) -> f64 {
        let edge = self.edge(coedge.edge);
        let curve = self.curve(edge.curve);
        let trace = traced(curve, surface, edge.from, edge.to, self.scale.eps()).ok();
        let free = matches!(surface, Surface::Spline(_)) || matches!(curve, Curve::Spline(_));
        if free && trace.is_none() {
            return f64::NAN;
        }
        let known = trace.as_ref().and_then(|trace| match integrand {
            Integrand::Flux => closed(surface, anchor, trace),
            Integrand::Area => area::closed(surface, anchor, trace),
        });
        let reading = Reading {
            surface,
            anchor,
            integrand,
            curve,
            from: edge.from,
            to: edge.to,
            trace,
            closed: known.is_some(),
        };
        let fits = reading.fits(self.told());
        let integral = if let Some(cast) = reading.cast() {
            reading.under(cast)
        } else if fits {
            known.unwrap_or_else(|| match integrand {
                Integrand::Flux => along(curve, edge.from, edge.to, surface, anchor),
                Integrand::Area => area::along(curve, edge.from, edge.to, surface, anchor),
            })
        } else {
            known.unwrap_or(0.0) + reading.standing_off()
        };
        let integral = integral + self.closing(edge, &reading, fits);
        if coedge.forward { integral } else { -integral }
    }
}

/// What a trace adds to the flux in closed form: for the lines and circles
/// a plane, a cylinder or a cone carries and for the rulings and conics of
/// an elliptic wall.
fn closed(surface: &Surface, anchor: f64, trace: &Trace) -> Option<f64> {
    match (surface, trace) {
        (Surface::Plane(plane), trace) => swept(trace).map(|area| plane.offset() * area),
        (Surface::Cylinder(cylinder), &Trace::Segment { from, to }) => {
            wall(cylinder, from.x, to.x, from.y, to.y)
        }
        (Surface::Cone(cone), &Trace::Segment { from, to }) => {
            cone::straight(cone, anchor, from, to)
        }
        (Surface::Elliptic(wall), &Trace::Segment { from, to }) => {
            elliptic::straight(wall, from, to)
        }
        (Surface::Sphere(_) | Surface::Torus(_), &Trace::Segment { from, to }) => {
            Meridian::of(surface).and_then(|round| round.straight(anchor, from, to))
        }
        (
            Surface::Elliptic(wall),
            Trace::Conic {
                conic,
                on: On::Wall,
                from,
                to,
            },
        ) => Some(elliptic::graph(wall, conic, *from, *to)),
        (Surface::Spline(_), _)
        | (
            _,
            Trace::Round { .. }
            | Trace::Tilted { .. }
            | Trace::Graph { .. }
            | Trace::Conic { .. }
            | Trace::Cast(_),
        ) => None,
    }
}

/// `½∫(s dt − t ds)` along a trace in a plane's parameters: the area Green's
/// theorem gives a plane face, whose flux is that area times the plane's
/// offset since the position's component along the normal is the offset
/// everywhere on it.
fn swept(trace: &Trace) -> Option<f64> {
    match *trace {
        Trace::Segment { from, to } => Some(from.perp_dot(to) / 2.0),
        Trace::Round {
            center,
            radius,
            start,
            sweep,
        } => {
            let (end_sin, end_cos) = (start + sweep).sin_cos();
            let (start_sin, start_cos) = start.sin_cos();
            let moment = center.x * (end_sin - start_sin) - center.y * (end_cos - start_cos);
            Some((radius * radius * sweep + radius * moment) / 2.0)
        }
        Trace::Graph { .. } | Trace::Conic { .. } | Trace::Tilted { .. } | Trace::Cast(_) => None,
    }
}

/// `−∫ h (r² + r o·ρ(θ)) dθ` along a straight trace in a cylinder's `(θ, h)`:
/// on the cylinder the position's component along the radial direction
/// `ρ(θ)` is `r + o·ρ(θ)` and the area element `r dθ dh`, and the 1-form
/// whose derivative that is, `−h (r² + r o·ρ) dθ`, is defined all the way
/// round, so a band with no seam needs none. A ruling adds nothing; a level
/// circle has a closed form; anything else is left to the quadrature.
fn wall(cylinder: &Cylinder, from: f64, to: f64, low: f64, high: f64) -> Option<f64> {
    if from == to {
        return Some(0.0);
    }
    if low != high {
        return None;
    }
    let radius = cylinder.radius;
    let (along_u, along_v) = (
        cylinder.origin.dot(cylinder.u),
        cylinder.origin.dot(cylinder.v),
    );
    let (to_sin, to_cos) = to.sin_cos();
    let (from_sin, from_cos) = from.sin_cos();
    let moment = along_u * (to_sin - from_sin) - along_v * (to_cos - from_cos);
    Some(-low * (radius * radius * (to - from) + radius * moment))
}

/// The flux a stretch of any curve adds on any surface, by composite
/// Gauss–Legendre over the curve's own parameter: on a cone, from its
/// 1-form anchored at the length `anchor` along the ruling.
fn along(curve: &Curve, from: f64, to: f64, surface: &Surface, anchor: f64) -> f64 {
    integrated(curve, from, to, Some(surface), |t| {
        density(surface, anchor, curve.point(t), curve.derivative(t))
    })
}

/// The flux's 1-form along a curve passing through `point` at `speed`.
fn density(surface: &Surface, anchor: f64, point: DVec3, speed: DVec3) -> f64 {
    match surface {
        // Read by its parameters (`spline.rs`), never by a place.
        Surface::Spline(_) => f64::NAN,
        Surface::Plane(plane) => planar(plane, point, speed),
        Surface::Cylinder(cylinder) => radial(cylinder, point, speed),
        Surface::Cone(cone) => cone::conical(cone, anchor, point, speed),
        Surface::Elliptic(wall) => elliptic::density(wall, point, speed),
        Surface::Sphere(_) | Surface::Torus(_) => {
            Meridian::of(surface).map_or(0.0, |round| round.density(anchor, point, speed))
        }
    }
}

fn planar(plane: &Plane, point: DVec3, speed: DVec3) -> f64 {
    let at = plane.parameters(point);
    let pace = glam::DVec2::new(speed.dot(plane.u), speed.dot(plane.v));
    plane.offset() * at.perp_dot(pace) / 2.0
}

fn radial(cylinder: &Cylinder, point: DVec3, speed: DVec3) -> f64 {
    let from = point - cylinder.origin;
    let height = from.dot(cylinder.axis);
    let outward = (from - cylinder.axis * height).normalize();
    let turning = speed.dot(cylinder.axis.cross(outward));
    -height * (cylinder.radius + cylinder.origin.dot(outward)) * turning
}

#[cfg(test)]
mod tests;
