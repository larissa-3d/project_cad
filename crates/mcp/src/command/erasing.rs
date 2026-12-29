//! Taking away what is drawn, measured or held.

use larissa_part::{Files, erasure_of};
use larissa_sketch::{Selection, Sketch};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::Carried;
use super::corners::followed;
use crate::attempt::Attempt;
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
            let (erased, notes) = taken_away(attempt, self.sketch, &self.of, names::erasable)?;
            let mut report = Report::answering(json!({ "erased": erased }));
            report.notes = notes;
            Ok(report)
        })
    }
}

/// Erases the things named, each read by `read`, as one step: the names of what
/// went as asked, once each, and what went besides.
pub(super) fn taken_away(
    attempt: &mut Attempt<'_>,
    sketch: u32,
    asked: &[String],
    read: impl Fn(&Sketch, &str) -> Result<Selection, Refusal>,
) -> Result<(Vec<String>, Vec<Note>), Refusal> {
    let sketch = names::sketch(attempt.document(), sketch)?;
    let before = attempt.document().sketches()[sketch].clone();
    let mut selection = Vec::new();
    let mut erased = Vec::new();
    for name in asked {
        let named = read(&before, name)?;
        if !selection.contains(&named) {
            selection.push(named);
            erased.push(name.trim().to_string());
        }
    }
    let erasure = erasure_of(sketch, &selection).ok_or(Refusal::NothingNamed)?;
    followed(attempt.apply(erasure)?)?;
    let after = &attempt.document().sketches()[sketch];
    let names = gone::besides(&erased, &before, after, |name| name);
    let notes = match names.is_empty() {
        true => Vec::new(),
        false => vec![Note::AlsoErased { names }],
    };
    Ok((erased, notes))
}
