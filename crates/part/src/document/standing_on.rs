//! What of the part stands on what, one operation at a time: what rests on some
//! of them, and what some cannot hold without.
//!
//! An operation stands on those that made or laid what it names. Some it does not
//! name keep it standing too, a line that makes a corner of another, say: only the
//! part rebuilt without them shows it.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use super::PartDocument;
use crate::broken::Broken;
use crate::history::{History, Operation, StepKind};
use crate::state::PartState;
use crate::variables::{VariableChange, VariableId};

/// The part with some operations taken back.
pub(super) struct Without {
    pub(super) history: History,
    pub(super) part: PartState,
    going: BTreeSet<u32>,
}

/// The part with some operations kept, and of others only what those need.
pub(super) struct Stands {
    /// Each of those kept, with all it stands on, itself among it.
    pub(super) under: BTreeMap<u32, BTreeSet<u32>>,
    pub(super) going: BTreeSet<u32>,
    /// What stays and rests on what goes.
    pub(super) resting: Vec<u32>,
}

impl PartDocument {
    /// What would no longer hold without those operations, or names something of
    /// them: in effect and not of them, in the order they were done.
    pub fn resting_on(&self, going: &BTreeSet<u32>) -> Vec<u32> {
        self.resting_without(&self.without(going), &self.replayed())
    }

    /// What is in effect of `of` and `kept` cannot hold without, all the way down;
    /// `kept` itself is left out of it. For matter, that is all that was done in
    /// the drawing it is raised from.
    pub fn needed_by(&self, kept: &BTreeSet<u32>, of: &BTreeSet<u32>) -> BTreeSet<u32> {
        let under = self.standing_with(kept, of, &[]).under.into_values();
        &(&under.flatten().collect() & of) - kept
    }

    /// What stays of `of` for `kept` to hold, and what goes, none of `lines` being
    /// cut in two. The part is rebuilt once for all of them, and again only while
    /// something kept is found broken without what it does not name.
    pub(super) fn standing_with(
        &self,
        kept: &BTreeSet<u32>,
        of: &BTreeSet<u32>,
        lines: &[BTreeSet<u32>],
    ) -> Stands {
        let was = self.replayed();
        let each = kept.iter().map(|one| {
            let mut under = BTreeSet::new();
            self.add_what_is_under(BTreeSet::from([*one]), &mut under, &was);
            (*one, under)
        });
        let mut under: BTreeMap<u32, BTreeSet<u32>> = each.collect();
        loop {
            for under in under.values_mut() {
                self.add_the_rest_of_its_lines(lines, of, under, &was);
            }
            let all = under.values().flatten().copied().collect();
            let going = self.in_effect_of(&(of - &all));
            let resting = match going.is_empty() {
                true => Vec::new(),
                false => self.resting_without(&self.without(&going), &was),
            };
            if !resting.iter().any(|number| all.contains(number)) {
                return Stands {
                    under,
                    going,
                    resting,
                };
            }
            for under in under.values_mut() {
                let broken = resting.iter().copied();
                let broken: Vec<u32> = broken.filter(|number| under.contains(number)).collect();
                if !broken.is_empty() {
                    let more = self.what_may_keep(&broken, going.clone());
                    self.add_what_is_under(more, under, &was);
                }
            }
        }
    }

    fn add_the_rest_of_its_lines(
        &self,
        lines: &[BTreeSet<u32>],
        of: &BTreeSet<u32>,
        under: &mut BTreeSet<u32>,
        was: &PartState,
    ) {
        loop {
            let is_cut =
                |line: &&BTreeSet<u32>| !line.is_disjoint(under) && !(*line & of).is_subset(under);
            let whole: BTreeSet<u32> = lines.iter().filter(is_cut).flatten().copied().collect();
            if whole.is_empty() {
                return;
            }
            self.add_what_is_under(whole, under, was);
        }
    }

    pub(super) fn without(&self, operations: &BTreeSet<u32>) -> Without {
        let going = self.places_to_take_back(operations);
        let mut history = self.history.clone();
        history.take_back(&going, Some(&self.state));
        let numbers = going.iter().filter_map(|at| self.history.number_at(*at));
        Without {
            part: PartState::rebuild(&history),
            going: numbers.collect(),
            history,
        }
    }

    /// `was` is the part as it stands with them.
    pub(super) fn resting_without(&self, without: &Without, was: &PartState) -> Vec<u32> {
        let broken = without.part.broken_since(was).into_iter();
        let mut resting: BTreeSet<u32> = broken
            .filter_map(|broken| operation_of(broken, &without.history, &without.part))
            .collect();
        let left = without.history.numbered_in_effect();
        let names_some =
            left.filter(|one| !self.right_under(*one, was).is_disjoint(&without.going));
        resting.extend(names_some.map(|(number, _)| number));
        resting.retain(|number| without.history.is_in_effect(*number));
        resting.into_iter().collect()
    }

