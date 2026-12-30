//! A step put in among the steps of the part, after the key step it is read
//! through and the blends standing on that one, rather than after the last.
//!
//! The operation opening it is numbered last, as everything recorded is, so
//! undo takes it back first: only its place among the steps is not the end.

use super::{History, Operation, StepKind};

impl History {
    /// Where a step put in after the `key_step`th key step in effect goes among
    /// the steps: right before the next one, after the blends standing on that
    /// one — at the end past the last.
    pub(crate) fn place_after(&self, key_step: usize) -> usize {
        self.place_of_key_step(key_step + 1)
            .unwrap_or(self.steps.len())
    }

    /// Records an operation opening a step of that kind, the step put in where
    /// [`Self::place_after`] says. What was undone is dropped first, as for
    /// anything recorded.
    pub(crate) fn insert_after(&mut self, key_step: usize, kind: StepKind, operation: Operation) {
        self.drop_what_was_undone();
        let at = self.place_after(key_step);
        let mut step = self.open(kind);
        let recorded = self.recorded();
        step.record(self.number(operation));
        self.steps.insert(at, step);
        self.settle_layouts(recorded, None);
    }

    /// The numbers of the operations that opened the steps of that kind, in
    /// the order they were made: a sketch's or a section's rank here is what
    /// every operation names it by.
    pub(crate) fn made(&self, kind: StepKind) -> Vec<u32> {
        kind.in_the_order_made(&self.steps)
            .into_iter()
            .map(|(number, _)| number)
            .collect()
    }
}
