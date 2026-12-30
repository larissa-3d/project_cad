//! Everything done to a part, in order, and what of it is in effect.

use std::collections::{BTreeMap, BTreeSet};

mod authorship;
mod blend;
mod counting;
mod cut_change;
mod disturbing;
mod done_again;
mod dropping;
mod edits;
mod ellipse_resize;
mod gesture;
mod import;
mod index;
mod insertion;
mod key_steps;
mod layouts;
mod lines;
mod listed;
mod marks;
mod matter_change;
mod mirror_asked;
mod names;
mod numbering;
mod operation;
mod pattern_change;
mod point_ref;
mod raising;
mod section;
mod settling;
mod sizes;
mod sketch_numbers;
mod step;
mod table;
mod tasks;
pub use blend::BlendShape;
pub use cut_change::{CutAsked, CutChange};
pub use ellipse_resize::EllipseResize;
pub(crate) use import::NoBody;
pub use import::{Import, LONGEST_IMPORT};
pub(crate) use index::Index;
pub(crate) use layouts::{Count, Counts, Written};
use layouts::{Layout, Remembered};
pub use lines::Line;
pub use listed::{Block, Listed};
pub use marks::Author;
pub(crate) use marks::Out;
use marks::{NextRedo, WorkedBy};
pub use mirror_asked::MirrorAsked;
pub(crate) use names::NamesIn;
pub use operation::Operation;
pub use pattern_change::PatternChange;
pub use point_ref::PointRef;
pub use raising::{ExtrusionMode, FaceAnchor, RevolutionAxis};
pub use section::{SectionAsked, SideDrawing};
use settling::Stood;
pub(crate) use settling::{face_ranked, thing_at};
pub(crate) use sizes::FirstValue;
pub use sizes::{ChamferAsked, RepeatsAsked};
pub use step::{Step, StepKind};
pub use tasks::Task;
pub(crate) use tasks::UnderAHold;

/// Everything done to a part, in order, with what of it is out of effect.
///
/// The part's geometry is not stored: it is rebuilt by replaying this list. So
/// undo, redo and "go back to this step" are all the same operation — marking
/// what is out — and what can be redone survives being saved and reopened.
///
/// The list is also grouped into the major steps of the design — a sketch and
/// what was drawn on it, an extrusion — and that grouping is recorded rather
/// than worked out from the list: it is what the file is laid out by, one
/// folder per step, and what an edit of a past step will hang on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct History {
    operations: Vec<Operation>,
    /// The number each operation was given, in the same order. Kept beside the
    /// list rather than worked out from a position: undoing and pushing again
    /// leaves a gap in the numbers, and the steps name operations by number.
    numbers: Vec<u32>,
    steps: Vec<Step>,
    /// The numbers of the changes made to the part's variables, in the order
    /// they were made. They are filed under no step: the variables are a
    /// table of the whole part, and every step reads its sizes from it.
    variables: Vec<u32>,
    /// The numbers of the operations a command of a model made.
    by_a_model: BTreeSet<u32>,
    /// What a model did in one go, in the order it was begun.
    tasks: Vec<Task>,
    /// What is out of effect, by number, and why.
    out: BTreeMap<u32, Out>,
    /// What operations were recorded under, where that is not what is out now.
    layouts: Vec<Layout>,
    /// How the part stood before the change it is about to be rebuilt with.
    stood: Option<Stood>,
    remembered: Remembered,
    author: WorkedBy,
    to_redo: NextRedo,
    last_operation_number: u32,
    /// The highest number a sketch was ever given, its sketch dropped or not.
    last_sketch_number: u32,
}

impl History {
    pub fn operations(&self) -> &[Operation] {
        &self.operations
    }

    /// The major steps of the design, in the order of the part: the order they
    /// were made, but for a step put in among the others.
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// The operations recorded under one step, in the order they were done.
    ///
    /// They are no longer a stretch of the list: an operation belongs to the
    /// step it edits, and one of those can be typed at any time.
    pub(crate) fn operations_of(&self, step: usize) -> Vec<Operation> {
        self.steps[step]
            .operations()
            .iter()
            .filter_map(|number| self.at(*number).cloned())
            .collect()
    }

    pub(crate) fn at(&self, number: u32) -> Option<&Operation> {
        let at = self.position_of(number)?;
        self.operations.get(at)
    }

    /// Whether the operation just recorded landed in the step the design ends
    /// on.
    ///
    /// When it did not, it is replayed before everything raised after it, and
    /// applying it to the part as it stands would change the drawing and leave
    /// the matter behind.
    pub fn last_is_at_the_end(&self) -> bool {
        match (self.steps.last(), self.numbers.last()) {
            (Some(step), Some(newest)) => step.operations().last() == Some(newest),
            _ => true,
        }
    }

