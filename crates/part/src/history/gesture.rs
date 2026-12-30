//! Several operations recorded one after the other, made one gesture.

use super::{History, Operation};

impl History {
    /// The number what comes next is given, to fold it into one gesture or to
    /// sign it: a place of the list would move with what recording drops.
    pub fn mark(&self) -> u32 {
        self.next_number()
    }

    /// Folds everything recorded since `mark` into a single gesture, so that
    /// undo takes the whole of it back rather than the last thing it laid.
    ///
    /// Done at the close rather than built up front because the operations of
    /// a gesture are written against the drawing the ones before them left:
    /// the trait has to exist before the value on it can say where it sits.
    ///
    /// The gesture is a model's as soon as one of its operations is.
    pub fn fold_into_one_gesture(&mut self, mark: u32) {
        let from = self.numbers.partition_point(|number| *number < mark);
        if self.operations.len() <= from + 1 {
            return;
        }
        let by_a_model = (from..self.operations.len()).any(|at| self.is_by_a_model(at));
        let done: Vec<Operation> = self.operations.drain(from..).collect();
        let numbers: Vec<u32> = self.numbers.drain(from..).collect();
        self.operations.push(Operation::Gesture(done));
        self.numbers.push(numbers[0]);
        if by_a_model {
            self.sign_as_a_model(mark);
        }

        self.out.remove(&numbers[0]);
        self.forget_what_left_the_list();
    }
}
