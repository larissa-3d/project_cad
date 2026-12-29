//! Recording what is done to a part, and moving through what was: the way in of
//! everything done by hand, and of a model's work in its own copy. What touches
//! something a model holds is refused before anything of it is done.

use super::{PartDocument, SCHEMA_VERSION};
use crate::history::Operation;
use crate::outcome::Outcome;
use crate::state::PartState;

impl PartDocument {
    /// How many changes the part went through, an undo and a redo each being
    /// one: two parts read at the same number are the same part, and the number
    /// only goes up. In memory alone; a copy goes on from the part's.
    pub fn version(&self) -> u64 {
        self.version
    }

    pub(super) fn changed(&mut self) {
        self.version += 1;
    }

    /// Records an operation and applies it. Recording and applying go together
    /// so the two can never fall out of step. A rule refused is neither: it
    /// left the drawing as it was, and would only be a step that does nothing.
    /// Nor is an edge the kernel declines: the part is put back as it stood.
    /// Nor is anything done to a reference, which has no history to record it
    /// in, nor what the history does not take: an import further down than the
    /// first step would leave a file that does not open again.
    pub fn apply(&mut self, operation: Operation) -> Option<Outcome> {
        if self.is_reference() || !self.history.takes(&operation) {
            return None;
        }
        if self.held_off_by(&self.touched_by(&operation)).is_some() {
            return None;
        }
        if matches!(operation, Operation::EditMatter { .. }) {
            return self.change_matter(operation);
        }
        let made = self.sections_made_if_undone();
        let before = matches!(operation, Operation::Blend { .. }).then(|| self.state.clone());
        let outcome = self
            .state
            .applied_live(self.history.next_number(), &operation);
        if let (Some(Outcome::BlendDeclined(_)), Some(before)) = (outcome, before) {
            self.state = before;
            return outcome;
        }
        if outcome == Some(Outcome::RuleRefused) {
            return outcome;
        }
        self.choices_on_recording(&operation, made);
        if matches!(operation, Operation::Import(_)) {
            self.metadata.schema_version = SCHEMA_VERSION;
        }
        // One naming a sketch the part does not have is not recorded.
        let listed = (self.history.next_number(), self.history.can_redo());
        self.history.push(operation);
        if listed != (self.history.next_number(), self.history.can_redo()) {
            self.changed();
        }
        // An edit landing in an earlier step changed a drawing the matter after
        // it stands on, so the part is built again rather than patched. Drawing
        // in the step already open lands at the end and costs nothing.
        if !self.history.last_is_at_the_end() {
            self.rebuild();
        }
        outcome
    }

    pub fn undo(&mut self) -> bool {
        self.history.can_undo() && self.go_to(self.history.applied() - 1)
    }

    pub fn redo(&mut self) -> bool {
        self.history.can_redo() && self.go_to(self.history.applied() + 1)
    }

    /// Puts the part back the way it was after `applied` operations.
    pub fn rewind_to(&mut self, applied: usize) {
        self.go_to(applied);
    }

    /// Moves the cursor of the history there, refused whole when a model holds
    /// something any operation crossed touches. The part is built again even
    /// where it already stands.
    fn go_to(&mut self, applied: usize) -> bool {
        let from = self.history.applied();
        let to = self.history.nearest_to(applied);
        let crossed = self.touched_crossing(from.min(to)..from.max(to));
        if from != to && self.held_off_by(&crossed).is_some() {
            return false;
        }
        self.history.rewind_to(to);
        if from != to {
            self.changed();
        }
        self.rebuild()
    }

    /// Rewrites the history down to the steps that still describe the part,
    /// dropping the redo tail with it. Refused while a model holds anything:
    /// every step is written again.
    pub fn compact_history(&mut self) {
        if self.held_off_whole().is_some() {
            return;
        }
        let made = self.sections_made_if_undone();
        let compacted = crate::compaction::compact(&self.history);
        if compacted != self.history {
            self.changed();
        }
        self.history = compacted;
        self.forget_choices_past(made);
        self.rebuild();
    }

    /// Builds the part again from its history — all but a reference, whose
    /// scale was read with its bodies, and which no history gives back.
    pub(super) fn rebuild(&mut self) -> bool {
        if !self.is_reference() {
            self.state = PartState::rebuild(&self.history);
        }
        true
    }
}
