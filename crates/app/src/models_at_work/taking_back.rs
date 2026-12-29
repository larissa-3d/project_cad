//! What a model holds given back to the user, by « Reprendre » or by
//! interrupting the model.

use larissa_part::{Holder, PartDocument};

use super::ModelsAtWork;

impl ModelsAtWork {
    /// At once, whatever the model does: its change under way is refused, and
    /// lands no more; with none, its next command tells it.
    pub fn take_back(&mut self, by: Holder, part: &mut PartDocument) {
        let Some(held) = self.known.takes_back(by, part) else {
            return;
        };
        let under_way = self
            .given
            .iter()
            .filter(|given| given.server == by.0 && given.command.changes_the_part());
        for given in under_way {
            if let Some(reply) = self.callers.answered_by_me(given.rank) {
                reply.with(held.taken_back(part).into());
                self.known.is_told_of_it(by.0);
            }
        }
        self.wake();
    }
}
