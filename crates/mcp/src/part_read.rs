//! The part a command that only looks is given to read: whole, and as it stands
//! where the model works, which are one with no step held.

use std::borrow::Cow;

use larissa_part::PartDocument;

use crate::held::{self, Held};
use crate::pictures::Pictures;
use crate::refusal::Refusal;
use crate::report::Report;

pub(crate) struct PartRead<'a> {
    pub whole: &'a PartDocument,
    /// What the matter, its names and its measures are read of.
    pub here: Cow<'a, PartDocument>,
    held: Option<&'a Held>,
}

impl<'a> PartRead<'a> {
    pub fn of(whole: &'a PartDocument, held: Option<&'a Held>) -> Self {
        Self {
            whole,
            here: held::where_it_works(whole, held),
            held,
        }
    }

    pub fn works_at(&self) -> Option<String> {
        self.held?.works_at(self.whole)
    }

    /// Whether the step opened by that operation comes after where the model
    /// works.
    pub fn is_later(&self, step: u32) -> bool {
        self.held
            .is_some_and(|held| held.is_before(step, self.whole))
    }

    /// What `look` answers, a refusal saying what is held.
    pub fn answers(
        &self,
        look: impl FnOnce(&Self, &mut dyn Pictures) -> Result<Report, Refusal>,
        pictures: &mut dyn Pictures,
    ) -> Result<Report, Refusal> {
        look(self, pictures).map_err(|refusal| held::said_with(refusal, self.whole, self.held))
    }
}
