//! The shapes drawn in a sketch.

use larissa_part::{Files, Operation};
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::names;
use crate::place::Place;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// Draws a straight line between two places of a sketch. An end laid on a point already there joins it, and one laid on a curve or an axis is held on it.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DrawLine {
    /// The number of the sketch to draw in.
    sketch: u32,
    from: Place,
    to: Place,
    /// Whether the line only helps to draw: it bounds no area.
    #[serde(default)]
    construction: bool,
}

impl Carried for DrawLine {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let start = self.from.landing(attempt.document(), sketch)?;
            let end = self.to.landing(attempt.document(), sketch)?;
            if start.is_at(&end) {
                return Err(Refusal::NoLength);
            }
            attempt.apply(Operation::AddSegment {
                sketch,
                start: start.refers_to,
                end: end.refers_to,
                construction: self.construction,
            })?;
            Ok(Report::making(attempt.drawn_in(sketch)?))
        })
    }
}
