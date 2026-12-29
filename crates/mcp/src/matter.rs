//! A step of matter tried on the part: raised, turned or blended, refused when
//! it cannot be built or changes nothing, and what is told of it.

use larissa_part::{ExtrusionMode, Operation, PartDocument, same_matter};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use crate::attempt::Attempt;
use crate::names;
use crate::refusal::Refusal;
use crate::report::Report;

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
    mode: Mode,
) -> Result<Report, Refusal> {
    let before = attempt.document().body().volume();
    let report = laid(attempt, operation)?;
    match (
        same_matter(before, attempt.document().body().volume()),
        mode,
    ) {
        (false, _) => Ok(report),
        (true, Mode::Add) => Err(Refusal::AddsNothing),
        (true, Mode::Cut) => Err(Refusal::RemovesNothing),
    }
}

/// Records a step of matter, and answers which it is and what the part now
/// holds.
pub(crate) fn laid(attempt: &mut Attempt<'_>, operation: Operation) -> Result<Report, Refusal> {
    let number = attempt.document().history.next_number();
    attempt.apply(operation)?;
    let document = attempt.document();
    if let Some(reason) = document.declined_because(number) {
        return Err(Refusal::NotBuilt(reason.into()));
    }
    Ok(Report::answering(json!({
        "step": names::step(document, number),
        "volume": volume(document),
    })))
}

/// The matter of the part, in cubic millimetres.
pub(crate) fn volume(document: &PartDocument) -> f64 {
    document.body().volume() * document.scale().powi(3)
}
