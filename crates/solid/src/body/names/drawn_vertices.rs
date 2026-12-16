//! Every vertex of a body under its name, where it stands: what a view lights
//! under the cursor for a measure to start or end at.

use glam::DVec3;

use crate::body::{Body, Matter};
use crate::brep::VertexName;

/// A vertex as the view draws it: its name, and where it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnVertex {
    pub name: VertexName,
    pub point: DVec3,
}

impl Body {
    /// Every vertex the body names, once each; none on a drawing clipped
    /// behind a plane or a mesh, which name none.
    pub fn drawn_vertices(&self) -> Vec<DrawnVertex> {
        let Matter::Exact(exact) = &self.matter else {
            return Vec::new();
        };
        let brep = exact.brep();
        exact
            .vertex_names()
            .iter()
            .zip(brep.vertex_ids())
            .map(|(name, vertex)| DrawnVertex {
                name: name.clone(),
                point: brep.vertex(vertex).point,
            })
            .collect()
    }
}
