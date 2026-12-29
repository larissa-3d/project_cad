//! Matter raised from the areas of a sketch, or taken away: straight along its
//! normal, or turned about an axis.

use larissa_part::{Files, Operation, RevolutionAxis, raises, turns};
use larissa_sketch::ChosenAxis;
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::areas;
use crate::matter::{Mode, raised};
use crate::measures::Size;
use crate::names;
use crate::place::Spot;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// Raises closed areas of a sketch straight along its normal, into matter added to the part or taken out of it, in one step. Answers the `step` and the `volume` of the whole part in cubic millimetres. Refused when nothing would be added or removed. The step follows its sketch, and its variables, when they change.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Extrude {
    /// The number of the sketch the areas are in.
    sketch: u32,
    /// A place inside each area meant, as describe_sketch gives them in `areas`. Left out, the only area the sketch has.
    areas: Option<Vec<Spot>>,
    /// How far, in millimetres, along the normal of the sketch, which describe_sketch gives under `plane`; negative goes the other way. On a face the normal is out of the matter: a pocket is a cut of a negative distance.
    distance: Size,
    /// "add" for matter added, "cut" for matter taken out.
    mode: Mode,
}

/// Turns closed areas of a sketch about an axis lying in it, into matter added to the part or taken out of it, in one step. An area the axis crosses is turned on each side of it. Answers the `step` and the `volume` of the whole part in cubic millimetres. Refused when nothing would be added or removed, and for an area with an ellipse in its outline.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Revolve {
    /// The number of the sketch the areas are in.
    sketch: u32,
    /// A place inside each area meant, as describe_sketch gives them in `areas`. Left out, the only area the sketch has.
    areas: Option<Vec<Spot>>,
    /// What to turn about: a line of the sketch such as "line 5", construction or not, "x axis" or "y axis".
    axis: String,
    /// How far round, in degrees, 360 at most; as a right hand turns about the axis, from the start of a line to its end, and negative the other way.
    angle: Size,
    /// "add" for matter added, "cut" for matter taken out.
    mode: Mode,
}

impl Carried for Extrude {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let sketch = names::sketch(document, self.sketch)?;
            let areas = areas::asked(document, sketch, self.areas.as_deref())?;
            let (distance, millimeters) = self.distance.read(document)?;
            if !raises(millimeters) {
                return Err(Refusal::NoDistanceToRaise);
            }
            let step = Operation::Extrude {
                sketch,
                areas,
                distance,
                mode: self.mode.into(),
            };
            raised(attempt, step, self.mode)
        })
    }
}

impl Carried for Revolve {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let sketch = names::sketch(document, self.sketch)?;
            let areas = areas::asked(document, sketch, self.areas.as_deref())?;
            let axis = match names::line_or_axis(&document.sketches()[sketch], &self.axis)? {
                ChosenAxis::Sketch(axis) => RevolutionAxis::Sketch(axis),
                ChosenAxis::Trait(line) => RevolutionAxis::Segment(line),
            };
            let (angle, degrees) = self.angle.read(document)?;
            if !raises(degrees) {
                return Err(Refusal::NoAngleToTurn);
            }
            if !turns(degrees) {
                return Err(Refusal::PastAWholeTurn(degrees));
            }
            let step = Operation::Revolve {
                sketch,
                areas,
                axis,
                angle,
                mode: self.mode.into(),
            };
            raised(attempt, step, self.mode)
        })
    }
}
