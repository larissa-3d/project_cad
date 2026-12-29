//! A step held while a model works on it, and given back.

use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::held::Held;
use crate::not_held::Unheld;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::steps;
use crate::workplace::Workplace;

/// Holds a step of the part, to work there while the user carries on further on. Nobody else changes it, nor what it rests on, until release; the user can take it back at any time. While it is held, the part is read as it stands just after it, by the names of that place, and each report says so in `working_at`; what is drawn goes into the sketch held; a new sketch, extrusion, revolution, edge blend or section goes in right after it, before the later steps, and is held with it; the next goes after that one. What is not held is left alone. One hold at a time: another takes the place of the first, and opening any part, the same one again too, lets go of it. This is no step of the history. Answers `held`, and `rests_on`, the steps and the variables nobody else changes either.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hold {
    /// "sketch 2", "section 1", or "step 14" as describe_part lists it; a step drawn in a sketch is the sketch it is in. Either step or whole_part.
    step: Option<String>,
    /// True to hold the whole part, which nobody else then changes: the work goes on at its end. Either step or whole_part.
    whole_part: Option<bool>,
}

/// Lets go of what is held, whatever changed since: the work goes on at the end of the part, and the later steps are read again. Answers `released`, what was held. Refused when nothing is.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Release {}

impl Carried for Hold {
    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.hold(|part| match (&self.step, self.whole_part) {
            (Some(name), None | Some(false)) => Ok(Held::Steps(vec![steps::named(part, name)?])),
            (None, Some(true)) => Ok(Held::WholePart),
            _ => Err(Unheld::StepOrWholePart.into()),
        })
    }
}

impl Carried for Release {
    const ONLY_LOOKS: bool = true;

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.release()
    }
}
