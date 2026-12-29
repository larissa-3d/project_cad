//! A command being tried: a copy of the part with no hold on it, worked on
//! beside the one kept.

use larissa_part::{Operation, Outcome, PartDocument, Refused, VariableChange};

use crate::consequences::{self, Consequences};
use crate::describing;
use crate::names;
use crate::refusal::Refusal;
use crate::report::Report;

pub(crate) struct Attempt<'a> {
    before: &'a PartDocument,
    document: PartDocument,
    recorded: usize,
}

impl<'a> Attempt<'a> {
    pub fn on(before: &'a PartDocument) -> Self {
        Self {
            before,
            document: before.copy_to_work_on(),
            recorded: 0,
        }
    }

    /// The part as the attempt has made it so far.
    pub fn document(&self) -> &PartDocument {
        &self.document
    }

    /// Records an operation, or refuses when the part did not take it. The
    /// outcome handed back is one that did change the part, and that may still
    /// not be what was asked: the command reads it.
    ///
    /// Every id the operation names has been checked by then: the part does
    /// not check them itself.
    pub fn apply(&mut self, operation: Operation) -> Result<Option<Outcome>, Refusal> {
        let number = self.document.history.next_number();
        let outcome = self.document.apply(operation);
        if self.document.history.next_number() == number {
            return Err(match outcome {
                Some(Outcome::RuleRefused) => Refusal::RuleRefused,
                Some(Outcome::BlendDeclined(reason)) => Refusal::NotBuilt(reason.into()),
                _ => Refusal::NotTaken,
            });
        }
        self.recorded += 1;
        Ok(outcome)
    }

    /// Changes the variables, as the panel does, or says why the part would
    /// not. It takes a change that changes nothing: the command refuses that.
    pub fn change_variable(&mut self, change: VariableChange) -> Result<(), Refused> {
        self.document.change_variable(change)?;
        self.recorded += 1;
        Ok(())
    }

    /// Goes back, or forward again, to the part after that many steps, and
    /// says how many it stands at: a part never goes back past its import.
    pub fn go_to(&mut self, applied: usize) -> usize {
        self.document.rewind_to(applied);
        self.document.history.applied()
    }

    /// Rewrites the history as the steps that still describe the part.
    pub fn compact(&mut self) {
        self.document.compact_history();
    }

    /// The names of what the attempt drew in a sketch; a refusal when it drew
    /// nothing, which the part records without a word.
    pub fn drawn_in(&self, sketch: usize) -> Result<Vec<String>, Refusal> {
        let made = names::made_between(
            self.before.sketches().get(sketch),
            &self.document.sketches()[sketch],
        );
        match made.is_empty() {
            true => Err(Refusal::NothingDrawn),
            false => Ok(made),
        }
    }

    /// The report of a shape: what it drew, the rules it laid by itself and the
    /// points already there it now stands on.
    pub fn shape_drawn_in(&self, sketch: usize) -> Result<Report, Refusal> {
        let made = self.drawn_in(sketch)?;
        let before = &self.before.sketches()[sketch];
        let after = &self.document.sketches()[sketch];
        let held = describing::rules_laid_since(before, after);
        let joined = names::joined(before, after, &made, &held);
        Ok(Report {
            made,
            held,
            joined,
            ..Report::default()
        })
    }

    /// The part the attempt leaves, everything it recorded folded into one
    /// step signed as a model's, and what that did beyond the drawing itself.
    pub fn kept(mut self) -> (PartDocument, Consequences) {
        if self.recorded == 0 {
            return (self.document, Consequences::default());
        }
        // From what is in effect rather than from the end of the list, which
        // held what had been undone until the first operation dropped it.
        let opened = self.before.history.applied();
        self.document.history.fold_into_one_gesture(opened);
        self.document.history.sign_as_a_model(opened);
        let besides = consequences::between(self.before, &self.document);
        (self.document, besides)
    }
}
