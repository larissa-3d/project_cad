//! The part as it stands at one of its steps, whole: what a model works on while
//! it holds that step, with the names and the measures of that place. Its
//! history is all there, so that a step goes by the number it has in the part;
//! what comes later is only not built.

use super::PartDocument;
use crate::history::{Operation, StepKind};
use crate::showing::{Showing, where_reading_stops};
use crate::state::PartState;

impl PartDocument {
    /// The part as it stands just after its `key_step`th key step in effect and
    /// the blends standing on that one, counted as [`Self::shown_through`]
    /// counts them; through the last, the part itself. To be read: what is done
    /// to a part is done to the whole of it.
    pub fn read_through(&self, key_step: usize) -> Self {
        let mut there = self.clone();
        let Some(stop) = where_reading_stops(&self.history, key_step) else {
            return there;
        };
        let mut state = PartState::rebuild_showing(&self.history, Showing::through(stop));
        // One unit is worth the same all along the part, though a dimension
        // further on be what says it.
        state.millimeters_per_unit = self.state.millimeters_per_unit;
        there.state = state;
        there
    }

    /// Where this part stops being built, when it is read through a step: the
    /// number of the operation opening the next.
    pub(crate) fn stops_at(&self) -> Option<u32> {
        self.state.showing.stops_at
    }

    /// Whether the step opened by the operation of that number comes after the
    /// one this part is read through; never of a part whole.
    pub fn comes_later(&self, step: u32) -> bool {
        let place = |number| self.history.place_opened_by(number);
        self.stops_at()
            .and_then(place)
            .zip(place(step))
            .is_some_and(|(stop, at)| at >= stop)
    }

    /// The operations the part is built from through that key step, in the order
    /// they replay, each as it now stands.
    pub fn operations_through(&self, key_step: usize) -> Vec<(u32, &Operation)> {
        let mut read = self.history.replay_order();
        if let Some(stop) = where_reading_stops(&self.history, key_step) {
            let end = read.iter().position(|(number, _)| *number == stop);
            read.truncate(end.unwrap_or(read.len()));
        }
        for (number, operation) in &mut read {
            *operation = self.read_as(*number).unwrap_or(operation);
        }
        read
    }

    /// The rank among the key steps in effect of the one opened by that number,
    /// or of the one a blend of that number stands on.
    pub fn key_step_under(&self, step: u32) -> Option<usize> {
        let place = self.history.place_opened_by(step)?;
        let before = self.history.key_steps().take_while(|(at, _)| *at <= place);
        before.count().checked_sub(1)
    }

    /// The step the operation of that number is recorded under, by the number
    /// of the one that opened it; nothing for a change of the variables.
    pub fn step_of(&self, number: u32) -> Option<u32> {
        let mut steps = self.history.steps().iter();
        let under = steps.find(|step| step.operations().contains(&number))?;
        under.operations().first().copied()
    }

    /// The step already there that recording this operation would change;
    /// nothing for one that opens a step, or changes the variables.
    pub fn step_changed_by(&self, operation: &Operation) -> Option<u32> {
        if StepKind::opened_by(operation).is_some() {
            return None;
        }
        let owner = StepKind::owner(self.history.steps(), operation)?;
        self.history.steps()[owner].operations().first().copied()
    }

    /// The step that opened the sketch of that rank, undone or not.
    pub fn step_of_sketch(&self, sketch: usize) -> Option<u32> {
        self.opening_of(StepKind::Sketch, sketch)
    }

    /// The same for the section of that id.
    pub fn step_of_section(&self, section: usize) -> Option<u32> {
        self.opening_of(StepKind::Section, section)
    }
}
