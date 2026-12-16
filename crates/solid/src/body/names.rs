//! What a body's edges and vertices answer to (#582): the numbers of the
//! faces they lie between, which a step pointing at one finds it again by.

mod drawn_edges;
mod drawn_vertices;

pub use drawn_edges::DrawnEdge;
pub use drawn_vertices::DrawnVertex;

use super::Body;
use crate::brep::{EdgeName, Lost, VertexName};

impl Body {
    /// The name of every edge, ascending; none on a drawing clipped behind a
    /// plane, which names its faces alone.
    pub fn edge_names(&self) -> Vec<EdgeName> {
        self.exact()
            .map(|exact| ascending(exact.edge_names()))
            .unwrap_or_default()
    }

    /// The name of every vertex, ascending; none on a drawing clipped behind
    /// a plane.
    pub fn vertex_names(&self) -> Vec<VertexName> {
        self.exact()
            .map(|exact| ascending(exact.vertex_names()))
            .unwrap_or_default()
    }

    /// What became of the edge a name was given to: nothing when the body
    /// still finds it, by its faces and its ends. On a drawing clipped behind
    /// a plane, which names no edge, every name is gone.
    pub fn lost(&self, name: &EdgeName) -> Option<Lost> {
        self.exact()
            .map_or(Some(Lost::Gone), |exact| exact.lost(name))
    }
}

fn ascending<T: Clone + Ord>(names: &[T]) -> Vec<T> {
    let mut names = names.to_vec();
    names.sort();
    names
}
