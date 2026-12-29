//! The flux of the position through a face of a sphere or a torus (#576).
//!
//! On the surface the position's component along the normal is `h sin φ +
//! ρ cos φ + o(θ) cos φ`, with `o(θ)` the origin's component along the
//! radial direction, and the area element `r ρ(φ) dθ dφ`: the 1-form whose
//! derivative that is, `−[P(φ) + o(θ)·Q(φ)] dθ`, is defined all the way
//! round, so a band with no seam needs none. A meridian adds nothing; a
//! latitude circle has a closed form; anything else is left to the
//! quadrature.
//!
//! `P` and `Q` vanish at the angle `anchor`: a pole the face reaches or
//! holds, so that the stretch of that pole no edge runs along adds nothing,
//! as it must; where it reaches none, an edge's start does. A face reaching
//! the other pole too is closed along it by the floor the domain lays, which
//! is read as a latitude circle.
//!
//! They are read from the anchor, never from the angle nought (#1316). On a
//! shallow cap of a sphere of radius `R` the terms of `P` written about
//! nought are of the order of `R³`, which cancel down to the cap's own
//! measure: what a double keeps of them is more than the kernel promises
//! anywhere else, and the cap is a small, thin part. With `t` the angle turned
//! from the anchor, `S = sin t` and `V = 1 − cos t`, the distance to the axis
//! and the position along the normal are sums of `1`, `S` and `V` whose
//! coefficients are lengths of the anchor's own place, so that `P` and `Q` are
//! sums of the integrals of the products of `1`, `S` and `V` over `[0, t]`.
//! Each has a closed form that holds its digits, but three: `∫V`, `∫S²` and
//! `∫V²` are a difference of nearly equal numbers at a small `t`, and are read
//! there by their series.

use std::f64::consts::TAU;

use glam::{DVec2, DVec3};

use super::Integrand;
use crate::brep::domain::floor;
use crate::brep::surface::{Sphere, Surface, Torus};
use crate::brep::topology::{Body, FaceId};
use crate::brep::trace::Trace;

impl Body {
    /// The angle along the meridian a face of a sphere or a torus anchors
    /// its flux at: a pole the face reaches by a corner or holds within it,
    /// where the stretch of that pole no edge runs along must add nothing.
    /// A face reaching none winds round the axis nought times, net, so that
    /// the anchor cancels: it is taken where an edge of the face starts, for
    /// what cancels to be of the face's own measure and not of the ball's.
    pub(super) fn round_anchor(&self, face: FaceId, surface: &Surface) -> f64 {
        let eps = self.scale.eps();
        let poles = floor::poles_of(surface, eps);
        let lying = self.face(face);
        let corners = lying
            .loops
            .iter()
            .flatten()
            .flat_map(|coedge| self.edge(coedge.edge).ends.into_iter().flatten());
        corners
            .chain(lying.poles.iter().copied())
            .map(|vertex| self.vertex(vertex).point)
            .find_map(|point| {
                poles
                    .iter()
                    .find(|pole| pole.point.distance(point) <= eps)
                    .map(|pole| pole.at)
            })
            .or_else(|| {
                let edge = self.edge(lying.loops.iter().flatten().next()?.edge);
                let start = self.curve(edge.curve).point(edge.from);
                Some(surface.parameters(start).y)
            })
            .unwrap_or(0.0)
    }

    /// What the stretches of the floors closing a face of a sphere or a
    /// torus add to the integral `round` reads: nothing at the anchor's
    /// pole, and at the far pole the 1-form along the stretch, as along a
    /// latitude circle there.
    pub(super) fn round_floors(
        &self,
        face: FaceId,
        surface: &Surface,
        round: &Meridian,
        anchor: f64,
    ) -> Vec<f64> {
        let Ok(loops) = self.traces(face) else {
            return Vec::new();
        };
        let lying = self.face(face);
        let poles = floor::poles_of(surface, self.scale.eps());
        if loops.is_empty() && poles.is_empty() {
            let side = if lying.flipped { -1.0 } else { 1.0 };
            return vec![side * round.whole()];
        }
        floor::floors_round(&poles, &loops, lying.flipped, floor::seam(surface))
            .iter()
            .filter_map(|floor| match *floor {
                Trace::Segment { from, to } => round.straight(anchor, from, to),
                Trace::Round { .. }
                | Trace::Graph { .. }
                | Trace::Conic { .. }
                | Trace::Tilted { .. }
                | Trace::Cast(_) => None,
            })
            .collect()
    }
}

