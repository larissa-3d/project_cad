//! Taking away what is drawn, measured or held.

use larissa_part::{Files, erasure_of};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::Carried;
use crate::gone;
use crate::names;
use crate::refusal::Refusal;
use crate::report::{Note, Report};
use crate::session::Session;

/// Erases things of a sketch, in one step. What leans on them goes too, and a note `also_erased` names it: a point takes the lines and curves that end on it, a line its dimensions and its rules, an original its mirrored twin. The ends of a line erased stay. The numbers of dimensions and rules close up afterwards: describe the sketch again before naming one.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Erase {
    /// The number of the sketch.
    sketch: u32,
    /// The names of what goes, all kinds together: "line 2", "point 5", "circle 1", "arc 1", "ellipse 1", "dimension 3", "rule 2", "cut 1". The origin cannot be erased.
    of: Vec<String>,
}

impl Carried for Erase {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let before = attempt.document().sketches()[sketch].clone();
            let mut selection = Vec::new();
            let mut erased = Vec::new();
            for name in &self.of {
                let named = names::erasable(&before, name)?;
                if !selection.contains(&named) {
                    selection.push(named);
                    erased.push(name.trim().to_string());
                }
            }
            attempt.apply(erasure_of(sketch, &selection).ok_or(Refusal::NothingNamed)?)?;
            let after = &attempt.document().sketches()[sketch];
            let names = gone::besides(&erased, &before, after, |name| name);
            let mut report = Report::answering(json!({ "erased": erased }));
            if !names.is_empty() {
                report.notes.push(Note::AlsoErased { names });
            }
            Ok(report)
        })
    }
}
