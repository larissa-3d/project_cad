//! The steps the models hold while they work on them: taken, given back, and
//! what stands in the way of the hand. In memory alone, never in the file.

use std::collections::{BTreeMap, BTreeSet};

use super::PartDocument;
use crate::history::{Author, UnderAHold};

/// Which model holds something. Whoever hands them out says what they mean.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Holder(pub u64);

/// What a model holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    /// The step opened by the operation of that number, and what it rests on.
    Step(u32),
    WholePart,
}

/// What stood in the way of a gesture: the hold itself, and not the step under
/// it that was touched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeldOff {
    pub by: Holder,
    pub hold: Hold,
}

/// Why a hold was not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotHeld {
    /// The part has no step opened by that number.
    Gone,
    /// Another holds the step, one that rests on it or one it rests on, or one
    /// of the two is the whole part.
    HeldByAnother(Holder),
}

/// The hold of a model, and the steps it put in since, which it holds too.
#[derive(Clone, Debug)]
pub(super) struct Taken {
    pub(super) hold: Hold,
    joined: Vec<u32>,
    /// The task of what it did there, by its number, once something was done.
    task: Option<u32>,
}

impl Taken {
    /// Each step held, the one asked first; none for the whole part.
    pub(super) fn steps(&self) -> impl Iterator<Item = u32> + '_ {
        let first = match self.hold {
            Hold::Step(step) => Some(step),
            Hold::WholePart => None,
        };
        first.into_iter().chain(self.joined.iter().copied())
    }

    fn worked_under(&self) -> UnderAHold {
        let after = match self.hold {
            Hold::Step(step) => Some(step),
            Hold::WholePart => None,
        };
        UnderAHold {
            after,
            task: self.task,
        }
    }

    pub(super) fn is_of_the_whole_part(&self) -> bool {
        self.hold == Hold::WholePart
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Holds {
    /// One a model.
    pub(super) taken: BTreeMap<Holder, Taken>,
    /// Why the last gesture refused was, until it is asked.
    pub(super) held_off: Option<HeldOff>,
    /// Whose copy this is.
    copy_of: Option<Holder>,
    /// What a model did, the user took out and lets be done again.
    pub(super) allowed: BTreeSet<u32>,
}

impl PartDocument {
    /// Takes a hold in place of the one that model had, if any, or says why not
    /// and leaves that one. Two steps that only rest on the same one can be held
    /// side by side. Taken again without a release, it is one hold, and what is
    /// done under it one task.
    pub fn hold(&mut self, by: Holder, held: Hold) -> Result<(), NotHeld> {
        self.hold_with(by, held, &[])
    }

    /// The same with the steps that `joined` the one held, those the model put
    /// in after it: the hold covers them all. One that is gone is left out.
    pub fn hold_with(&mut self, by: Holder, held: Hold, joined: &[u32]) -> Result<(), NotHeld> {
        self.may_hold(by, held, joined)?;
        let mut joined = joined.to_vec();
        joined.retain(|step| self.history.has_step(*step));
        let task = self.task_under(by, held);
        let taken = Taken {
            hold: held,
            joined,
            task,
        };
        self.holds.taken.insert(by, taken);
        Ok(())
    }

    /// Whether that model may take that hold, nothing being taken.
    pub fn may_hold(&self, by: Holder, held: Hold, joined: &[u32]) -> Result<(), NotHeld> {
        if let Hold::Step(step) = held
            && !self.history.has_step(step)
        {
            return Err(NotHeld::Gone);
        }
        let asked = Taken {
            hold: held,
            joined: joined.to_vec(),
            task: None,
        };
        let mut others = self.holds.taken.iter().filter(|(other, _)| **other != by);
        match others.find(|(_, taken)| self.overlap(taken, &asked)) {
            Some((other, _)) => Err(NotHeld::HeldByAnother(*other)),
            None => Ok(()),
        }
    }

    /// Gives back what that model holds, if anything.
    pub fn release(&mut self, by: Holder) {
        self.holds.taken.remove(&by);
    }

    pub fn held_by(&self, by: Holder) -> Option<Hold> {
        self.holds.taken.get(&by).map(|taken| taken.hold)
    }

    /// The steps that model holds, the one asked first, then those it put in
    /// since; none when it holds the whole part, or nothing.
    pub fn steps_held_by(&self, by: Holder) -> Vec<u32> {
        let taken = self.holds.taken.get(&by);
        taken.into_iter().flat_map(Taken::steps).collect()
    }

    /// The models that hold something.
    pub fn holders(&self) -> Vec<Holder> {
        self.holds.taken.keys().copied().collect()
    }

    /// The hold that covers the step of that number, as the one held or as one
    /// it rests on.
    pub fn who_holds(&self, step: u32) -> Option<HeldOff> {
        self.holds
            .taken
            .iter()
            .find(|(_, taken)| {
                taken.is_of_the_whole_part() || taken.steps().any(|held| self.is_on(held, step))
            })
            .map(|(by, taken)| HeldOff {
                by: *by,
                hold: taken.hold,
            })
    }

    /// Why the last gesture refused was refused, given once.
    pub fn take_held_off(&mut self) -> Option<HeldOff> {
        self.holds.held_off.take()
    }

    /// Whether a gesture was refused for a hold since [`Self::take_held_off`]
    /// was last asked: what recorded nothing leaves what it was made with open.
    pub fn was_held_off(&self) -> bool {
        self.holds.held_off.is_some()
    }

    /// The part with no hold on it, for a model to work in: what it does there
    /// is free, and is held against the part's own holds where it lands.
    pub fn copy_to_work_on(&self) -> Self {
        Self {
            holds: Holds::default(),
            ..self.clone()
        }
    }

    /// The same for that model, which others may be beside: what they hold holds
    /// it off there as it does the hand. What is recorded there is its own, and
    /// it undoes and redoes there what models did.
    pub fn copy_to_work_on_as(&self, by: Holder) -> Self {
        let mut copy = self.clone();
        let hold = self.holds.taken.get(&by).map(Taken::worked_under);
        copy.release(by);
        copy.holds.held_off = None;
        copy.holds.copy_of = Some(by);
        copy.history.worked_by(Author::Model, hold);
        copy
    }

    /// Takes over the holds of `before`, the part this one takes the place of,
    /// as [`Self::keep_holds_of`] does, and goes back into the user's hands.
    pub fn take_holds_of(&mut self, before: &Self) {
        self.keep_holds_of(before);
        self.holds.copy_of = None;
        self.history.worked_by(Author::User, None);
    }

    /// The task done here under that hold of that model, if anything was.
    fn task_under(&self, by: Holder, held: Hold) -> Option<u32> {
        if self.holds.copy_of == Some(by) {
            return self.history.task_at_work();
        }
        let taken = self.holds.taken.get(&by);
        taken.filter(|taken| taken.hold == held)?.task
    }

    /// Holds what is held on `before`, but for what is on a step gone, and with
    /// the task begun here if it is not there yet. The
    /// version goes on from that part's, past it when this one is another,
    /// however far it was undone and redone since the copy was made.
    pub fn keep_holds_of(&mut self, before: &Self) {
        let mut holds = before.holds.clone();
        for (by, taken) in &mut holds.taken {
            taken.task = taken.task.or_else(|| self.task_under(*by, taken.hold));
        }
        holds.copy_of = self.holds.copy_of;
        self.holds = holds;
        let history = &self.history;
        self.holds.taken.retain(|_, taken| {
            taken.joined.retain(|step| history.has_step(*step));
            match taken.hold {
                Hold::Step(step) => history.has_step(step),
                Hold::WholePart => true,
            }
        });
        let raised = u64::from(!self.is_unchanged_since(before));
        self.version = self.version.max(before.version + raised);
    }

    fn overlap(&self, one: &Taken, other: &Taken) -> bool {
        if one.is_of_the_whole_part() || other.is_of_the_whole_part() {
            return true;
        }
        one.steps().any(|one| {
            let mut others = other.steps();
            others.any(|other| self.is_on(one, other) || self.is_on(other, one))
        })
    }

    /// Whether `step` is `under`, or rests on it.
    pub(super) fn is_on(&self, step: u32, under: u32) -> bool {
        step == under || self.rests_on(step).steps.contains(&under)
    }
}