/// The meridian circle a face's flux is read about, the frame it turns in,
/// and a torus's own, whose window along the meridian the 1-form is read
/// in, as the floors closing a face along its cut are (#624); or its area,
/// whose 1-form is `−A(φ) dθ`, `A` the integral of the area element
/// `r ρ(φ)`.
pub(super) struct Meridian {
    origin: DVec3,
    axis: DVec3,
    u: DVec3,
    v: DVec3,
    center: DVec2,
    radius: f64,
    window: Option<Torus>,
    integrand: Integrand,
}

impl Meridian {
    /// The meridian a face's flux is read about.
    pub(super) fn of(surface: &Surface) -> Option<Meridian> {
        match surface {
            Surface::Sphere(sphere) => Some(Meridian::of_sphere(sphere)),
            Surface::Torus(torus) => Some(Meridian::of_torus(torus)),
            Surface::Plane(_)
            | Surface::Cylinder(_)
            | Surface::Cone(_)
            | Surface::Elliptic(_)
            | Surface::Spline(_) => None,
        }
    }

    fn of_sphere(sphere: &Sphere) -> Meridian {
        Meridian {
            origin: sphere.origin,
            axis: sphere.axis,
            u: sphere.u,
            v: sphere.v,
            center: DVec2::new(sphere.center, 0.0),
            radius: sphere.radius,
            window: None,
            integrand: Integrand::Flux,
        }
    }

    fn of_torus(torus: &Torus) -> Meridian {
        Meridian {
            origin: torus.origin,
            axis: torus.axis,
            u: torus.u,
            v: torus.v,
            center: torus.center,
            radius: torus.radius,
            window: Some(*torus),
            integrand: Integrand::Flux,
        }
    }

    /// The same meridian, read for `integrand`.
    pub(super) fn integrating(self, integrand: Integrand) -> Meridian {
        Meridian { integrand, ..self }
    }

    /// `P` and `Q` at `phi`, from `anchor`: `∫ r ρ(φ) (h_c sin φ + r +
    /// R cos φ) dφ`, or for the area `∫ r ρ(φ) dφ`, and `∫ r ρ(φ) cos φ dφ`,
    /// the share the origin's place has in the flux, none in the area.
    ///
    /// With `t = φ − anchor`, `(d, c)` the sine and cosine of the anchor, and
    /// `(ρ, h)` the anchor's distance to the axis and height, the meridian
    /// reads `ρ(φ) = ρ − r (c V + d S)` and the position along the normal
    /// `N(φ) = A + (r − A) V + B S`, where `A` and `B` are the anchor's
    /// position along its normal and along its tangent: the lengths of the
    /// part, whatever the sphere's radius.
    fn since(&self, anchor: f64, phi: f64) -> [f64; 2] {
        let (h_c, big, r) = (self.center.x, self.center.y, self.radius);
        let t = phi - anchor;
        let (d, c) = anchor.sin_cos();
        let (rho, h) = (big + r * c, h_c + r * d);
        let (half_sin, half_cos) = (t / 2.0).sin_cos();
        let (s, v) = (2.0 * half_sin * half_cos, 2.0 * half_sin * half_sin);
        let integral = Integrals::of(t, s, v);
        if self.integrand == Integrand::Area {
            return [r * (rho * t - r * (c * integral.v + d * v)), 0.0];
        }
        let (a, b) = (rho * c + h * d, h * c - rho * d);
        let flux =
            rho * a * t + (rho * (r - a) - r * c * a) * integral.v + (rho * b - r * d * a) * v
                - r * c * (r - a) * integral.vv
                - r * (c * b + d * (r - a)) * v * v / 2.0
                - r * d * b * integral.ss;
        let moment = rho * c * t - (rho + r * c) * (c * integral.v + d * v)
            + r * (c * c * integral.vv + c * d * v * v + d * d * integral.ss);
        [r * flux, r * moment]
    }

    /// The flux through a whole ring torus, which no loop and no pole
    /// bounds: what its 1-form sweeps round a whole turn of the meridian,
    /// `6π²Rr²`, the one term of `P` that does not come back on itself; or
    /// its area, `4π²Rr`, likewise.
    pub(super) fn whole(&self) -> f64 {
        let (big, r) = (self.center.y, self.radius);
        match self.integrand {
            Integrand::Flux => TAU * TAU * 1.5 * big * r * r,
            Integrand::Area => TAU * TAU * big * r,
        }
    }

