//! What the models hold on the part shown, against what their sessions say that
//! they hold as a command comes.
//!
//! A hold is on the part itself, and ends with it. One the session took in the
//! file is laid; one that was laid before and is not there any more was taken
//! back, or went with the part it was on.

use std::collections::BTreeMap;

use larissa_mcp::{Held, HoldLost, PartTold, Refusal, with_what_changed};
use larissa_part::{Holder, PartDocument};

use super::callers::{Callers, Session};
use crate::screens::OpenPart;

/// What the user took back from each, until its session says no more that it
/// holds it: an answer that tells it may be lost.
#[derive(Default)]
pub(super) struct WhatTheyHold {
    taken_back: BTreeMap<Holder, TakenBack>,
}

struct TakenBack {
    held: Held,
    how: How,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum How {
    /// The user took that alone, which the next command tells the model as it is
    /// carried out.
    ByTheUser,
    /// By « Arrêter »: whatever command comes next is refused, one that only looks
    /// too.
    ByAStop,
    /// The same, blocked by what it was refused: the user took nothing back.
    Blocked,
}

impl WhatTheyHold {
    /// At the top of a frame: a server gone holds nothing any more, and one that
    /// was stopped or blocked gives back what it held.
    pub fn follow(&mut self, part: Option<&mut OpenPart>, callers: &Callers) {
        self.taken_back
            .retain(|Holder(server), _| callers.is_there(*server));
        let Some(part) = part else {
            return;
        };
        for holder in part.doc.holders() {
            let Holder(server) = holder;
            if !callers.is_there(server) {
                part.doc.release(holder);
            } else if !callers.is_at_work(server) {
                let how = match callers.is_stopped(server) {
                    true => How::ByAStop,
                    false => How::Blocked,
                };
                self.takes(holder, &mut part.doc, how);
            }
        }
    }

    /// Gives the user what that model holds, which its next command tells it.
    /// Hands back what it was.
    pub fn takes_back(&mut self, by: Holder, part: &mut PartDocument) -> Option<Held> {
        self.takes(by, part, How::ByTheUser)
    }

    fn takes(&mut self, by: Holder, part: &mut PartDocument, how: How) -> Option<Held> {
        let held = Held::of(part, by)?;
        part.release(by);
        let taken = TakenBack {
            held: held.clone(),
            how,
        };
        self.taken_back.insert(by, taken);
        Some(held)
    }

    pub fn taken_back_from(&self, by: Holder) -> Option<&Held> {
        self.taken_back.get(&by).map(|taken| &taken.held)
    }

    /// Takes in what a session says of itself with a command on the part shown,
    /// and lays what it holds; or says, once, why it holds nothing any more.
    pub fn hears(
        &mut self,
        by: Holder,
        Session { held, laid }: Session,
        told: Option<&PartTold>,
        part: &mut OpenPart,
    ) -> Result<(), Refusal> {
        if held.is_none() || !laid {
            self.taken_back.remove(&by);
        }
        let taken = self.taken_back.get(&by);
        let refusal = taken.and_then(|taken| match taken.how {
            How::ByTheUser => None,
            How::ByAStop => Some(taken.held.taken_back(&part.doc)),
            How::Blocked => Some(HoldLost::Blocked.into()),
        });
        if let Some(refusal) = refusal {
            return Err(with_what_changed(refusal, told, &part.doc));
        }
        let is_known = self.taken_back.contains_key(&by) || part.doc.held_by(by).is_some();
        let Some(held) = held.filter(|_| !is_known) else {
            return Ok(());
        };
        let lost = if laid {
            HoldLost::PartClosed.into()
        } else if open_under(&held, part, &part.doc).is_some() {
            HoldLost::OpenOnTheScreen.into()
        } else {
            match held.laid_on(&mut part.doc, by) {
                Ok(()) => return Ok(()),
                Err(why) => Held::lost(&part.doc, why),
            }
        };
        Err(with_what_changed(lost, told, &part.doc))
    }
}

/// The step the user is in that would be held with it, `after` being the part it
/// would be held on: the sketch open, or what a panel was reopened on.
pub(super) fn open_under(held: &Held, part: &OpenPart, after: &PartDocument) -> Option<u32> {
    let sketch = part.editor.active_sketch();
    let section = part.viewport.section().and_then(|section| section.editing);
    let matter = part.extrusion.reopened.as_ref();
    let steps = [
        sketch.and_then(|sketch| after.step_of_sketch(sketch)),
        section.and_then(|section| after.step_of_section(section)),
        matter.map(|reopened| reopened.raised_by),
        part.blend.reopened,
    ];
    let mut open = steps.into_iter().flatten();
    open.find(|step| held.covers(after, *step))
}
