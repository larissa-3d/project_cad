//! What of the list is out of effect, by whom, and moving through it.
//!
//! A user and a model work on the same list. Each undoes and redoes what they
//! did themselves, wherever it stands: the last thing they did that is in
//! effect goes out, the first they undid comes back. What is out keeps its place
//! in the list, and what is done after it is still read as it was recorded
//! (`layouts.rs`).
//!
//! What the user undid at the very end is what an application with one hand at
//! work undoes: the file says it by a length, as it did there.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::{History, Operation, StepKind, UnderAHold};
use crate::state::PartState;
use crate::variables::VariableChange;

/// Who records in a history, and undoes in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Author {
    #[default]
    User,
    Model,
}

/// Why an operation is out of effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Out {
    /// Undone by that one, who can redo it.
    Undone(Author),
    /// Out for good as far as undo and redo go: whoever undid it went on.
    ForGood,
    /// The same of a model's work, undone by the user: it is not done again
    /// without them (`done_again.rs`).
    ForGoodByTheUser,
    /// Taken back by the user with the task it is of, and put back with it.
    TakenBack,
    /// Undone by that one before operations of its task were taken back, the first
    /// of which is `with`: once that comes back it can be redone again.
    UndoneBefore { by: Author, with: u32 },
}

impl Out {
    pub(super) fn undone_by(self) -> Option<Author> {
        match self {
            Self::Undone(by) | Self::UndoneBefore { by, .. } => Some(by),
            Self::ForGood | Self::ForGoodByTheUser | Self::TakenBack => None,
        }
    }
}

/// Who works in this copy of the history, and under which hold. No part of what
/// the history is: two that differ by it alone are the same.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct WorkedBy {
    pub(super) author: Author,
    pub(super) hold: Option<UnderAHold>,
}

impl PartialEq for WorkedBy {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// Where what redo brings back stands, and the name it would give twice.
type ToRedo = (Option<usize>, Option<String>);

/// The answer to what redo does next, once asked. No part of what the history is.
#[derive(Clone, Debug, Default)]
pub(super) struct NextRedo(OnceLock<ToRedo>);

impl PartialEq for NextRedo {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl History {
    /// Hands the history to that one, whose work what is recorded, undone and
    /// redone from then on is; a model may work under a hold.
    pub(crate) fn worked_by(&mut self, author: Author, hold: Option<UnderAHold>) {
        self.author = WorkedBy { author, hold };
        self.to_redo = NextRedo::default();
    }

    pub(super) fn is_worked_by_a_model(&self) -> bool {
        self.author.author == Author::Model
    }

    /// What is in effect, by its place in the list.
    pub fn in_effect(&self) -> impl Iterator<Item = (usize, &Operation)> {
        let listed = self.operations.iter().enumerate();
        listed.filter(|(position, _)| !self.is_undone(*position))
    }

    /// The same, the last first.
    pub fn last_in_effect(&self) -> impl Iterator<Item = (usize, &Operation)> {
        let listed = self.operations.iter().enumerate();
        listed
            .rev()
            .filter(|(position, _)| !self.is_undone(*position))
    }

    /// The same, each by its number.
    pub(crate) fn numbered_in_effect(&self) -> impl Iterator<Item = (u32, &Operation)> {
        self.in_effect()
            .map(|(position, operation)| (self.numbers[position], operation))
    }

    /// Whether the operation at that place of the list is out of effect.
    pub fn is_undone(&self, position: usize) -> bool {
        self.out_at(position).is_some()
    }

    pub(super) fn out_at(&self, position: usize) -> Option<Out> {
        self.out.get(&self.numbers[position]).copied()
    }

    /// Whether the operation of that number is in effect: recorded, and not
    /// undone.
    pub(crate) fn is_in_effect(&self, number: u32) -> bool {
        self.position_of(number)
            .is_some_and(|at| !self.is_undone(at))
    }

    /// Whether the sketch or the section of that rank is out of effect.
    pub(crate) fn is_out(&self, kind: StepKind, rank: usize) -> bool {
        let made = || self.made(kind).get(rank).copied();
        self.has_something_out() && made().is_some_and(|number| !self.is_in_effect(number))
    }

