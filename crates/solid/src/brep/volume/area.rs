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

    /// The first face whose loops run the wrong way round it: its area reads
    /// negative, by more than a face that is right ever does. The loops of one
    /// pass within the body's tolerance, slack included, of corners that bound
    /// an area, and take off it no more than that all along the rim; far from
    /// the origin `rounding` takes more. A face of a sphere or of a ring
    /// reads the part of its surface left of its loops, never negative, and is
    /// never found, nor is one whose area is no number ([`Body::untold`]).
    pub(crate) fn turned_over(&self) -> Option<FaceId> {
        self.face_ids().find(|&face| {
            let area = self.area(face);
            let rounding = self.rounding(face);
            area < -rounding
                && (self.perimeter(&[face]))
                    .is_some_and(|rim| area < -rounding - self.scale.eps() * rim)
        })
    }

    /// Whether a figure of the body cannot be told: one no closed form gives, and
    /// whose quadrature did not settle.
    pub(crate) fn untold(&self) -> bool {
        self.volume().is_nan() || self.face_ids().any(|face| self.area(face).is_nan())
    }

    /// What rounding may take off the area of a face, its places read off by no
    /// more than `told`. It is no bound on what is read far from the origin: a
    /// wall's loop that slips there by a large part of a turn reads off by far
    /// more.
    ///
    /// A wall counts each angle turned for the height it is turned at times the
    /// speed of its section, and that height, counted from the point of the axis
    /// nearest the origin or from beside the face, is no more than the reach. On a
    /// round wall an angle is off by what its place is over the radius and counts
    /// for the radius: the radius cancels, however small. On an elliptic one it is
    /// off by as much as that over the small half axis, and counts for as much as
    /// the great one: their ratio stays. The speed, read at that angle, is off by
    /// no more.
    ///
    /// No other surface has such a ratio. A cone's `Q` over the radius there
    /// would be one, did it count from as far as the origin; anchored on the
    /// face, it is no more than the face's own length and radii give, and what
    /// it is off by falls short of the area by as much as a rounding does of the
    /// arc turned. A plane so far away is read from a place of its own.
    fn rounding(&self, face: FaceId) -> f64 {
        let stretched = match self.surface(self.face(face).surface) {
            Surface::Elliptic(wall) => wall.major / wall.minor,
            Surface::Plane(_)
            | Surface::Cylinder(_)
            | Surface::Cone(_)
            | Surface::Sphere(_)
            | Surface::Torus(_)
            | Surface::Spline(_) => 1.0,
        };
        self.told() * self.scale.reach() * stretched
    }
}

/// What a trace adds to the area in closed form: along a plane's lines and
/// circles, and along a ruling or a level circle of a cylinder, a cone, a
/// sphere or a torus; along a ruling of an elliptic wall, nothing.
pub(super) fn closed(surface: &Surface, anchor: f64, trace: &Trace) -> Option<f64> {
    match (surface, trace) {
        (Surface::Plane(_), trace) => swept(trace),
        (Surface::Cylinder(cylinder), &Trace::Segment { from, to }) => {
            level(from, to, |h| h * cylinder.radius)
        }
        (Surface::Cone(wall), &Trace::Segment { from, to }) => {
            level(from, to, |l| cone::swept(wall, anchor, l))
        }
        (Surface::Elliptic(_), &Trace::Segment { from, to }) => (from.x == to.x).then_some(0.0),
        (Surface::Sphere(_) | Surface::Torus(_), &Trace::Segment { from, to }) => {
            Meridian::of(surface)?
                .integrating(Integrand::Area)
                .straight(anchor, from, to)
        }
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
    integrated(curve, from, to, Some(surface), |t| {
        density(surface, anchor, curve.point(t), curve.derivative(t))
    })
}

/// The 1-form read along a curve passing through `point` at `speed`.
pub(super) fn density(surface: &Surface, anchor: f64, point: DVec3, speed: DVec3) -> f64 {
    match surface {
        // Read by its parameters (`spline.rs`), never by a place.
        Surface::Spline(_) => f64::NAN,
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
