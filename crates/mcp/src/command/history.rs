//! Going back over what was done, and forward again; and the history rewritten
//! as what still describes the part.

use std::num::NonZeroUsize;

use larissa_part::PartDocument;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::Carried;
use crate::describing;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::steps;
use crate::workplace::Workplace;

/// Takes back the last things done to the part, whoever did them, one command at a time; a section and a change of a circular pattern count, though they take no step number. They can be redone until something else is done. Answers `undone`, what went, the last first, each its `kind` and its `step` when it has one; `steps_in_effect`, the number of the last step left; and `steps_to_redo`, how many times redo can go. While a step is held, what the user did elsewhere is not taken back.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Undo {
    /// How many to take back: one when left out.
    times: Option<NonZeroUsize>,
}

/// Does again the last thing taken back. Answers `redone`, its `kind` and its `step` when it has one, then `steps_in_effect` and `steps_to_redo`, as undo.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Redo {}

/// Puts the part as it stood just after a step, the sections and the changes of a pattern done right after it kept. The later steps can be redone until something else is done; a step taken back is gone forward to the same way. Answers `steps_in_effect` and `steps_to_redo`, as undo.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GoBackToStep {
    /// The number of the step to stand at, as describe_part lists it.
    step: usize,
}

/// Rewrites the history as the steps that still describe the part, which stays as it is: what was moved, erased or changed on the way is no longer told. This cannot be undone, and nothing taken back can be redone (redo) any more. The steps are numbered again, and the points, lines and curves of a sketch may change names: read describe_part and describe_sketch again. A drawing may take more steps than before, a rectangle coming back side by side. Answers `steps_before` and `steps_in_effect`, how many steps were in effect and how many are now. Refused while something is held, and on a part open in the application, where the user alone compacts it.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CompactHistory {}

impl Carried for Undo {
    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        let asked = self.times.map_or(1, NonZeroUsize::get);
        workplace.change(|attempt| {
            let applied = attempt.document().history.applied();
            let left = attempt.go_to(applied.saturating_sub(asked))?;
            let possible = applied - left;
            if possible < asked {
                return Err(Refusal::NotSoFarBack { asked, possible });
            }
            let undone = (left..applied).rev();
            Ok(standing_after(attempt.document(), "undone", undone))
        })
    }
}

impl Carried for Redo {
    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.change(|attempt| {
            if !attempt.document().history.can_redo() {
                return Err(Refusal::NothingToRedo);
            }
            let applied = attempt.document().history.applied();
            let now = attempt.go_to(applied + 1)?;
            Ok(standing_after(attempt.document(), "redone", applied..now))
        })
    }
}

impl Carried for GoBackToStep {
    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.change(|attempt| {
            let line = steps::line(attempt.document(), self.step)?;
            if line.current {
                return Err(Refusal::AlreadyAtStep(self.step));
            }
            attempt.go_to(line.back_to)?;
            Ok(Report::answering(where_it_stands(attempt.document())))
        })
    }
}

impl Carried for CompactHistory {
    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.may_compact()?;
        workplace.change(|attempt| {
            let document = attempt.document();
            if !document.history.can_compact() {
                return Err(Refusal::NothingToCompact);
            }
            let before = steps::in_effect(document);
            attempt.compact()?;
            Ok(Report::answering(json!({
                "steps_before": before,
                "steps_in_effect": steps::in_effect(attempt.document()),
            })))
        })
    }
}

/// Where the part stands, and what the operations at those places are, which
/// went or came back.
fn standing_after(
    document: &PartDocument,
    what: &str,
    moved: impl Iterator<Item = usize>,
) -> Report {
    let mut said = where_it_stands(document);
    said[what] = moved
        .map(|position| moved_over(document, position))
        .collect();
    Report::answering(said)
}

fn moved_over(document: &PartDocument, position: usize) -> Value {
    let history = &document.history;
    let operation = &history.operations()[position];
    let mut said = json!({ "kind": describing::kind_of(operation) });
    if !operation.takes_no_line() {
        said["step"] = json!(history.line_after(position + 1));
    }
    said
}

fn where_it_stands(document: &PartDocument) -> Value {
    let history = &document.history;
    json!({
        "steps_in_effect": steps::in_effect(document),
        "steps_to_redo": history.operations().len() - history.applied(),
    })
}
