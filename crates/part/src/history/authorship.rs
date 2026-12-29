//! Which operations a command of a model made, by their numbers: said once
//! they are recorded, and kept for as long as they are in the list.

use std::collections::BTreeSet;

use super::{History, Operation};
use crate::variables::{VariableChange, VariableId};

impl History {
    /// Says that everything recorded from that place of the list on is a
    /// model's: `since` is what [`Self::mark`] gave, or [`Self::applied`]
    /// before a command that drops what was undone.
    pub fn sign_as_a_model(&mut self, since: usize) {
        self.by_a_model.extend(self.numbers.iter().skip(since));
    }

    /// Whether the operation at that place of the list is a model's.
    pub fn is_by_a_model(&self, position: usize) -> bool {
        self.number_at(position)
            .is_some_and(|number| self.by_a_model.contains(&number))
    }

    /// Whether one of the operations in effect under that step is a model's.
    fn holds_a_model_s(&self, step: usize) -> bool {
        self.steps[step]
            .operations()
            .iter()
            .any(|number| self.by_a_model.contains(number) && self.in_effect(*number))
    }

    /// Gives every step whole to a model where the step of `old` it was
    /// written from holds something of a model's. The two answer step for
    /// step, in the order of the part, once [`Self::arranged_as`] laid them.
    pub(crate) fn signed_as(&mut self, old: &History) {
        let written_from: Vec<usize> = (0..old.steps.len())
            .filter(|step| {
                let opening = old.steps[*step].operations().first();
                opening.is_some_and(|number| old.in_effect(*number))
            })
            .collect();
        if written_from.len() != self.steps.len() {
            return;
        }
        for (step, was) in self.steps.iter().zip(written_from) {
            if old.holds_a_model_s(was) {
                self.by_a_model.extend(step.operations());
            }
        }
    }

    /// The variables a model added or changed, by what is in effect.
    pub(crate) fn variables_of_a_model(&self) -> BTreeSet<VariableId> {
        let mut added = 0;
        let mut written = BTreeSet::new();
        for (position, operation) in self.applied_operations().iter().enumerate() {
            let Operation::Variable(change) = operation else {
                continue;
            };
            let variable = match change {
                VariableChange::Added { .. } => {
                    added += 1;
                    VariableId(added - 1)
                }
                VariableChange::Edited { variable, .. } | VariableChange::Erased { variable } => {
                    *variable
                }
            };
            if self.is_by_a_model(position) {
                written.insert(variable);
            }
        }
        written
    }
}
