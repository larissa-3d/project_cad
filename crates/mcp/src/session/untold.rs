//! What someone else did to the part and the model was not told: said by the
//! next report, or by refusing once a change made on names that may be old.
//! What the model holds goes with it, for a file may lose the step held.

use larissa_part::{Files, PartDocument};
use serde_json::json;

use super::{Open, Session};
use crate::changed_since::{self, Changed, Told};
use crate::command::Command;
use crate::held::Held;
use crate::refusal::Refusal;
use crate::report::{Note, Report};

/// A change of the part, by the lines of its history, and the version after it.
pub(super) struct Untold {
    version: u64,
    changed: Vec<String>,
}

impl<F: Files> Session<F> {
    /// Lets go of what is held, the work leaving the part for another: on the
    /// screen it is the user's again.
    pub(super) fn let_go(&mut self) {
        self.untold = None;
        let release = Command::read("release", json!({}));
        if self.held.is_some()
            && let (Some(Open::OnTheScreen { path, .. }), Ok(release)) = (&self.open, release)
        {
            // An application that does not answer is gone, and what was held of
            // its part with it.
            let path = path.clone();
            let _ = self.give(&path, &release);
        }
        self.held = None;
    }

    /// Refuses once a change that was made not knowing of it.
    pub(super) fn refuses_what_is_untold(&mut self) -> Result<(), Refusal> {
        match self.untold.take() {
            Some(Untold { version, changed }) => Err(Refusal::ChangedSince {
                version,
                changed: changed.join("; "),
            }),
            None => Ok(()),
        }
    }

    /// The report of the application as the model reads it: a release tells
    /// nothing of what changed, which is kept for the next change, or the next
    /// look.
    pub(super) fn told_by(&mut self, command: &Command, mut report: Report) -> Report {
        if let Some(Untold { changed, .. }) = self.untold.take() {
            report.notes.push(Note::ChangedSince { changed });
        }
        if command.releases() {
            for note in std::mem::take(&mut report.notes) {
                match note {
                    Note::ChangedFurtherOn { changed } => {
                        self.untold = Some(Untold {
                            version: report.version.unwrap_or_default(),
                            changed,
                        });
                    }
                    note => report.notes.push(note),
                }
            }
        }
        report
    }

    /// Takes in what a file found changed did to the part since `was`: refused
    /// when what the model works on may be other than it was told, and kept for
    /// the next report when it is all after the step held.
    pub(super) fn takes_in(&mut self, was: &PartDocument, is_a_hold: bool) -> Result<(), Refusal> {
        let Some(Open::InItsFile(open)) = &self.open else {
            return Ok(());
        };
        let part = open.document();
        let version = part.version();
        let since = |held| changed_since::since(was, part, held);
        let held = self.held.as_ref().filter(|_| !is_a_hold);
        let (mut changed, is_felt) = match since(held) {
            Changed::Nothing => (vec![Told::NoStep.to_string()], true),
            Changed::FurtherOn(changed) => (changed, false),
            Changed::InTheWay(changed) => (changed, true),
        };
        let gone = lost(&mut self.held, was, part);
        changed.extend(gone.map(|held| Told::HeldIsGone(held).to_string()));
        let before = self.untold.take().into_iter().flat_map(|kept| kept.changed);
        let changed = before.chain(changed).collect();
        self.untold = Some(Untold { version, changed });
        match is_felt {
            true => self.refuses_what_is_untold(),
            false => Ok(()),
        }
    }

    /// The same for what only looks, which is told that the part was read again
    /// and reads what is there.
    pub(super) fn looks_past(&mut self, was: Option<PartDocument>) -> Option<Note> {
        self.untold = None;
        let Some(Open::InItsFile(open)) = &mut self.open else {
            return None;
        };
        let was = was?;
        open.was_read_again();
        lost(&mut self.held, &was, open.document()).map(|held| Note::TakenBack { held })
    }

    /// What changed after the step held, once.
    pub(super) fn says_what_changed_further_on(&mut self) -> Option<Note> {
        let Untold { changed, .. } = self.untold.take()?;
        Some(Note::ChangedFurtherOn { changed })
    }
}

/// Lets go of what is held when the part has it no more, and says what it was.
fn lost(held: &mut Option<Held>, was: &PartDocument, now: &PartDocument) -> Option<String> {
    let had = held.take()?;
    *held = had.clone().still_in(now);
    held.is_none().then(|| had.called(was))
}
