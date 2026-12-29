//! The flux of the position through a face of a cone (#536).
//!
//! On the cone the position's component along the normal is `c + w_h·o(θ)`,
//! with `c` the meridian line's offset and `o(θ)` the origin's component
//! along the radial direction, and the area element `ρ(l) dθ dl`: the
//! 1-form whose derivative that is, `−Q(l)·(c + w_h·o(θ)) dθ` with `Q` the
//! integral of `ρ` from an anchor, is defined all the way round, so a band
//! with no seam needs none. A ruling adds nothing; a level circle has a
//! closed form; anything else is left to the quadrature.
//!
//! The anchor is the apex on a face that reaches it, by a corner or by
//! holding it within: `Q` vanishes there, so the stretch of the apex no edge
//! runs along adds nothing, as it must. On any other face the loops go round
//! the axis nought times, net, so the anchor cancels, and it is taken at the
//! foot of the meridian line, within the box, where the apex of a cone a
//! hair from a cylinder would stand a hundred million reaches away. But an
//! angle a rounding out counts for all the cone between the anchor and the edge
//! it is read on, and the foot of a small cone far from the origin stands as
//! far off as the origin: a face further from it than [`FAR`] times its own
//! length along the ruling is anchored where the edge starting nearest the apex
//! does, and an area always is, as a ball's (#1346). An angle is read the worse
//! the nearer the apex, where that anchor makes it count for nothing (#1403).

use glam::{DVec2, DVec3};

use super::Integrand;
use super::plane::FAR;
use crate::brep::surface::Cone;
use crate::brep::topology::{Body, FaceId};

impl Body {
    /// The length along the ruling a face of `cone` anchors its `integrand` at.
    pub(super) fn anchor(&self, face: FaceId, cone: &Cone, integrand: Integrand) -> f64 {
        let apex = cone.apex();
        let eps = self.scale.eps();
        let edges =
            || (self.face(face).loops.iter().flatten()).map(|coedge| self.edge(coedge.edge));
        let at_the_apex = edges().any(|edge| {
            (edge.ends.iter().flatten())
                .any(|vertex| self.vertex(*vertex).point.distance(apex) <= eps)
        });
        if at_the_apex || !self.poles_held(face).is_empty() {
            return cone.apex_at();
        }
        let [near, far] = edges()
            .map(|edge| cone.parameters(self.curve(edge.curve).point(edge.from)).y)
            .fold([f64::INFINITY, f64::NEG_INFINITY], |[near, far], at| {
                [near.min(at), far.max(at)]
            });
        let by_the_foot =
            integrand == Integrand::Flux && near.abs().max(far.abs()) <= FAR * (far - near);
        if by_the_foot || far < near { 0.0 } else { near }
    }
}

/// `∫ρ dl` from `anchor` to `l`: exact as a trapezoid, `ρ` being linear.
pub(super) fn swept(cone: &Cone, anchor: f64, l: f64) -> f64 {
    (l - anchor) * (cone.radius_at(anchor) + cone.radius_at(l)) / 2.0
}

/// What a straight trace in the cone's `(θ, l)` adds: nothing along a
/// ruling, the closed form along a level circle, and none for anything else.
pub(super) fn straight(cone: &Cone, anchor: f64, from: DVec2, to: DVec2) -> Option<f64> {
    if from.x == to.x {
        return Some(0.0);
    }
    if from.y != to.y {
        return None;
    }
    let offset = cone.ruling.perp().dot(cone.foot);
    let (along_u, along_v) = (cone.origin.dot(cone.u), cone.origin.dot(cone.v));
    let (to_sin, to_cos) = to.x.sin_cos();
    let (from_sin, from_cos) = from.x.sin_cos();
    let moment = along_u * (to_sin - from_sin) - along_v * (to_cos - from_cos);
    Some(-swept(cone, anchor, from.y) * (offset * (to.x - from.x) + cone.ruling.x * moment))
}

/// The flux a curve passing through `point` at `speed` adds per unit of its
/// parameter, from the same 1-form: nought at the apex itself, where it
/// vanishes on a face anchored there.
pub(super) fn conical(cone: &Cone, anchor: f64, point: DVec3, speed: DVec3) -> f64 {
    let from = point - cone.origin;
    let height = from.dot(cone.axis);
    let radial = from - cone.axis * height;
    let rho = radial.length();
    if rho == 0.0 {
        return 0.0;
    }
    let outward = radial / rho;
    let turning = speed.dot(cone.axis.cross(outward)) / rho;
    let l = (DVec2::new(height, rho) - cone.foot).dot(cone.ruling);
    form(cone, anchor, l, outward, turning)
}

/// The same 1-form at the parameters `at`, the angle about the axis turning
/// at `turning`: a hair from the apex, that angle read back from a place is
/// the place's own rounding.
pub(super) fn turned(cone: &Cone, anchor: f64, at: DVec2, turning: f64) -> f64 {
    form(cone, anchor, at.y, cone.radial(at.x), turning)
}

fn form(cone: &Cone, anchor: f64, l: f64, outward: DVec3, turning: f64) -> f64 {
    let offset = cone.ruling.perp().dot(cone.foot);
    -swept(cone, anchor, l) * (offset + cone.ruling.x * cone.origin.dot(outward)) * turning
}
