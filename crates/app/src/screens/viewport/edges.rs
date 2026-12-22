//! The edges and vertices of the part as the view draws and picks them: each
//! under its name, an edge through the points the kernel draws it through.

use std::cell::RefCell;
use std::rc::Rc;

use glam::DVec3;
use larissa_solid::{Body, DrawnEdge, DrawnVertex, EdgeName};

use super::ViewportState;

/// How far from an edge on screen, in points, the hand still takes it.
pub const EDGE_REACH: f32 = 6.0;

/// The edges and vertices of the bodies last asked for, the least lately
/// asked first. A part's body changes only when it is rebuilt, and drawing its
/// edges costs the kernel a sampling of each; its vertices, read with them,
/// are not named again every frame the hand moves, nor those of each body of
/// a part read with several.
#[derive(Default)]
pub(crate) struct DrawnEdges {
    kept: RefCell<Vec<Drawn>>,
}

/// How many bodies' edges are kept beside those of a body asked for alone:
/// every body of an assembly of a few dozen, asked for one by one. Every body
/// of the part asked for at once keeps theirs, and theirs alone, more than
/// this as they may be: one asked for alone after them takes none of their room
/// away.
const KEPT: usize = 64;

struct Drawn {
    body: Body,
    edges: Rc<[DrawnEdge]>,
    vertices: Rc<[DrawnVertex]>,
}

/// What is drawn of a body's edges and vertices, shared with the cache.
pub(crate) type EdgesAndVertices = (Rc<[DrawnEdge]>, Rc<[DrawnVertex]>);

impl DrawnEdges {
    pub(crate) fn of(&self, body: &Body) -> Rc<[DrawnEdge]> {
        let mut kept = self.kept.borrow_mut();
        let room = kept.len().max(KEPT);
        let (edges, _) = asked(&mut kept, body);
        let stale = kept.len().saturating_sub(room);
        kept.drain(..stale);
        edges
    }

    /// The edges and the vertices of each of `bodies`, in their order, for
    /// one comparison of each body with the one kept: what is kept of any
    /// other body is dropped.
    pub(crate) fn of_each(&self, bodies: &[Body]) -> Vec<EdgesAndVertices> {
        let mut kept = self.kept.borrow_mut();
        let each = bodies.iter().map(|body| asked(&mut kept, body)).collect();
        let stale = kept.len().saturating_sub(bodies.len());
        kept.drain(..stale);
        each
    }
}

/// The edges and vertices of `body`, worked out only when none are kept for
/// it, and kept as the last asked for.
fn asked(kept: &mut Vec<Drawn>, body: &Body) -> EdgesAndVertices {
    let drawn = match kept.iter().position(|drawn| drawn.body == *body) {
        Some(rank) => kept.remove(rank),
        None => Drawn {
            body: body.clone(),
            edges: body.drawn_edges().into(),
            vertices: body.drawn_vertices().into(),
        },
    };
    let both = (Rc::clone(&drawn.edges), Rc::clone(&drawn.vertices));
    kept.push(drawn);
    both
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
