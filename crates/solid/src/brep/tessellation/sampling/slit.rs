//! Two edges between the same two vertices, a hair apart, sampled alike
//! (#853).
//!
//! A curve passing a hair through a surface crosses it twice, and what it
//! leaves there is bounded by two edges between the same two corners: a rim
//! passing into a post by less than the tolerance, and the curve the two
//! walls meet along. Each is sampled on its own, and one may be left with
//! its ends alone, its middle too close to a wall facing it, where the other
//! keeps a step of its grid. With both at their ends alone the sliver
//! between them is a slit, which the sweep of a face takes as a side of the
//! triangles on both its sides. With a sample on one and none on the other,
//! that sample stands on the other's chord but for a hair, and the loop
//! touches itself in the middle of a segment, which no sweep cuts.

use std::collections::BTreeMap;

use super::Samples;
use super::chords::straight;
use crate::brep::topology::{Body, EdgeId, VertexId};

/// Leaves at its ends alone, among the edges running between the same two
/// vertices where one is, every other standing within `eps` of the chord
/// between its ends. One bending further off keeps its samples: what lies
/// between the two is no slit.
pub(super) fn closed(body: &Body, samples: &mut Samples, eps: f64) {
    let mut between: BTreeMap<[VertexId; 2], Vec<EdgeId>> = BTreeMap::new();
    for id in body.edge_ids() {
        if let Some([start, end]) = body.edge(id).ends
            && start != end
        {
            let pair = [start.min(end), start.max(end)];
            between.entry(pair).or_default().push(id);
        }
    }
    for twins in between.values() {
        if !twins.iter().any(|id| samples.edge(*id).len() == 2) {
            continue;
        }
        for &id in twins {
            let edge = body.edge(id);
            let curve = body.curve(edge.curve);
            let run = &mut samples.edges[id.0 as usize];
            if run.len() > 2 && straight(&|t| curve.point(t), edge.from, edge.to, eps) {
                run.drain(1..run.len() - 1);
            }
        }
    }
}
