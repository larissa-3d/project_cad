//! What a model did in one go, which the user takes back whole.
//!
//! Under a hold, all it does until it lets go is one task, which stands after the
//! step held. With none, it goes on with its last task until the user does
//! something, or takes that one back; and so is gathered what a part from before
//! the tasks holds.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{History, Out};
use crate::state::PartState;

/// What a model did from a hold to its release, or in a row without one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    /// That of its first operation, even once that one left the list.
    pub number: u32,
    /// The step held, by the operation that opened it; none without one, or with
    /// the whole part held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<u32>,
    /// Its operations still in the list, in the order they were done.
    pub operations: Vec<u32>,
}

/// What a model that holds something works on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct UnderAHold {
    pub(crate) after: Option<u32>,
    /// Nothing until something is done under the hold.
    pub(crate) task: Option<u32>,
}

impl History {
    /// In the order they were begun.
    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    pub fn task(&self, number: u32) -> Option<&Task> {
        self.tasks.iter().find(|task| task.number == number)
    }

    /// Whether something of that task is in effect, for the user to take back.
    pub fn can_take_back(&self, task: u32) -> bool {
        self.has_one_of(task, |place| {
            place >= self.floor() && !self.is_undone(place)
        })
    }

    /// Whether something of that task was taken back, for the user to put back.
    pub fn can_put_back(&self, task: u32) -> bool {
        self.has_one_of(task, |place| self.is_taken_back(place))
    }

    /// Whether the operation at that place is out and comes back with its task
    /// alone: taken back with some of it, or undone before that.
    pub fn is_out_with_its_task(&self, position: usize) -> bool {
        let out = self.out_at(position);
        matches!(out, Some(Out::TakenBack | Out::UndoneBefore { .. }))
    }

    /// Takes the operations at those places out with their task, and keeps what
    /// was undone of it already from coming back without them.
    pub(crate) fn take_back(&mut self, going: &[usize], standing: Option<&PartState>) {
        let going: BTreeSet<u32> = going.iter().map(|at| self.numbers[*at]).collect();
        let mut marks = Vec::new();
        for task in &self.tasks {
            let mut operations = task.operations.iter();
            let Some(with) = operations.find(|one| going.contains(one)) else {
                continue;
            };
            for one in &task.operations {
                if let Some(Out::Undone(by)) = self.out.get(one) {
                    let (by, with) = (*by, *with);
                    marks.push((*one, Out::UndoneBefore { by, with }));
                }
            }
        }
        self.remark(standing, |out, _| {
            out.extend(marks);
            out.extend(going.iter().map(|number| (*number, Out::TakenBack)));
        });
    }

    /// Brings them back in effect, and what was undone before they went can be
    /// redone again.
    pub(crate) fn put_back(&mut self, coming: &[usize], standing: Option<&PartState>) {
        let coming: BTreeSet<u32> = coming.iter().map(|at| self.numbers[*at]).collect();
        self.remark(standing, |out, _| {
            out.retain(|number, _| !coming.contains(number));
            for out in out.values_mut() {
                match *out {
                    Out::UndoneBefore { by, with } if coming.contains(&with) => {
                        *out = Out::Undone(by);
                    }
                    _ => {}
                }
            }
        });
    }

    fn has_one_of(&self, task: u32, is_one: impl Fn(usize) -> bool) -> bool {
        let operations = self.task(task).map(|task| &task.operations);
        let mut places = (operations.into_iter().flatten())
            .filter_map(|number| self.numbers.binary_search(number).ok());
        places.any(is_one)
    }

    /// The task what is done under the hold goes in.
    pub(crate) fn task_at_work(&self) -> Option<u32> {
        self.author.hold?.task
    }

    /// Whether whoever works here may undo and redo what stands at that place: a
    /// model that holds something, in the task of that hold alone.
    pub(super) fn is_of_the_task_at_work(&self, position: usize) -> bool {
        let Some(hold) = self.author.hold else {
            return true;
        };
        let mut tasks = self.tasks.iter();
        let task = tasks.find(|task| Some(task.number) == hold.task);
        task.is_some_and(|task| task.operations.contains(&self.numbers[position]))
    }

    /// Puts what a model just did, the last of the list, in the task it is of.
    pub(super) fn file_under_its_task(&mut self, number: u32) {
        let Some(hold) = &mut self.author.hold else {
            self.group_into_tasks();
            return;
        };
        let task = *hold.task.get_or_insert(number);
        let at = self.tasks.partition_point(|one| one.number < task);
        // One whose operations had all left is begun again as it was.
        if self.tasks.get(at).is_none_or(|one| one.number != task) {
            let begun = Task {
                number: task,
                after: hold.after,
                operations: Vec::new(),
            };
            self.tasks.insert(at, begun);
        }
        self.tasks[at].operations.push(number);
    }

    /// Puts what a model did under no hold, and is of no task yet, with what it
    /// did right before, nothing of the user's being in between: unless the user
    /// took that back.
    pub(super) fn group_into_tasks(&mut self) {
        if self.by_a_model.is_empty() {
            return;
        }
        let tasks = std::mem::take(&mut self.tasks).into_iter();
        let mut tasks: BTreeMap<u32, Task> = tasks.map(|task| (task.number, task)).collect();
        let filed = tasks.values().flat_map(|task| {
            let operations = task.operations.iter();
            operations.map(|operation| (*operation, task.number))
        });
        let filed: BTreeMap<u32, u32> = filed.collect();
        let is_taken_back = |task: &Task| {
            let mut operations = task.operations.iter();
            operations.any(|one| self.out.get(one) == Some(&Out::TakenBack))
        };
        let mut last = None;
        for number in &self.numbers {
            if !self.by_a_model.contains(number) {
                last = None;
            } else if let Some(task) = filed.get(number) {
                if tasks[task].after.is_none() {
                    last = Some(*task);
                }
            } else {
                let task = last.filter(|task| !is_taken_back(&tasks[task]));
                let task = *last.insert(task.unwrap_or(*number));
                let task = tasks.entry(task).or_insert_with(|| Task {
                    number: *number,
                    after: None,
                    operations: Vec::new(),
                });
                task.operations.push(*number);
            }
        }
        self.tasks = tasks.into_values().collect();
    }

    /// Each operation is of one task at the most, whatever a file says.
    pub(super) fn keep_tasks_of_what_is_listed(&mut self, listed: &BTreeSet<u32>) {
        let mut left = listed.clone();
        self.tasks.retain_mut(|task| {
            task.operations.retain(|number| left.remove(number));
            !task.operations.is_empty()
        });
    }
}