    /// Whether an operation is done in a sketch out of effect, or to a section.
    pub(crate) fn is_done_where_all_is_out(&self, operation: &Operation) -> bool {
        let sketch = operation.drawing();
        let section = match operation {
            Operation::CreateSketchOnSection { section, .. } => Some(*section),
            _ => operation.edits_section(),
        };
        sketch.is_some_and(|sketch| self.is_out(StepKind::Sketch, sketch))
            || section.is_some_and(|section| self.is_out(StepKind::Section, section))
    }

    /// Where the end of the list the user undid starts: with one hand at work,
    /// all that is ever out.
    pub(super) fn undone_last_from(&self) -> usize {
        let undone = Some(Out::Undone(Author::User));
        let last = (0..self.operations.len()).rev();
        self.operations.len() - last.take_while(|at| self.out_at(*at) == undone).count()
    }

    /// What is out before that place of the list.
    pub(super) fn out_before(&self, place: usize) -> BTreeMap<u32, Out> {
        let mut out = self.out.clone();
        if let Some(first) = self.numbers.get(place) {
            out.split_off(first);
        }
        out
    }

    /// Whether anything but what the user undid at the end is out: what an
    /// application that knows no marks would show in effect.
    pub(crate) fn has_marks(&self) -> bool {
        let undone_last = self.operations.len() - self.undone_last_from();
        self.out.len() > undone_last || !self.layouts.is_empty()
    }

    pub(crate) fn has_something_out(&self) -> bool {
        !self.out.is_empty()
    }

    /// The numbers of what is out.
    pub(super) fn numbers_out(&self) -> impl Iterator<Item = u32> {
        self.out.keys().copied()
    }

    /// Whether the user undid the operation at that place, and can redo it.
    pub fn is_undone_by_the_user(&self, position: usize) -> bool {
        self.out_at(position) == Some(Out::Undone(Author::User))
    }

    /// Whether the operation at that place was undone and can no longer be
    /// redone, by whoever nor by going back to it.
    pub fn is_undone_for_good(&self, position: usize) -> bool {
        let out = self.out_at(position);
        matches!(out, Some(Out::ForGood | Out::ForGoodByTheUser))
    }

    /// Whether the user took the operation at that place back with its task.
    pub fn is_taken_back(&self, position: usize) -> bool {
        self.out_at(position) == Some(Out::TakenBack)
    }

    /// Whether the operation at that place is the user's, and can no longer be
    /// redone: nothing tells of it any more.
    pub fn is_forgotten(&self, position: usize) -> bool {
        self.is_undone_for_good(position) && !self.is_by_a_model(position)
    }

    /// Where what undo would take back stands, the first to go first: what is
    /// in effect of whoever works in this history, but for the import a part
    /// stands on. A model that holds something goes through its task alone.
    pub fn left_to_undo(&self) -> impl Iterator<Item = usize> {
        let floor = self.floor();
        self.last_in_effect()
            .map(|(position, _)| position)
            .filter(move |position| *position >= floor && self.is_theirs_to_undo(*position))
    }

    /// Where the operation redo would bring back stands: the first they undid.
    /// Nothing while it would give a variable a name another took since.
    pub fn next_to_redo(&self) -> Option<usize> {
        let (next, taken) = self.to_redo();
        next.filter(|_| taken.is_none())
    }

    /// The name another variable took since, which keeps redo from being done.
    pub fn name_redo_would_double(&self) -> Option<&str> {
        self.to_redo().1.as_deref()
    }

    /// Asked at every frame, and worked out once for each thing done. The user
    /// goes down what the list shows, a model through what it did.
    fn to_redo(&self) -> &ToRedo {
        self.to_redo.0.get_or_init(|| {
            let mut all = match self.is_worked_by_a_model() {
                true => (0..self.operations.len()).collect(),
                false => self.positions_shown(),
            }
            .into_iter();
            let next = all.find(|position| self.is_theirs_to_redo(*position));
            (next, next.and_then(|next| self.name_doubled_by(&[next])))
        })
    }

    /// How many times redo can go.
    pub fn left_to_redo(&self) -> usize {
        (0..self.operations.len())
            .filter(|position| self.is_theirs_to_redo(*position))
            .count()
    }

    fn is_theirs_to_undo(&self, position: usize) -> bool {
        self.is_their_own(position) && self.is_of_the_task_at_work(position)
    }

    fn is_theirs_to_redo(&self, position: usize) -> bool {
        self.out_at(position) == Some(Out::Undone(self.author.author))
            && self.is_of_the_task_at_work(position)
    }

