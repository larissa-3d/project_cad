//! A command being tried: a copy of the part without the hold of its model,
//! worked on beside the one kept. With a step held, what opens a step goes in
//! right after it, and the part is read as it stands there.

use std::cell::OnceCell;

use larissa_part::history::{Line, StepKind};
use larissa_part::{Holder, Operation, Outcome, PartDocument, Refused, VariableChange};

use crate::consequences::{self, Consequences};
use crate::describing;
use crate::held::{self, Held};
use crate::names;
use crate::not_again;
use crate::not_held::Unheld;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::steps;

pub(crate) struct Attempt<'a> {
    before: &'a PartDocument,
    document: PartDocument,
    held: Option<Held>,
    /// The part as it stands where the work goes on, read when it is asked for.
    here: OnceCell<PartDocument>,
    recorded: usize,
}

/// What an attempt leaves: the part, what is held on it from then on, and what
/// the command did besides.
pub(crate) struct Kept {
    pub document: PartDocument,
    pub held: Option<Held>,
    pub besides: Consequences,
}

impl<'a> Attempt<'a> {
    /// By that model, which holds `held` on the part.
    pub fn on(before: &'a PartDocument, by: Holder, held: Option<&Held>) -> Self {
        Self {
            before,
            document: before.copy_to_work_on_as(by),
            held: held.cloned(),
            here: OnceCell::new(),
            recorded: 0,
        }
    }

    /// The part as the attempt has made it so far, as it stands where it works.
    pub fn document(&self) -> &PartDocument {
        match self.works_after() {
            Some(here) => self.here.get_or_init(|| self.document.read_through(here)),
            None => &self.document,
        }
    }

    fn works_after(&self) -> Option<usize> {
        self.held.as_ref()?.works_after(&self.document)
    }

    /// Refuses, while a step is held, a change of what is called that and is not
    /// held.
    pub fn leaves_alone(&self, asked: impl FnOnce() -> String) -> Result<(), Refusal> {
        match &self.held {
            Some(held @ Held::Steps(_)) => Err(Unheld::LeftAlone {
                asked: asked(),
                held: held.called(&self.document),
            }
            .into()),
            _ => Ok(()),
        }
    }

    /// Refuses what another model holds, which the part did not let be changed.
    fn nobody_holds_it(&mut self) -> Result<(), Refusal> {
        match self.document.take_held_off() {
            Some(held_off) => Err(held::by_another(&self.document, held_off.by)),
            None => Ok(()),
        }
    }

    /// Records an operation, or refuses when the part did not take it. The
    /// outcome handed back is one that did change the part, and that may still
    /// not be what was asked: the command reads it.
    ///
    /// Every id the operation names has been checked by then: the part does
    /// not check them itself.
    pub fn apply(&mut self, operation: Operation) -> Result<Option<Outcome>, Refusal> {
        let number = self.document.history.next_number();
        let opens = StepKind::opened_by(&operation).is_some();
        let changed = self.document.step_changed_by(&operation);
        let is_held = |step| self.held.as_ref().is_none_or(|held| held.holds(step));
        if let Some(step) = changed.filter(|step| !is_held(*step)) {
            self.leaves_alone(|| steps::name(&self.document, step))?;
        }
        let outcome = match self.works_after().filter(|_| opens) {
            Some(here) => self.document.insert_after(here, operation),
            None => self.document.apply(operation),
        };
        self.here.take();
        if self.document.history.next_number() == number {
            self.nobody_holds_it()?;
            return Err(match outcome {
                Some(Outcome::RuleRefused) => Refusal::RuleRefused,
                Some(Outcome::BlendDeclined(reason)) => Refusal::NotBuilt(reason.into()),
                _ => Refusal::NotTaken,
            });
        }
        if let Some(held) = self.held.as_mut().filter(|_| opens) {
            held.joined_by(number);
        }
        self.recorded += 1;
        Ok(outcome)
    }

    /// Changes the variables, as the panel does, or says why the part would
    /// not. It takes a change that changes nothing: the command refuses that.
    pub fn change_variable(&mut self, change: VariableChange) -> Result<(), Refused> {
        self.document.change_variable(change)?;
        self.here.take();
        self.recorded += 1;
        Ok(())
    }

