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
        step.record(self.number(operation));
        self.steps.insert(at, step);
    }

    /// Lays the steps out as `old` lays out those they were written from: the
    /// steps of each taken in the order they were made, `old`'s in effect
    /// only. What compaction writes, step for step in the order things were
    /// done, so keeps the order of the part. Left as they are when the two do
    /// not answer step for step.
    pub(crate) fn arranged_as(&mut self, old: &History) {
        let openings = |history: &History| -> Vec<(u32, usize)> {
            let mut made: Vec<(u32, usize)> = history
                .steps
                .iter()
                .enumerate()
                .filter_map(|(at, step)| Some((*step.operations().first()?, at)))
                .filter(|(number, _)| history.in_effect(*number))
                .collect();
            made.sort_unstable();
            made
        };
        let (was, now) = (openings(old), openings(self));
        if was.len() != now.len() || now.len() != self.steps.len() {
            return;
        }
        let mut places: Vec<(usize, usize)> = was
            .iter()
            .zip(&now)
            .map(|((_, there), (_, here))| (*there, *here))
            .collect();
        places.sort_unstable();
        self.steps = places
            .into_iter()
            .map(|(_, here)| self.steps[here].clone())
            .collect();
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
