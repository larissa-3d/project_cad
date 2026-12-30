use crate::document::PartDocument;
use crate::history::{Operation, StepKind};
use crate::outcome::Outcome;

impl PartDocument {
    /// Records an operation made while the part is read through its
    /// `key_step`th key step in effect, counted as [`Self::shown_through`]
    /// counts them: one that opens a step, a blend included, puts it in after
    /// that one and the blends standing on it, and the steps after it replay on
    /// top. A blend the kernel declines there records nothing, as in
    /// [`Self::apply`]. Anything else — a stroke in a sketch, an import, which
    /// is the first step or none — is recorded as [`Self::apply`] records it,
    /// and nothing is recorded in a reference.
    pub fn insert_after(&mut self, key_step: usize, operation: Operation) -> Option<Outcome> {
        if self.is_reference() {
            return None;
        }
        let put_in = |kind: &StepKind| *kind != StepKind::Import;
        let Some(kind) = StepKind::opened_by(&operation).filter(put_in) else {
            return self.apply(operation);
        };
        let touched = self.touched_putting_in(&operation, self.history.place_after(key_step));
        if self.held_off_by(&touched).is_some() {
            return None;
        }
        if self.history.is_done_where_all_is_out(&operation) {
            return None;
        }
        let number = self.history.next_number();
        let made = self.sections_made_if_undone();
        let before = (kind == StepKind::Blend).then(|| self.clone());
        self.choices_on_recording(&operation, made);
        self.history.insert_after(key_step, kind, operation);
        self.history.notes_how_it_stood(&self.state);
        self.rebuild();
        if let (Some(reason), Some(before)) = (self.declined_because(number), before) {
            *self = before;
            return Some(Outcome::BlendDeclined(reason));
        }
        self.changed();
        None
    }
}
