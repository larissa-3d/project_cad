//! A point, and a line drawn out from its middle.

use larissa_part::{Files, Operation, PointRef};
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::names;
use crate::place::Landed;
use crate::place::Place;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// Lays a point in a sketch. Laid on a curve or an axis, it is held there; laid on nothing, it is free. It is refused where a point is already.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DrawPoint {
    /// The number of the sketch to draw in.
    sketch: u32,
    /// Where to lay it, in millimetres along the sketch's own axes.
    at: Place,
}

impl Carried for DrawPoint {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let landing = self.at.landing(attempt.document(), sketch)?;
            let (position, on) = match landing.refers_to {
                PointRef::Existing(point) => {
                    return Err(Refusal::PointThere(names::of_element(
                        larissa_sketch::Element::Point(point),
                    )));
                }
                PointRef::New(position) => (position, Vec::new()),
                PointRef::Held { at, on } => (at, on),
            };
            attempt.apply(Operation::AddPoint {
                sketch,
                position,
                on,
            })?;
            Ok(Report::making(attempt.drawn_in(sketch)?))
        })
    }
}

/// Draws a straight line that grows equally on both sides of its middle: from the middle to the end, and as far again beyond it. A rule holds the middle halfway along the line. An end laid on a point already there joins it.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DrawSymmetricLine {
    /// The number of the sketch to draw in.
    sketch: u32,
    /// The middle of the line, in millimetres along the sketch's own axes.
    middle: Place,
    /// One end of the line. The other lies the same distance on the far side of the middle.
    end: Place,
    /// Whether the line only helps to draw: it bounds no area.
    #[serde(default)]
    construction: bool,
}

impl Carried for DrawSymmetricLine {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let landed = Landed::of(attempt.document(), sketch, &[&self.middle, &self.end])?;
            if landed.given(0).is_at(landed.given(1)) {
                return Err(Refusal::NoLength);
            }
            let drawn = Operation::AddSymmetricSegment {
                sketch,
                middle: landed.given(0).refers_to.clone(),
                end: landed.given(1).refers_to.clone(),
                construction: self.construction,
            };
            attempt.apply(drawn)?;
            Ok(Report::making(attempt.drawn_in(sketch)?))
        })
    }
}
