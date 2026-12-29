//! The foot of a run (#1423): the edges its walls stand on, where every wall is
//! of one height and stands on a flat face square to it, a plate's bottom, a
//! pocket's floor, the wider face round a boss. A blend as wide as the walls
//! are high takes them whole and ends on those edges.

use std::collections::BTreeSet;

use super::TangentRun;
use super::outline::Outline;
use crate::brep::{self, Coedge, EdgeId, Scale, Surface, VertexId};

pub(super) struct Foot {
    /// How far the foot stands under the flat face.
    pub high: f64,
    /// The corner each corner of the run stands over.
    pub corners: Vec<VertexId>,
    /// The edge each side of the run stands over, as its wall uses it.
    pub edges: Vec<Coedge>,
}

impl Foot {
    /// The foot of `run`; none where a wall is not bounded by its edge of the
    /// run, its two uprights and one edge more, or stands there on a face that
    /// is not flat and level with the run's, where another edge ends at a
    /// corner of the foot, or where the uprights differ by more than the
    /// kernel's tolerance.
    pub fn of(body: &brep::Body, run: &TangentRun, outline: &Outline) -> Option<Foot> {
        let corners = (run.corners.iter())
            .map(|corner| {
                let mut ends = body.edge(corner.upright).ends?.into_iter();
                ends.find(|end| *end != corner.vertex)
            })
            .collect::<Option<Vec<VertexId>>>()?;
        let edges = (run.sides.iter().enumerate())
            .map(|(rank, side)| {
                let next = &run.corners[(rank + 1) % run.corners.len()];
                let around = [side.edge, run.corners[rank].upright, next.upright];
                let [lap] = &body.face(side.wall).loops[..] else {
                    return None;
                };
                let mut under = lap.iter().filter(|coedge| !around.contains(&coedge.edge));
                let coedge = *under.next().filter(|_| lap.len() == 4)?;
                let level = |face: brep::FaceId| {
                    matches!(body.surface(body.face(face).surface), Surface::Plane(plane)
                        if plane.normal.cross(run.up).length() <= Scale::RELATIVE)
                };
                (body.uses(coedge.edge).iter())
                    .all(|&(face, _)| face == side.wall || level(face))
                    .then_some(coedge)
            })
            .collect::<Option<Vec<Coedge>>>()?;
        let held: BTreeSet<EdgeId> = (edges.iter().map(|coedge| coedge.edge))
            .chain(run.corners.iter().map(|corner| corner.upright))
            .collect();
        let apart = body.edge_ids().all(|edge| {
            let mut ends = body.edge(edge).ends.into_iter().flatten();
            held.contains(&edge) || !ends.any(|end| corners.contains(&end))
        });
        let [high, deepest] = (corners.iter())
            .map(|corner| outline.depth(body.vertex(*corner).point))
            .fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], depth| {
                [low.min(depth), high.max(depth)]
            });
        (apart && deepest - high <= body.scale().eps()).then_some(Foot {
            high,
            corners,
            edges,
        })
    }

    /// Whether a blend of `value` takes the walls whole, to the kernel.
    pub fn is_reached(&self, value: f64, scale: Scale) -> bool {
        self.high - value <= scale.eps()
    }
}
