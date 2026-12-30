//! What a model did taken out of the part whole, and put back, whatever was done
//! since. While something in effect rests on it (`standing_on.rs`), it is
//! refused, naming it, or that is broken knowingly.

use std::collections::BTreeSet;

use super::PartDocument;
use super::standing_on::Without;

/// Why a task was neither taken back nor put back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotMoved {
    /// None of it is in effect, or none was taken back.
    Nothing,
    /// A model holds what it touches: [`PartDocument::take_held_off`] says which.
    Held,
    /// These operations in effect name something of it, or would no longer hold
    /// without it, in the order they were done.
    RestedOn(Vec<u32>),
    /// Another variable took that name since.
    NameTaken(String),
}

impl PartDocument {
    /// Takes out what is in effect of those operations, for the user alone to put
    /// back.
    pub fn take_back(&mut self, operations: &BTreeSet<u32>) -> Result<(), NotMoved> {
        let without = self.free_without(operations)?;
        let resting = self.resting_without(&without, &self.replayed());
        if !resting.is_empty() {
            return Err(NotMoved::RestedOn(resting));
        }
        self.go_on_without(without);
        Ok(())
    }

    /// The same whatever rests on them, which is broken until they are put back.
    pub fn take_back_all_the_same(&mut self, operations: &BTreeSet<u32>) -> Result<(), NotMoved> {
        let without = self.free_without(operations)?;
        self.go_on_without(without);
        Ok(())
    }

    fn free_without(&mut self, operations: &BTreeSet<u32>) -> Result<Without, NotMoved> {
        self.may_move(&self.places_to_take_back(operations))?;
        Ok(self.without(operations))
    }

    fn go_on_without(&mut self, Without { history, part, .. }: Without) {
        self.history = history;
        self.state = part;
        self.changed();
    }

    /// Where those of them in effect stand, but for the import a part stands on.
    pub(super) fn places_to_take_back(&self, operations: &BTreeSet<u32>) -> Vec<usize> {
        let floor = self.history.floor();
        let in_effect = |place: &usize| *place >= floor && !self.history.is_undone(*place);
        self.places_of(operations).filter(in_effect).collect()
    }

    /// Puts back what was taken back of those operations, and nothing else that
    /// is out.
    pub fn put_back(&mut self, operations: &BTreeSet<u32>) -> Result<(), NotMoved> {
        let is_taken_back = |place: &usize| self.history.is_taken_back(*place);
        let coming: Vec<usize> = self.places_of(operations).filter(is_taken_back).collect();
        self.may_move(&coming)?;
        if let Some(name) = self.history.name_doubled_by(&coming) {
            return Err(NotMoved::NameTaken(name));
        }
        self.history.put_back(&coming, Some(&self.state));
        self.changed();
        self.rebuild();
        Ok(())
    }

    fn places_of(&self, operations: &BTreeSet<u32>) -> impl Iterator<Item = usize> {
        let numbers = operations.iter();
        numbers.filter_map(|number| self.history.position_of(*number))
    }

    fn may_move(&mut self, places: &[usize]) -> Result<(), NotMoved> {
        match places.is_empty() {
            true => Err(NotMoved::Nothing),
            false if self.is_held_over(places) => Err(NotMoved::Held),
            false => Ok(()),
        }
    }
}
