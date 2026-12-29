//! The history as it is read: a flat list, one line per action, numbered from
//! one. A section is a way of looking at the part, not an action on it, and
//! takes no line; nor does a change to a circular pattern, which belongs to the
//! line that laid it. The number of a line is what a panel shows and what a
//! model names a step by.

use super::History;

/// One line of the history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    pub number: usize,
    /// Where its operation stands in the list.
    pub position: usize,
    /// Taken back by an undo or a rewind, and still there to be redone.
    pub undone: bool,
    /// The part stands just after this action, the operations with no line
    /// kept right after it included.
    pub current: bool,
    /// How many operations stand applied once the part is put back to just
    /// after this action, those with no line kept right after it still in
    /// effect.
    pub back_to: usize,
}

impl History {
    /// Every line of the history, undone ones included.
    pub fn lines(&self) -> impl Iterator<Item = Line> + '_ {
        let applied = self.applied();
        self.operations()
            .iter()
            .enumerate()
            .filter(|(_, operation)| !operation.takes_no_line())
            .zip(1..)
            .map(move |((position, _), number)| {
                let ends = self.line_ends(position);
                Line {
                    number,
                    position,
                    undone: position >= applied,
                    current: position < applied && applied <= ends,
                    back_to: applied.clamp(position + 1, ends),
                }
            })
    }

    /// The number of the last line among the first `operations` of the list:
    /// that of the last of them, when it has one.
    pub fn line_after(&self, operations: usize) -> usize {
        self.operations()[..operations]
            .iter()
            .filter(|operation| !operation.takes_no_line())
            .count()
    }

    /// Where the line at `position` ends: past the operations with no line
    /// right after it, so that going back to that line keeps them.
    fn line_ends(&self, position: usize) -> usize {
        let operations = self.operations();
        (position + 1..operations.len())
            .find(|after| !operations[*after].takes_no_line())
            .unwrap_or(operations.len())
    }
}
