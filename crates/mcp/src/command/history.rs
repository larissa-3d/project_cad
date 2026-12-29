//! Going back over what was done, and forward again.

use std::num::NonZeroUsize;

use larissa_part::{Files, PartDocument};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::Carried;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// Takes back the last steps of the part, whoever did them. One command is one step. They can be redone until something else is done.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Undo {
    /// How many steps to take back: one when left out.
    times: Option<NonZeroUsize>,
}

/// Does again the last step taken back.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Redo {}

impl Carried for Undo {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        let asked = self.times.map_or(1, NonZeroUsize::get);
        session.change(|attempt| {
            let applied = attempt.document().history.applied();
            let possible = applied - attempt.go_to(applied.saturating_sub(asked));
            if possible < asked {
                return Err(Refusal::NotSoFarBack { asked, possible });
            }
            Ok(where_it_stands(attempt.document()))
        })
    }
}

impl Carried for Redo {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            if !attempt.document().history.can_redo() {
                return Err(Refusal::NothingToRedo);
            }
            attempt.go_to(attempt.document().history.applied() + 1);
            Ok(where_it_stands(attempt.document()))
        })
    }
}

fn where_it_stands(document: &PartDocument) -> Report {
    let history = &document.history;
    Report::answering(json!({
        "steps_in_effect": history.applied(),
        "steps_to_redo": history.operations().len() - history.applied(),
    }))
}