    pub(super) fn is_their_own(&self, position: usize) -> bool {
        self.is_by_a_model(position) == self.is_worked_by_a_model()
    }

    /// The name those operations, back in effect, would give to two variables.
    pub(crate) fn name_doubled_by(&self, back: &[usize]) -> Option<String> {
        let changes = |position: &usize| {
            matches!(
                self.operations[*position],
                Operation::Variable(VariableChange::Added { .. } | VariableChange::Edited { .. })
            )
        };
        if !self.has_marks() || !back.iter().any(changes) {
            return None;
        }
        let mut trial = self.clone();
        trial.marked(|out, numbers| {
            for position in back {
                out.remove(&numbers[*position]);
            }
        });
        let table = trial.table();
        let mut names: Vec<&str> = table.live().map(|(_, one)| one.name()).collect();
        names.sort_unstable();
        let alike = names.windows(2).find(|pair| pair[0] == pair[1]);
        alike.map(|pair| pair[0].to_string())
    }

    pub fn can_undo(&self) -> bool {
        self.left_to_undo().next().is_some()
    }

    pub fn can_redo(&self) -> bool {
        self.next_to_redo().is_some()
    }

    pub fn undo(&mut self) -> bool {
        self.undo_the_last(1, None)
    }

    /// Takes back that many at once, and says whether there were as many.
    /// `standing` is the part this history comes to, when it is at hand.
    pub(crate) fn undo_the_last(&mut self, times: usize, standing: Option<&PartState>) -> bool {
        let going: Vec<usize> = self.left_to_undo().take(times).collect();
        if going.is_empty() || going.len() < times {
            return false;
        }
        let undone = Out::Undone(self.author.author);
        self.remark(standing, |out, numbers| {
            out.extend(going.iter().map(|place| (numbers[*place], undone)));
        });
        true
    }

    pub fn redo(&mut self) -> bool {
        self.redo_the_next(None)
    }

    pub(crate) fn redo_the_next(&mut self, standing: Option<&PartState>) -> bool {
        let Some(next) = self.next_to_redo() else {
            return false;
        };
        self.remark(standing, |out, numbers| {
            out.remove(&numbers[next]);
        });
        true
    }

    /// Puts the part back the way it was at that place of the list, whoever did
    /// what: from there on all is out, before it all that was undone is in
    /// effect again. The import a part stands on stays, and what can no longer
    /// be redone stays out.
    pub fn rewind_to(&mut self, place: usize) {
        self.go_to(&self.kept_going_to(place), None);
    }

    /// Whether each operation would be in effect once the part went back to that
    /// place, but for what does not come back.
    pub(crate) fn kept_going_to(&self, place: usize) -> Vec<bool> {
        let place = self.nearest_to(place);
        (0..self.operations.len()).map(|at| at < place).collect()
    }

    pub(crate) fn go_to(&mut self, kept: &[bool], standing: Option<&PartState>) {
        let undone = Out::Undone(self.author.author);
        let crossed = self.crossed_keeping(kept);
        self.remark(standing, |out, numbers| {
            for number in crossed.iter().map(|at| numbers[*at]) {
                if out.remove(&number).is_none() {
                    out.insert(number, undone);
                }
            }
        });
    }

    /// The places of the operations [`Self::rewind_to`] would take back or bring
    /// back.
    pub fn crossed_going_to(&self, place: usize) -> Vec<usize> {
        self.crossed_keeping(&self.kept_going_to(place))
    }

    pub(crate) fn crossed_keeping(&self, kept: &[bool]) -> Vec<usize> {
        let is_crossed = |position: &usize| match self.out_at(*position) {
            None => !kept[*position],
            Some(Out::Undone(_)) => kept[*position],
            Some(_) => false,
        };
        (0..self.operations.len()).filter(is_crossed).collect()
    }

    /// Marks and unmarks, every name still read as it was recorded.
    pub(super) fn remark(
        &mut self,
        standing: Option<&PartState>,
        change: impl FnOnce(&mut BTreeMap<u32, Out>, &[u32]),
    ) {
        let (before, recorded) = (self.clone(), self.recorded());
        self.marked(change);
        let stood = standing.and_then(|part| self.as_it_stood_before(&before, part));
        self.settle_layouts(recorded, stood);
    }

    fn marked(&mut self, change: impl FnOnce(&mut BTreeMap<u32, Out>, &[u32])) {
        self.to_redo = NextRedo::default();
        change(&mut self.out, &self.numbers);
    }
}
