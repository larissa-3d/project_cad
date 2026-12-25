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

impl History {
    /// The values the circular pattern of that number has now: those of its
    /// latest change in effect, or the ones it was laid with. Nothing while it
    /// is undone, nor for the number of anything else.
    pub fn pattern_as_it_stands(&self, number: u32) -> Option<PatternChange> {
        let laid = self.pattern_as_laid(number)?;
        let changed =
            self.applied_operations()
                .iter()
                .rev()
                .find_map(|operation| match operation {
                    Operation::PatternChange(change) if change.laid_by == number => Some(change),
                    _ => None,
                });
        Some(changed.cloned().unwrap_or(laid))
    }

    /// Whether the change names a circular pattern in effect in its sketch.
    pub(super) fn holds_the_pattern_of(&self, change: &PatternChange) -> bool {
        self.pattern_as_laid(change.laid_by)
            .is_some_and(|laid| laid.sketch == change.sketch)
    }

    fn pattern_as_laid(&self, number: u32) -> Option<PatternChange> {
        let at = self.position_of(number)?;
        match self.applied_operations().get(at)? {
            Operation::CircularPattern {
                sketch,
                elements,
                centre,
                degrees,
                count,
            } => Some(PatternChange {
                laid_by: number,
                sketch: *sketch,
                elements: elements.clone(),
                centre: *centre,
                degrees: degrees.clone(),
                count: count.clone(),
            }),
            _ => None,
        }
    }
}
