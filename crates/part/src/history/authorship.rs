//! Which operations a command of a model made, by their numbers: said once
//! they are recorded, and kept for as long as they are in the list.

use super::History;

impl History {
    /// Says that everything recorded from that place of the list on is a
    /// model's: `since` is what [`Self::mark`] gave, or [`Self::applied`]
    /// before a command that drops what was undone.
    pub fn sign_as_a_model(&mut self, since: usize) {
        self.by_a_model.extend(self.numbers.iter().skip(since));
    }

    /// Whether the operation at that place of the list is a model's.
    pub fn is_by_a_model(&self, position: usize) -> bool {
        self.number_at(position)
            .is_some_and(|number| self.by_a_model.contains(&number))
    }
}
