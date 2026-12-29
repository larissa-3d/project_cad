//! What a session knows of the part it works on, and says with every command:
//! what the model holds, and the part as it was last told of it. Both are taken
//! from an answer as it is heard, and at no other moment. What was told is kept
//! for each part the session worked on.

use std::path::{Path, PathBuf};

use larissa_part::{Files, PartDocument};
use serde_json::json;

use super::in_the_file::in_its_file;
use super::{Open, Session};
use crate::application::Given;
use crate::command::Command;
use crate::held::Held;
use crate::not_held::HoldLost;
use crate::part_told::{Changed, PartTold, with_what_changed};
use crate::refusal::Refusal;
use crate::report::Note;

#[derive(Default)]
pub(crate) struct Known {
    pub held: Option<Held>,
    /// Whether a window had that hold on its screen: it is of the part there
    /// from then on, ends with it, and is laid nowhere else.
    pub laid: bool,
    /// Whether the user stopped the model since it took that hold, which is over
    /// and not told yet.
    is_stopped: bool,
    /// Nothing before the first answer.
    pub told: Option<PartTold>,
}

/// A part worked on before another, and what the model knew of it.
pub(super) struct Left {
    path: PathBuf,
    /// The same STL file in another unit is another part.
    mm_per_unit: Option<f64>,
    known: Known,
}

impl Known {
    /// What an application answered.
    pub fn hears(&mut self, held: Option<Held>, told: PartTold) {
        self.lets_go();
        self.laid = held.is_some();
        self.held = held;
        self.told = Some(told);
    }

    pub fn lets_go(&mut self) {
        (self.held, self.laid, self.is_stopped) = (None, false, false);
    }

    pub fn is_stopped(&mut self) {
        self.is_stopped = self.held.is_some();
    }

    pub fn is_told(&mut self, part: &PartDocument) {
        self.told = Some(PartTold::of(part, self.held.as_ref()));
    }

    /// Whether what is held is only where a window has it, if one still does: it
    /// is over in the file, and a window that does not have it lays it no more.
    pub fn is_laid_no_more(&self) -> bool {
        self.held.is_some() && (self.laid || self.is_stopped)
    }

    /// Why nothing is held any more, which the model is told once.
    fn unheld(&mut self, why: Refusal, part: &PartDocument) -> Refusal {
        self.lets_go();
        let refusal = with_what_changed(why, self.told.as_ref(), part);
        self.is_told(part);
        refusal
    }

    /// The same of what is laid no more, the part being in its file.
    pub fn ended(&mut self, part: &PartDocument) -> Refusal {
        let why = match &self.held {
            Some(held) if self.is_stopped => held.taken_back(part),
            _ => HoldLost::OffTheScreen.into(),
        };
        self.unheld(why, part)
    }

    /// What someone else did to the part in its file, `is_a_hold` when what is
    /// held is about to be let go of. Refused once when the step held went.
    pub fn since(&mut self, part: &PartDocument, is_a_hold: bool) -> Result<Changed, Refusal> {
        if let Some(had) = self.held.take() {
            self.held = had.still_in(part);
            if self.held.is_none() {
                return Err(self.unheld(HoldLost::Gone.into(), part));
            }
        }
        let held = self.held.as_ref().filter(|_| !is_a_hold);
        let told = self.told.as_ref();
        Ok(told.map_or(Changed::Nothing, |told| told.since(part, held)))
    }

    /// What the model is told of the part in its file as it opens it, which lets
    /// go of what it held there.
    pub fn as_it_opens(&mut self, part: &PartDocument) -> Option<Note> {
        let since = match self.is_laid_no_more() {
            true => Err(self.ended(part)),
            false => self.since(part, true),
        };
        self.lets_go();
        match since {
            Err(why) => Some(Note::HoldEnded {
                why: why.to_string(),
            }),
            Ok(Changed::Nothing) => None,
            Ok(Changed::FurtherOn(changed) | Changed::InTheWay(changed)) => {
                Some(Note::ChangedSince { changed })
            }
        }
    }
}

impl<F: Files> Session<F> {
    /// The work goes to that part, or stays on it when it is the open one.
    pub(super) fn goes_to(&mut self, path: &Path, mm_per_unit: Option<f64>) {
        let is_it = |open: &Open| {
            open.mm_per_unit() == mm_per_unit && self.files.is_same_file(open.path(), path)
        };
        if !self.open.as_ref().is_some_and(is_it) {
            self.leaves_the_part();
            self.known = self.known_of(path, mm_per_unit).unwrap_or_default();
        }
    }

