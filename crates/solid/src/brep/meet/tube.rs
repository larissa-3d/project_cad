//! A cylinder whose axis runs square to a ring torus's and right through its
//! tube (#624), read along the cylinder's rulings. The ruling at the angle
//! `t` about the cylinder's axis keeps one height `z` over the torus's
//! middle plane and one distance `δ` from its axis across both axes, so it
//! meets the tube's outer wall — the circle of radius `ρ = R + √(r² − z²)`
//! about that axis — where its height along the cylinder's axis is
//! `h = e ± √((ρ − δ)(ρ + δ))`, `e` where the torus's axis crosses the
//! cylinder's. The pair is read only where every ruling stays within the
//! tube's height, meets the outer wall twice and passes the inner one by,
//! each by more than the tolerance however it is turned: two loops then,
//! below `e` and above it, each run once round by the cylinder's own angle,
//! `t` itself, and none of their roots ever vanishing.
//!
//! On the torus a loop is seen in `(θ, φ)`: it never comes near the axis nor
//! round it, so `θ` is read about the direction from the axis towards the
//! cylinder's, and on the outer wall `φ` stays within a quarter turn of the
//! crest, windowed once for the whole loop.

use std::f64::consts::TAU;

use glam::{DVec2, DVec3};

use crate::brep::scale::Scale;
use crate::brep::surface::{Cylinder, Torus};

/// A component of the curve: the cylinder, the torus, the direction square
/// to both axes, `e`, and the side of it the loop runs on.
pub(super) struct Tube {
    cylinder: Cylinder,
    torus: Torus,
    across: DVec3,
    e: f64,
    sign: f64,
}

/// Whether `cylinder` passes right through the tube of `torus` as the
/// module reads it, each gap more than `eps`: its axis square to the
/// torus's to rounding, the torus a ring, the cylinder within the tube's
/// height, and its rulings nearer the axis than the outer wall reaches and
/// further than the inner one does — bounded by the cylinder's axis and its
/// radius.
pub(super) fn through(cylinder: &Cylinder, torus: &Torus, eps: f64) -> bool {
    if 2.0 * torus.axis.dot(cylinder.axis).abs() > Scale::RELATIVE {
        return false;
    }
    let (big, r) = (torus.center.y, torus.radius);
    let across = torus.axis.cross(cylinder.axis).normalize();
    let from = cylinder.origin - torus.origin;
    let sway = |direction: DVec3| {
        cylinder.radius * direction.dot(cylinder.u).hypot(direction.dot(cylinder.v))
    };
    let high = (from.dot(torus.axis) - torus.center.x).abs() + sway(torus.axis);
    let off = from.dot(across).abs();
    if big - r <= eps || r - high <= eps {
        return false;
    }
    let least = ((r - high) * (r + high)).sqrt();
    big + least - (off + sway(across)) > eps && off - sway(across) - (big - least) > eps
}

impl Tube {
    /// The component `component` of the curve `cylinder` meets `torus`
    /// along: the lower side of `e` first.
    pub fn of(cylinder: &Cylinder, torus: &Torus, component: u8) -> Tube {
        Tube {
            cylinder: *cylinder,
            torus: *torus,
            across: torus.axis.cross(cylinder.axis).normalize(),
            e: (torus.origin - cylinder.origin).dot(cylinder.axis),
            sign: if component == 0 { -1.0 } else { 1.0 },
        }
    }

    /// How far the pair reaches from the world's origin, which its rounding
    /// is read at.
    pub fn size(&self) -> f64 {
        self.cylinder.origin.length()
            + self.torus.origin.length()
            + self.torus.center.length()
            + self.torus.radius
            + self.cylinder.radius
    }

    /// The point at `t`, with its first and second derivatives.
    pub fn local(&self, t: f64) -> [DVec3; 3] {
        let ([q, q1, q2], [h, h1, h2]) = (self.ruling(t), self.height(t));
        let axis = self.cylinder.axis;
        [q + axis * h, q1 + axis * h1, q2 + axis * h2]
    }

    /// Where the ruling at `t` leaves the cylinder's circle through its
    /// origin, with its first and second derivatives.
    fn ruling(&self, t: f64) -> [DVec3; 3] {
        let cylinder = &self.cylinder;
        let (sin, cos) = t.sin_cos();
        let radial = (cylinder.u * cos + cylinder.v * sin) * cylinder.radius;
        let turned = (cylinder.v * cos - cylinder.u * sin) * cylinder.radius;
        [cylinder.origin + radial, turned, -radial]
    }

