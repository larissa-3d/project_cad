//! What a part does when a tool lays copies down: the mirror and the two
//! patterns, each reading its lengths in millimetres and settling the drawing
//! around what it left.

use larissa_sketch::{
    ChosenAxis, Element, LaidPattern, PatternChanged, PointId, Repeats, largest_count_around,
};
use serde::{Deserialize, Serialize};

use crate::broken::Broken;
use crate::formula::Formula;
use crate::history::{PatternChange, RepeatsAsked};
use crate::outcome::Outcome;
use crate::state::PartState;

/// A circular pattern asked for more copies than a full turn holds, and laying
/// the full turn: a warning rather than a fault, since the variable that turned
/// it onto itself may move back.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Capped {
    pub asked: usize,
    pub laid: usize,
    pub degrees: f64,
}

impl Capped {
    /// What is left of `asked` copies, `degrees` from one to the next, when a
    /// full turn holds fewer.
    pub fn of(degrees: f64, asked: usize) -> Option<Self> {
        largest_count_around(degrees)
            .filter(|laid| *laid < asked)
            .map(|laid| Self {
                asked,
                laid,
                degrees,
            })
    }
}

/// What a circular pattern laid, and in which sketch. One whose values lay
/// nothing is kept all the same, so that a change can give it copies.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct PatternLaid {
    pub(crate) sketch: usize,
    pub(crate) laid: LaidPattern,
}

impl PartState {
    pub(crate) fn mirror(
        &mut self,
        index: usize,
        elements: &[Element],
        axis: ChosenAxis,
        held: bool,
    ) -> Option<Outcome> {
        let scale = self.scale();
        let sketch = self.sketches.get_mut(index)?;
        match held {
            true => sketch.mirror(elements, axis)?,
            false => sketch.mirror_bare(elements, axis)?,
        };
        sketch.resolve(scale);
        None
    }

    pub(crate) fn pattern_around(
        &mut self,
        index: usize,
        elements: &[Element],
        centre: PointId,
        degrees: &Formula,
        count: &Formula,
    ) -> Option<Outcome> {
        self.sketches.get(index)?;
        self.keep_pattern(self.replaying, index, LaidPattern::default());
        let degrees = self.size(degrees, |_| true)?;
        let Some(count) = count.whole(&self.values) else {
            self.broke(Broken::Operation(self.replaying));
            return None;
        };
        self.note_a_full_turn(self.replaying, degrees, count);
        let scale = self.scale();
        let laid = self
            .sketches
            .get_mut(index)?
            .lay_pattern(elements, centre, degrees, count);
        if let Some(laid) = &laid {
            self.keep_pattern(self.replaying, index, laid.clone());
        }
        self.settle_the_copies(index, laid, scale)
    }

    /// Gives a circular pattern already laid the values of a change, on the
    /// copies the drawing holds. What is wrong with them is noted under the
    /// pattern's own number, in place of what was wrong with the ones they
    /// replace.
    pub(crate) fn change_pattern(&mut self, change: &PatternChange) -> Option<Outcome> {
        let standing = self.patterns.get(&change.laid_by)?;
        if standing.sketch != change.sketch {
            return None;
        }
        let standing = standing.laid.clone();
        let broken = Broken::Operation(change.laid_by);
        self.held(broken);
        self.capped.remove(&change.laid_by);
        let Some(changed) = self.lay_again(change, &standing) else {
            self.broke(broken);
            return None;
        };
        self.keep_pattern(change.laid_by, change.sketch, changed.laid);
        let (rules, values) = (changed.rules, changed.values);
        (rules + values > 0).then_some(Outcome::PatternChanged { rules, values })
    }

    fn lay_again(
        &mut self,
        change: &PatternChange,
        standing: &LaidPattern,
    ) -> Option<PatternChanged> {
        let degrees = change.degrees.value(&self.values)?;
        let count = change.count.whole(&self.values)?;
        self.note_a_full_turn(change.laid_by, degrees, count);
        let scale = self.scale();
        let sketch = self.sketches.get_mut(change.sketch)?;
        let changed =
            sketch.change_pattern(standing, &change.elements, change.centre, degrees, count)?;
        sketch.resolve(scale);
        Some(changed)
    }

    /// Notes a circular pattern asked for more copies than a full turn holds.
    fn note_a_full_turn(&mut self, number: u32, degrees: f64, asked: usize) {
        if let Some(capped) = Capped::of(degrees, asked) {
            self.capped.insert(number, capped);
        }
    }

    fn keep_pattern(&mut self, number: u32, sketch: usize, laid: LaidPattern) {
        self.patterns.insert(number, PatternLaid { sketch, laid });
    }

    pub(crate) fn pattern_along(
        &mut self,
        index: usize,
        elements: &[Element],
        direction: ChosenAxis,
        along: &RepeatsAsked,
        across: &RepeatsAsked,
    ) -> Option<Outcome> {
        let (Some(along), Some(across)) = (
            along.worked_out(&self.values),
            across.worked_out(&self.values),
        ) else {
            self.broke(Broken::Operation(self.replaying));
            return None;
        };
        self.fix_a_unit_at_a_millimetre();
        let scale = self.scale();
        let in_units = |run: Repeats| Repeats {
            step: run.step / scale,
            count: run.count,
        };
        let laid = self.sketches.get_mut(index)?.pattern_along(
            elements,
            direction,
            in_units(along),
            in_units(across),
        );
        self.settle_the_copies(index, laid, scale)
    }

    /// Settles the drawing round what a pattern laid, or notes the pattern as
    /// broken when the drawing laid nothing — a count too small, or copies
    /// piling up on one another.
    fn settle_the_copies<T>(
        &mut self,
        index: usize,
        laid: Option<T>,
        scale: f64,
    ) -> Option<Outcome> {
        if laid.is_none() {
            self.broke(Broken::Operation(self.replaying));
            return None;
        }
        self.sketches.get_mut(index)?.resolve(scale);
        None
    }
}
