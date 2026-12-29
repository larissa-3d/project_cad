//! Edges of the part rounded or chamfered.

use larissa_part::history::BlendShape;
use larissa_part::{Files, Operation, is_a_blend_size};
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::body_names;
use crate::matter::laid;
use crate::measures::Size;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// Rounds or chamfers edges of the part, all at the same size, in one step. Edges inside a corner are filled as those outside are cut. Answers the `step` and the `volume` of the whole part in cubic millimetres. A size the faces have no room for is laid at the most they give, with a note `blend_reduced`.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlendEdges {
    /// The names of the edges, such as "edge 7", as describe_body gives them now.
    edges: Vec<String>,
    /// "fillet" for a round, "chamfer" for a flat.
    shape: Shape,
    /// In millimetres: the radius of a fillet, or how far back a chamfer cuts each face.
    size: Size,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Shape {
    Fillet,
    Chamfer,
}

impl From<Shape> for BlendShape {
    fn from(shape: Shape) -> Self {
        match shape {
            Shape::Fillet => Self::Fillet,
            Shape::Chamfer => Self::Chamfer,
        }
    }
}

impl Carried for BlendEdges {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            if self.edges.is_empty() {
                return Err(Refusal::NothingNamed);
            }
            let edges = body_names::edges(document.body(), &self.edges)?;
            let (size, millimeters) = self.size.read(document)?;
            if !is_a_blend_size(millimeters) {
                return Err(Refusal::NotAboveZero(millimeters));
            }
            let shape = self.shape.into();
            laid(attempt, Operation::Blend { edges, shape, size })
        })
    }
}
