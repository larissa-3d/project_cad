//! What a command made of the part, put on the screen while the part is still
//! the one it was tried on.

use larissa_mcp::{Busy, Refusal};
use larissa_part::Holder;

use super::computing::{Tried, answer_of};
use super::what_they_hold::open_under;
use super::{ModelsAtWork, Step};
use crate::commands;
use crate::screens::OpenPart;
use crate::screens::selected_by_hand::SelectedByHand;

impl ModelsAtWork {
    pub(super) fn land(
        &mut self,
        (rank, by): (u64, Holder),
        Tried { on, made, broke }: Tried,
        part: &mut OpenPart,
    ) -> Step {
        let mut done = match made {
            Ok(done) => done,
            refused => {
                self.callers.answer(rank, answer_of(refused, &on, by));
                return Step::Answered;
            }
        };
        let mut made = done.part.take();
        if let Some(made) = &mut made {
            made.take_holds_of(&part.doc);
        }
        let after = made.as_ref().unwrap_or(&part.doc);
        let held = done.held.as_ref();
        // Another model may have taken it since the command was tried, and the
        // user stays in a sketch for as long as they like, which nothing waits
        // for.
        let held_there = held.map_or(Ok(()), |held| {
            held.may_be_held(after, by)?;
            match open_under(held, part, after) {
                Some(_) if made.is_none() => Err(Refusal::UserBusy(Busy::ReopeningAStep)),
                Some(step) => Err(Refusal::the_user_is_in(after, step)),
                None => Ok(()),
            }
        });
        if let Err(refusal) = held_there {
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
        // Laid again without being let go of, it is one hold, and what is done
        // under it one task.
        match held {
            // It was asked just above whether it may be.
            Some(held) => drop(held.laid_on(&mut part.doc, by)),
            None => part.doc.release(by),
        }
        // An eye opened meanwhile is a change too.
        done.report.version = Some(part.doc.version());
        Step::Landed(Box::new(done), reply)
    }
}
