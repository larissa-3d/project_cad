//! What « Mesurer » holds of an imported body from one frame to the next:
//! what the hand is on, the vertex or edge a distance started from, and what
//! the view writes of the last measure. The input fills it and the view draws
//! it; nothing of it reaches the part.

use glam::DVec3;
use larissa_solid::{EdgeName, Element, VertexName};

#[derive(Default)]
pub(crate) struct PartMeasure {
    /// What the hand is on this frame, lit.
    pub(crate) lit: Option<Under>,
    /// The vertex or edge a distance started from, waiting for the second.
    pub(crate) first: Option<Element>,
    /// What the view writes of the last measure.
    pub(crate) written: Option<Written>,
}

/// What of the body lies under the hand: a vertex where it stands, an edge,
/// or a face of the part, with where the ray met it and the triangles it is
/// drawn with there.
#[derive(Clone, Debug)]
pub(crate) enum Under {
    Vertex {
        name: VertexName,
        at: DVec3,
    },
    Edge(EdgeName),
    Face {
        face: usize,
        at: DVec3,
        drawn: Vec<[DVec3; 3]>,
    },
}

/// A pill the view writes: what it says, the point of the world it stands
/// at, and for a distance the two nearest points the dashed line joins, the
/// first pick's first.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Written {
    pub(crate) text: String,
    pub(crate) at: DVec3,
    pub(crate) between: Option<[DVec3; 2]>,
}
