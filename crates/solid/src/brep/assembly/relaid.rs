//! A body laid again with corners, edges and surfaces of its own beside those
//! it holds, for a step whose faces no boolean lays (#1403): each is added to
//! the body's arenas, the faces are drawn on the lot, and whatever no face
//! uses is left out.

use glam::DVec3;

use super::tidied;
use crate::brep::Declined;
use crate::brep::curve::Curve;
use crate::brep::surface::Surface;
use crate::brep::topology::{
    Body, Coedge, CurveId, Edge, EdgeId, Face, SurfaceId, Vertex, VertexId,
};

impl Body {
    /// A corner added at `point`, the surfaces it lies on left for
    /// [`Body::relaid`] to read off the faces that end there.
    pub(crate) fn corner_added(&mut self, point: DVec3) -> VertexId {
        let on = Vec::new();
        self.vertices.push(Vertex { point, on });
        VertexId(self.vertices.len() as u32 - 1)
    }

    pub(crate) fn surface_added(&mut self, surface: Surface) -> SurfaceId {
        self.surfaces.push(surface);
        self.arrivals.push(self.scale);
        SurfaceId(self.surfaces.len() as u32 - 1)
    }

    fn edge_added(&mut self, curve: Curve, ends: [VertexId; 2], [from, to]: [f64; 2]) -> EdgeId {
        self.curves.push(curve);
        self.edges.push(Edge {
            curve: CurveId(self.curves.len() as u32 - 1),
            ends: Some(ends),
            from,
            to,
        });
        EdgeId(self.edges.len() as u32 - 1)
    }

    /// An edge beside `edge`, along `curve` between `ends`: it runs the way
    /// that one does and, round a circle, over the same turn of it.
    pub(crate) fn edge_beside(
        &mut self,
        edge: EdgeId,
        curve: Curve,
        ends: [VertexId; 2],
    ) -> EdgeId {
        let held = self.edge(edge);
        let near = |end: VertexId, before: f64| {
            let at = curve.parameter(self.vertex(end).point);
            let turns = |period: f64| ((before - at) / period).round() * period;
            at + curve.period().map_or(0.0, turns)
        };
        let stretch = [near(ends[0], held.from), near(ends[1], held.to)];
        self.edge_added(curve, ends, stretch)
    }

    /// An edge along `curve` between `ends`, passing `through` a point of it
    /// where the curve closes on itself, used from the first to the second.
    pub(crate) fn edge_between(
        &mut self,
        curve: Curve,
        ends: [VertexId; 2],
        through: DVec3,
    ) -> Coedge {
        let [first, second] = ends.map(|end| curve.parameter(self.vertex(end).point));
        let (forward, stretch) = match curve.period() {
            None => (first < second, [first.min(second), first.max(second)]),
            Some(period) => {
                let past = |from: f64, to: f64| (to - from).rem_euclid(period);
                let forward = past(first, curve.parameter(through)) < past(first, second);
                let (from, to) = if forward {
                    (first, second)
                } else {
                    (second, first)
                };
                (forward, [from, from + past(from, to)])
            }
        };
        let ends = if forward { ends } else { [ends[1], ends[0]] };
        Coedge {
            edge: self.edge_added(curve, ends, stretch),
            forward,
        }
    }

    /// The body `faces` make, all it will hold, of what this one holds:
    /// `before`, and the corners, edges and surfaces added to it since.
    /// Declined `Unverified` where a face an added edge bounds stands off
    /// that edge, as [`Body::strays`] reads it, and as [`tidied`] declines.
    pub(crate) fn relaid(mut self, before: &Body, faces: Vec<Face>) -> Result<Body, Declined> {
        let added = before.edges.len() as u32;
        let touched = |face: &&Face| {
            let mut uses = face.loops.iter().flatten();
            uses.any(|coedge| coedge.edge.0 >= added)
        };
        if (faces.iter().filter(touched)).any(|face| self.strays(self.surface(face.surface), face))
        {
            return Err(Declined::Unverified);
        }
        for face in &faces {
            for coedge in face.loops.iter().flatten() {
                for end in self.edge(coedge.edge).ends.into_iter().flatten() {
                    let on = &mut self.vertices[end.0 as usize].on;
                    let added = end.0 >= before.vertices.len() as u32
                        || face.surface.0 >= before.surfaces.len() as u32;
                    if added && let Err(at) = on.binary_search(&face.surface) {
                        on.insert(at, face.surface);
                    }
                }
            }
        }
        tidied(self, faces, &[]).map(|relaid| relaid.told_as(before))
    }
}
