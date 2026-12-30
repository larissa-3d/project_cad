//! What a step of the part rests on: every step, and every variable, whose
//! change could change it.

use std::collections::BTreeSet;

use super::PartDocument;
use crate::formula::Formula;
use crate::history::{Operation, SectionAsked, StepKind};
use crate::variables::VariableId;

/// The steps, by the number of the operation that opened each, and the
/// variables a step rests on, all the way down. The step itself is not among
/// them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RestsOn {
    pub steps: BTreeSet<u32>,
    pub variables: BTreeSet<VariableId>,
}

impl PartDocument {
    /// What the step opened by the operation of that number rests on, as the
    /// part stands; nothing for a number that opens no step in effect.
    ///
    /// A step laid on faces or edges of the matter rests on every step of matter
    /// before it, for want of a finer link: a face says where it lies, not which
    /// of the steps before shaped it.
    pub fn rests_on(&self, step: u32) -> RestsOn {
        let mut rests = RestsOn::default();
        let opened = self.history.place_opened_by(step);
        if opened.is_none() || !self.history.is_in_effect(step) {
            return rests;
        }
        let mut left = vec![step];
        while let Some(next) = left.pop() {
            for under in self.steps_right_under(next) {
                if under != step && rests.steps.insert(under) {
                    left.push(under);
                }
            }
            for variable in self.variables_written_in(next) {
                self.gather_variable(variable, &mut rests.variables);
            }
        }
        rests
    }

    /// Whether the step of that number is found on the matter before it: a
    /// blend, a sketch or a section on a face, a sketch on such a section, whose
    /// face is looked for on the part the sketch is laid on.
    pub(super) fn is_laid_on_matter(&self, step: u32) -> bool {
        match self.raised_as(step) {
            Some(Operation::Blend { .. }) => true,
            Some(Operation::CreateSketch { on, .. }) => on.is_some(),
            Some(Operation::CreateSketchOnSection { section, .. }) => self
                .opening_of(StepKind::Section, *section)
                .is_some_and(|section| self.is_laid_on_matter(section)),
            Some(Operation::SaveSection(asked)) => {
                self.last_asked_of(step).unwrap_or(asked).on.is_some()
            }
            _ => false,
        }
    }

    /// The number of the operation that opened the sketch or the section of
    /// that rank, undone or not.
    pub(super) fn opening_of(&self, kind: StepKind, rank: usize) -> Option<u32> {
        self.history.made(kind).get(rank).copied()
    }

    fn steps_right_under(&self, step: u32) -> Vec<u32> {
        let named = match self.raised_as(step) {
            Some(Operation::Extrude { sketch, .. } | Operation::Revolve { sketch, .. }) => {
                self.opening_of(StepKind::Sketch, *sketch)
            }
            Some(Operation::CreateSketchOnSection { section, .. }) => {
                self.opening_of(StepKind::Section, *section)
            }
            _ => None,
        };
        let mut under: Vec<u32> = named.into_iter().collect();
        if self.is_laid_on_matter(step) {
            under.extend(self.matter_before(step));
        }
        under
    }

    fn matter_before(&self, step: u32) -> impl Iterator<Item = u32> + '_ {
        let place = self.history.place_opened_by(step).unwrap_or(0);
        self.history.steps()[..place]
            .iter()
            .filter(|step| step.kind().is_matter())
            .filter_map(|step| step.operations().first().copied())
            .filter(|number| self.history.is_in_effect(*number))
    }

    /// What the section opened by that number was last changed to, when it was.
    fn last_asked_of(&self, section: u32) -> Option<&SectionAsked> {
        self.operations_under(section)
            .into_iter()
            .rev()
            .find_map(|operation| match operation {
                Operation::EditSection { to, .. } => Some(to),
                _ => None,
            })
    }

    /// The operations in effect under the step of that number.
    fn operations_under(&self, step: u32) -> Vec<&Operation> {
        let Some(place) = self.history.place_opened_by(step) else {
            return Vec::new();
        };
        self.history.steps()[place]
            .operations()
            .iter()
            .filter_map(|number| self.history.position_of(*number))
            .filter(|position| !self.history.is_undone(*position))
            .map(|position| &self.history.operations()[position])
            .collect()
    }

    /// The variables the sizes of that step are written from: those of its
    /// operation as it now stands, or, for a sketch, of its tools and of the
    /// values on its drawing, which a cut may have handed on.
    fn variables_written_in(&self, step: u32) -> Vec<VariableId> {
        let of = |sizes: Vec<&Formula>| -> Vec<VariableId> {
            sizes.into_iter().flat_map(Formula::variables).collect()
        };
        let Some(opening) = self.raised_as(step) else {
            return Vec::new();
        };
        if StepKind::opened_by(opening) != Some(StepKind::Sketch) {
            return of(opening.sizes());
        }
        let tools = self.operations_under(step);
        let mut written = of(tools.into_iter().flat_map(Operation::sizes).collect());
        let rank = self.history.made(StepKind::Sketch);
        let rank = rank.iter().position(|number| *number == step);
        let drawing = rank.and_then(|rank| self.sketches().get(rank));
        for value in drawing.into_iter().flat_map(|drawing| drawing.dimensions()) {
            let formula = value.written.as_deref().and_then(Formula::from_stored);
            written.extend(formula.iter().flat_map(Formula::variables));
        }
        written
    }

    /// A variable, and those it is written from in turn.
    fn gather_variable(&self, variable: VariableId, gathered: &mut BTreeSet<VariableId>) {
        if !gathered.insert(variable) {
            return;
        }
        if let Some(found) = self.variables().get(variable) {
            for under in found.formula().variables() {
                self.gather_variable(under, gathered);
            }
        }
    }
}
