//! What a model did, the user took out and a model does again: found where it is
//! done, and allowed by the user. What is allowed is in memory alone, never in the
//! file.

use super::PartDocument;

impl PartDocument {
    /// The number of what the user took out of a model's work, that what was
    /// recorded here from the number `since` on does again without their leave.
    /// Nothing is replayed, and nothing looked at while the user took out nothing.
    pub fn does_again(&self, since: u32) -> Option<u32> {
        let numbers = self.history.numbers();
        let done = &numbers[numbers.partition_point(|number| *number < since)..];
        let mut again = done.iter().filter_map(|done| {
            let out = self.history.taken_out_alike(*done, &self.state)?;
            (!self.is_allowed_again(out)).then_some(out)
        });
        again.next()
    }

    /// Lets the models do again what the operation of that number did, for as long
    /// as the user leaves it out and the part is open.
    pub fn allow_again(&mut self, number: u32) {
        if self.is_taken_out_by_the_user(number) {
            self.holds.allowed.insert(number);
        }
    }

    /// Whether the user lets the models do again what that operation did.
    pub fn is_allowed_again(&self, number: u32) -> bool {
        self.holds.allowed.contains(&number)
    }

    /// Whether that operation is a model's, and the user took it out of effect.
    pub fn is_taken_out_by_the_user(&self, number: u32) -> bool {
        self.history.is_taken_out_by_the_user(number)
    }

    pub(super) fn forget_what_came_back(&mut self) {
        let history = &self.history;
        let allowed = &mut self.holds.allowed;
        allowed.retain(|number| history.is_taken_out_by_the_user(*number));
    }
}
