//! What a gesture would change of the part, held against what the models hold.
//! Asked before anything of the gesture is done, so that one refused leaves the
//! part, what can be redone and the eyes of its sections as they were.

use std::collections::BTreeSet;
use std::ops::Range;

use super::PartDocument;
use super::holds::{HeldOff, Taken};
use crate::history::{Operation, StepKind};
use crate::variables::{VariableChange, VariableId};

/// What a gesture changes: steps, by the number of the operation that opened
/// each, variables, and the first place among the steps where matter comes or
/// goes, which every step laid on the matter after it would feel.
#[derive(Clone, Debug, Default)]
pub(super) struct Touched {
    steps: BTreeSet<u32>,
    variables: BTreeSet<VariableId>,
    matter_from: Option<usize>,
}

impl PartDocument {
    /// The hold a gesture runs into, kept for [`Self::take_held_off`]; nothing
    /// when it is free.
    pub(super) fn held_off_by(&mut self, touched: &Touched) -> Option<HeldOff> {
        self.held_off_where(|part, taken| {
            taken.is_of_the_whole_part() || taken.steps().any(|step| part.feels(step, touched))
        })
    }

    /// The same for what rewrites every step of the part.
    pub(super) fn held_off_whole(&mut self) -> Option<HeldOff> {
        self.held_off_where(|_, _| true)
    }

    /// Whether the hand may open that step to change it. When a model holds it,
    /// or holds one that rests on it, why not is kept for
    /// [`Self::take_held_off`].
    pub fn may_be_opened(&mut self, step: u32) -> bool {
        self.held_off_where(|part, taken| {
            taken.is_of_the_whole_part() || taken.steps().any(|held| part.is_on(held, step))
        })
        .is_none()
    }

    fn held_off_where(&mut self, in_the_way: impl Fn(&Self, &Taken) -> bool) -> Option<HeldOff> {
        let (by, taken) = self
            .holds
            .taken
            .iter()
            .find(|(_, taken)| in_the_way(self, taken))?;
        let held_off = HeldOff {
            by: *by,
            hold: taken.hold,
        };
        self.holds.held_off = Some(held_off);
        Some(held_off)
    }

    /// Whether the step held, or one it rests on, would change.
    fn feels(&self, held: u32, touched: &Touched) -> bool {
        let mut covered = self.rests_on(held);
        covered.steps.insert(held);
        let is_past = |step: u32, from: usize| {
            let place = self.history.place_opened_by(step);
            place.is_some_and(|place| place >= from) && self.is_laid_on_matter(step)
        };
        !covered.steps.is_disjoint(&touched.steps)
            || !covered.variables.is_disjoint(&touched.variables)
            || touched
                .matter_from
                .is_some_and(|from| covered.steps.iter().any(|step| is_past(*step, from)))
    }

    /// What recording that operation touches. A step it opens at the end, or a
    /// variable it adds, is nothing yet; a section saved gives back to the rule
    /// the eyes opened by hand.
    pub(super) fn touched_by(&self, operation: &Operation) -> Touched {
        let mut touched = Touched::default();
        self.gather(operation, &mut touched);
        if matches!(operation, Operation::SaveSection(_)) {
            let opened = self.section_choices.iter().filter(|(_, shown)| **shown);
            touched.steps = self.sections_opened(opened.map(|(section, _)| *section));
        }
        touched
    }

    /// The same, the step it opens put in at that place among the steps.
    pub(super) fn touched_putting_in(&self, operation: &Operation, place: usize) -> Touched {
        let is_matter = StepKind::opened_by(operation).is_some_and(StepKind::is_matter);
        Touched {
            matter_from: is_matter.then_some(place),
            ..self.touched_by(operation)
        }
    }

    /// What undoing or redoing the operations at those places of the list
    /// touches: what each did, and the step it opened, gone or back.
    pub(super) fn touched_crossing(&self, crossed: Range<usize>) -> Touched {
        let mut touched = Touched::default();
        for position in crossed {
            self.gather(&self.history.operations()[position], &mut touched);
            let opened = self.history.number_at(position).and_then(|number| {
                let place = self.history.place_opened_by(number)?;
                Some((number, place))
            });
            if let Some((number, place)) = opened {
                touched.steps.insert(number);
                if self.history.steps()[place].kind().is_matter() {
                    let from = touched.matter_from.map_or(place, |from| from.min(place));
                    touched.matter_from = Some(from);
                }
            }
        }
        touched
    }

    /// What changing the eyes of those sections touches.
    pub(super) fn touched_eyes(&self, sections: impl Iterator<Item = usize>) -> Touched {
        Touched {
            steps: self.sections_opened(sections),
            ..Touched::default()
        }
    }

    /// What any stroke in that sketch touches.
    pub(super) fn touched_drawing_in(&self, sketch: usize) -> Touched {
        Touched {
            steps: self
                .opening_of(StepKind::Sketch, sketch)
                .into_iter()
                .collect(),
            ..Touched::default()
        }
    }

    fn sections_opened(&self, sections: impl Iterator<Item = usize>) -> BTreeSet<u32> {
        sections
            .filter_map(|section| self.opening_of(StepKind::Section, section))
            .collect()
    }

    fn gather(&self, operation: &Operation, touched: &mut Touched) {
        match operation {
            Operation::Gesture(done) => {
                for one in done {
                    self.gather(one, touched);
                }
            }
            Operation::Variable(
                VariableChange::Edited { variable, .. } | VariableChange::Erased { variable },
            ) => {
                touched.variables.insert(*variable);
            }
            Operation::EditMatter { raised_by, .. } => {
                touched.steps.insert(*raised_by);
            }
            _ => {
                let edited = match (operation.edits(), operation.edits_section()) {
                    (Some(sketch), _) => self.opening_of(StepKind::Sketch, sketch),
                    (None, Some(section)) => self.opening_of(StepKind::Section, section),
                    (None, None) => None,
                };
                touched.steps.extend(edited);
            }
        }
    }
}
