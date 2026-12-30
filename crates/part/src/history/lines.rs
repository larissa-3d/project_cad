//! The history as it is read: a flat list, one line per action, numbered from
//! one. A section is a way of looking at the part, not an action on it, and
//! takes no line; nor does a change to a circular pattern, which belongs to the
//! line that laid it, nor what the user undid and can no longer redo. The
//! number of a line is what a panel shows and what a model names a step by.

use super::History;

/// One line of the history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    pub number: usize,
    /// Where its operation stands in the list.
    pub position: usize,
    /// Taken back by an undo or a rewind.
    pub undone: bool,
    /// The last of them in effect: the part stands just after it.
    pub current: bool,
    /// Where [`History::rewind_to`] puts the part back to just after this
    /// action, the operations with no line kept right after it still in effect.
    pub back_to: usize,
}

impl History {
    /// Every line of the history, undone ones included.
    pub fn lines(&self) -> impl Iterator<Item = Line> + '_ {
        let has_line = |position: &usize| self.has_line(*position);
        let is_in_effect = |position: &usize| !self.is_undone(*position);
        let mut backwards = (0..self.operations.len()).rev();
        let current = backwards.find(|position| has_line(position) && is_in_effect(position));
        (0..self.operations.len())
            .filter(|position| self.has_line(*position))
            .zip(1..)
            .map(move |(position, number)| Line {
                number,
                position,
                undone: self.is_undone(position),
                current: Some(position) == current,
                back_to: self.back_to(position),
            })
    }

    /// The number of the last line among the first `operations` of the list:
    /// that of the last of them, when it has one.
    pub fn line_after(&self, operations: usize) -> usize {
        (0..operations)
            .filter(|position| self.has_line(*position))
            .count()
    }

    /// The number of the last line in effect, nought when there is none.
    pub fn current_line(&self) -> usize {
        self.lines()
            .find(|line| line.current)
            .map_or(0, |line| line.number)
    }

    pub(super) fn has_line(&self, position: usize) -> bool {
        !self.operations[position].takes_no_line() && !self.is_forgotten(position)
    }

    /// Past the last operation in effect among those with no line right after
    /// the one at `position`, so that going back to its line keeps them.
    fn back_to(&self, position: usize) -> usize {
        (position + 1..self.operations.len())
            .take_while(|after| !self.has_line(*after))
            .filter(|after| !self.is_undone(*after))
            .last()
            .unwrap_or(position)
            + 1
    }
}
