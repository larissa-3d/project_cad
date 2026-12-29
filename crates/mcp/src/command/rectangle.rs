//! A rectangle, as the application's tool draws one.

use larissa_part::{Files, shapes};
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::names;
use crate::place::{Landed, Place};
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// Draws a rectangle along the sketch's axes from one corner to the opposite one: four corner points, four sides, and the three right angles that make it a rectangle, in one step. A corner laid on a point already there joins it. Its width and height are not dimensioned: use set_dimension for that.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DrawRectangle {
    /// The number of the sketch to draw in.
    sketch: u32,
    /// One corner, in millimetres along the sketch's own axes.
    corner: Place,
    /// The corner opposite it. It must differ from the first in both x and y.
    opposite: Place,
    /// Whether the sides only help to draw: they bound no area.
    #[serde(default)]
    construction: bool,
}

impl Carried for DrawRectangle {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let landed = Landed::of(attempt.document(), sketch, &[&self.corner, &self.opposite])?;
            let (corner, opposite) = (landed.given(0), landed.given(1));
            if corner.is_flat_with(opposite) {
                return Err(Refusal::FlatRectangle);
            }
            let laid = shapes::rectangle(
                &attempt.document().sketches()[sketch],
                sketch,
                corner.refers_to.clone(),
                opposite.refers_to.clone(),
                self.construction,
            );
            for step in laid {
                attempt.apply(step)?;
            }
            Ok(Report::making(attempt.drawn_in(sketch)?))
        })
    }
}
