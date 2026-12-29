//! The number a step goes by, both ways: that of its line in the history the
//! user reads. A section and a change of a circular pattern take no line and
//! shift none.

use larissa_part::history::Line;
use larissa_part::{Operation, PartDocument};

use crate::refusal::Refusal;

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

/// The number the part gave the operation of that step.
pub(crate) fn operation(document: &PartDocument, step: usize) -> Result<u32, Refusal> {
    let position = line(document, step)?.position;
    document
        .history
        .number_at(position)
        .ok_or(Refusal::NoSuchStep(step))
}