    /// What a straight trace in `(θ, φ)` adds: nothing along a meridian,
    /// the closed form along a latitude circle, and none for anything else.
    pub(super) fn straight(&self, anchor: f64, from: DVec2, to: DVec2) -> Option<f64> {
        if from.x == to.x {
            return Some(0.0);
        }
        if from.y != to.y {
            return None;
        }
        let (along_u, along_v) = (self.origin.dot(self.u), self.origin.dot(self.v));
        let (to_sin, to_cos) = to.x.sin_cos();
        let (from_sin, from_cos) = from.x.sin_cos();
        let moment = along_u * (to_sin - from_sin) - along_v * (to_cos - from_cos);
        let [p, q] = self.since(anchor, from.y);
        Some(-(p * (to.x - from.x) + q * moment))
    }

    /// The flux a curve passing through `point` at `speed` adds per unit of
    /// its parameter, from the same 1-form, along the meridian in a torus's
    /// window: nought on the axis, where the angle about it turns no area.
    pub(super) fn density(&self, anchor: f64, point: DVec3, speed: DVec3) -> f64 {
        let from = point - self.origin;
        let height = from.dot(self.axis);
        let radial = from - self.axis * height;
        let rho = radial.length();
        if rho == 0.0 {
            return 0.0;
        }
        let outward = radial / rho;
        let turning = speed.dot(self.axis.cross(outward)) / rho;
        let phi = (height - self.center.x).atan2(rho - self.center.y);
        let phi = self.window.map_or(phi, |torus| torus.windowed(phi));
        self.form(anchor, phi, outward, turning)
    }

    /// The 1-form at the parameters `at`, the angle about the axis turning
    /// at `turning`, along the meridian as `at` counts it.
    pub(super) fn turned(&self, anchor: f64, at: DVec2, turning: f64) -> f64 {
        let (sin, cos) = at.x.sin_cos();
        self.form(anchor, at.y, self.u * cos + self.v * sin, turning)
    }

    fn form(&self, anchor: f64, phi: f64, outward: DVec3, turning: f64) -> f64 {
        let along = self.origin.dot(outward);
        let [p, q] = self.since(anchor, phi);
        -(p + along * q) * turning
    }
}

/// How `w_k` comes to `w_(k+1)` but for `−t²`: `1 / ((2k + 2)(2k + 3))`.
const STEPS: [f64; 12] = {
    let mut steps = [0.0; 12];
    let mut k = 1;
    while k <= 12 {
        steps[k - 1] = 1.0 / ((2 * k + 2) * (2 * k + 3)) as f64;
        k += 1;
    }
    steps
};

/// The integrals over `[0, t]` of `V`, `S²` and `V²`, each of the order of
/// `t³` or `t⁵` at a small `t` and written as a difference of numbers of the
/// order of `t`.
struct Integrals {
    /// `∫ V = t − sin t`.
    v: f64,
    /// `∫ S² = (t − sin t cos t) / 2`.
    ss: f64,
    /// `∫ V² = 3t/2 − 2 sin t + sin t cos t / 2`.
    vv: f64,
}

impl Integrals {
    /// Within `|t| ≤ 1` the terms `w_k = (−1)^(k+1) t^(2k+1) / (2k+1)!` of
    /// the series of `t − sin t` give `∫V = Σ w_k`, `∫S² = Σ 2^(2k−1) w_k` and
    /// `∫V² = Σ (2 − 2^(2k−1)) w_k`, which starts at `t⁵/20`: twelve terms
    /// leave less than a double's last digit. Past it `s = sin t` and
    /// `v = 1 − cos t` give the closed forms, which lose a few digits of a
    /// value of the order of one.
    fn of(t: f64, s: f64, v: f64) -> Integrals {
        if t.abs() > 1.0 {
            let sc = s * (1.0 - v);
            return Integrals {
                v: t - s,
                ss: (t - sc) / 2.0,
                vv: 1.5 * t - 2.0 * s + sc / 2.0,
            };
        }
        let (mut term, mut weight, square) = (t * t * t / 6.0, 2.0, -t * t);
        let mut sums = Integrals {
            v: 0.0,
            ss: 0.0,
            vv: 0.0,
        };
        for step in STEPS {
            sums.v += term;
            sums.ss += term * weight;
            sums.vv += term * (2.0 - weight);
            term *= square * step;
            weight *= 4.0;
        }
        sums
    }
}
