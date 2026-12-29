//! A solid listed by its corners, its curved edges and its faces.

use glam::DVec3;

use crate::brep::curve::{Curve, Line};
use crate::brep::listing::{ListedEdge, ListedFace, Listing};
use crate::brep::surface::{Plane, Surface};
use crate::brep::topology::{Body, FaceId};

/// A solid being listed: its corners, its curved edges by the corners they
/// join, and its faces, each with the corners it goes round, seen from outside
/// with the matter on their left. Two corners no curve joins are joined by a
/// line.
#[derive(Default)]
pub(crate) struct Draft {
    pub corners: Vec<DVec3>,
    curves: Vec<([usize; 2], Curve, [f64; 2])>,
    faces: Vec<(Surface, bool, Vec<usize>)>,
}

impl Draft {
    pub fn of(corners: &[DVec3]) -> Draft {
        Draft {
            corners: corners.to_vec(),
            ..Draft::default()
        }
    }

    pub fn curve(&mut self, ends: [usize; 2], curve: Curve, stretch: [f64; 2]) {
        self.curves.push((ends, curve, stretch));
    }

    pub fn face(&mut self, surface: Surface, outward: bool, ring: &[usize]) {
        self.faces.push((surface, outward, ring.to_vec()));
    }

    /// A flat face, whose ring says which way it faces.
    pub fn flat(&mut self, ring: &[usize]) {
        let first = self.corners[ring[0]];
        let outward: DVec3 = (ring.windows(2))
            .map(|pair| (self.corners[pair[0]] - first).cross(self.corners[pair[1]] - first))
            .sum();
        let (plane, turned) = Plane::through(first, outward);
        self.face(Surface::Plane(plane), !turned, ring);
    }

    pub fn listing(self) -> Listing {
        let corners = self.corners;
        let mut edges: Vec<ListedEdge> = (self.curves.into_iter())
            .map(|(ends, curve, [from, to])| ListedEdge {
                curve,
                from,
                to,
                ends: Some(ends),
                sides: Vec::new(),
            })
            .collect();
        let mut faces = Vec::new();
        for (rank, (surface, outward, ring)) in self.faces.into_iter().enumerate() {
            let mut lap = Vec::new();
            for (at, &start) in ring.iter().enumerate() {
                let end = ring[(at + 1) % ring.len()];
                let known = |edge: &ListedEdge| {
                    edge.ends == Some([start, end]) || edge.ends == Some([end, start])
                };
                let edge = edges.iter().position(known).unwrap_or_else(|| {
                    let [from, to] = [start, end].map(|corner| corners[corner]);
                    let line = Line::through(from, to - from);
                    let [from, to] = [from, to].map(|point| line.parameter(point));
                    let along = from < to;
                    edges.push(ListedEdge {
                        curve: Curve::Line(line),
                        from: from.min(to),
                        to: from.max(to),
                        ends: Some(if along { [start, end] } else { [end, start] }),
                        sides: Vec::new(),
                    });
                    edges.len() - 1
                });
                let forward = edges[edge].ends == Some([start, end]);
                edges[edge].sides.push((rank, forward));
                lap.push((edge, forward));
            }
            faces.push(ListedFace {
                surface,
                outward,
                loops: vec![lap],
                poles: Vec::new(),
            });
        }
        Listing {
            faces,
            edges,
            vertices: corners,
        }
    }
}

/// The body a listing describes, given no slack.
pub(crate) fn laid(what: &str, listing: &Listing) -> Body {
    Body::listed(listing, 0.0).unwrap_or_else(|unlaid| panic!("{what} is not laid: {unlaid:?}"))
}

/// The face answering to `rank` in the listing the body was laid from.
pub(crate) fn face_of(body: &Body, rank: usize) -> FaceId {
    (body.face_ids())
        .find(|&face| body.numbers(face) == [rank as u32])
        .unwrap_or_else(|| panic!("no face answers to {rank} alone"))
}
