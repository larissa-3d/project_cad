//! What the file keeps of a history beside its operations, and a history put
//! back together from it.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::layouts::{Remembered, Written};
use super::marks::{Author, NextRedo, Out, WorkedBy};
use super::step::{Step, StepKind};
use super::{History, Operation, Task};

/// A design with its operations taken out: the ordered index of the steps,
/// what is out of effect, and the numbers already handed out.
///
/// This is what `design/history.json` holds, and it is enough on its own to
/// say what the part is made of and in what order — the operations of a step
/// are read from that step's folder, and only when they are wanted.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Index {
    pub steps: Vec<Step>,
    /// The numbers of the changes made to the variables.
    #[serde(default)]
    pub variables: Vec<u32>,
    /// The numbers of the operations a command of a model made.
    #[serde(default)]
    pub by_a_model: BTreeSet<u32>,
    #[serde(default)]
    pub tasks: Vec<Task>,
    /// How many operations there are but for those the user undid at the end.
    pub applied: usize,
    /// What is out among them.
    #[serde(default)]
    pub out: BTreeMap<u32, Out>,
    #[serde(default)]
    pub layouts: Vec<Written>,
    /// What some of a model's work the user took out was recorded under.
    #[serde(default)]
    pub taken_out: Vec<Written>,
    pub last_operation_number: u32,
    #[serde(default)]
    pub last_sketch_number: u32,
}

impl History {
    /// The index alone, as it goes into the file.
    pub(crate) fn index(&self) -> Index {
        let applied = self.undone_last_from();
        Index {
            steps: self.steps.clone(),
            variables: self.variables.clone(),
            by_a_model: self.by_a_model.clone(),
            tasks: self.tasks.clone(),
            applied,
            out: self.out_before(applied),
            layouts: self.written_layouts(&self.layouts),
            taken_out: self.written_layouts(&self.what_was_taken_out_from()),
            last_operation_number: self.last_operation_number,
            last_sketch_number: self.last_sketch_number,
        }
    }

    /// Puts a history back together from its index and the operations of every
    /// step, run together in the order the index names them.
    ///
    /// Returns nothing when the two do not answer to each other — a step
    /// whose folder holds another number of operations than the index says,
    /// or an end past the last. The part then fails to open rather than
    /// opening on a design nobody can vouch for.
    pub(crate) fn restore(index: Index, operations: Vec<Operation>) -> Option<Self> {
        let counted: usize =
            index.steps.iter().map(Step::len).sum::<usize>() + index.variables.len();
        if counted != operations.len() || index.applied > operations.len() {
            return None;
        }
        // Each step's operations come back from its own folder, so what is
        // handed over is grouped by step, the table's changes last. The list
        // itself is kept in the order things were done, which is what the
        // numbers say and what undo walks.
        let mut taken = operations.into_iter();
        let mut numbered: Vec<(u32, Operation)> = Vec::with_capacity(counted);
        for number in index
            .steps
            .iter()
            .flat_map(Step::operations)
            .chain(&index.variables)
        {
            numbered.push((*number, taken.next()?));
        }
        numbered.sort_by_key(|(number, _)| *number);
        let (numbers, operations): (Vec<u32>, _) = numbered.into_iter().unzip();
        let mut out = index.out;
        let undone_last = numbers[index.applied..].iter();
        out.extend(undone_last.map(|number| (*number, Out::Undone(Author::User))));
        let mut history = Self {
            operations,
            numbers,
            steps: index.steps,
            variables: Vec::new(),
            by_a_model: index.by_a_model,
            tasks: index.tasks,
            out,
            layouts: Vec::new(),
            stood: None,
            remembered: Remembered::default(),
            author: WorkedBy::default(),
            to_redo: NextRedo::default(),
            last_operation_number: index.last_operation_number,
            last_sketch_number: index.last_sketch_number,
        };
        history.regroup();
        history.layouts = history.layouts_read(index.layouts);
        history.remember(history.layouts_read(index.taken_out));
        history.keep_marks_of_what_is_listed();
        history.group_into_tasks();
        history.number_the_unnumbered();
        history.stands_on_what_it_lists().then_some(history)
    }

    /// Puts every operation back under the step it edits.
    ///
    /// Which step an operation belongs to is worked out from the operation
    /// itself, so it is never read back wrong: a design written before that
    /// was decided comes back grouped the way it is replayed, rather than the
    /// way it happened to be filed. Only an operation opening a step is taken
    /// at the index's word, which lists it first in that step: a step put in
    /// among the others stands in the index where it is in the part, not where
    /// its number would put it.
    fn regroup(&mut self) {
        let mut steps: Vec<Step> = self.steps.iter().map(Step::emptied).collect();
        let mut variables = Vec::new();
        for (number, operation) in self.numbers.iter().zip(&self.operations) {
            if matches!(operation, Operation::Variable(_)) {
                variables.push(*number);
                continue;
            }
            let owner = match StepKind::opened_by(operation) {
                Some(_) => self
                    .steps
                    .iter()
                    .position(|step| step.operations().first() == Some(number)),
                None => StepKind::owner(&steps, operation),
            };
            if let Some(step) = owner.and_then(|owner| steps.get_mut(owner)) {
                step.record(*number);
            }
        }
        self.steps = steps;
        self.variables = variables;
    }
}
