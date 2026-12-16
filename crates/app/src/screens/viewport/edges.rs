//! The edges and vertices of the part as the view draws and picks them: each
//! under its name, an edge through the points the kernel draws it through.

use std::cell::RefCell;
use std::rc::Rc;

use glam::DVec3;
use larissa_solid::{Body, DrawnEdge, DrawnVertex, EdgeName};

use super::ViewportState;

/// How far from an edge on screen, in points, the hand still takes it.
pub const EDGE_REACH: f32 = 6.0;

/// The edges and vertices of the last body asked for. The part's body changes
/// only when it is rebuilt, and drawing its edges costs the kernel a sampling
/// of each; its vertices, read with them, are not named again every frame the
/// hand moves.
#[derive(Default)]
pub(crate) struct DrawnEdges {
    last: RefCell<Option<Drawn>>,
}

struct Drawn {
    body: Body,
    edges: Rc<[DrawnEdge]>,
    vertices: Rc<[DrawnVertex]>,
}

impl DrawnEdges {
    pub(crate) fn of(&self, body: &Body) -> Rc<[DrawnEdge]> {
        self.with_vertices(body).0
    }

    /// The edges and the vertices at once, for one comparison of the body
    /// with the one kept.
    pub(crate) fn with_vertices(&self, body: &Body) -> (Rc<[DrawnEdge]>, Rc<[DrawnVertex]>) {
        let mut last = self.last.borrow_mut();
        let drawn = match last.take() {
            Some(kept) if kept.body == *body => kept,
            _ => Drawn {
                body: body.clone(),
                edges: body.drawn_edges().into(),
                vertices: body.drawn_vertices().into(),
            },
        };
        let both = (Rc::clone(&drawn.edges), Rc::clone(&drawn.vertices));
        *last = Some(drawn);
        both
    }
}

impl ViewportState {
    /// The points the edge of that name is drawn through on `body`, when the
    /// body still names one so.
    pub(crate) fn edge_points(&self, body: &Body, name: &EdgeName) -> Option<Vec<DVec3>> {
        self.edges
            .of(body)
            .iter()
            .find(|edge| edge.name == *name)
            .map(|edge| edge.points.clone())
    }
}
