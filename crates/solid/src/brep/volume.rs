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
mod round;
mod shares;
mod spline;

use std::f64::consts::{PI, TAU};

use glam::DVec3;

use super::conic::On;
use super::curve::Curve;
use super::domain::traced;
use super::surface::{Cylinder, Plane, Surface};
use super::topology::{Body, Coedge, FaceId};
use super::trace::Trace;
use closing::Reading;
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
    integrated(curve, from, to, surface, |point, speed| {
        density(surface, anchor, point, speed)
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

/// A 1-form read along a stretch of a curve on `surface`, by composite
/// Gauss–Legendre over the curve's own parameter, in the panels
/// [`panels_on`] lays: `density` is what it adds per unit of the parameter
/// where the curve passes through a point at a speed.
fn integrated(
    curve: &Curve,
    from: f64,
    to: f64,
    surface: &Surface,
    density: impl Fn(DVec3, DVec3) -> f64,
) -> f64 {
    gauss(panels_on(curve, from, to, surface), |t| {
        density(curve.point(t), curve.derivative(t))
    })
}

/// `∫ f` over `panels`, by the eight-point Gauss–Legendre rule on each.
pub(super) fn gauss(panels: Vec<[f64; 2]>, f: impl Fn(f64) -> f64) -> f64 {
    let mut total = 0.0;
    for [start, end] in panels {
        let (middle, width) = ((start + end) / 2.0, end - start);
        for (node, weight) in GAUSS_LEGENDRE {
            for side in [-1.0, 1.0] {
                total += weight * f(middle + side * node * width / 2.0) * width / 2.0;
            }
        }
    }
    total
}

/// The panels a stretch is integrated over, from `from` to `to`.
///
/// Equal ones in general. The curve two perpendicular cylinders meet along
/// reaches an end of its span at every multiple of π, where one of its roots
/// vanishes, or nearly: a bore a hair from touching a wall leaves a waist
/// there, which the curve turns through within the square root of that hair
/// of its parameter, much narrower than any equal panel. Its stretch is cut
/// at those places, and each piece in panels halving towards both of its
/// ends, down to far below any waist the kernel keeps apart from a touch.
/// An oval a plane cuts a ring along (#624) is cut too where it runs most
/// steeply: leaning a hair past the planes that cut the ring along two
/// circles, it swings about the axis within a sliver of its parameter, and
/// a ring cut so was two hundredths off half its volume. A free-form curve is
/// never asked for here: it is read by its shadow, between its knots
/// (`spline.rs`).
pub(super) fn panels(curve: &Curve, from: f64, to: f64) -> Vec<[f64; 2]> {
    const EQUAL: usize = 64;
    let meet = match curve {
        Curve::Meet(meet) => meet,
        Curve::Line(_) | Curve::Circle(_) | Curve::Conic(_) | Curve::Spline(_) => {
            let width = (to - from) / EQUAL as f64;
            return (0..EQUAL)
                .map(|panel| [panel, panel + 1].map(|end| from + width * end as f64))
                .collect();
        }
    };
    let (low, high) = (from.min(to), from.max(to));
    let mut inner = every(PI, 0.0, low, high);
    inner.extend(
        meet.steep()
            .into_iter()
            .flat_map(|t| every(TAU, t, low, high)),
    );
    inner.sort_by(f64::total_cmp);
    inner.dedup();
    halved(from, to, inner)
}

/// The panels a stretch of `curve` on `surface` is integrated over: on a
/// sphere, a circle of another axis is cut where it comes nearest each
/// pole, and each piece halved towards both of its ends as the curve two
/// walls meet along is (#805). The angle about the axis turns fastest
/// there, by half a turn within as much of the circle's own parameter as the
/// circle passes from the pole, and over equal panels a ball cut at a slant
/// a twentieth of a unit from its pole was two hundred-thousandths off its
/// volume.
fn panels_on(curve: &Curve, from: f64, to: f64, surface: &Surface) -> Vec<[f64; 2]> {
    let (circle, sphere) = match (curve, surface) {
        (Curve::Circle(circle), Surface::Sphere(sphere)) => (circle, sphere),
        (Curve::Line(_) | Curve::Meet(_) | Curve::Conic(_) | Curve::Spline(_), _)
        | (
            _,
            Surface::Plane(_)
            | Surface::Cylinder(_)
            | Surface::Cone(_)
            | Surface::Elliptic(_)
            | Surface::Torus(_)
            | Surface::Spline(_),
        ) => return panels(curve, from, to),
    };
    let (low, high) = (from.min(to), from.max(to));
    let mut inner: Vec<f64> = [-1.0, 1.0]
        .into_iter()
        .flat_map(|side| {
            let pole = sphere.middle() + sphere.axis * (side * sphere.radius) - circle.center;
            let nearest = pole.dot(circle.v).atan2(pole.dot(circle.u));
            every(TAU, nearest, low, high)
        })
        .collect();
    inner.sort_by(f64::total_cmp);
    inner.dedup();
    halved(from, to, inner)
}

/// Every place `at` plus a whole number of `period`s strictly between `low`
/// and `high`, in order.
fn every(period: f64, at: f64, low: f64, high: f64) -> Vec<f64> {
    let first = ((low - at) / period).floor() as i64 + 1;
    (first..)
        .map(|turns| at + period * turns as f64)
        .take_while(|place| *place < high)
        .collect()
}

/// Panels from `from` to `to`, cut at `inner`, in order between them, and
/// halving towards both ends of each piece.
fn halved(from: f64, to: f64, inner: Vec<f64>) -> Vec<[f64; 2]> {
    const HALVINGS: i32 = 40;
    let mut cuts = vec![from];
    cuts.extend(inner);
    cuts.push(to);
    let last = cuts.len() - 1;
    if to < from {
        cuts[1..last].reverse();
    }
    let mut panels = Vec::new();
    for piece in cuts.windows(2) {
        let (start, half) = (piece[0], (piece[1] - piece[0]) / 2.0);
        let mut places: Vec<f64> = (0..=HALVINGS)
            .rev()
            .map(|halving| start + half * 0.5f64.powi(halving))
            .collect();
        places.extend((1..=HALVINGS).map(|halving| piece[1] - half * 0.5f64.powi(halving)));
        places.insert(0, start);
        places.push(piece[1]);
        panels.extend(places.windows(2).map(|pair| [pair[0], pair[1]]));
    }
    panels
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

/// The positive nodes of the eight-point rule on `[-1, 1]`, with their weights.
const GAUSS_LEGENDRE: [(f64, f64); 4] = [
    (0.183_434_642_495_649_8, 0.362_683_783_378_362),
    (0.525_532_409_916_329, 0.313_706_645_877_887_3),
    (0.796_666_477_413_626_7, 0.222_381_034_453_374_5),
    (0.960_289_856_497_536_3, 0.101_228_536_290_376_3),
];

#[cfg(test)]
mod tests;
