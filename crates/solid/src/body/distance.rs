//! The shortest distance between two vertices or edges of a body, and the
//! length of an edge, as a measure reads them: on the exact body's true
//! points and curves, never on the points they are drawn through.

use glam::DVec3;

use super::Body;
use super::caught::quietly;
use super::exact::Exact;
use crate::brep::{EdgeId, EdgeName, Stretch, VertexId, VertexName};

/// A vertex or an edge of a body, by its name: what a measure is taken
/// between.
#[derive(Clone, Debug, PartialEq)]
pub enum Element {
    Vertex(VertexName),
    Edge(EdgeName),
}

impl Body {
    /// The shortest distance between two vertices or edges of the body,
    /// whichever comes first, or `None` when it finds either no more, or
    /// names none: a mesh, or a drawing clipped behind a plane, names none.
    /// Two edges are searched along in the order of their names, so that
    /// either order reads the very same figure.
    pub fn distance_between(&self, from: &Element, to: &Element) -> Option<f64> {
        let exact = self.exact()?;
        match (from, to) {
            (Element::Vertex(one), Element::Vertex(other)) => {
                Some(point(exact, one)?.distance(point(exact, other)?))
            }
            (Element::Vertex(vertex), Element::Edge(edge))
            | (Element::Edge(edge), Element::Vertex(vertex)) => {
                let (point, stretch) = (point(exact, vertex)?, stretch(exact, edge)?);
                quietly(|| point.distance(stretch.nearest(point)))
            }
            (Element::Edge(one), Element::Edge(other)) => {
                let (first, second) = if one <= other {
                    (one, other)
                } else {
                    (other, one)
                };
                let (first, second) = (stretch(exact, first)?, stretch(exact, second)?);
                quietly(|| first.distance_to(&second))
            }
        }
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