    /// The height along the cylinder's axis at `t`, with its first and
    /// second derivatives, each root written as a product.
    fn height(&self, t: f64) -> [f64; 3] {
        let [q, q1, q2] = self.ruling(t);
        let torus = &self.torus;
        let from = q - torus.origin;
        let z = from.dot(torus.axis) - torus.center.x;
        let [z1, z2] = [q1, q2].map(|v| v.dot(torus.axis));
        let [d, d1, d2] = [from, q1, q2].map(|v| v.dot(self.across));
        let r = torus.radius;
        let s = ((r - z) * (r + z)).sqrt();
        let s1 = -z * z1 / s;
        let s2 = -(z1 * z1 + z * z2 + s1 * s1) / s;
        let rho = torus.center.y + s;
        let f = (rho - d) * (rho + d);
        let f1 = 2.0 * (rho * s1 - d * d1);
        let f2 = 2.0 * (s1 * s1 + rho * s2 - d1 * d1 - d * d2);
        let g = f.sqrt();
        let g1 = f1 / (2.0 * g);
        let g2 = (f2 - 2.0 * g1 * g1) / (2.0 * g);
        [self.e + self.sign * g, self.sign * g1, self.sign * g2]
    }

    /// The cylinder's angle of `point`, in `[0, 2π)`.
    pub fn parameter(&self, point: DVec3) -> f64 {
        let from = point - self.cylinder.origin;
        let t = from
            .dot(self.cylinder.v)
            .atan2(from.dot(self.cylinder.u))
            .rem_euclid(TAU);
        if t < TAU { t } else { 0.0 }
    }

    /// The point at `t` in the cylinder's `(θ, h)`, with its first and
    /// second derivatives: its angle `t` itself.
    pub fn seen_on_the_cylinder(&self, t: f64) -> [DVec2; 3] {
        let [h, h1, h2] = self.height(t);
        [DVec2::new(t, h), DVec2::new(1.0, h1), DVec2::new(0.0, h2)]
    }

    /// The point at `t` in the torus's `(θ, φ)`, with its first and second
    /// derivatives: `θ` read about the direction from the axis towards the
    /// cylinder's, `φ` windowed where the loop stands about the cylinder's
    /// axis.
    pub fn seen_on_the_torus(&self, t: f64) -> [DVec2; 3] {
        let torus = &self.torus;
        let axis = torus.axis;
        let toward = self.across
            * (self.cylinder.origin - torus.origin)
                .dot(self.across)
                .signum();
        let [point, speed, bend] = self.local(t);
        let level = |v: DVec3| v - axis * v.dot(axis);
        let [g, g1, g2] = [level(point - torus.origin), level(speed), level(bend)];
        let flat = |v: DVec3| DVec2::new(v.dot(toward), axis.dot(toward.cross(v)));
        let [p, p1, p2] = [flat(g), flat(g1), flat(g2)];
        let square = p.length_squared();
        let turn = p.perp_dot(p1) / square;
        let sway = p.perp_dot(p2) / square - 2.0 * turn * p.dot(p1) / square;
        let theta = toward.dot(torus.v).atan2(toward.dot(torus.u)) + p.y.atan2(p.x);

        let rho = g.length();
        let rho1 = g.dot(g1) / rho;
        let rho2 = (g1.length_squared() + g.dot(g2)) / rho - rho1 * rho1 / rho;
        let [w, w1, w2] = [
            (point - torus.origin).dot(axis) - torus.center.x,
            speed.dot(axis),
            bend.dot(axis),
        ];
        let [s, s1, s2] = [rho - torus.center.y, rho1, rho2];
        let whole = s * s + w * w;
        let climb = s * w1 - w * s1;
        let climb1 = s * w2 - w * s2;
        let r = torus.radius;
        let middle = (self.cylinder.origin - torus.origin).dot(axis) - torus.center.x;
        let crossed = middle.atan2(((r - middle) * (r + middle)).sqrt());
        let phi = w.atan2(s) + (torus.windowed(crossed) - crossed);
        [
            DVec2::new(theta, phi),
            DVec2::new(turn, climb / whole),
            DVec2::new(
                sway,
                climb1 / whole - climb * 2.0 * (s * s1 + w * w1) / (whole * whole),
            ),
        ]
    }
}
