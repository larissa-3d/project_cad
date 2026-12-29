//! What a command made of the part, put on the screen while the part is still
//! the one it was tried on.

use larissa_mcp::{Busy, Done, Refusal};

use super::computing::{Tried, answer_of};
use super::what_each_knows::is_open_under;
use super::{ModelsAtWork, Step};
use crate::commands;
use crate::screens::OpenPart;
use crate::screens::selected_by_hand::SelectedByHand;

impl ModelsAtWork {
    pub(super) fn land(
        &mut self,
        (rank, server): (u64, u64),
        Tried { on, made, broke }: Tried,
        part: &mut OpenPart,
    ) -> Step {
        let Done {
            mut report,
            part: made,
            held,
            ..
        } = match made {
            Ok(done) => done,
            refused => {
                self.known.is_told(server, &on, &refused);
                self.callers.answer(rank, answer_of(refused));
                return Step::Answered;
            }
        };
        // Refused at once, the user staying in a sketch for as long as they
        // like: nothing is waited for.
        let after = made.as_ref().unwrap_or(&part.doc);
        if held
            .as_ref()
            .is_some_and(|held| is_open_under(held, part, after))
        {
            let refusal = Refusal::UserBusy(Busy::ReopeningAStep);
            self.callers.answer(rank, refusal.into());
            return Step::Answered;
        }
        // Called off or stopped just now, it does not land.
        let Some(reply) = self.callers.answered_by_me(rank) else {
            return Step::Answered;
        };
        if let Some(made) = made {
            commands::land(part, made);
            SelectedByHand::follow(part);
            self.broken.takes_in(broke, &part.doc);
        }
        self.known.has_seen(server, &part.doc);
        self.known.holds_now(server, held.as_ref(), &mut part.doc);
        // An eye opened meanwhile is a change too.
        report.version = Some(part.doc.version());
        Step::Landed(report, held, reply)
    }
}
