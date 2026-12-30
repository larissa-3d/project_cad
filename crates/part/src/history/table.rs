//! The changes made to the part's variables, as the history keeps them: under
//! no step, since the variables are a table of the whole part.

use super::{History, Operation};
use crate::variables::{VariableChange, Variables};

impl History {
    /// Every change made to the part's variables, undone ones included, in
    /// the order they were made — what the part file keeps of the table.
    pub(crate) fn table_operations(&self) -> Vec<Operation> {
        self.variables
            .iter()
            .filter_map(|number| self.at(*number).cloned())
            .collect()
    }

    /// The table as what was done before the operation of that number leaves it.
    pub(crate) fn table_before(&self, number: u32) -> Variables {
        self.table_up_to(self.numbers.partition_point(|given| *given < number))
    }

    /// The table as the history leaves it: a variable whose adding is out keeps
    /// its rank.
    pub(crate) fn table(&self) -> Variables {
        self.table_up_to(self.operations.len())
    }

    fn table_up_to(&self, place: usize) -> Variables {
        let mut table = Variables::default();
        let last = self.last_in_effect().next();
        let place = place.min(last.map_or(0, |(last, _)| last + 1));
        let listed = self.operations[..place].iter();
        for (position, operation) in listed.enumerate() {
            match operation {
                Operation::Variable(change) if self.is_undone(position) => table.leave_out(change),
                Operation::Variable(change) => table.change(change),
                _ => {}
            }
        }
        table
    }

    /// The changes to the variables in effect, in the order they were made:
    /// what the table is played from before any step is.
    pub fn variable_changes(&self) -> Vec<&VariableChange> {
        self.in_effect()
            .filter_map(|(_, operation)| match operation {
                Operation::Variable(change) => Some(change),
                _ => None,
            })
            .collect()
    }
}
