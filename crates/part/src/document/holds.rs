//! The steps the models hold while they work on them: taken, given back, and
//! what stands in the way of the hand. In memory alone, never in the file.

use std::collections::BTreeMap;

use super::PartDocument;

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

#[derive(Clone, Debug, Default)]
pub(super) struct Holds {
    /// One a model.
    pub(super) taken: BTreeMap<Holder, Hold>,
    /// Why the last gesture refused was, until it is asked.
    pub(super) held_off: Option<HeldOff>,
}

impl PartDocument {
    /// Takes a hold in place of the one that model had, if any, or says why not
    /// and leaves that one. Two steps that only rest on the same one can be held
    /// side by side.
    pub fn hold(&mut self, by: Holder, held: Hold) -> Result<(), NotHeld> {
        if let Hold::Step(step) = held
            && !self.history.has_step(step)
        {
            return Err(NotHeld::Gone);
        }
        let others = self.holds.taken.iter().filter(|(other, _)| **other != by);
        for (other, taken) in others {
            if self.overlap(*taken, held) {
                return Err(NotHeld::HeldByAnother(*other));
            }
        }
        self.holds.taken.insert(by, held);
        Ok(())
    }

    /// Gives back what that model holds, if anything.
    pub fn release(&mut self, by: Holder) {
        self.holds.taken.remove(&by);
    }

    pub fn held_by(&self, by: Holder) -> Option<Hold> {
        self.holds.taken.get(&by).copied()
    }

    /// The hold that covers the step of that number, as the one held or as one
    /// it rests on.
    pub fn who_holds(&self, step: u32) -> Option<HeldOff> {
        self.holds
            .taken
            .iter()
            .find(|(_, hold)| match hold {
                Hold::WholePart => true,
                Hold::Step(held) => self.is_on(*held, step),
            })
            .map(|(by, hold)| HeldOff {
                by: *by,
                hold: *hold,
            })
    }

    /// Why the last gesture refused was refused, given once.
    pub fn take_held_off(&mut self) -> Option<HeldOff> {
        self.holds.held_off.take()
    }

    /// The part with no hold on it, for a model to work in: what it does there
    /// is free, and is held against the part's own holds where it lands.
    pub fn copy_to_work_on(&self) -> Self {
        Self {
            holds: Holds::default(),
            ..self.clone()
        }
    }

    /// Takes over the holds of `before`, the part this one takes the place of,
    /// but for those whose step is gone. The version goes on from that part's
    /// when this one is another, however far it was undone and redone since the
    /// copy was made.
    pub fn take_holds_of(&mut self, before: &Self) {
        self.holds = before.holds.clone();
        let history = &self.history;
        self.holds.taken.retain(|_, hold| match hold {
            Hold::Step(step) => history.has_step(*step),
            Hold::WholePart => true,
        });
        if !self.is_unchanged_since(before) {
            self.version = self.version.max(before.version + 1);
        }
    }

    fn overlap(&self, one: Hold, other: Hold) -> bool {
        match (one, other) {
            (Hold::Step(one), Hold::Step(other)) => {
                self.is_on(one, other) || self.is_on(other, one)
            }
            _ => true,
        }
    }

    /// Whether `step` is `under`, or rests on it.
    fn is_on(&self, step: u32, under: u32) -> bool {
        step == under || self.rests_on(step).steps.contains(&under)
    }
}
