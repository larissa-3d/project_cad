//! An extrusion or a revolution already made given other values, its place in
//! the part kept: what the panel reopened on the step applies.

use std::collections::BTreeSet;

use larissa_part::{Files, Formula, Operation, PartDocument};
use larissa_sketch::Area;
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use super::extruding::{an_angle, axis_of, far_enough};
use crate::areas;
use crate::matter::{Mode, raised_again};
use crate::measures::{Size, kept_or};
use crate::place::Spot;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;
use crate::steps;

/// Changes an extrusion already made, in one more step of the history that one undo takes back. The step keeps its number and its place, what is left out stays as it stands now, and the steps after it are built again on it: notes say which no longer hold. Answers the `step` changed and the `volume` of the whole part in cubic millimetres. Refused when the step would add or remove nothing, or cannot be built.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeExtrusion {
    /// The number of the step, as extrude answered it and describe_part lists it.
    step: usize,
    /// How far, in millimetres, along the normal of its sketch; negative goes the other way.
    distance: Option<Size>,
    /// A place inside each area meant, in place of those it stands on, in the same sketch.
    areas: Option<Vec<Spot>>,
    /// "add" for matter added, "cut" for matter taken out.
    mode: Option<Mode>,
}

/// Changes a revolution already made, in one more step of the history that one undo takes back. The step keeps its number and its place, what is left out stays as it stands now, and the steps after it are built again on it: notes say which no longer hold. Answers the `step` changed and the `volume` of the whole part in cubic millimetres. Refused when the step would add or remove nothing, or cannot be built.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeRevolution {
    /// The number of the step, as revolve answered it and describe_part lists it.
    step: usize,
    /// How far round, in degrees, 360 at most either way.
    angle: Option<Size>,
    /// What to turn about, in the same sketch: a line such as "line 5", "x axis" or "y axis".
    axis: Option<String>,
    /// A place inside each area meant, in place of those it stands on, in the same sketch.
    areas: Option<Vec<Spot>>,
    /// "add" for matter added, "cut" for matter taken out.
    mode: Option<Mode>,
}

impl Carried for ChangeExtrusion {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let number = steps::operation(document, self.step)?;
            let Some(
                standing @ Operation::Extrude {
                    sketch,
                    areas,
                    distance,
                    mode,
                },
            ) = document.raised_as(number)
            else {
                return Err(Refusal::NotAnExtrusion(self.step));
            };
            if self.distance.is_none() && self.areas.is_none() && self.mode.is_none() {
                return Err(Refusal::NoExtrusionValue);
            }
            let mode = self.mode.map_or(*mode, Into::into);
            let to = Operation::Extrude {
                sketch: *sketch,
                areas: areas_or(document, *sketch, self.areas.as_deref(), areas)?,
                distance: size_or(document, self.distance.as_ref(), distance, far_enough)?,
                mode,
            };
            if to == *standing {
                return Err(Refusal::StepAlreadySo(self.step));
            }
            raised_again(attempt, number, to, mode)
        })
    }
}

impl Carried for ChangeRevolution {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let number = steps::operation(document, self.step)?;
            let Some(
                standing @ Operation::Revolve {
                    sketch,
                    areas,
                    axis,
                    angle,
                    mode,
                },
            ) = document.raised_as(number)
            else {
                return Err(Refusal::NotARevolution(self.step));
            };
            if self.angle.is_none()
                && self.axis.is_none()
                && self.areas.is_none()
                && self.mode.is_none()
            {
                return Err(Refusal::NoRevolutionValue);
            }
            let mode = self.mode.map_or(*mode, Into::into);
            let to = Operation::Revolve {
                sketch: *sketch,
                areas: areas_or(document, *sketch, self.areas.as_deref(), areas)?,
                axis: match &self.axis {
                    Some(name) => axis_of(&document.sketches()[*sketch], name)?,
                    None => *axis,
                },
                angle: size_or(document, self.angle.as_ref(), angle, an_angle)?,
                mode,
            };
            if to == *standing {
                return Err(Refusal::StepAlreadySo(self.step));
            }
            raised_again(attempt, number, to, mode)
        })
    }
}

/// The size asked, or the one that stands: left out, or written alike.
fn size_or(
    document: &PartDocument,
    asked: Option<&Size>,
    standing: &Formula,
    check: impl Fn(f64) -> Result<(), Refusal>,
) -> Result<Formula, Refusal> {
    match asked {
        None => Ok(standing.clone()),
        Some(size) => {
            let (written, value) = size.read(document)?;
            check(value)?;
            Ok(kept_or(written, standing))
        }
    }
}

/// The areas asked, or those that stand: left out, or the same ones whatever
/// the places they were named by.
fn areas_or(
    document: &PartDocument,
    sketch: usize,
    asked: Option<&[Spot]>,
    standing: &[Area],
) -> Result<Vec<Area>, Refusal> {
    let Some(places) = asked else {
        return Ok(standing.to_vec());
    };
    let areas = areas::asked(document, sketch, Some(places))?;
    let now = document.areas_standing(sketch, standing);
    let none_lost = now.len() == standing.len();
    let ranks = |of: Vec<usize>| of.into_iter().collect::<BTreeSet<usize>>();
    let same = ranks(now) == ranks(document.areas_standing(sketch, &areas));
    Ok(match none_lost && same {
        true => standing.to_vec(),
        false => areas,
    })
}