    /// The operations in effect in the order they are replayed: each step whole,
    /// in the order the steps were made, rather than in the order things were
    /// typed.
    ///
    /// That is what makes an extrusion rebuild when the sketch it stands on is
    /// edited long afterwards. Undo walks the other order, which is the one
    /// the list is kept in.
    ///
    /// Each comes with its number, which is what names a step whose size does
    /// not hold once the part is rebuilt. A step of matter changed since it
    /// was raised comes as its latest change in effect, under its own number.
    pub fn replay_order(&self) -> Vec<(u32, &Operation)> {
        let laid = self.laying_order().into_iter();
        laid.filter(|(_, _, in_effect)| *in_effect)
            .map(|(number, operation, _)| (number, operation))
            .collect()
    }

    /// The same with what is out before something done since: whether each is in
    /// effect.
    pub(crate) fn laying_order(&self) -> Vec<(u32, &Operation, bool)> {
        let last = self.last_in_effect().next();
        let listed = last.map_or(0, |(last, _)| last + 1);
        let listed: BTreeSet<u32> = self.numbers[..listed].iter().copied().collect();
        let changed = self.changes_in_effect();
        self.steps
            .iter()
            .flat_map(|step| step.operations())
            .filter(|number| listed.contains(number))
            .filter_map(|number| {
                let replayed = changed.get(number).copied().or_else(|| self.at(*number));
                Some((*number, replayed?, !self.out.contains_key(number)))
            })
            .collect()
    }

    /// Where the operation of that number stands in the list, which is the
    /// place the history shows it at.
    pub fn position_of(&self, number: u32) -> Option<usize> {
        self.numbers.binary_search(&number).ok()
    }

    /// Whether the first size this part was ever given is one with nothing
    /// drawn to read it against — a step of matter's depth, a pattern's step.
    ///
    /// Asked in the order things were typed, which [`Self::replay_order`] is
    /// not: a value set on a drawing replays with that drawing's step, so a
    /// dimension typed long after an extrusion still reaches the part before
    /// it. Chronology is what "the part's first value" means, and a replay that
    /// asked its own order would hand the scale to the dimension every time.
    pub(crate) fn first_size_is_off_the_drawing(&self) -> bool {
        self.in_effect()
            .find_map(|(_, operation)| operation.first_value())
            == Some(FirstValue::OffTheDrawing)
    }

    pub fn is_empty(&self) -> bool {
        self.operations.is_empty()
    }

    /// Records a new operation. What its author had undone can no longer be
    /// redone: the part has taken a different turn, and keeping the old branch
    /// would leave a redo that no longer follows from what is on screen. What
    /// the other had undone still can. An operation the history does not take
    /// records nothing, and drops nothing.
    pub fn push(&mut self, operation: Operation) {
        if !self.takes(&operation) {
            return;
        }
        self.drop_what_was_undone();
        let recorded = self.recorded();
        self.record(operation);
        self.settle_layouts(recorded, None);
    }

    fn record(&mut self, operation: Operation) {
        if matches!(operation, Operation::Variable(_)) {
            let number = self.number(operation);
            self.variables.push(number);
            return;
        }
        // An operation that opens no step names the sketch it belongs to. With
        // none of that name it is of a sketch the part does not have:
        // `PartState` makes nothing of it either, so recording it would leave a
        // step in the file with nothing to say what it stands on. Nothing
        // happened, and the two stay in step.
        let owner = match StepKind::opened_by(&operation) {
            Some(kind) => {
                let opened = self.open(kind);
                self.steps.push(opened);
                self.steps.len() - 1
            }
            None => match StepKind::owner(&self.steps, &operation) {
                Some(step) => step,
                None => return,
            },
        };
        let number = self.number(operation);
        self.steps[owner].record(number);
    }

    /// Takes out of the steps, the variables, the marks and what a model made
    /// every number that names no operation of the list any more.
    fn forget_what_left_the_list(&mut self) {
        let left: BTreeSet<u32> = self.numbers.iter().copied().collect();
        self.steps.retain_mut(|step| {
            step.keep_only(&left);
            !step.is_empty()
        });
        self.variables.retain(|number| left.contains(number));
        self.keep_marks_of_what_is_listed();
    }

    fn keep_marks_of_what_is_listed(&mut self) {
        let listed: BTreeSet<u32> = self.numbers.iter().copied().collect();
        self.by_a_model.retain(|number| listed.contains(number));
        self.out.retain(|number, _| listed.contains(number));
        self.keep_tasks_of_what_is_listed(&listed);
        self.keep_layouts_of_what_is_listed(&listed);
        self.to_redo = NextRedo::default();
    }
}

#[cfg(test)]
mod tests;
