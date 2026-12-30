//! Which operations may have others, done before them, lay another number of
//! things than they did.
//!
//! Told from the list alone, and never too few: what they came to is counted on
//! the part.

use std::collections::BTreeMap;

use super::{History, NamesIn, Operation, StepKind};
use crate::variables::VariableChange;

/// An operation, and what it may move: what was counted since `after`, and
/// before it was done.
#[derive(Clone, Copy, Debug)]
struct Disturber {
    after: u32,
    done: u32,
    /// Whether that is so in the drawings too, or of the matter alone.
    in_drawings: bool,
}

/// All of them in a list, in the order they were done.
pub(super) struct Disturbers(Vec<Disturber>);

impl Disturbers {
    /// Whether what the operation of that number names may be counted otherwise
    /// for one of those done since that is `there`.
    pub(super) fn reach(&self, number: u32, names: NamesIn, there: impl Fn(u32) -> bool) -> bool {
        self.0.iter().any(|one| {
            (one.in_drawings || names == NamesIn::Matter)
                && one.after < number
                && number < one.done
                && there(one.done)
        })
    }
}

impl History {
    pub(super) fn disturbers(&self) -> Disturbers {
        let mut raised_first = BTreeMap::new();
        for (number, operation) in self.numbers.iter().zip(&self.operations) {
            if let Some(sketch) = operation.as_it_changes().raised_from() {
                raised_first.entry(sketch).or_insert(*number);
            }
        }
        let listed = self.numbers.iter().zip(&self.operations);
        let disturbers = listed.filter_map(|(done, operation)| {
            let in_drawings = changes_a_variable(operation);
            let after = match operation {
                _ if in_drawings => 0,
                Operation::EditMatter { raised_by, .. } => *raised_by,
                Operation::EditSection { .. } | Operation::DeleteSection { .. } => 0,
                _ if StepKind::opened_by(operation).is_some_and(StepKind::is_matter) => {
                    self.first_done_after_in_the_part(*done)?
                }
                _ => *raised_first.get(&operation.edits()?)?,
            };
            Some(Disturber {
                after,
                done: *done,
                in_drawings,
            })
        });
        Disturbers(disturbers.collect())
    }

    /// The first done of the steps a step put in among the others comes before.
    fn first_done_after_in_the_part(&self, opened_by: u32) -> Option<u32> {
        let opened = self.steps.iter().rev();
        let opened = opened.filter_map(|step| step.operations().first().copied());
        let after = opened.take_while(|number| *number != opened_by);
        after.filter(|number| *number < opened_by).min()
    }
}

fn changes_a_variable(operation: &Operation) -> bool {
    use VariableChange::{Edited, Erased};
    matches!(
        operation,
        Operation::Variable(Edited { .. } | Erased { .. })
    )
}
