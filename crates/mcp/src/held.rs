//! What a model holds of the part while it works on it: a step and those it put
//! in after it since, or the whole part. Its work goes on right after them.

use std::borrow::Cow;

use larissa_part::{Hold, Holder, NotHeld, PartDocument, VariableId};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::not_held::{Called, HoldLost, Unheld};
use crate::refusal::Refusal;
use crate::report::Report;
use crate::steps;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Held {
    /// By the number of the operation that opened each: the one asked first,
    /// then those the model put in after it, in order.
    Steps(Vec<u32>),
    WholePart,
}

impl Held {
    /// What that model holds on the part, if anything.
    pub fn of(part: &PartDocument, by: Holder) -> Option<Self> {
        Some(match part.held_by(by)? {
            Hold::WholePart => Self::WholePart,
            Hold::Step(_) => Self::Steps(part.steps_held_by(by)),
        })
    }

    /// Has that model hold the same on `part`, in place of what it held there,
    /// or says why not and leaves that.
    pub fn laid_on(&self, part: &mut PartDocument, by: Holder) -> Result<(), NotHeld> {
        let (hold, joined) = self.asked()?;
        part.hold_with(by, hold, joined)
    }

    /// Why it could not be laid on that part, as the model that held it reads it.
    pub fn lost(part: &PartDocument, why: NotHeld) -> Refusal {
        match why {
            NotHeld::Gone => HoldLost::Gone,
            NotHeld::HeldByAnother(other) => {
                let held = Self::of(part, other);
                HoldLost::ToAnother(held.map_or_else(String::new, |held| held.called(part)))
            }
        }
        .into()
    }

    /// What the model is refused with when the user took it back.
    pub fn taken_back(&self, part: &PartDocument) -> Refusal {
        Refusal::TakenBack(self.called(part))
    }

    /// Whether it covers that step, as one held or as one rested on.
    pub fn covers(&self, part: &PartDocument, step: u32) -> bool {
        match self {
            Self::Steps(steps) => steps
                .iter()
                .any(|held| *held == step || part.rests_on(*held).steps.contains(&step)),
            Self::WholePart => true,
        }
    }

    fn asked(&self) -> Result<(Hold, &[u32]), NotHeld> {
        match self {
            Self::WholePart => Ok((Hold::WholePart, &[])),
            Self::Steps(steps) => match steps.split_first() {
                Some((first, joined)) => Ok((Hold::Step(*first), joined)),
                None => Err(NotHeld::Gone),
            },
        }
    }

    /// Refuses what another model holds.
    pub fn may_be_held(&self, part: &PartDocument, by: Holder) -> Result<(), Refusal> {
        let asked = self.asked();
        match asked.and_then(|(hold, joined)| part.may_hold(by, hold, joined)) {
            Ok(()) => Ok(()),
            Err(NotHeld::HeldByAnother(other)) => Err(by_another(part, other)),
            Err(NotHeld::Gone) => Err(Refusal::NotTaken),
        }
    }

    /// What is left of it on the part as it stands: nothing once the step asked
    /// is gone.
    pub(crate) fn still_in(self, part: &PartDocument) -> Option<Self> {
        let Self::Steps(mut steps) = self else {
            return Some(self);
        };
        let first = steps.first().copied()?;
        steps.retain(|step| part.history.has_step(*step));
        (steps.first() == Some(&first)).then_some(Self::Steps(steps))
    }

    pub(crate) fn joined_by(&mut self, step: u32) {
        if let Self::Steps(steps) = self {
            steps.push(step);
        }
    }

    pub(crate) fn holds(&self, step: u32) -> bool {
        match self {
            Self::Steps(steps) => steps.contains(&step),
            Self::WholePart => true,
        }
    }

    pub(crate) fn names(&self, part: &PartDocument) -> Vec<String> {
        match self {
            Self::Steps(steps) => steps.iter().map(|step| steps::name(part, *step)).collect(),
            Self::WholePart => vec![Called::WholePart.to_string()],
        }
    }

    pub(crate) fn called(&self, part: &PartDocument) -> String {
        self.names(part).join(", ")
    }

    /// The step the work goes on after, by its name; nothing with the whole part
    /// held, whose work goes on at the end.
    pub(crate) fn works_at(&self, part: &PartDocument) -> Option<String> {
        match self {
            Self::Steps(steps) => steps.last().map(|step| steps::name(part, *step)),
            Self::WholePart => None,
        }
    }

    /// The key step in effect a new step goes in after.
    pub(crate) fn works_after(&self, part: &PartDocument) -> Option<usize> {
        match self {
            Self::Steps(steps) => {
                let under = steps.iter().filter_map(|step| part.key_step_under(*step));
                under.max()
            }
            Self::WholePart => None,
        }
    }

    /// Whether that step comes after where the work goes on.
    pub(crate) fn is_before(&self, step: u32, part: &PartDocument) -> bool {
        self.works_after(part)
            .is_some_and(|here| part.key_step_under(step).is_some_and(|at| at > here))
    }

    /// What `hold` answers: what is held, and the rest that is held with it.
    pub(crate) fn told(&self, part: &PartDocument) -> Value {
        let steps: &[u32] = match self {
            Self::Steps(steps) => steps,
            Self::WholePart => &[],
        };
        let under: Vec<_> = steps.iter().map(|step| part.rests_on(*step)).collect();
        let is_under = |step: &u32| under.iter().any(|rests| rests.steps.contains(step));
        let opened = part.history.steps().iter();
        let mut rests_on: Vec<String> = opened
            .filter_map(|step| step.operations().first().copied())
            .filter(|step| is_under(step) && !steps.contains(step))
            .map(|step| steps::name(part, step))
            .collect();
        let is_written_in =
            |id: VariableId| under.iter().any(|rests| rests.variables.contains(&id));
        let variables = part.variables();
        let written = variables.live().filter(|(id, _)| is_written_in(*id));
        rests_on.extend(written.map(|(_, variable)| format!("variable {}", variable.name())));
        json!({ "held": self.names(part), "rests_on": rests_on })
    }
}

/// Lets go of what is held, and answers what it was.
pub(crate) fn released(held: &mut Option<Held>, part: &PartDocument) -> Result<Report, Refusal> {
    let released = held.take().ok_or(Unheld::Nothing)?;
    Ok(Report::answering(
        json!({ "released": released.names(part) }),
    ))
}

/// The part as it stands where a model that holds `held` works.
pub(crate) fn where_it_works<'a>(
    part: &'a PartDocument,
    held: Option<&Held>,
) -> Cow<'a, PartDocument> {
    match held.and_then(|held| held.works_after(part)) {
        Some(here) => Cow::Owned(part.read_through(here)),
        None => Cow::Borrowed(part),
    }
}

pub(crate) fn by_another(part: &PartDocument, other: Holder) -> Refusal {
    let held = Held::of(part, other);
    Unheld::ByAnother {
        held: held.map_or_else(String::new, |held| held.called(part)),
        by: other,
    }
    .into()
}

/// A refusal of what comes later, which says what is held.
pub(crate) fn said_with(refusal: Refusal, part: &PartDocument, held: Option<&Held>) -> Refusal {
    match (refusal, held) {
        (Refusal::Unheld(Unheld::ComesLater(asked)), Some(held)) => Unheld::LeftAlone {
            asked,
            held: held.called(part),
        }
        .into(),
        (refusal, _) => refusal,
    }
}
