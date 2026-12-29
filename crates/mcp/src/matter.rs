//! A step of matter tried on the part: raised, turned or blended, or one of
//! them changed; refused when it cannot be built or changes nothing, and what
//! is told of it.

use larissa_part::{ExtrusionMode, Operation, PartDocument, same_matter};
use larissa_solid::Body;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use crate::attempt::Attempt;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::steps;

/// Whether the matter is added to the part, or taken out of it.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Mode {
    Add,
    Cut,
}

impl From<Mode> for ExtrusionMode {
    fn from(mode: Mode) -> Self {
        match mode {
            Mode::Add => Self::Add,
            Mode::Cut => Self::Cut,
        }
    }
}

/// Records a step that raises or turns areas. One that leaves the part with the
/// matter it had is refused, where the panel records it and says so.
pub(crate) fn raised(
    attempt: &mut Attempt<'_>,
    operation: Operation,
    mode: ExtrusionMode,
) -> Result<Report, Refusal> {
    let without = attempt.document().body().volume();
    let report = laid(attempt, operation)?;
    does_something(without, attempt.document(), mode)?;
    Ok(report)
}

/// Records a step of matter, and answers which it is and what the part now
/// holds.
pub(crate) fn laid(attempt: &mut Attempt<'_>, operation: Operation) -> Result<Report, Refusal> {
    let number = attempt.document().history.next_number();
    attempt.apply(operation)?;
    built(attempt.document(), number)
}

/// Records a change of the step raised or turned by the operation of that
/// number, judged against the part without that step as the panel judges it.
pub(crate) fn raised_again(
    attempt: &mut Attempt<'_>,
    number: u32,
    to: Operation,
    mode: ExtrusionMode,
) -> Result<Report, Refusal> {
    let without = attempt.document().volume_without(number);
    let report = laid_again(attempt, number, to)?;
    does_something(without, attempt.document(), mode)?;
    Ok(report)
}

/// Records a change of the step of matter of that number, and answers as the
/// step did.
pub(crate) fn laid_again(
    attempt: &mut Attempt<'_>,
    number: u32,
    to: Operation,
) -> Result<Report, Refusal> {
    attempt.apply(Operation::EditMatter {
        raised_by: number,
        to: Box::new(to),
    })?;
    built(attempt.document(), number)
}

fn built(document: &PartDocument, number: u32) -> Result<Report, Refusal> {
    if let Some(reason) = document.declined_because(number) {
        return Err(Refusal::NotBuilt(reason.into()));
    }
    Ok(Report::answering(json!({
        "step": steps::of(document, number),
        "volume": volume(document.body(), document.scale()),
    })))
}

fn does_something(
    without: f64,
    document: &PartDocument,
    mode: ExtrusionMode,
) -> Result<(), Refusal> {
    match (same_matter(without, document.body().volume()), mode) {
        (false, _) => Ok(()),
        (true, ExtrusionMode::Add) => Err(Refusal::AddsNothing),
        (true, ExtrusionMode::Cut) => Err(Refusal::RemovesNothing),
    }
}

/// How much matter a body of the part holds, in cubic millimetres.
pub(crate) fn volume(body: &Body, scale: f64) -> f64 {
    body.volume() * scale.powi(3)
}
