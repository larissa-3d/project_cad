//! What each face of a body counts for in its volume, seen from a point: the
//! matter of the cone from that point over the face, which all the faces' add
//! up to the volume whatever the point.
//!
//! Seen from the origin, a face read twice, its boundary a little apart from
//! one reading to the other, counts for as much more or less as that little
//! times the distance to the origin; seen from the middle of the body, times
//! the body's own size at most.
//!
//! The flux of the position from a point is the flux from the origin less the
//! point along the face's area vector, `½∮ (x − p) × dx` round the boundary
//! `closing.rs` closes the face on: its edges in space, each run straight on
//! to its vertices. The vector is read off the edges and not in the chart of
//! the surface, so that a chart read wrong counts here for all it is off by in
//! the volume.

use std::f64::consts::FRAC_PI_2;

use glam::DVec3;

use super::{gauss, panels};
use crate::brep::curve::Curve;
use crate::brep::topology::{Body, Edge};

/// What a face counts for in the volume, seen from a point, and what it would
/// count for more, at the most, for each unit its boundary moves by: along all
/// of its edges, and along those that are not straight.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Share {
    pub volume: f64,
    pub rim: f64,
    pub bent_rim: f64,
}

impl Body {
    /// The share of each face, by its rank, seen from `middle`.
    pub(crate) fn shares(&self, middle: DVec3) -> Vec<Share> {
        let runs: Vec<[f64; 2]> = (self.edges.iter())
            .map(|edge| self.seen_from(middle, edge))
            .collect();
        self.face_ids()
            .map(|face| {
                let mut flux: f64 = self.fluxes(face).sum();
                let [mut rim, mut bent] = [0.0; 2];
                for coedge in self.face(face).loops.iter().flatten() {
                    let [swept, swung] = runs[coedge.edge.0 as usize];
                    flux -= if coedge.forward { swept } else { -swept };
                    rim += swung;
                    if !matches!(self.curve(self.edge(coedge.edge).curve), Curve::Line(_)) {
                        bent += swung;
                    }
                }
                Share {
                    volume: flux / 3.0,
                    rim: rim / 3.0,
                    bent_rim: bent / 3.0,
                }
            })
            .collect()
    }

    /// `middle` along what `edge`, run on to its vertices, adds to the area
    /// vector of a face on its left; and `∫ |x − middle| |dx|` along it.
    fn seen_from(&self, middle: DVec3, edge: &Edge) -> [f64; 2] {
        let curve = self.curve(edge.curve);
        let (from, to) = (edge.from, edge.to);
        let even = match curve {
            Curve::Line(_) => Some(1),
            Curve::Circle(_) => Some(((to - from).abs() / FRAC_PI_2).ceil().max(1.0) as u32),
            _ => None,
        };
        let panels = even.map_or_else(
            || panels(curve, from, to),
            |even| {
                let width = (to - from) / f64::from(even);
                (0..even)
                    .map(|panel| [panel, panel + 1].map(|end| from + width * f64::from(end)))
                    .collect()
            },
        );
        let swept = |at: DVec3, along: DVec3| middle.dot((at - middle).cross(along)) / 2.0;
        let along = gauss(panels.clone(), |t| {
            swept(curve.point(t), curve.derivative(t))
        });
        let swung = gauss(panels, |t| {
            curve.point(t).distance(middle) * curve.derivative(t).length()
        });
        let run_on = edge.ends.map_or(0.0, |ends| {
            let [start, end] = ends.map(|end| self.vertex(end).point);
            let [first, last] = [from, to].map(|t| curve.point(t));
            swept(start, first - start) + swept(last, end - last)
        });
        [along + run_on, swung.abs()]
    }
}
