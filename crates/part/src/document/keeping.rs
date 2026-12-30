//! What goes of a model's task when some of it is kept, all that this needs being
//! kept with it.

use std::collections::{BTreeMap, BTreeSet};

use super::PartDocument;

impl PartDocument {
    /// What is in effect of that task and `kept` holds without: `kept` are lines of
    /// it, or operations of anyone's, by their numbers. What has no line stays or
    /// goes with the line before it.
    pub fn rest_of(&self, task: u32, kept: &BTreeSet<u32>) -> BTreeSet<u32> {
        self.rest(task, kept.clone(), false)
    }

    /// The same, less all that anything else of the part rests on.
    pub fn rest_nothing_stands_on(&self, task: u32, kept: &BTreeSet<u32>) -> BTreeSet<u32> {
        self.rest(task, kept.clone(), true)
    }

    /// What stays of that task for each of those lines of it to hold, the line
    /// itself among it; nothing for one out of effect.
    pub fn staying_for(&self, task: u32, lines: &BTreeSet<u32>) -> BTreeMap<u32, BTreeSet<u32>> {
        let all = self.left_of(task);
        let stands = self.standing_with(lines, &all, &self.history.lines_of_task(task));
        let each = stands.under.into_iter();
        each.map(|(line, under)| (line, &under & &all)).collect()
    }

    fn rest(&self, task: u32, mut kept: BTreeSet<u32>, and_what_stands: bool) -> BTreeSet<u32> {
        let all = self.left_of(task);
        if kept.is_empty() && !and_what_stands {
            return all;
        }
        let lines = self.history.lines_of_task(task);
        loop {
            let stands = self.standing_with(&kept, &all, &lines);
            let resting: BTreeSet<u32> = stands.resting.into_iter().collect();
            if !and_what_stands || resting.is_subset(&kept) {
                return stands.going;
            }
            kept.extend(resting);
        }
    }

    /// What is in effect of that task and may be taken back.
    fn left_of(&self, task: u32) -> BTreeSet<u32> {
        let all = self.history.task(task).map(|task| &task.operations);
        let all = self.places_to_take_back(&all.into_iter().flatten().copied().collect());
        let all = all.into_iter().filter_map(|at| self.history.number_at(at));
        all.collect()
    }
}
