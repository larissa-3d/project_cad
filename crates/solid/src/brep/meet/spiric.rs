//! A plane at a slant through the centre of a ring torus, leaning further
//! from the ring's own plane than the planes that cut it along two circles
//! (#624), read along the torus's meridian. With `β` the angle the plane's
//! normal leans from the axis, `θ_w` the angle about the axis it leans
//! towards and `g` how far the plane stands from the centre along it, the
//! point at `(θ, φ)` lies on the plane where
//! `cos(θ − θ_w) = (g − r cos β sin φ) / (sin β (R + r cos φ))`. Past those
//! planes, `sin β > r / R`, that ratio stays within `(−1, 1)` all round the
//! meridian — at most `r cot β / √(R² − r²)` through the centre — and the
//! plane cuts the tube along two ovals, `θ = θ_w ∓ acos`, one either side
//! of the centre, each winding once round the tube. The pair is read only
//! where the plane holds the centre within the tolerance and the two ovals
//! stand further apart than it.
//!
//! The parameter is the angle along the meridian from the bottom of the
//! torus's chart window: a whole oval runs that window from its bottom to its
//! top, so that it starts and ends on its cut.

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};

use crate::brep::surface::{Plane, Torus};

/// A component of the curve: the plane, the torus, how the plane's normal
/// leans from the axis — its cosine and its sine, the normal taken along the
/// axis — the angle about the axis it leans towards, how far the plane
/// stands from the centre along that normal, and the side of `θ_w` the oval
/// stands on.
pub(super) struct Spiric {
    plane: Plane,
    torus: Torus,
    lean: [f64; 2],
    toward: f64,
    gap: f64,
    sign: f64,
}

/// Whether `plane` cuts the tube of `torus` along two ovals as the module
/// reads it, each gap more than `eps`: the torus a ring, the plane through
/// its centre, and the ovals apart.
pub(super) fn sectioned(plane: &Plane, torus: &Torus, eps: f64) -> bool {
    let spiric = Spiric::of(plane, torus, 0);
    let (big, r) = (torus.center.y, torus.radius);
    let [cos, sin] = spiric.lean;
    if big - r <= eps || spiric.gap.abs() > eps || sin <= 0.0 {
        return false;
    }
    let reach =
        spiric.gap.abs() / (sin * (big - r)) + r * cos / (sin * ((big - r) * (big + r)).sqrt());
    reach < 1.0 && 2.0 * (big - r) * ((1.0 - reach) * (1.0 + reach)).sqrt() > eps
}

impl Spiric {
    /// The component `component` of the curve `plane` cuts `torus` along:
    /// the one on the side of `θ_w` the angle about the axis falls first.
    pub fn of(plane: &Plane, torus: &Torus, component: u8) -> Spiric {
        let axis = torus.axis;
        let normal = if plane.normal.dot(axis) < 0.0 {
            -plane.normal
        } else {
            plane.normal
        };
        let cos = normal.dot(axis);
        let level = normal - axis * cos;
        let centre = torus.origin + axis * torus.center.x;
        Spiric {
            plane: *plane,
            torus: *torus,
            lean: [cos, level.length()],
            toward: level.dot(torus.v).atan2(level.dot(torus.u)),
            gap: normal.dot(plane.origin - centre),
            sign: if component == 0 { -1.0 } else { 1.0 },
        }
    }

    /// How far the pair reaches from the world's origin, which its rounding
    /// is read at.
    pub fn size(&self) -> f64 {
        self.plane.origin.length()
            + self.torus.origin.length()
            + self.torus.center.length()
            + self.torus.radius
    }

