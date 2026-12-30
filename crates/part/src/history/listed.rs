//! The history as the list shows it: what a model did in one task is one block,
//! right after the step it held, and the rest is in the order it was done.

use std::collections::{BTreeMap, BTreeSet};

use super::{History, Line, Task};

/// One thing of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Listed {
    Line(Line),
    Block(Block),
}

/// A task of a model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub task: u32,
    /// None when nothing of it has a line, a section kept say.
    pub lines: Vec<Line>,
    /// Whether something of it was taken back by the user.
    pub can_be_put_back: bool,
}

enum Shown<'a> {
    /// What stands at that place of the list.
    One(usize),
    Task(&'a Task),
}

impl History {
    /// The list as it is shown. A line keeps the number it has in
    /// [`Self::lines`]; its `current` and its `back_to`, which
    /// `PartDocument::stand_after` takes, go by what is shown.
    pub fn listed(&self) -> Vec<Listed> {
        let shown = self.shown();
        let mut lines = self.lines_shown(&self.positions_of(&shown));
        let taken = |lines: &mut BTreeMap<usize, Line>, position| lines.remove(&position);
        shown
            .iter()
            .filter_map(|one| match one {
                Shown::One(position) => taken(&mut lines, *position).map(Listed::Line),
                Shown::Task(task) => {
                    let places = self.places_of(task);
                    Some(Listed::Block(Block {
                        task: task.number,
                        can_be_put_back: places.iter().any(|at| self.is_taken_back(*at)),
                        lines: (places.into_iter())
                            .filter_map(|position| taken(&mut lines, position))
                            .collect(),
                    }))
                }
            })
            .collect()
    }

    /// What is in effect of that task, line by line: the operation the line shows,
    /// then those with none after it. What has no line before it is left out.
    pub(crate) fn lines_of_task(&self, task: u32) -> Vec<BTreeSet<u32>> {
        let places = self.task(task).map(|task| self.places_of(task));
        let places = places.into_iter().flatten();
        let mut lines: Vec<BTreeSet<u32>> = Vec::new();
        for place in places.filter(|place| !self.is_undone(*place)) {
            if self.has_line(place) {
                lines.push(BTreeSet::new());
            }
            if let Some(line) = lines.last_mut() {
                line.insert(self.numbers[place]);
            }
        }
        lines
    }

    /// The places of the operations in the order they are shown, those with no
    /// line after the line they go with.
    pub(super) fn positions_shown(&self) -> Vec<usize> {
        match self.tasks.is_empty() {
            true => (0..self.operations.len()).collect(),
            false => self.positions_of(&self.shown()),
        }
    }

    /// Whether each operation would be in effect with what is shown down to the
    /// one before that place, but for what does not come back.
    pub(crate) fn kept_standing_after(&self, place: usize) -> Vec<bool> {
        let place = self.nearest_to(place);
        let mut kept = vec![false; self.operations.len()];
        kept[..self.floor()].fill(true);
        if let Some(last) = place.checked_sub(1) {
            for position in self.positions_shown() {
                kept[position] = true;
                if position == last {
                    break;
                }
            }
        }
        kept
    }

    /// Whether that place is the `back_to` of the line the part stands at.
    pub(crate) fn stands_after(&self, place: usize) -> bool {
        let lines = self.lines_shown(&self.positions_shown());
        let mut lines = lines.values();
        lines.any(|line| line.current && line.back_to == place)
    }

    fn lines_shown(&self, shown: &[usize]) -> BTreeMap<usize, Line> {
        let listed = 0..self.operations.len();
        let numbers = listed.filter(|at| self.has_line(*at)).zip(1..);
        let mut lines = BTreeMap::new();
        for (position, number) in numbers {
            let line = Line {
                number,
                position,
                undone: self.is_undone(position),
                current: false,
                back_to: position + 1,
            };
            lines.insert(position, line);
        }
        let mut kept_with_it = None;
        let mut is_the_last = true;
        for position in shown.iter().rev() {
            let in_effect = !self.is_undone(*position);
            match lines.get_mut(position) {
                Some(line) => {
                    if let Some(last) = kept_with_it.take() {
                        line.back_to = last + 1;
                    }
                    line.current = in_effect && std::mem::take(&mut is_the_last);
                }
                None if in_effect && kept_with_it.is_none() => kept_with_it = Some(*position),
                None => {}
            }
        }
        lines
    }

    fn positions_of(&self, shown: &[Shown]) -> Vec<usize> {
        let each = shown.iter().flat_map(|one| match one {
            Shown::One(position) => vec![*position],
            Shown::Task(task) => self.places_of(task),
        });
        each.collect()
    }

    fn places_of(&self, task: &Task) -> Vec<usize> {
        let operations = task.operations.iter();
        operations
            .filter_map(|number| self.numbers.binary_search(number).ok())
            .collect()
    }

    /// A task with no step held stands where it was begun, the others each where
    /// its step does.
    fn shown(&self) -> Vec<Shown<'_>> {
        let is_after_a_step = |task: &Task| {
            let after = task.after.map(|after| self.numbers.binary_search(&after));
            after.is_some_and(|found| found.is_ok())
        };
        let mut of_a_task = BTreeMap::new();
        for task in &self.tasks {
            of_a_task.extend(task.operations.iter().map(|number| (*number, task)));
        }
        let numbered = self.numbers.iter().enumerate();
        let mut shown: Vec<Shown> = numbered
            .filter_map(|(position, number)| match of_a_task.get(number) {
                None => Some(Shown::One(position)),
                Some(task) => {
                    let begins = task.operations.first() == Some(number) && !is_after_a_step(task);
                    begins.then_some(Shown::Task(task))
                }
            })
            .collect();
        for task in self.tasks.iter().filter(|task| is_after_a_step(task)) {
            let at = task
                .after
                .map(|step| self.place_after_the_step(step, &shown));
            shown.insert(at.unwrap_or(shown.len()), Shown::Task(task));
        }
        shown
    }

    /// Past the unbroken run of lines of that step from its opening, and past the
    /// blocks already there; or past the block that opened it, which is not cut.
    fn place_after_the_step(&self, step: u32, shown: &[Shown]) -> usize {
        let opened = shown.iter().position(|one| match one {
            Shown::One(position) => self.numbers[*position] == step,
            Shown::Task(task) => task.operations.contains(&step),
        });
        let Some(opened) = opened else {
            return shown.len();
        };
        let run: BTreeSet<u32> = match shown[opened] {
            Shown::One(_) => {
                let place = self.place_opened_by(step);
                let run = place.map(|place| self.steps[place].operations());
                run.unwrap_or_default().iter().copied().collect()
            }
            Shown::Task(_) => BTreeSet::new(),
        };
        let goes_on = |position: usize| {
            let is_of_the_step = run.contains(&self.numbers[position]);
            !run.is_empty() && (is_of_the_step || !self.has_line(position))
        };
        let run = shown[opened + 1..].iter().take_while(|one| match one {
            Shown::One(position) => goes_on(*position),
            Shown::Task(task) if task.after.is_some() => true,
            Shown::Task(task) => self.places_of(task).into_iter().all(goes_on),
        });
        opened + 1 + run.count()
    }
}
