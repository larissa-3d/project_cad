//! A cylinder or a cone laid back onto the circles its faces are bounded by:
//! about the axis of the widest of them, or else about the line through the
//! centres of the two furthest apart, whichever holds every edge. A cylinder is
//! as wide as its circles. A cone runs through the widest and the one furthest
//! from it along the axis, or the furthest point its faces reach where there
//! is no other circle, the tip where they go up to it; with the one circle
//! alone it keeps the half angle the file writes.
//!
//! Either is ruled, and a face of it holds each ruling between two of its
//! edges, or between an edge and the tip: it moves no further than it does
//! there.

use std::f64::consts::PI;

use glam::{DVec2, DVec3};

use super::Outline;
use crate::brep::{Circle, Cone, Cylinder};

/// The cylinders `circles` may be bounding, the likeliest first.
pub(super) fn cylinders(circles: &[Circle], uncertainty: f64) -> Vec<Cylinder> {
    let Some(rim) = widest(circles) else {
        return Vec::new();
    };
    (axes(rim, circles, uncertainty).into_iter())
        .map(|(point, axis)| Cylinder::about(point, axis, rim.radius))
        .collect()
}

/// The cones the edges of `outline` may be bounding, the likeliest first,
/// opening the way `cone` does where one circle alone tells of them. Two
/// circles, or a circle and a point, no further apart along the axis than
/// `uncertainty` are one; and a cone narrows by more than `eps`.
pub(super) fn cones(cone: &Cone, outline: &Outline, uncertainty: f64, eps: f64) -> Vec<Cone> {
    let circles = outline.circles();
    let Some(rim) = widest(&circles) else {
        return Vec::new();
    };
    let reached: Vec<DVec3> = outline.poles().chain(outline.points()).collect();
    (axes(rim, &circles, uncertainty).into_iter())
        .filter_map(|(point, axis)| {
            let axis = axis * axis.dot(cone.axis).signum();
            let height = |at: DVec3| (at - point).dot(axis);
            let base = DVec2::new(height(rim.center), rim.radius);
            let furthest = |corners: Vec<DVec2>| {
                (corners.into_iter())
                    .filter(|corner| (corner.x - base.x).abs() > uncertainty)
                    .max_by(|one, other| {
                        (one.x - base.x).abs().total_cmp(&(other.x - base.x).abs())
                    })
            };
            let round = (circles.iter())
                .map(|circle| DVec2::new(height(circle.center), circle.radius))
                .collect();
            let single = || {
                (reached.iter())
                    .map(|&at| {
                        let off = at - point - axis * height(at);
                        DVec2::new(height(at), off.length())
                    })
                    .collect()
            };
            let corner = furthest(round)
                .or_else(|| furthest(single()))
                .unwrap_or(base + cone.ruling * rim.radius);
            ((corner.y - base.y).abs() > eps).then(|| Cone::through(point, axis, [base, corner]))
        })
        .collect()
}

fn widest(circles: &[Circle]) -> Option<&Circle> {
    (circles.iter()).max_by(|one, other| one.radius.total_cmp(&other.radius))
}

/// The lines the axis of a wall round `circles` may run along, a point and a
/// direction each: that of `rim`, and the one through the two centres furthest
/// apart where they stand more than `uncertainty` from each other.
fn axes(rim: &Circle, circles: &[Circle], uncertainty: f64) -> Vec<(DVec3, DVec3)> {
    let furthest = |from: DVec3| {
        (circles.iter())
            .map(|circle| circle.center)
            .max_by(|one, other| from.distance(*one).total_cmp(&from.distance(*other)))
            .unwrap_or(from)
    };
    let one = furthest(rim.center);
    let other = furthest(one);
    let mut axes = vec![(rim.center, rim.axis)];
    if one.distance(other) > uncertainty {
        axes.push((one, (other - one).normalize()));
    }
    axes
}

/// How far the faces of `outline` move from the cylinder `from` to the one
/// their edges lie on.
pub(super) fn cylinder_moved(from: &Cylinder, outline: &Outline) -> f64 {
    outline.furthest(|point| from.distance(point))
}

/// How far the faces of `outline` move from the cone `from` to the cone `to`,
/// which their edges lie on: the tip counts where their edges go round it.
pub(super) fn cone_moved(from: &Cone, to: &Cone, outline: &Outline) -> f64 {
    let along_the_edges = outline.furthest(|point| from.distance(point));
    if outline.around(to.origin, to.axis, |_| 1.0).abs() < PI {
        return along_the_edges;
    }
    (along_the_edges)
        .max(from.distance(to.apex()).abs())
        .max(to.distance(from.apex()).abs())
}

/// Whether the normal of the cone `to` runs against that of `from`, the two
/// all but one. The way an axis is laid is read off its largest component, so
/// that a hair turns it round on a diagonal of two world axes; and a cone all
/// but a cylinder opens the other way within a hair.
pub(super) fn cone_turned_over(from: &Cone, to: &Cone) -> bool {
    let along_the_axis = from.ruling.y * to.ruling.y * from.axis.dot(to.axis);
    from.ruling.x * to.ruling.x + along_the_axis < 0.0
}
