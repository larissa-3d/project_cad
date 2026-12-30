//! A circular pattern changed after it was laid: one step of the history,
//! taken back by one undo. It is replayed where it was made rather than in
//! place of the pattern, since what was drawn in between names the elements of
//! the drawing by rank.

use larissa_sketch::{Element, PointId};
use serde::{Deserialize, Serialize};

use super::{History, Operation};
use crate::formula::Formula;

/// The values a circular pattern is given again, as `Operation::CircularPattern`
/// writes them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PatternChange {
    /// The number of the operation that laid the pattern.
    pub laid_by: u32,
    pub sketch: usize,
    pub elements: Vec<Element>,
    pub centre: PointId,
    /// Degrees between one copy and the next.
    pub degrees: Formula,
    /// How many stand there in the end, the original among them.
    pub count: Formula,
}

impl Operation {
    /// Whether the list of what was done leaves the step out: a section is a
    /// way of looking, and a change to a pattern belongs to the line of the
    /// step before it.
    pub fn takes_no_line(&self) -> bool {
        self.is_about_a_section() || matches!(self, Self::PatternChange(_))
    }
}

impl PatternChange {
    /// The values an operation gives the pattern of that number: the one that
    /// laid it, or a change to it.
    pub(crate) fn of(laid_by: u32, operation: &Operation) -> Option<Self> {
        match operation {
            Operation::CircularPattern {
                sketch,
                elements,
                centre,
                degrees,
                count,
            } => Some(Self {
                laid_by,
                sketch: *sketch,
                elements: elements.clone(),
                centre: *centre,
                degrees: degrees.clone(),
                count: count.clone(),
            }),
            Operation::PatternChange(change) if change.laid_by == laid_by => Some(change.clone()),
            _ => None,
        }
    }
}

impl History {
    /// The operations in effect that gave the circular pattern of that number
    /// its values, the last first, each by its own: its changes, then the one
    /// that laid it. None while it is undone, nor for the number of anything
    /// else.
    pub(crate) fn given_to_the_pattern(&self, number: u32) -> Vec<(u32, &Operation)> {
        if self.pattern_as_laid(number).is_none() {
            return Vec::new();
        }
        let given = self.last_in_effect();
        let given = given.map(|(position, operation)| (self.numbers[position], operation));
        let given = given.filter(|(given_by, operation)| match operation {
            Operation::PatternChange(change) => change.laid_by == number,
            _ => *given_by == number,
        });
        given.collect()
    }

    /// Whether the change names a circular pattern in effect in its sketch.
    pub(super) fn holds_the_pattern_of(&self, change: &PatternChange) -> bool {
        self.pattern_as_laid(change.laid_by)
            .is_some_and(|laid| laid.sketch == change.sketch)
    }

    fn pattern_as_laid(&self, number: u32) -> Option<PatternChange> {
        let at = self.position_of(number).filter(|at| !self.is_undone(*at))?;
        match &self.operations[at] {
            laying @ Operation::CircularPattern { .. } => PatternChange::of(number, laying),
            _ => None,
        }
    }
}
