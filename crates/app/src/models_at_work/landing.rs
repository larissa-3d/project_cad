//! What a command made of the part, put on the screen while the part is still
//! the one it was tried on.

use larissa_mcp::{Busy, Done, Held, Refusal};
use larissa_part::{Holder, PartDocument};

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
            part: mut made,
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
        if let Some(made) = &mut made {
            made.take_holds_of(&part.doc);
        }
        let after = made.as_ref().unwrap_or(&part.doc);
        let held_there = held
            .as_ref()
            .map_or(Ok(()), |held| may_be_held(held, server, part, after));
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
        self.known.has_seen(server, &part.doc);
        part.doc.release(Holder(server));
        if let Some(held) = &held {
            // It was asked just above whether it may be.
            let _ = held.laid_on(&mut part.doc, Holder(server));
        }
        // An eye opened meanwhile is a change too.
        report.version = Some(part.doc.version());
        Step::Landed(report, held, reply)
    }
}

/// Whether that server may hold it on `after`, the part as it is about to be:
/// another model may have taken it since the command was tried, and the user
/// stays in a sketch for as long as they like, which nothing waits for.
fn may_be_held(
    held: &Held,
    server: u64,
    part: &OpenPart,
    after: &PartDocument,
) -> Result<(), Refusal> {
    held.may_be_held(after, Holder(server))?;
    match is_open_under(held, part, after) {
        true => Err(Refusal::UserBusy(Busy::ReopeningAStep)),
        false => Ok(()),
    }
}
