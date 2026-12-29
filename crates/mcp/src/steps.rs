//! The number a step goes by, both ways: that of its line in the history the
//! user reads. A section and a change of a circular pattern take no line and
//! shift none.

use larissa_part::history::{Line, StepKind};
use larissa_part::{Operation, PartDocument};

use crate::names;
use crate::not_held::{Called, Unheld};
use crate::refusal::Refusal;
use crate::section_names;

/// The step an operation is in, from the number the part gave it. A change of
/// a pattern goes by the step that laid the pattern, and one folded into the
/// step just done is that step.
pub(crate) fn of(document: &PartDocument, number: u32) -> usize {
    let history = &document.history;
    let Some(position) = history.position_of(number) else {
        return in_effect(document);
    };
    let laid_by = match &history.operations()[position] {
        Operation::PatternChange(change) => history.position_of(change.laid_by),
        _ => None,
    };
    history.line_after(laid_by.unwrap_or(position) + 1)
}

/// The last step in effect, 0 when there is none.
pub(crate) fn in_effect(document: &PartDocument) -> usize {
    document.history.line_after(document.history.applied())
}

/// The line of that step, undone or not.
pub(crate) fn line(document: &PartDocument, step: usize) -> Result<Line, Refusal> {
    document
        .history
        .lines()
        .find(|line| line.number == step)
        .ok_or(Refusal::NoSuchStep(step))
}

/// The number the part gave the operation of that step; refused when the part
/// is read through an earlier one.
pub(crate) fn operation(document: &PartDocument, step: usize) -> Result<u32, Refusal> {
    let position = line(document, step)?.position;
    let number = document.history.number_at(position);
    let number = number.ok_or(Refusal::NoSuchStep(step))?;
    let under = document.step_of(number);
    match under.is_some_and(|under| document.comes_later(under)) {
        true => Err(Unheld::ComesLater(format!("step {step}")).into()),
        false => Ok(number),
    }
}

/// What the step opened by the operation of that number is called: a sketch or
/// a section by its number, any other by that of its line.
pub(crate) fn name(document: &PartDocument, opened_by: u32) -> String {
    let mut steps = document.history.steps().iter();
    let found = steps.find(|step| step.operations().first() == Some(&opened_by));
    let Some(found) = found else {
        return Called::AStepGone.to_string();
    };
    let sections = || (0..).map_while(|rank| document.step_of_section(rank));
    match found.kind() {
        StepKind::Sketch => format!("sketch {}", found.number().unwrap_or_default()),
        StepKind::Section => {
            let rank = sections().position(|section| section == opened_by);
            section_names::of_section(rank.unwrap_or_default())
        }
        _ => format!("step {}", of(document, opened_by)),
    }
}

/// The step of that name, by the number of the operation that opened it: for a
/// stroke, the sketch it is in.
pub(crate) fn named(document: &PartDocument, name: &str) -> Result<u32, Refusal> {
    let not_a_step = || Unheld::NotAStep(name.to_string());
    let (kind, number) = names::kind_and_number(name).ok_or_else(not_a_step)?;
    let found = match kind {
        "sketch" => {
            let number = u32::try_from(number).map_err(|_| not_a_step())?;
            document.step_of_sketch(names::sketch(document, number)?)
        }
        "section" => document.step_of_section(section_names::section(document, number)?.id),
        "step" => {
            if line(document, number)?.undone {
                return Err(Unheld::Undone(number).into());
            }
            return document
                .step_of(operation(document, number)?)
                .ok_or(Unheld::OfNoStep(number).into());
        }
        _ => None,
    };
    Ok(found.ok_or_else(not_a_step)?)
}
