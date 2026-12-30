//! A step of matter changed after it was raised: what it is replayed as.

use std::collections::BTreeMap;

use super::{History, Operation};

impl History {
    /// Every change in effect of each step of matter, by the number of the step,
    /// each with its own, the last first.
    pub(crate) fn every_change_in_effect(&self) -> BTreeMap<u32, Vec<(u32, &Operation)>> {
        let mut changes: BTreeMap<u32, Vec<(u32, &Operation)>> = BTreeMap::new();
        for (position, operation) in self.last_in_effect() {
            if let Operation::EditMatter { raised_by, to } = operation
                && self.stands_for(*raised_by, to)
            {
                let changes = changes.entry(*raised_by).or_default();
                changes.push((self.numbers[position], to));
            }
        }
        changes
    }

    /// The latest change in effect of each step of matter changed since it
    /// was raised, by the number of the operation that raised it. A change
    /// that would turn the step into another shape, which a file can carry,
    /// is no change of it.
    pub fn changes_in_effect(&self) -> BTreeMap<u32, &Operation> {
        self.in_effect()
            .filter_map(|(_, operation)| match operation {
                Operation::EditMatter { raised_by, to } => Some((*raised_by, &**to)),
                _ => None,
            })
            .filter(|(raised_by, to)| self.stands_for(*raised_by, to))
            .collect()
    }

    /// Whether an operation is one to record: anything but a change naming no
    /// step of matter in effect, or turning it into another shape; a change
    /// naming no circular pattern in effect in its sketch; an import once
    /// anything is recorded, undone or not; and a gesture holding any of them.
    pub(crate) fn takes(&self, operation: &Operation) -> bool {
        match operation {
            Operation::Import(_) => self.is_empty(),
            Operation::Gesture(done) => done
                .iter()
                .all(|one| !matches!(one, Operation::Import(_)) && self.takes(one)),
            Operation::EditMatter { raised_by, to } => {
                self.is_in_effect(*raised_by) && self.stands_for(*raised_by, to)
            }
            Operation::PatternChange(change) => self.holds_the_pattern_of(change),
            _ => true,
        }
    }

    /// Whether `to` can stand for the operation of that number: a step of
    /// matter, raised the same way.
    fn stands_for(&self, raised_by: u32, to: &Operation) -> bool {
        matches!(
            (self.at(raised_by), to),
            (Some(Operation::Extrude { .. }), Operation::Extrude { .. })
                | (Some(Operation::Revolve { .. }), Operation::Revolve { .. })
                | (Some(Operation::Blend { .. }), Operation::Blend { .. })
        )
    }

    /// The number of the change in effect of each step of matter changed
    /// since it was raised, by the number of the operation that raised it:
    /// what the faces the change names were numbered against.
    pub(crate) fn changes_named_by(&self) -> BTreeMap<u32, u32> {
        self.numbered_in_effect()
            .filter_map(|(number, operation)| match operation {
                Operation::EditMatter { raised_by, to } if self.stands_for(*raised_by, to) => {
                    Some((*raised_by, number))
                }
                _ => None,
            })
            .collect()
    }

    /// How many edges each blend step was first laid with, by the number of
    /// its operation: a change keeps the block of face numbers that gave it.
    pub(crate) fn blends_first_laid(&self) -> BTreeMap<u32, usize> {
        self.numbers
            .iter()
            .zip(&self.operations)
            .filter_map(|(number, operation)| match operation {
                Operation::Blend { edges, .. } => Some((*number, edges.len())),
                _ => None,
            })
            .collect()
    }

    /// The operation of that number, as the step it opened is replayed now:
    /// its latest change in effect, or itself. Nothing while it is undone.
    pub fn raised_as(&self, number: u32) -> Option<&Operation> {
        let at = self.position_of(number).filter(|at| !self.is_undone(*at))?;
        let changed = self.changes_in_effect().remove(&number);
        Some(changed.unwrap_or(&self.operations[at]))
    }
}
