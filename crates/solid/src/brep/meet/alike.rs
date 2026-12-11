//! Which of its two walls a curve two walls meet along runs round, read
//! within the tolerance.

use super::super::curve::{Meet, Wall};
use super::super::scale::Scale;

impl Meet {
    /// Whether `wall` is one of the two the curve runs round, within `eps`:
    /// the first, or the second. None for any other, a wall parallel to one
    /// of them a hair off it among them.
    pub(in crate::brep) fn own(&self, wall: &Wall, eps: f64) -> Option<bool> {
        if alike(&self.first, wall, eps) {
            Some(true)
        } else if alike(&self.second, wall, eps) {
            Some(false)
        } else {
            None
        }
    }
}

/// Whether two walls are one within `eps`: two of a kind, every pair of
/// kinds named, so that a new kind of wall makes the compiler point here.
fn alike(own: &Wall, wall: &Wall, eps: f64) -> bool {
    match (own, wall) {
        (Wall::Cylinder(own), Wall::Cylinder(cylinder)) => {
            let from = own.origin - cylinder.origin;
            own.axis.cross(cylinder.axis).length() <= Scale::RELATIVE
                && (from - cylinder.axis * from.dot(cylinder.axis)).length() <= eps
                && (own.radius - cylinder.radius).abs() <= eps
        }
        (Wall::Elliptic(own), Wall::Elliptic(oval)) => {
            own.axis.cross(oval.axis).length() <= Scale::RELATIVE && own.within(oval, eps)
        }
        (Wall::Cone(own), Wall::Cone(cone)) => own.within(cone, eps),
        (Wall::Sphere(own), Wall::Sphere(ball)) => {
            own.middle().distance(ball.middle()) <= eps && (own.radius - ball.radius).abs() <= eps
        }
        (Wall::Torus(own), Wall::Torus(ring)) => {
            own.axis.cross(ring.axis).length() <= Scale::RELATIVE
                && own.origin.distance(ring.origin) <= eps
                && (own.center - ring.center).length() <= eps
                && (own.radius - ring.radius).abs() <= eps
        }
        (Wall::Plane(own), Wall::Plane(plane)) => {
            own.normal.cross(plane.normal).length() <= Scale::RELATIVE
                && own.distance(plane.origin).abs() <= eps
        }
        (
            Wall::Cylinder(_),
            Wall::Elliptic(_) | Wall::Cone(_) | Wall::Sphere(_) | Wall::Torus(_) | Wall::Plane(_),
        )
        | (
            Wall::Elliptic(_),
            Wall::Cylinder(_) | Wall::Cone(_) | Wall::Sphere(_) | Wall::Torus(_) | Wall::Plane(_),
        )
        | (
            Wall::Cone(_),
            Wall::Cylinder(_)
            | Wall::Elliptic(_)
            | Wall::Sphere(_)
            | Wall::Torus(_)
            | Wall::Plane(_),
        )
        | (
            Wall::Sphere(_),
            Wall::Cylinder(_) | Wall::Elliptic(_) | Wall::Cone(_) | Wall::Torus(_) | Wall::Plane(_),
        )
        | (
            Wall::Torus(_),
            Wall::Cylinder(_)
            | Wall::Elliptic(_)
            | Wall::Cone(_)
            | Wall::Sphere(_)
            | Wall::Plane(_),
        )
        | (
            Wall::Plane(_),
            Wall::Cylinder(_)
            | Wall::Elliptic(_)
            | Wall::Cone(_)
            | Wall::Sphere(_)
            | Wall::Torus(_),
        ) => false,
    }
}
