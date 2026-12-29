//! What a session knows of the part it works on, and says with every command:
//! what the model holds, and the part as it was last told of it. Both are taken
//! from an answer as it is heard, and at no other moment.

use larissa_part::{Files, PartDocument};
use serde_json::json;

use super::in_the_file::in_its_file;
use super::{Open, Session};
use crate::command::Command;
use crate::held::Held;
use crate::not_held::HoldLost;
use crate::part_told::{Changed, PartTold, with_what_changed};
use crate::refusal::Refusal;

#[derive(Default)]
pub(crate) struct Known {
    pub held: Option<Held>,
    /// Whether a window had that hold on its screen: it is of the part there
    /// from then on, ends with it, and is laid nowhere else.
    pub laid: bool,
    /// Nothing before the first answer.
    pub told: Option<PartTold>,
}

impl Known {
    /// What an application answered.
    pub fn hears(&mut self, held: Option<Held>, told: PartTold) {
        self.laid = held.is_some();
        self.held = held;
        self.told = Some(told);
    }

    pub fn lets_go(&mut self) {
        (self.held, self.laid) = (None, false);
    }

    pub fn is_told(&mut self, part: &PartDocument) {
        self.told = Some(PartTold::of(part, self.held.as_ref()));
    }

    /// Why nothing is held any more, which the model is told once.
    fn unheld(&mut self, why: HoldLost, part: &PartDocument) -> Refusal {
        self.lets_go();
        let refusal = with_what_changed(why.into(), self.told.as_ref(), part);
        self.is_told(part);
        refusal
    }

    /// The part being on the screen no more.
    pub fn leaves_the_screen(&mut self, part: &PartDocument) -> Result<(), Refusal> {
        match self.laid {
            true => Err(self.unheld(HoldLost::OffTheScreen, part)),
            false => Ok(()),
        }
    }

    /// What someone else did to the part in its file, `is_a_hold` when what is
    /// held is about to be let go of. Refused once when the step held went.
    pub fn since(&mut self, part: &PartDocument, is_a_hold: bool) -> Result<Changed, Refusal> {
        if let Some(had) = self.held.take() {
            self.held = had.still_in(part);
            if self.held.is_none() {
                return Err(self.unheld(HoldLost::Gone, part));
            }
        }
        let held = self.held.as_ref().filter(|_| !is_a_hold);
        let told = self.told.as_ref();
        Ok(told.map_or(Changed::Nothing, |told| told.since(part, held)))
    }
}

impl<F: Files> Session<F> {
    /// Lets go of what is held and forgets what was told, the work leaving the
    /// part for another: on the screen it is the user's again.
    pub(super) fn let_go(&mut self) {
        let release = Command::read("release", json!({}));
        if self.known.held.is_some()
            && let (Some(Open::OnTheScreen { path, .. }), Ok(release)) = (&self.open, release)
        {
            // An application that does not answer is gone, and what was held of
            // its part with it.
            let path = path.clone();
            let _ = self.give(&path, &release);
        }
        self.known = Known::default();
    }

    /// The part in its file, as the model is told of it by what comes next.
    pub(super) fn is_told_of_the_file(&mut self) -> Result<(), Refusal> {
        self.known.is_told(in_its_file(&mut self.open)?.document());
        Ok(())
    }
}
