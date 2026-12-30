//! The circular patterns of a part as they stand: which ones a drawing holds,
//! with what values, and which copies are theirs.

use larissa_sketch::{Element, LaidPattern};

use super::PartDocument;
use crate::history::PatternChange;

impl PartDocument {
    /// The circular patterns in effect in a sketch, by the number of the
    /// operation that laid each, in the order they were laid.
    pub fn patterns_of(&self, sketch: usize) -> Vec<u32> {
        self.state
            .patterns
            .iter()
            .filter(|(_, pattern)| pattern.sketch == sketch)
            .map(|(number, _)| *number)
            .collect()
    }

    /// The values the circular pattern of that number has now: those of its
    /// latest change in effect, or the ones it was laid with.
    pub fn pattern_as_it_stands(&self, number: u32) -> Option<PatternChange> {
        let given = self.history.given_to_the_pattern(number).into_iter();
        let mut done = given.filter(|(by, _)| !self.state.replay.waiting.contains(by));
        let (by, operation) = done.next()?;
        PatternChange::of(number, self.read_as(by).unwrap_or(operation))
    }

    /// The circular pattern an element still drawn is a copy of, a point one
    /// of its copies stands on included. Nothing for an original.
    pub fn pattern_that_laid(&self, sketch: usize, element: Element) -> Option<u32> {
        if !self.state.sketches.get(sketch)?.is_drawn(element) {
            return None;
        }
        self.state
            .patterns
            .iter()
            .find(|(_, pattern)| pattern.sketch == sketch && pattern.laid.laid(element))
            .map(|(number, _)| *number)
    }

    /// What the circular pattern of that number laid, copy by copy, while it
    /// is in effect.
    pub fn pattern_laid(&self, number: u32) -> Option<&LaidPattern> {
        self.state
            .patterns
            .get(&number)
            .map(|pattern| &pattern.laid)
    }

    /// The copies of the circular pattern of that number still drawn, in order
    /// round.
    pub fn copies_of(&self, number: u32) -> Vec<Element> {
        let Some(pattern) = self.state.patterns.get(&number) else {
            return Vec::new();
        };
        let Some(sketch) = self.state.sketches.get(pattern.sketch) else {
            return Vec::new();
        };
        let drawn = pattern.laid.copies().filter(|copy| sketch.is_drawn(*copy));
        drawn.collect()
    }
}