    /// Takes back the last things models did, that many, and says where each
    /// stands; the user's work stays, wherever it is.
    pub fn undo(&mut self, times: usize) -> Result<Vec<usize>, Refusal> {
        let history = &self.document.history;
        let going: Vec<usize> = history.left_to_undo().take(times).collect();
        if going.len() < times {
            return Err(Refusal::NotSoFarBack {
                asked: times,
                possible: going.len(),
            });
        }
        self.document.undo_the_last(times);
        self.moved_over(&[])?;
        Ok(going)
    }

    /// Does again the first thing a model undid, and says where it stands.
    pub fn redo(&mut self) -> Result<usize, Refusal> {
        let history = &self.document.history;
        let Some(next) = history.next_to_redo() else {
            let mut listed = 0..history.operations().len();
            return Err(
                match listed.rfind(|place| {
                    history.is_undone_by_the_user(*place) || history.is_taken_back(*place)
                }) {
                    Some(place) => Unheld::UndoneByTheUser(self.line(place)).into(),
                    None => Refusal::NothingToRedo,
                },
            );
        };
        self.document.redo();
        self.moved_over(&[next])?;
        Ok(next)
    }

    /// Goes back, or forward again, to the part as it stood just after that line,
    /// and never over what the user did or undid.
    pub fn go_to(&mut self, line: Line) -> Result<(), Refusal> {
        let (history, place) = (&self.document.history, line.back_to);
        if history.is_out_with_its_task(line.position) {
            return Err(Unheld::UndoneByTheUser(self.line(line.position)).into());
        }
        let crossed = history.crossed_going_to(place);
        let (back, brought): (Vec<usize>, Vec<usize>) =
            crossed.iter().partition(|crossed| **crossed >= place);
        let is_the_user_s = |place: &&usize| !history.is_by_a_model(**place);
        if let Some(done) = back.iter().rfind(is_the_user_s) {
            return Err(Unheld::DoneByTheUser(self.line(*done)).into());
        }
        let undone = |place: &&usize| history.is_undone_by_the_user(**place);
        if let Some(undone) = brought.iter().find(undone) {
            return Err(Unheld::UndoneByTheUser(self.line(*undone)).into());
        }
        self.document.rewind_to(place);
        self.moved_over(&brought)
    }

    /// What is held once the part went back or forward, which `brought` back
    /// what stands at those places.
    fn moved_over(&mut self, brought: &[usize]) -> Result<(), Refusal> {
        self.nobody_holds_it()?;
        self.here.take();
        let held = self.held.take();
        self.held = held.and_then(|held| held.still_in(&self.document));
        for position in brought {
            self.holds_again(*position);
        }
        Ok(())
    }

    fn line(&self, position: usize) -> String {
        describing::lines_between(&self.document, position..position + 1, None).join(", ")
    }

    /// A step done again right where the work goes on is held again.
    fn holds_again(&mut self, position: usize) {
        let document = &self.document;
        let opened = document.history.number_at(position);
        let Some(step) = opened.filter(|step| document.history.has_step(*step)) else {
            return;
        };
        let is_next = |held: &Held| {
            let (here, there) = (held.works_after(document), document.key_step_under(step));
            here.zip(there)
                .is_some_and(|(here, there)| there == here || there == here + 1)
        };
        let held = self.held.as_mut();
        if let Some(held) = held.filter(|held| !held.holds(step) && is_next(held)) {
            held.joined_by(step);
        }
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
    /// Refused when that step is one the user undid.
    pub fn kept(mut self) -> Result<Kept, Refusal> {
        if self.recorded == 0 {
            return Ok(Kept {
                document: self.document,
                held: self.held,
                besides: Consequences::default(),
            });
        }
        let opened = self.before.history.mark();
        self.document.history.fold_into_one_gesture(opened);
        self.document.history.sign_as_a_model(opened);
        not_again::is_not_done_again(&self.document, opened)?;
        let besides = consequences::between(self.before, &self.document, || self.document());
        Ok(Kept {
            document: self.document,
            held: self.held,
            besides,
        })
    }
}
