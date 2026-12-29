//! What a model holds given back to the user, by « Reprendre » or by
//! interrupting the model.

use larissa_mcp::{Answer, with_what_changed};
use larissa_part::{Holder, PartDocument};

use super::ModelsAtWork;

impl ModelsAtWork {
    /// At once, whatever the model does: its change under way is refused, and
    /// lands no more, by one sentence that says what else the user changed. Its
    /// next command tells it too, unless its session says by then that it holds
    /// nothing.
    pub fn take_back(&mut self, by: Holder, part: &mut PartDocument) {
        let Some(held) = self.holds.takes_back(by, part) else {
            return;
        };
        let under_way = self
            .given
            .iter()
            .filter(|given| given.by == by && given.command.changes_the_part());
        for given in under_way {
            if let Some(reply) = self.callers.answered_by_me(given.rank) {
                let refusal = with_what_changed(held.taken_back(part), given.told.as_ref(), part);
                reply.with(Answer::refused(refusal, part, by));
            }
        }
        self.wake();
    }
}
