//! The steps of the user's that a model left broken, said over the view until
//! the user looks at them, or until they are built again or gone.

use std::collections::BTreeSet;

use larissa_part::PartDocument;

#[derive(Default)]
pub(super) struct BrokenByAModel {
    /// By the number of the operation that opened each, the first broken first.
    steps: Vec<u32>,
    /// The version of the part they were last held against.
    as_of: u64,
}

impl BrokenByAModel {
    /// What a command that landed broke, `part` being the part as it left it.
    pub fn takes_in(&mut self, broke: Vec<u32>, part: &PartDocument) {
        for step in broke {
            if !self.steps.contains(&step) {
                self.steps.push(step);
            }
        }
        if self.steps.is_empty() {
            self.as_of = part.version();
        }
    }

    /// Those still broken, which the part is asked for once a version.
    pub fn still(&mut self, part: &PartDocument) -> &[u32] {
        if !self.steps.is_empty() && self.as_of != part.version() {
            let broken = broken_in(part);
            self.steps.retain(|step| broken.contains(step));
            self.as_of = part.version();
        }
        &self.steps
    }

    pub fn is_shown(&mut self, shown: u32) {
        self.steps.retain(|step| *step != shown);
    }
}

/// The steps of the user's broken in `after` that were not in `before`.
pub(super) fn broken_between(before: &PartDocument, after: &PartDocument) -> Vec<u32> {
    let was = broken_in(before);
    let now = broken_in(after);
    now.difference(&was).copied().collect()
}

/// The steps that do not hold as the part stands: one of a size or of areas it
/// cannot use, a sketch or a section whose face is gone. What a model made, a
/// step or a stroke in one of the user's, is its own affair.
fn broken_in(part: &PartDocument) -> BTreeSet<u32> {
    let is_the_user_s = |number: &u32| {
        let position = part.history.position_of(*number);
        position.is_some_and(|position| !part.history.is_by_a_model(position))
    };
    let adrift = (0..part.sketches().len()).filter(|sketch| part.is_adrift(*sketch));
    let adrift = adrift.filter_map(|sketch| part.step_of_sketch(sketch));
    let sections = part.sections().into_iter().filter(|kept| kept.broken);
    let faceless = sections.filter_map(|kept| part.step_of_section(kept.id));
    part.broken_steps()
        .into_iter()
        .chain(adrift)
        .chain(faceless)
        .filter(is_the_user_s)
        .filter_map(|number| part.step_of(number))
        .collect()
}
