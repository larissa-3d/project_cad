//! A body built from its listing, as a file describes it: no operation laid
//! it, so it is laid here the way an operation lays its result.

use super::Declined;
use super::assembly::tidied;
use super::laying::Laying;
use super::listing::Listing;
use super::scale::Scale;
use super::topology::{Body, Coedge, CurveId, Edge, EdgeId, Face, SurfaceId, Vertex, VertexId};

impl Body {
    /// The body `listing` describes, each face answering to its rank in it.
    /// Its surfaces are shared where a raise or a turn would share them, at
    /// the tolerance of the body's reach, and each corner lies on the
    /// surfaces of the faces round it; the sides of its edges and the poles
    /// of its faces are read again off the rest. Tidied and verified as an
    /// operation's result is: a listing that bounds no solid is declined.
    pub(crate) fn listed(listing: &Listing) -> Result<Body, Declined> {
        let mut body = Body::empty();
        body.surfaces = listing.faces.iter().map(|face| face.surface).collect();
        body.curves = listing.edges.iter().map(|edge| edge.curve).collect();
        body.vertices = (listing.vertices.iter())
            .map(|&point| Vertex {
                point,
                on: Vec::new(),
            })
            .collect();
        body.edges = (listing.edges.iter().enumerate())
            .map(|(rank, edge)| Edge {
                curve: CurveId(rank as u32),
                ends: edge.ends.map(|ends| ends.map(|end| VertexId(end as u32))),
                from: edge.from,
                to: edge.to,
            })
            .collect();
        body.faces = (listing.faces.iter().enumerate())
            .map(|(rank, face)| Face {
                surface: SurfaceId(rank as u32),
                flipped: !face.outward,
                loops: (face.loops.iter())
                    .map(|lap| {
                        lap.iter()
                            .map(|&(edge, forward)| Coedge {
                                edge: EdgeId(edge as u32),
                                forward,
                            })
                            .collect()
                    })
                    .collect(),
                numbers: vec![rank as u32],
                poles: Vec::new(),
            })
            .collect();
        let scale = Scale::of(body.reach());
        let mut laying = Laying::new(scale.eps());
        let mut faces = std::mem::take(&mut body.faces);
        for face in &mut faces {
            let corners: Vec<_> = (face.loops.iter().flatten())
                .flat_map(|coedge| {
                    let edge = body.edge(coedge.edge);
                    let middle = (edge.from + edge.to) / 2.0;
                    [edge.from, middle, edge.to].map(|t| body.curve(edge.curve).point(t))
                })
                .collect();
            face.surface = laying.surface(*body.surface(face.surface), &corners);
            for coedge in face.loops.iter().flatten() {
                for end in body.edge(coedge.edge).ends.into_iter().flatten() {
                    let on = &mut body.vertices[end.0 as usize].on;
                    if let Err(at) = on.binary_search(&face.surface) {
                        on.insert(at, face.surface);
                    }
                }
            }
        }
        body.surfaces = laying.body.surfaces;
        body.scale = scale;
        body.arrivals = vec![scale; body.surfaces.len()];
        let mut body = tidied(body, faces, &[])?;
        body.scale = body.scale.joined(Scale::of(body.reach()));
        body.arrivals = vec![body.scale; body.surfaces.len()];
        Ok(body)
    }
}