    /// The parameters in `[0, 2π)` where the oval runs most steeply about
    /// the axis: where the ratio its angle is the arc cosine of stands
    /// furthest from nought, `g sin φ − cos β (R cos φ + r) = 0`. Near the
    /// planes that cut the ring along two circles the ratio comes near one
    /// there, and the angle swings by most of a quarter turn within a sliver
    /// of the meridian.
    pub fn steep(&self) -> Vec<f64> {
        let (big, r) = (self.torus.center.y, self.torus.radius);
        let [cos, _] = self.lean;
        let (along, across) = (self.gap, -big * cos);
        let reach = along.hypot(across);
        let swing = (r * cos / reach).clamp(-1.0, 1.0).acos();
        let middle = along.atan2(across);
        [middle - swing, middle + swing]
            .map(|phi| (phi - self.bottom()).rem_euclid(TAU))
            .into_iter()
            .filter(|t| *t < TAU)
            .collect()
    }

    /// The bottom of the torus's chart window, where the parameter starts.
    fn bottom(&self) -> f64 {
        self.torus.seam - PI
    }

    /// The angle about the axis at the angle `phi` along the meridian, with
    /// its first and second derivatives.
    fn angle(&self, phi: f64) -> [f64; 3] {
        let (big, r) = (self.torus.center.y, self.torus.radius);
        let [cos, sin] = self.lean;
        let (s, c) = phi.sin_cos();
        let rho = big + r * c;
        let ratio = (self.gap - r * cos * s) / (sin * rho);
        let rate = r * (self.gap * s - cos * (big * c + r));
        let ratio1 = rate / (sin * rho * rho);
        let ratio2 = (r * (self.gap * c + cos * big * s) * rho + 2.0 * r * s * rate)
            / (sin * rho * rho * rho);
        let room = (1.0 - ratio) * (1.0 + ratio);
        let root = room.sqrt();
        [
            self.toward + self.sign * ratio.acos(),
            -self.sign * ratio1 / root,
            -self.sign * (ratio2 * room + ratio * ratio1 * ratio1) / (room * root),
        ]
    }

    /// The point at `t`, with its first and second derivatives.
    pub fn local(&self, t: f64) -> [DVec3; 3] {
        let torus = &self.torus;
        let r = torus.radius;
        let phi = self.bottom() + t;
        let [theta, theta1, theta2] = self.angle(phi);
        let (s, c) = phi.sin_cos();
        let [rho, rho1, rho2] = [torus.center.y + r * c, -r * s, -r * c];
        let radial = torus.radial(theta);
        let turned = torus.axis.cross(radial);
        [
            torus.point(DVec2::new(theta, phi)),
            turned * (rho * theta1) + radial * rho1 + torus.axis * (r * c),
            radial * (rho2 - rho * theta1 * theta1) + turned * (rho * theta2 + 2.0 * rho1 * theta1)
                - torus.axis * (r * s),
        ]
    }

    /// The angle along the meridian of `point` from the bottom of the
    /// window, in `[0, 2π)`.
    pub fn parameter(&self, point: DVec3) -> f64 {
        let t = (self.torus.parameters(point).y - self.bottom()).rem_euclid(TAU);
        if t < TAU { t } else { 0.0 }
    }

    /// The point at `t` in the plane's own parameters, with its first and
    /// second derivatives.
    pub fn seen_on_the_plane(&self, t: f64) -> [DVec2; 3] {
        let plane = &self.plane;
        let [point, speed, bend] = self.local(t);
        let flat = |v: DVec3| DVec2::new(v.dot(plane.u), v.dot(plane.v));
        [plane.parameters(point), flat(speed), flat(bend)]
    }

    /// The point at `t` in the torus's `(θ, φ)`, with its first and second
    /// derivatives: `φ` from the bottom of the window up, unwrapped.
    pub fn seen_on_the_torus(&self, t: f64) -> [DVec2; 3] {
        let phi = self.bottom() + t;
        let [theta, theta1, theta2] = self.angle(phi);
        [
            DVec2::new(theta, phi),
            DVec2::new(theta1, 1.0),
            DVec2::new(theta2, 0.0),
        ]
    }
}
