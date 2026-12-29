//! The corners a drawing laid on a face is anchored to.

use std::f64::consts::TAU;

use glam::DVec3;

use super::{Body, FaceId};
use crate::brep::conic::Conic;
use crate::brep::curve::{Circle, Curve};

impl Body {
    /// The corners of a face, the points of its edges where a coordinate
    /// turns back, and points all along its circles and its closed conics,
    /// in the order its loops run: read off the exact curves, so they do not
    /// move with how finely the face is drawn.
    ///
    /// A drawing laid on the face takes the corner nearest the bottom-left of
    /// its span. The ends and turning points of a circle stand two at a time
    /// at the same reach from there — the left and the bottom of a disc, both
    /// ends of a rounded corner — and the drawing would jump from one to the
    /// other as a size changed; the points along it hold one nearest, which
    /// moves with the circle, as the flats' 48 steps did.
    pub fn corners_of(&self, face: FaceId) -> Vec<DVec3> {
        let mut corners = Vec::new();
        for coedge in self.face(face).loops.iter().flatten() {
            let edge = self.edge(coedge.edge);
            let mut points = self.extremes(edge);
            if let Some([from, to]) = edge.ends {
                points[0] = self.vertex(from).point;
                points[1] = self.vertex(to).point;
            }
            match self.curve(edge.curve) {
                Curve::Circle(circle) => points.extend(along(circle, edge.from, edge.to)),
                Curve::Conic(conic) => points.extend(along_a_conic(conic, edge.from, edge.to)),
                Curve::Line(_) | Curve::Meet(_) | Curve::Spline(_) => {}
            }
            corners.extend(points);
        }
        corners
    }
}

/// How many points [`Body::corners_of`] reads along a closed curve, a turn
/// round, as the flats did.
const STEPS: f64 = 48.0;

/// The points of a circle, between two of its parameters, every 48th of a
/// turn from where its angle is read.
fn along(circle: &Circle, from: f64, to: f64) -> Vec<DVec3> {
    let step = TAU / STEPS;
    let first = (from / step).ceil() as i64;
    let last = (to / step).floor() as i64;
    (first..=last)
        .map(|index| circle.point(index as f64 * step))
        .collect()
}

/// The points of a closed conic, between two of its parameters, every 48th
/// of its period from its anchor; none along a conic that does not close,
/// whose ends and turning points move with it already.
fn along_a_conic(conic: &Conic, from: f64, to: f64) -> Vec<DVec3> {
    let Some(period) = conic.period() else {
        return Vec::new();
    };
    let step = period / STEPS;
    let first = (from / step).ceil() as i64;
    let last = (to / step).floor() as i64;
    (first..=last)
        .map(|index| conic.point(index as f64 * step))
        .collect()
}
