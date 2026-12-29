//! Copies laid across an axis.

use larissa_part::history::MirrorAsked;
use larissa_part::{Files, Operation};
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::copies::{laid, originals};
use crate::names;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// Copies things of a sketch to the other side of an axis, in one step. Each copy is held symmetric to its original and follows it. Erasing an original erases its copy.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Mirror {
    /// The number of the sketch.
    sketch: u32,
    /// The names of what is copied, all kinds together: "line 1", "circle 1", "arc 1", "ellipse 1", "point 3". Each comes with the points it stands on.
    elements: Vec<String>,
    /// What the copy lies across: a line of the sketch, "line 2", or "x axis" or "y axis".
    axis: String,
}

impl Carried for Mirror {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let drawing = &attempt.document().sketches()[sketch];
            let elements = originals(drawing, &self.elements)?;
            let axis = names::line_or_axis(drawing, &self.axis)?;
            let cuts = drawing.corner_cuts().len();
            attempt.apply(Operation::HeldMirror(MirrorAsked {
                sketch,
                elements,
                axis,
            }))?;
            Ok(Report::making(laid(attempt, sketch, cuts)?))
        })
    }
}
