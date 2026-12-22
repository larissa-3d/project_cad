//! The shortest distance between two vertices or edges of a body, or of two
//! bodies, and the length of an edge, as a measure reads them: on the exact
//! bodies' true points and curves, never on the points they are drawn through.

use glam::DVec3;

use super::Body;
use super::caught::quietly;
use super::exact::Exact;
use crate::brep::{EdgeId, EdgeName, FaceId, Stretch, VertexId, VertexName};

/// A vertex or an edge of a body, by its name: what a measure is taken
/// between.
#[derive(Clone, Debug, PartialEq)]
pub enum Element {
    Vertex(VertexName),
    Edge(EdgeName),
}

impl Body {
    /// The shortest distance between two vertices or edges of the body,
    /// whichever comes first: the distance between their nearest points, or
    /// `None` when it finds either no more, or names none: a mesh, or a
    /// drawing clipped behind a plane, names none.
    pub fn distance_between(&self, from: &Element, to: &Element) -> Option<f64> {
        let (one, other) = self.nearest_points_between(from, to)?;
        Some(one.distance(other))
    }

    /// The point of each of two vertices or edges nearest the other, `from`'s
    /// first: the two ends of the shortest distance between them, or `None`
    /// where [`Body::distance_between`] reads none. Two edges are searched
    /// along in the order of their names, then of where their middles stand,
    /// two bodies naming theirs alike, so that either order finds the very
    /// same points.
    pub fn nearest_points_between(&self, from: &Element, to: &Element) -> Option<(DVec3, DVec3)> {
        self.nearest_points_to(from, self, to)
    }

    /// The same between a vertex or edge of this body and one of `other`,
    /// which may be this body itself: `from`'s point first, `None` where
    /// either body reads none.
    pub fn nearest_points_to(
        &self,
        from: &Element,
        other: &Body,
        to: &Element,
    ) -> Option<(DVec3, DVec3)> {
        let (exact, others) = (self.exact()?, other.exact()?);
        match (from, to) {
            (Element::Vertex(one), Element::Vertex(another)) => {
                Some((point(exact, one)?, point(others, another)?))
            }
            (Element::Vertex(vertex), Element::Edge(edge)) => {
                let (point, stretch) = (point(exact, vertex)?, stretch(others, edge)?);
                quietly(|| (point, stretch.nearest(point)))
            }
            (Element::Edge(edge), Element::Vertex(vertex)) => {
                let (point, stretch) = (point(others, vertex)?, stretch(exact, edge)?);
                quietly(|| (stretch.nearest(point), point))
            }
            (Element::Edge(one), Element::Edge(another)) => {
                let (first, second) = (stretch(exact, one)?, stretch(others, another)?);
                quietly(|| {
                    let in_order =
                        (one, first.middle().to_array()) <= (another, second.middle().to_array());
                    if in_order {
                        first.nearest_to(&second)
                    } else {
                        let (far, near) = second.nearest_to(&first);
                        (near, far)
                    }
                })
            }
        }
    }

    /// The point halfway along an edge, where its length is written, or
    /// `None` when the body finds it no more, or names none.
    pub fn middle_of(&self, edge: &EdgeName) -> Option<DVec3> {
        let stretch = stretch(self.exact()?, edge)?;
        quietly(|| stretch.middle())
    }

    /// How far round a face runs: the lengths of the edges of its loops, its
    /// holes' included, a seam it runs along twice left out; `None` for a face
    /// with no edge to run along, as a whole ball, which has no perimeter to
    /// read, or where the body names no such face.
    pub fn perimeter_of(&self, face: usize) -> Option<f64> {
        let exact = self.exact()?;
        let faces: Vec<FaceId> = exact.named(face).collect();
        quietly(|| exact.brep().perimeter(&faces)).flatten()
    }

    /// The length of an edge along its curve, between its own ends, or
    /// `None` when the body finds it no more, or names none.
    pub fn length_of(&self, edge: &EdgeName) -> Option<f64> {
        let stretch = stretch(self.exact()?, edge)?;
        quietly(|| stretch.length())
    }
}

/// Where the vertex a name finds stands.
fn point(exact: &Exact, name: &VertexName) -> Option<DVec3> {
    let rank = exact.vertex_names().iter().position(|each| each == name)?;
    Some(exact.brep().vertex(VertexId(rank as u32)).point)
}

/// The stretch of its curve the edge a name finds runs along.
fn stretch(exact: &Exact, name: &EdgeName) -> Option<Stretch> {
    let rank = exact.edge_names().iter().position(|each| each == name)?;
    Some(exact.brep().stretch(EdgeId(rank as u32)))
}
