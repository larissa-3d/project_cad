//! The numbers operations are given: one each, in the order they are
//! recorded, never handed out twice.

use super::{History, NextRedo, Operation};

impl History {
    /// The number the next operation recorded will be given, which is what
    /// names it while it is applied, before it is recorded.
    pub fn next_number(&self) -> u32 {
        self.last_operation_number + 1
    }

    /// The number the operation at that place in the list was given.
    pub fn number_at(&self, position: usize) -> Option<u32> {
        self.numbers.get(position).copied()
    }

    /// Those of the whole list, which only go up.
    pub(crate) fn numbers(&self) -> &[u32] {
        &self.numbers
    }

    /// Puts an operation at the end of the list under the next number, and
    /// says which, what was undone having been dropped. One recorded in the copy
    /// a model works in is a model's.
    pub(super) fn number(&mut self, operation: Operation) -> u32 {
        self.last_operation_number += 1;
        let number = self.last_operation_number;
        self.to_redo = NextRedo::default();
        self.operations.push(operation);
        self.numbers.push(number);
        if self.is_worked_by_a_model() {
            self.by_a_model.insert(number);
            self.file_under_its_task(number);
        }
        number
    }
}
