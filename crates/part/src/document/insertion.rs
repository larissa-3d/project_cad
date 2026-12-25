use crate::document::PartDocument;
use crate::history::{Operation, StepKind};
use crate::outcome::Outcome;

impl PartDocument {
    /// Records an operation made while the part is read through its
    /// `key_step`th key step in effect, counted as [`Self::shown_through`]
    /// counts them: one that opens a key step puts it in right after that
    /// one, and the steps after it replay on top. Anything else — a stroke in
    /// a sketch, a blend, an import, which is the first step or none — is
    /// recorded as [`Self::apply`] records it, and nothing is recorded in a
    /// reference.
    pub fn insert_after(&mut self, key_step: usize, operation: Operation) -> Option<Outcome> {
        if self.is_reference() {
            return None;
        }
        let put_in = |kind: &StepKind| kind.is_key() && *kind != StepKind::Import;
        let Some(kind) = StepKind::opened_by(&operation).filter(put_in) else {
            return self.apply(operation);
        };
        let made = self.sections_made_if_undone();
        self.choices_on_recording(&operation, made);
        self.history.insert_after(key_step, kind, operation);
        self.rebuild();
        None
    }
}
