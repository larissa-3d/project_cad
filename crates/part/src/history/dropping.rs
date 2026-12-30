//! What leaves the list as something is recorded: what was undone at its end.

use super::{Author, History, Out, StepKind};

impl History {
    /// What recording drops first: what their author undid leaves the list from
    /// its end, and what cannot leave can no longer be redone. A model's that
    /// the user undid cannot leave: its line says so.
    pub(crate) fn drop_what_was_undone(&mut self) {
        if !self.has_something_to_drop() {
            return;
        }
        let recorded = self.recorded();
        let author = Some(self.author.author);
        let left = self.left_once_dropped();
        self.operations.truncate(left);
        self.numbers.truncate(left);
        self.forget_what_left_the_list();
        for (number, out) in &mut self.out {
            if out.undone_by() == author {
                let is_a_model_s = self.by_a_model.contains(number);
                *out = match author {
                    Some(Author::User) if is_a_model_s => Out::ForGoodByTheUser,
                    _ => Out::ForGood,
                };
            }
        }
        self.settle_layouts(recorded, None);
    }

    /// How many operations stay in the list once recording dropped what it does.
    fn left_once_dropped(&self) -> usize {
        let listed = (0..self.operations.len()).rev();
        self.operations.len() - listed.take_while(|last| self.leaves(*last)).count()
    }

    /// The numbers of what opened the steps of that kind, as the next operation
    /// finds them, its own the last.
    pub(crate) fn made_once_recorded(&self, kind: StepKind) -> Vec<u32> {
        let mut made = self.made(kind);
        if let Some(first_dropped) = self.numbers.get(self.left_once_dropped()) {
            made.retain(|number| number < first_dropped);
        }
        made.push(self.next_number());
        made
    }

    /// Whether recording drops anything that was undone.
    pub(crate) fn has_something_to_drop(&self) -> bool {
        let author = Some(self.author.author);
        let last = self.operations.len().checked_sub(1);
        self.out.values().any(|out| out.undone_by() == author)
            || last.is_some_and(|last| self.leaves(last))
    }

    /// Whether what was undone at that place leaves the list from its end.
    fn leaves(&self, last: usize) -> bool {
        let undone_by = self.out_at(last).and_then(Out::undone_by);
        let by_its_author = undone_by == Some(self.author.author);
        self.is_forgotten(last) || (by_its_author && self.is_their_own(last))
    }
}
