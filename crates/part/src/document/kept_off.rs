//! All that the models keep the hand off, read once for every line and every
//! row that says so.

use super::{PartDocument, RestsOn};
use crate::history::Operation;
use crate::variables::{VariableChange, VariableId};

/// The steps and the variables a hold covers, held or rested on, whichever
/// model holds them.
#[derive(Clone, Debug, Default)]
pub struct KeptOff {
    whole_part: bool,
    covered: RestsOn,
}

impl PartDocument {
    pub fn kept_off(&self) -> KeptOff {
        let mut kept = KeptOff::default();
        for taken in self.holds.taken.values() {
            kept.whole_part |= taken.is_of_the_whole_part();
            for step in taken.steps() {
                let RestsOn { steps, variables } = self.rests_on(step);
                kept.covered.steps.insert(step);
                kept.covered.steps.extend(steps);
                kept.covered.variables.extend(variables);
            }
        }
        kept
    }

    /// The variable the operation at that place of the list adds or changes.
    fn variable_changed_at(&self, position: usize) -> Option<VariableId> {
        let operations = self.history.operations();
        let Operation::Variable(change) = operations.get(position)? else {
            return None;
        };
        Some(match change {
            VariableChange::Edited { variable, .. } | VariableChange::Erased { variable } => {
                *variable
            }
            VariableChange::Added { .. } => {
                let is_added = |operation: &&Operation| {
                    matches!(operation, Operation::Variable(VariableChange::Added { .. }))
                };
                VariableId(operations[..position].iter().filter(is_added).count())
            }
        })
    }
}

impl KeptOff {
    pub fn holds_variable(&self, variable: VariableId) -> bool {
        self.whole_part || self.covered.variables.contains(&variable)
    }

    /// Whether the operation at that place of the list of `part` opened a step
    /// covered, is in one, or is of a variable covered.
    pub fn holds_operation(&self, part: &PartDocument, position: usize) -> bool {
        let covers_steps = !self.covered.steps.is_empty();
        self.whole_part
            || (covers_steps && {
                let number = part.history.number_at(position);
                let step = number.and_then(|number| part.step_of(number));
                step.is_some_and(|step| self.covered.steps.contains(&step))
            })
            || (!self.covered.variables.is_empty()
                && part
                    .variable_changed_at(position)
                    .is_some_and(|variable| self.covered.variables.contains(&variable)))
    }
}
