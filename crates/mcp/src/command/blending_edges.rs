//! Edges of the part rounded or chamfered, and such a step changed.

use larissa_part::history::BlendShape;
use larissa_part::{Files, Formula, Operation, PartDocument, is_a_blend_size};
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::body_names;
use crate::matter::{laid, laid_again};
use crate::measures::{Size, kept_or};
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;
use crate::steps;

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

/// Changes a fillet or a chamfer of edges already made, in one more step of the history that one undo takes back. The step keeps its number and its place, and what is left out stays as it stands now. Answers the `step` changed and the `volume` of the whole part in cubic millimetres. A size the faces have no room for is laid at the most they give, with a note `blend_reduced`.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeEdgeBlend {
    /// The number of the step, as blend_edges answered it and describe_part lists it.
    step: usize,
    /// The names of all the edges to blend, in place of those it blends. They are those of the part before the step, which describe_body gives with `before_step`: an edge the step rounded is on the part no more.
    edges: Option<Vec<String>>,
    /// "fillet" for a round, "chamfer" for a flat.
    shape: Option<Shape>,
    /// In millimetres: the radius of a fillet, or how far back a chamfer cuts each face.
    size: Option<Size>,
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
            let size = a_size(document, &self.size)?;
            let shape = self.shape.into();
            laid(attempt, Operation::Blend { edges, shape, size })
        })
    }
}

fn a_size(document: &PartDocument, asked: &Size) -> Result<Formula, Refusal> {
    let (size, millimeters) = asked.read_length(document)?;
    match is_a_blend_size(millimeters) {
        true => Ok(size),
        false => Err(Refusal::NotAboveZero(millimeters)),
    }
}

impl Carried for ChangeEdgeBlend {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let number = steps::operation(document, self.step)?;
            let Some(Operation::Blend { shape, size, .. }) = document.raised_as(number) else {
                return Err(Refusal::NotABlend(self.step));
            };
            if self.edges.is_none() && self.shape.is_none() && self.size.is_none() {
                return Err(Refusal::NoBlendValue);
            }
            let edges = match &self.edges {
                None => document.edges_before(number),
                Some(names) => {
                    let before = document.step_reopened(number);
                    body_names::edges(before.body(), names).map_err(|refusal| match refusal {
                        Refusal::NoSuchEdge(edge) => Refusal::NoSuchEdgeBefore {
                            edge,
                            step: self.step,
                        },
                        other => other,
                    })?
                }
            };
            if edges.is_empty() {
                return Err(Refusal::NothingNamed);
            }
            let to = Operation::Blend {
                edges,
                shape: self.shape.map_or(*shape, Into::into),
                size: match &self.size {
                    Some(asked) => kept_or(a_size(document, asked)?, size),
                    None => size.clone(),
                },
            };
            if document.blend_stands_as(number, &to) {
                return Err(Refusal::StepAlreadySo(self.step));
            }
            laid_again(attempt, number, to)
        })
    }
}