    /// The part as its history replays, which one opened on its geometry is not.
    pub(super) fn replayed(&self) -> Cow<'_, PartState> {
        match self.state.broken_unread {
            true => Cow::Owned(PartState::rebuild(&self.history)),
            false => Cow::Borrowed(&self.state),
        }
    }

    fn in_effect_of(&self, operations: &BTreeSet<u32>) -> BTreeSet<u32> {
        let operations = operations.iter().copied();
        operations
            .filter(|number| self.history.is_in_effect(*number))
            .collect()
    }

    /// Adds those operations in effect, and all they stand on.
    fn add_what_is_under(
        &self,
        operations: BTreeSet<u32>,
        under: &mut BTreeSet<u32>,
        was: &PartState,
    ) {
        let mut left = self.in_effect_of(&operations);
        while let Some(number) = left.pop_first() {
            if !under.insert(number) {
                continue;
            }
            let Some(operation) = self.history.at(number) else {
                continue;
            };
            let mut named = self.right_under((number, operation), was);
            if let Some(sketch) = operation.as_it_changes().raised_from() {
                named.extend(self.drawn_in(sketch));
            }
            left.extend(&self.in_effect_of(&named) - under);
        }
    }

    /// The operations that made or laid what that one names; none for one done to
    /// what is left of it.
    fn right_under(&self, one: (u32, &Operation), was: &PartState) -> BTreeSet<u32> {
        if one.1.is_done_to_the_rest() {
            return BTreeSet::new();
        }
        let mut under = was.laid_what_is_named(one, self.history.numbers());
        under.extend(self.made_what_is_named(one.1));
        under
    }

    /// What made the step, the sketch, the section, the pattern and the variables
    /// it names.
    fn made_what_is_named(&self, operation: &Operation) -> BTreeSet<u32> {
        let section = match operation {
            Operation::CreateSketchOnSection { section, .. } => Some(*section),
            _ => operation.edits_section(),
        };
        let changed = match operation {
            Operation::EditMatter { raised_by, .. } => Some(*raised_by),
            Operation::PatternChange(change) => Some(change.laid_by),
            _ => None,
        };
        let sketch = operation.as_it_changes().drawing();
        let sketch = sketch.and_then(|sketch| self.opening_of(StepKind::Sketch, sketch));
        let section = section.and_then(|section| self.opening_of(StepKind::Section, section));
        let variables = operation.variables_named().into_iter();
        let variables = variables.filter_map(|variable| self.history.added_by(variable));
        let steps = [sketch, section, changed].into_iter().flatten();
        steps.chain(variables).collect()
    }

    fn drawn_in(&self, sketch: usize) -> BTreeSet<u32> {
        let opened = self.opening_of(StepKind::Sketch, sketch);
        let place = opened.and_then(|step| self.history.place_opened_by(step));
        let drawn = place.map(|place| self.history.steps()[place].operations());
        drawn.into_iter().flatten().copied().collect()
    }

    /// Of `going`, what may keep standing those it breaks and that do not name it:
    /// what was done in their drawings, then what makes the matter, then all.
    fn what_may_keep(&self, broken: &[u32], going: BTreeSet<u32>) -> BTreeSet<u32> {
        let broken = broken.iter().filter_map(|number| self.history.at(*number));
        let drawings = broken.filter_map(|operation| operation.as_it_changes().drawing());
        let beside: BTreeSet<u32> = drawings.flat_map(|sketch| self.drawn_in(sketch)).collect();
        let is_matter = |number: &u32| {
            let operation = self.history.at(*number);
            operation.is_some_and(|operation| match operation {
                Operation::EditMatter { .. } => true,
                _ => StepKind::opened_by(operation).is_some_and(StepKind::is_matter),
            })
        };
        let matter = going.iter().copied().filter(is_matter).collect();
        [&going & &beside, matter]
            .into_iter()
            .find(|some| !some.is_empty())
            .unwrap_or(going)
    }
}

/// The operation in effect that says what no longer holds. One that lays another
/// number of things than it did breaks what names those gone, and nothing else.
fn operation_of(broken: Broken, history: &History, part: &PartState) -> Option<u32> {
    let last = |says: &dyn Fn(&Operation) -> bool| {
        let in_effect = history.numbered_in_effect();
        let saying = in_effect.filter(|(number, recorded)| {
            let read = part.replay.read.get(number);
            says(read.unwrap_or(recorded))
        });
        saying.map(|(number, _)| number).last()
    };
    match broken {
        Broken::Operation(number) => Some(number),
        Broken::Renumbered { .. } => None,
        Broken::Adrift(sketch) => history.made(StepKind::Sketch).get(sketch).copied(),
        Broken::Dimension { sketch, target } => {
            last(&|operation| operation.sets_the_size(sketch, target))
        }
        Broken::Variable(variable) => {
            let added = history.added_by(variable);
            let edited = last(&|operation| {
                matches!(operation, Operation::Variable(VariableChange::Edited { variable: one, .. })
                    if *one == variable)
            });
            edited.or(added)
        }
    }
}

impl History {
    /// The number of the operation that added that variable, in effect or not.
    fn added_by(&self, variable: VariableId) -> Option<u32> {
        let listed = self.operations().iter().enumerate();
        let mut added = listed.filter(|(_, operation)| {
            matches!(operation, Operation::Variable(VariableChange::Added { .. }))
        });
        self.number_at(added.nth(variable.0)?.0)
    }
}
