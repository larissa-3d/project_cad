//! A torus built again from the circles its face is bounded by: another
//! program fits the torus of a rounded edge more loosely than its edges, and
//! the circle its tube was drawn as is then no meridian of it (#1209).

use glam::{DVec2, DVec3};

use super::PARALLEL;
use crate::brep::{Circle, Torus};

/// The torus along the axis of `torus` that `circles` bound a face of: its
/// tube the first of them round it, its axis through the centre of one about
/// that axis, or where the planes of two round the tube cross. None where no
/// circle runs round the tube, or nothing tells where the axis stands.
pub(super) fn through(torus: &Torus, circles: &[Circle]) -> Option<Torus> {
    let axis = torus.axis;
    let (round_the_tube, about_the_axis): (Vec<&Circle>, Vec<&Circle>) =
        (circles.iter()).partition(|circle| circle.axis.dot(axis).abs() < 0.5);
    let tube = round_the_tube.first()?;
    let foot = match about_the_axis.first() {
        Some(circle) => circle.center,
        None => (round_the_tube.iter()).find_map(|other| crossing(axis, tube, other))?,
    };
    let from = tube.center - foot;
    let h = from.dot(axis);
    let center = DVec2::new(h, (from - axis * h).length().copysign(torus.center.y));
    let crest = center + DVec2::new(0.0, tube.radius);
    Some(Torus::through(foot, axis, center, tube.radius, crest))
}

/// The point on the plane through the origin square to `axis` where the planes
/// of two circles round a tube about it cross: none where they are one plane,
/// or nearly.
fn crossing(axis: DVec3, one: &Circle, other: &Circle) -> Option<DVec3> {
    let turn = one.axis.cross(other.axis).dot(axis);
    let [near, far] = [one, other].map(|circle| circle.axis.dot(circle.center));
    (turn.abs() > PARALLEL)
        .then(|| (other.axis.cross(axis) * near + axis.cross(one.axis) * far) / turn)
}

/// No less than how far any point of one of two tori about one direction
/// stands from the other.
pub(super) fn moved(from: &Torus, to: &Torus) -> f64 {
    from.origin.distance(to.origin)
        + from.center.distance(to.center)
        + (from.radius - to.radius).abs()
}
