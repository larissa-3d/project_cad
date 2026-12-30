//! The matter of a part as its steps made it: which faces each one raised or
//! cut, for what names a step to show it where it stands.

use std::collections::BTreeSet;

use larissa_solid::{Body, Declined, Unstable};

use super::PartDocument;
use crate::broken::Broken;
use crate::history::Operation;
use crate::nothing_raised::same_matter;
use crate::outcome::Outcome;
use crate::state::PartState;

impl PartDocument {
    /// Records a change of a step of matter and builds the part again from
    /// that step. A blend step the kernel declines laid that way records
    /// nothing, and the part stands as it did.
    pub(super) fn change_matter(&mut self, change: Operation) -> Option<Outcome> {
        let Operation::EditMatter { raised_by, to } = &change else {
            return None;
        };
        let raised_by = *raised_by;
        let before = matches!(**to, Operation::Blend { .. })
            .then(|| (self.history.clone(), self.state.clone()));
        let made = self.sections_made_if_undone();
        self.history.push(change);
        self.history.notes_how_it_stood(&self.state);
        self.rebuild();
        match (self.declined_because(raised_by), before) {
            (Some(reason), Some((history, state))) => {
                self.history = history;
                self.state = state;
                Some(Outcome::BlendDeclined(reason))
            }
            _ => {
                self.forget_choices_past(made);
                self.changed();
                None
            }
        }
    }

    /// The matter a step of matter would raise or take away, alone, for a
    /// panel to show while it is still open: the same for an addition and a
    /// cut, neither joined to the part nor cut from it, and nothing recorded.
    /// Nothing for another operation, a size that raises nothing, or a tool
    /// the kernel declines.
    pub fn tool_of(&self, operation: &Operation) -> Option<Body> {
        self.state.tool_of(operation)
    }

    /// The faces of the part a step of matter made, by the number of its
    /// operation — nothing for any other step, and nothing when a geometry
    /// cached before the faces were noted leaves them unknown: better none
    /// than another step's.
    pub fn faces_made_by(&self, step: u32) -> Vec<usize> {
        self.state.faces_made(step)
    }

    /// The operation the step of matter of that number is replayed as now:
    /// its latest change, or the operation that raised it, its names said as the
    /// part numbers its things.
    pub fn raised_as(&self, step: u32) -> Option<&Operation> {
        self.read_as(step).or_else(|| self.history.raised_as(step))
    }

    /// The same for any operation in effect, but only where the part reads it
    /// otherwise than it was recorded: under other ranks, or a change left out.
    pub fn read_as(&self, number: u32) -> Option<&Operation> {
        self.state.replay.read.get(&number)
    }

    /// Whether the kernel declined the step of matter of that number: the
    /// part stands as it did before it, and the step is broken.
    pub fn is_declined(&self, step: u32) -> bool {
        self.state.declined.contains_key(&step)
    }

    /// The numbers of the operations in effect that do not hold as the part
    /// stands: a size that comes to nothing it can use, an area the drawing no
    /// longer encloses, or a step the kernel declined. A part opened on its
    /// cached geometry is replayed to know them.
    pub fn broken_steps(&self) -> BTreeSet<u32> {
        let numbers = |state: &PartState| {
            let broken = state.broken.iter();
            broken
                .filter_map(|broken| match broken {
                    Broken::Operation(number) => Some(*number),
                    _ => None,
                })
                .collect()
        };
        match self.state.broken_unread {
            true => numbers(&PartState::rebuild(&self.history)),
            false => numbers(&self.state),
        }
    }

    /// The sketches the matter of the part is made from. One whose steps are
    /// all broken, or do nothing to the part as it stands, is not among them.
    pub fn sketches_in_matter(&self) -> BTreeSet<usize> {
        let broken = self.broken_steps();
        let made_from = |(_, opened_at): (usize, usize)| {
            let number = self.history.number_at(opened_at)?;
            if self.comes_later(number) {
                return None;
            }
            let operation = self.raised_as(number)?;
            let sketch = (0..self.sketches().len()).find(|rank| operation.is_made_from(*rank))?;
            (!broken.contains(&number) && self.does_something(number)).then_some(sketch)
        };
        self.history.key_steps().filter_map(made_from).collect()
    }

    /// Whether the part would be another without that step of matter. Replayed
    /// only when no face it made is left: one that fills a hole flush has none.
    fn does_something(&self, step: u32) -> bool {
        !self.faces_made_by(step).is_empty()
            || !same_matter(self.volume_without(step), self.body().volume())
    }

    /// Why the kernel declined the step of matter of that number, for a
    /// developer to read: nothing on screen says it.
    pub fn declined_because(&self, step: u32) -> Option<Declined> {
        self.state.declined.get(&step).copied()
    }

    /// How the kernel leaned the step of matter of that number, when it built
    /// it though it reads it unstably: a change too small to see may change
    /// what is built, which the user is told (#552).
    pub fn unstable_at(&self, step: u32) -> Option<Unstable> {
        self.state.unstable.get(&step).copied()
    }

    /// How the circular pattern of that number falls short of its count, when
    /// a full turn holds fewer copies than it asks for.
    pub fn capped_at(&self, step: u32) -> Option<crate::copying::Capped> {
        self.state.capped.get(&step).copied()
    }

    /// The size the chamfer or fillet of that number asked and the one its
    /// edge's faces gave, when they gave less.
    pub fn reduced_at(&self, step: u32) -> Option<crate::Reduced> {
        self.state.reduced.get(&step).copied()
    }

    /// The mirrored twins the erase of that number took along beyond the
    /// elements it was given.
    pub fn twins_erased_at(&self, step: u32) -> &[larissa_sketch::Element] {
        self.state
            .twins_erased
            .get(&step)
            .map_or(&[], Vec::as_slice)
    }
}