    /// Lets go of what is held, the work leaving the part for another: on the
    /// screen it is the user's again. What was told of it is kept.
    pub(super) fn leaves_the_part(&mut self) {
        let mut known = std::mem::take(&mut self.known);
        let Some(open) = &self.open else {
            return;
        };
        let (path, mm_per_unit) = (open.path().to_path_buf(), open.mm_per_unit());
        if known.laid {
            self.releases(&path, &mut known);
        }
        known.lets_go();
        self.left.push(Left {
            path,
            mm_per_unit,
            known,
        });
    }

    /// What was told of a part worked on before, which is no more one left.
    pub(super) fn known_of(&mut self, path: &Path, mm_per_unit: Option<f64>) -> Option<Known> {
        let is_it = |left: &Left| {
            left.mm_per_unit == mm_per_unit && self.files.is_same_file(&left.path, path)
        };
        let place = self.left.iter().position(is_it)?;
        Some(self.left.swap_remove(place).known)
    }

    /// Gives back to the user what is held on the screen. What no window heard
    /// is owed. Hands back what one refused it with, when it did not have it.
    fn releases(&mut self, path: &Path, known: &mut Known) -> Option<Given> {
        let released = self.gives_of_itself("release", path, known);
        if released.is_err() {
            let unheard = Known {
                held: known.held.take(),
                laid: true,
                ..Known::default()
            };
            self.owed.push((path.to_path_buf(), unheard));
        }
        released.ok()
    }

    /// Gives again each release that no window heard. A part no more on the
    /// screen took what was held of it along. Refused when the open part is
    /// still not given back: a command would not be heard there either.
    pub(super) fn gives_back_what_it_owes(&mut self) -> Result<(), Refusal> {
        let mut still_owed = Ok(());
        for (path, known) in std::mem::take(&mut self.owed) {
            let Some(shown) = self.application.shows(&self.files, &path) else {
                continue;
            };
            let path = shown.path.clone();
            if let Err(refusal) = self.gives_of_itself("release", &path, &known) {
                let is_it = |open: &Open| self.files.is_same_file(open.path(), &path);
                if self.open.as_ref().is_some_and(is_it) {
                    still_owed = Err(refusal);
                }
                self.owed.push((path, known));
            }
        }
        still_owed
    }

    /// What the model is told of the part on the screen as it opens it, which
    /// lets go of what it held there. The window alone knows what changed: it is
    /// asked only when something was told before, and one that does not answer
    /// keeps nobody from opening the part, the next command telling it then.
    pub(super) fn news_of_the_screen(&mut self, path: &Path) -> Vec<Note> {
        let mut known = std::mem::take(&mut self.known);
        let news = self.news_since(path, &mut known);
        self.known = known;
        news
    }

    fn news_since(&mut self, path: &Path, known: &mut Known) -> Vec<Note> {
        if known.is_laid_no_more() {
            match self.releases(path, known) {
                Some(Given::RefusedOnce { said, held, told }) => {
                    known.hears(held, told);
                    return vec![Note::HoldEnded { why: said }];
                }
                // It just left the screen: the next command says so.
                Some(Given::NotDone { .. }) => return Vec::new(),
                Some(Given::Done(_)) | None => {}
            }
        }
        known.lets_go();
        let is_it = |(owed, _): &(PathBuf, Known)| self.files.is_same_file(owed, path);
        if known.told.is_none() || self.owed.iter().any(is_it) {
            return Vec::new();
        }
        match self.gives_of_itself("describe_variables", path, known) {
            Ok(Given::Done(made)) => {
                known.hears(made.held, made.told);
                made.report.notes
            }
            _ => Vec::new(),
        }
    }

    /// Has the application do what the model did not ask by itself.
    fn gives_of_itself(
        &mut self,
        name: &str,
        path: &Path,
        known: &Known,
    ) -> Result<Given, Refusal> {
        let command = Command::read(name, json!({}))?;
        let application = &mut self.application;
        application.give(path, &command, known, &self.called_off)
    }

    /// The part in its file, as the model is told of it by what comes next.
    pub(super) fn is_told_of_the_file(&mut self) -> Result<(), Refusal> {
        self.known.is_told(in_its_file(&mut self.open)?.document());
        Ok(())
    }
}
