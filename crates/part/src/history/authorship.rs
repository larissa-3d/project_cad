//! Which operations a command of a model made, by their numbers: said once
//! they are recorded, and kept for as long as they are in the list.

use super::{History, NextRedo};

impl History {
    /// Says that everything recorded from that number on is a model's: `since`
    /// is what [`Self::mark`] gave. What is recorded in the copy a model works
    /// in is from the start.
    pub fn sign_as_a_model(&mut self, since: u32) {
        let recorded = self.numbers.iter().filter(|number| **number >= since);
        self.by_a_model.extend(recorded);
        self.to_redo = NextRedo::default();
        self.group_into_tasks();
    }

    /// Whether the operation at that place of the list is a model's.
    pub fn is_by_a_model(&self, position: usize) -> bool {
        self.number_at(position)
            .is_some_and(|number| self.by_a_model.contains(&number))
    }

    /// Whether the user recorded something from that number on, in effect or not;
    /// `since` is what [`Self::mark`] gave.
    pub fn is_gone_on_with_by_the_user(&self, since: u32) -> bool {
        let first = self.numbers.partition_point(|number| *number < since);
        let mut recorded = self.numbers[first..].iter();
        recorded.any(|number| !self.by_a_model.contains(number))
    }
}
