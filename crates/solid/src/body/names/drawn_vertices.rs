//! Every vertex of a body under its name, where it stands: what a view lights
//! under the cursor for a measure to start or end at.

use std::collections::BTreeSet;

use glam::DVec3;

use crate::body::{Body, Matter};
use crate::brep::{Surface, VertexName};

/// A vertex as the view draws it: its name, and where it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnVertex {
    pub name: VertexName,
    pub point: DVec3,
}

impl Body {
    /// Every vertex the body names where something is drawn, once each:
    /// where an edge ends, or where a cone comes to a point, though no edge
    /// ends at its apex; never at a pole of a ball or a ring, where the
    /// surface is smooth and nothing is drawn. None on a drawing clipped
    /// behind a plane or a mesh, which name none.
    pub fn drawn_vertices(&self) -> Vec<DrawnVertex> {
        let Matter::Exact(exact) = &self.matter else {
            return Vec::new();
        };
        let brep = exact.brep();
        let ends = brep
            .edge_ids()
            .flat_map(|edge| brep.edge(edge).ends.into_iter().flatten());
        let apexes = brep
            .face_ids()
            .map(|face| brep.face(face))
            .filter(|face| matches!(brep.surface(face.surface), Surface::Cone(_)))
            .flat_map(|face| face.poles.iter().copied());
        let drawn: BTreeSet<_> = ends.chain(apexes).collect();
        exact
            .vertex_names()
            .iter()
            .zip(brep.vertex_ids())
            .filter(|(_, vertex)| drawn.contains(vertex))
            .map(|(name, vertex)| DrawnVertex {
                name: name.clone(),
                point: brep.vertex(vertex).point,
            })
            .collect()
    }
}
