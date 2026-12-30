//! Recording what is done to a part, and moving through what was: the way in of
//! everything done by hand, and of a model's work in its own copy. What touches
//! something a model holds is refused before anything of it is done.

use super::{PartDocument, VERSION_WITH_AN_IMPORT};
use crate::history::{History, Operation, StepKind};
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
        self.forget_what_came_back();
    }

    /// Records an operation and applies it. Recording and applying go together
    /// so the two can never fall out of step. A rule refused is neither: it
    /// left the drawing as it was, and would only be a step that does nothing.
    /// Nor is an edge the kernel declines: the part is put back as it stood.
    /// Nor is anything done to a reference, which has no history to record it
    /// in, nor what the history does not take: an import further down than the
    /// first step would leave a file that does not open again; nor what is done
    /// in a sketch, or to a section, that is out of effect.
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
        if self.history.is_done_where_all_is_out(&operation) {
            return None;
        }
        self.apply_live(operation)
    }

    /// The part as the next operation is recorded on it, when that is not as it
    /// is shown: what whoever records had undone last leaves the list. Nothing
    /// else moves, and what is there keeps its name.
    pub fn as_recorded_on(&self) -> Option<Self> {
        self.history.has_something_to_drop().then(|| {
            let mut dropped = self.clone();
            dropped.history.drop_what_was_undone();
            dropped
        })
    }

    fn apply_live(&mut self, operation: Operation) -> Option<Outcome> {
        let made = self.sections_made_if_undone();
        let before = matches!(operation, Operation::Blend { .. }).then(|| self.state.clone());
        let is_something_out = self.history.has_something_out();
        if is_something_out && let Some(kind) = StepKind::opened_by(&operation) {
            let made = self.history.made_once_recorded(kind);
            self.state.about_to_make(kind, made);
        }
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
            self.metadata.schema_version = VERSION_WITH_AN_IMPORT;
        }
        let changes_a_variable = matches!(operation, Operation::Variable(_));
        // One naming a sketch the part does not have is not recorded.
        let listed = (self.history.next_number(), self.history.can_redo());
        self.history.push(operation);
        if listed != (self.history.next_number(), self.history.can_redo()) {
            self.changed();
        }
        // What another undid last may have a rank in the table from now on.
        if changes_a_variable && is_something_out {
            self.state.read_variables(&self.history);
        }
        // An edit landing in an earlier step changed a drawing the matter after
        // it stands on, so the part is built again rather than patched. Drawing
        // in the step already open lands at the end and costs nothing.
        if !self.history.last_is_at_the_end() {
            self.history.notes_how_it_stood(&self.state);
            self.rebuild();
        }
        outcome
    }

    /// Takes back the last thing done by whoever works in this copy: the user,
    /// or a model in its own.
    pub fn undo(&mut self) -> bool {
        self.undo_the_last(1)
    }

    /// Takes back that many of them at once, or none when there are fewer.
    pub fn undo_the_last(&mut self, times: usize) -> bool {
        let going: Vec<usize> = self.history.left_to_undo().take(times).collect();
        if going.is_empty() || going.len() < times {
            return false;
        }
        self.go_over(&going, |history, standing| {
            history.undo_the_last(times, Some(standing));
        })
    }

    pub fn redo(&mut self) -> bool {
        let next = self.history.next_to_redo();
        next.is_some_and(|next| {
            self.go_over(&[next], |history, standing| {
                history.redo_the_next(Some(standing));
            })
        })
    }

    /// Puts the part back the way it was at that place of the list, whoever did
    /// what is crossed.
    pub fn rewind_to(&mut self, place: usize) {
        self.go_to(&self.history.kept_going_to(place));
    }

    /// Leaves in effect what the list shows down to the operation before that
    /// place, and nothing after it. Nothing changes where the part stands already.
    pub fn stand_after(&mut self, place: usize) {
        if self.history.stands_after(place) {
            return;
        }
        self.go_to(&self.history.kept_standing_after(place));
    }

    fn go_to(&mut self, kept: &[bool]) {
        let crossed = self.history.crossed_keeping(kept);
        self.go_over(&crossed, |history, standing| {
            history.go_to(kept, Some(standing));
        });
    }

    /// Moves through the history over the operations at those places, refused
    /// whole when a model holds something any of them touches. The part is built
    /// again even where it already stands, and once: `goes` is given the part as it
    /// stood, for what it needs to know of it.
    fn go_over(&mut self, crossed: &[usize], goes: impl FnOnce(&mut History, &PartState)) -> bool {
        if self.is_held_over(crossed) {
            return false;
        }
        goes(&mut self.history, &self.state);
        if !crossed.is_empty() {
            self.changed();
        }
        self.rebuild()
    }

    /// Whether a model holds something the operations at those places touch, which
    /// [`Self::take_held_off`] then says.
    pub(super) fn is_held_over(&mut self, crossed: &[usize]) -> bool {
        let touched = self.touched_crossing(crossed);
        !crossed.is_empty() && self.held_off_by(&touched).is_some()
    }

    /// Builds the part again from its history — all but a reference, whose
    /// scale was read with its bodies, and which no history gives back.
    pub(super) fn rebuild(&mut self) -> bool {
        if !self.is_reference() {
            self.state = self.history.rebuilt();
        }
        true
    }
}
