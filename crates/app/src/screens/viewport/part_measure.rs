//! What « Mesurer » holds of a 3D body from one frame to the next: what the
//! hand is on, the vertex or edge a distance started from, what the view
//! writes of the last measure, and what that measure read, which its palette
//! shows row by row. The input fills it and the view draws it; nothing of it
//! reaches the part.

use glam::DVec3;
use larissa_mcp::Thing;
use larissa_part::{PartDocument, Shown};
use larissa_prefs::config::UnitDisplay;
use larissa_solid::{Body, EdgeName, Element, VertexName};

use crate::lang::Catalogue;
use crate::screens::sketch::{SketchEditor, Tool};

/// How much smaller than its distance a reach along an axis is to be none:
/// the ends of a distance come out of a search, and a reach of their rounding
/// is not written.
const NONE_ALONG: f64 = 1e-9;

#[derive(Default)]
pub(crate) struct PartMeasure {
    /// What the hand is on this frame, lit.
    pub(crate) lit: Option<Under>,
    /// The rank among the bodies [`measured`] of the one what is lit is of:
    /// two bodies number their vertices, edges and faces alike.
    pub(crate) lit_on: usize,
    /// The vertex or edge a distance started from, waiting for the second,
    /// with the rank of its body among those [`measured`].
    pub(crate) first: Option<(usize, Element)>,
    /// What the last measure was picked on, in the order it was: one thing, or
    /// the two a distance runs between.
    pub(crate) picked: Vec<Thing>,
    /// What the view writes of the last measure.
    pub(crate) written: Option<Written>,
    /// What the last measure read, which the palette shows.
    pub(crate) reading: Option<Reading>,
}

/// What a measure read: an edge picked alone, its length; two picks, their
/// two nearest points, the first pick's first; a face, its area and how far
/// round it runs, where an edge does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Reading {
    Length(f64),
    Distance([DVec3; 2]),
    Face { area: f64, perimeter: Option<f64> },
}

/// A row of the palette: the axis it reads along, for a component of a
/// distance, its label and its value as written.
pub(crate) struct Row {
    pub(crate) along: Option<Axis>,
    pub(crate) label: String,
    pub(crate) value: String,
}

/// What of a body lies under the hand: a vertex where it stands, an edge,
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

impl Under {
    /// The same as a model is told of it, on the body of that rank.
    pub(crate) fn named(&self, body: usize) -> Thing {
        match self {
            Self::Vertex { name, .. } => Thing::Corner {
                body,
                corner: name.clone(),
            },
            Self::Edge(edge) => Thing::Edge {
                body,
                edge: edge.clone(),
            },
            Self::Face { face, .. } => Thing::Face { body, face: *face },
        }
    }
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

/// Whether « Mesurer » measures the part: in hand with no sketch open, on
/// bodies that are not a mesh, imported or of one's own.
pub(crate) fn offered(editor: &SketchEditor, document: &PartDocument) -> bool {
    editor.tool == Tool::Measure && editor.active_sketch().is_none() && !of_a_mesh(document)
}

/// Whether the part holds a mesh, which has no face to measure.
pub(crate) fn of_a_mesh(document: &PartDocument) -> bool {
    document.bodies().iter().any(Body::is_mesh)
}

/// The bodies a measure reads, in the order they are drawn: the one drawn,
/// which the history read back to a step, a volume hidden or a step reopened
/// makes other than the part's own; every body of a part read with several.
pub(crate) fn measured<'a>(shown: Option<&'a Shown>, document: &'a PartDocument) -> &'a [Body] {
    shown.map_or(document.bodies(), |shown| std::slice::from_ref(&shown.body))
}

impl PartMeasure {
    /// Lights what the hand is on, on the body of that rank, or nothing.
    pub(crate) fn light(&mut self, under: Option<(usize, Under)>) {
        (self.lit_on, self.lit) = match under {
            Some((body, under)) => (body, Some(under)),
            None => (0, None),
        };
    }

    /// The body what is lit is of, among `bodies`, those [`measured`].
    pub(crate) fn lit_body<'a>(&self, bodies: &'a [Body]) -> Option<&'a Body> {
        self.lit.as_ref().and(bodies.get(self.lit_on))
    }

    /// The palette's rows for the reading made now: a length, or a distance,
    /// with its reaches along X, Y and Z, a reach of nothing written as none
    /// in the distance's own unit, « — » where nothing is read, and nothing read
    /// at all shown as a length; or a face's area and perimeter.
    pub(crate) fn rows(&self, lang: &Catalogue, unit: UnitDisplay, figures: u32) -> Vec<Row> {
        let none = || lang.t("measure.row.none");
        let length = |millimetres: f64| unit.in_figures(millimetres, figures);
        let row = |along, key: &str, value| Row {
            along,
            label: lang.t(key),
            value,
        };
        let (headline, reaches) = match self.reading {
            Some(Reading::Face { area, perimeter }) => {
                return vec![
                    row(
                        None,
                        "measure.row.area",
                        unit.surface_in_figures(area, figures),
                    ),
                    row(
                        None,
                        "measure.row.perimeter",
                        perimeter.map_or_else(none, length),
                    ),
                ];
            }
            None => (row(None, "measure.row.length", none()), [None, None, None]),
            Some(Reading::Length(read)) => (
                row(None, "measure.row.length", length(read)),
                [None, None, None],
            ),
            Some(Reading::Distance([from, to])) => {
                let span = to - from;
                let reach = |along: f64| match along.abs() > NONE_ALONG * span.length() {
                    true => Some(length(along.abs())),
                    false => Some(unit.unit_for(span.length()).in_figures(0.0, figures)),
                };
                let distance = row(None, "measure.row.distance", length(span.length()));
                (distance, [reach(span.x), reach(span.y), reach(span.z)])
            }
        };
        let axes = [
            (Axis::X, "measure.row.x"),
            (Axis::Y, "measure.row.y"),
            (Axis::Z, "measure.row.z"),
        ];
        let components = (axes.into_iter().zip(reaches))
            .map(|((axis, key), reach)| row(Some(axis), key, reach.unwrap_or_else(none)));
        std::iter::once(headline).chain(components).collect()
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
