//! What « Mesurer » holds of a 3D body from one frame to the next:
//! what the hand is on, the vertex or edge a distance started from, what the
//! view writes of the last measure, and every reading made since the tool was
//! taken, which its palette lists. The input fills it and the view draws it;
//! nothing of it reaches the part.

use glam::DVec3;
use larissa_part::{PartDocument, Shown};
use larissa_prefs::config::UnitDisplay;
use larissa_solid::{Body, EdgeName, Element, VertexName};

use crate::screens::sketch::{SketchEditor, Tool};

/// How much smaller than its distance a reach along an axis is to be none:
/// the ends of a distance come out of a search, and a reach of their rounding
/// is not written.
const NONE_ALONG: f64 = 1e-9;

#[derive(Default)]
pub(crate) struct PartMeasure {
    /// What the hand is on this frame, lit.
    pub(crate) lit: Option<Under>,
    /// The vertex or edge a distance started from, waiting for the second.
    pub(crate) first: Option<Element>,
    /// What the view writes of the last measure.
    pub(crate) written: Option<Written>,
    /// What each measure made since the tool was taken wrote, in order.
    pub(crate) listed: Vec<String>,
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

/// An axis of the world a component of a distance runs along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Axis {
    X,
    Y,
    Z,
}

/// A component of a distance: the axis it runs along, what it reads, and the
/// side it is written on.
pub(crate) struct Component {
    pub(crate) axis: Axis,
    pub(crate) text: String,
    pub(crate) side: [DVec3; 2],
}

/// Whether « Mesurer » measures the part: in hand with no sketch open, on a
/// body that is not a mesh, imported or of one's own.
pub(crate) fn offered(editor: &SketchEditor, document: &PartDocument) -> bool {
    editor.tool == Tool::Measure && editor.active_sketch().is_none() && !document.body().is_mesh()
}

/// The body a measure reads: the one drawn, which the history read back to a
/// step, a volume hidden or a step reopened makes other than the part's own.
pub(crate) fn measured<'a>(shown: Option<&'a Shown>, document: &'a PartDocument) -> &'a Body {
    shown.map_or(document.body(), |shown| &shown.body)
}

impl PartMeasure {
    /// Drops the measure under way and what the view writes of it, keeping
    /// the list of what was measured since the tool was taken.
    pub(crate) fn forget(&mut self) {
        let listed = std::mem::take(&mut self.listed);
        *self = PartMeasure {
            listed,
            ..PartMeasure::default()
        };
    }
}

impl Written {
    /// The sides of the staircase from a distance's first point to its
    /// second, along X, then Y, then Z, each with the axis it runs along and
    /// how far: what its components are drawn on. A reach of nothing has no
    /// side.
    pub(crate) fn sides(&self) -> Vec<(Axis, f64, [DVec3; 2])> {
        let Some([from, to]) = self.between else {
            return Vec::new();
        };
        let span = to - from;
        let mut corner = from;
        [
            (Axis::X, DVec3::X),
            (Axis::Y, DVec3::Y),
            (Axis::Z, DVec3::Z),
        ]
        .into_iter()
        .filter_map(|(axis, along)| {
            let reach = span.dot(along);
            let start = corner;
            corner += along * reach;
            (reach.abs() > NONE_ALONG * span.length()).then_some((axis, reach, [start, corner]))
        })
        .collect()
    }

    /// The components of a distance, each written on its side, as a sketch
    /// writes how far across and up a distance reaches.
    pub(crate) fn components(&self, unit: UnitDisplay, figures: u32) -> Vec<Component> {
        (self.sides().into_iter())
            .map(|(axis, reach, side)| Component {
                axis,
                text: unit.in_figures(reach.abs(), figures),
                side,
            })
            .collect()
    }
}
