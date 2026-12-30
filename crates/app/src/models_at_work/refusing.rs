//! A change refused on the part shown: counted against the model, and what it
//! wanted to do again of what the user undid, kept for them to allow.

use larissa_mcp::{Answer, Command, NotAgain, Refusal, Unheld};
use larissa_part::{Hold, Holder, PartDocument};

use super::{ModelsAtWork, Step};
use crate::lang::Catalogue;
use crate::screens::OpenPart;
use crate::wording::refused;

/// Why the last thing a model asked was refused.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Why {
    /// The user undid it already, the operation of that number.
    Undone(u32),
    HeldByAnother(Hold),
    #[default]
    Other,
}

impl ModelsAtWork {
    /// `on` is the part the command was tried on, `part` the one shown.
    pub(super) fn refuses(
        &mut self,
        (rank, by, command): (u64, Holder, &Command),
        refusal: Refusal,
        on: &PartDocument,
        part: &OpenPart,
    ) -> Step {
        // Called off or stopped just now, it was answered.
        let Some(reply) = self.callers.answered_by_me(rank) else {
            return Step::Answered;
        };
        if let Refusal::NotAgain(NotAgain::Undone { number, .. }) = &refusal {
            self.wanted_again = Some(*number);
        }
        let why = why(&refusal, &part.doc);
        let refusal = self.callers.counts(by, command, refusal, why);
        reply.with(Answer::refused(refusal, on, by));
        self.wake();
        Step::Answered
    }

    /// Keeps why each blocked model is, in the words of the part it was refused on:
    /// its numbers name nothing once another is shown.
    pub(super) fn say_why_they_are_blocked(&mut self, part: &PartDocument, lang: &Catalogue) {
        let blocked = self.callers.blocked();
        self.said_blocked
            .retain(|by, _| blocked.iter().any(|(blocked, _)| blocked == by));
        for (by, why) in blocked {
            self.said_blocked.entry(by).or_insert_with(|| match why {
                Why::Undone(number) => refused::undone(lang, part, number),
                Why::HeldByAnother(held) => refused::held_by_another(lang, part, held),
                Why::Other => refused::not_taken(lang),
            });
        }
    }

    /// The user lets what that operation did be done again: a model blocked by it
    /// goes on, and one they stopped does not.
    pub fn allow_again(&mut self, number: u32, part: &mut PartDocument) {
        part.allow_again(number);
        self.wanted_again = None;
        self.callers.let_go_on_after(number);
    }
}

/// Whether the user let be done, while it was computed, what it was refused for.
pub(super) fn is_allowed_since(refusal: &Refusal, part: &PartDocument) -> bool {
    match refusal {
        Refusal::NotAgain(NotAgain::Undone { number, .. }) => part.is_allowed_again(*number),
        _ => false,
    }
}

fn why(refusal: &Refusal, part: &PartDocument) -> Why {
    match refusal {
        Refusal::NotAgain(NotAgain::Undone { number, .. }) => Why::Undone(*number),
        Refusal::Unheld(Unheld::ByAnother { by, .. }) => {
            part.held_by(*by).map_or(Why::Other, Why::HeldByAnother)
        }
        _ => Why::Other,
    }
}
