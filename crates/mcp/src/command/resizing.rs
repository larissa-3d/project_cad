//! A curve drawn to another size about its centre.

use larissa_part::Files;
use larissa_part::dragging::resize_operation;
use larissa_sketch::{Curved, Element, Sketch};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::Carried;
use super::moving::landed_elsewhere;
use crate::measures::{Size, to_units};
use crate::names;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// How near the reach asked the curve has to come out, as a share of it.
const AS_ASKED: f64 = 1e-6;

/// Draws a circle, an arc or an ellipse to another size about its centre, and the drawing settles around it. The size is drawn and not held: set_dimension holds one.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ResizeCurve {
    /// The number of the sketch.
    sketch: u32,
    /// The name of the curve: "circle 1", "arc 1" or "ellipse 1".
    curve: String,
    /// The radius of a circle or an arc, or half the first axis of an ellipse, whose second axis keeps its proportion. In millimetres, above zero.
    reach: Size,
}

impl Carried for ResizeCurve {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let sketch = names::sketch(document, self.sketch)?;
            let drawing = &document.sketches()[sketch];
            let (curve, centre) = curved(drawing, &self.curve)?;
            let name = self.curve.trim();
            // The formula works out a size and is not kept: a size drawn holds
            // nothing.
            let (_, value) = self.reach.read_length(document)?;
            if value <= 0.0 {
                return Err(Refusal::NotAboveZero(value));
            }
            let reach = to_units(document, value);
            let as_asked =
                |sketch: &Sketch| (sketch.reach_now(curve) - reach).abs() <= reach * AS_ASKED;
            if as_asked(drawing) {
                return Err(Refusal::NothingMoved(name.to_string()));
            }
            let stood = drawing.point(centre);
            attempt.apply(resize_operation(sketch, curve, reach))?;
            if !as_asked(&attempt.document().sketches()[sketch]) {
                return Err(Refusal::CannotGo(name.to_string()));
            }
            let mut report = Report::answering(json!({ "resized": name }));
            report.notes = landed_elsewhere(attempt, sketch, &[(centre, stood)]);
            Ok(report)
        })
    }
}

fn curved(drawing: &Sketch, name: &str) -> Result<(Curved, larissa_sketch::PointId), Refusal> {
    match names::element(drawing, name)? {
        Element::Circle(id) => Ok((Curved::Circle(id), drawing.circle(id).center)),
        Element::Arc(id) => Ok((Curved::Arc(id), drawing.arc(id).center)),
        Element::Ellipse(id) => Ok((Curved::Ellipse(id), drawing.ellipses()[id.0].center)),
        Element::Point(_) | Element::Segment(_) => Err(Refusal::NotResizable(name.to_string())),
    }
}
