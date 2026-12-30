//! The part as a model was last told of it: a light list, one entry for each
//! thing done, which its session keeps and says with every command. Whoever
//! carries the command out holds it against the part as it is.

use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;

use larissa_part::{Operation, PartDocument, VariableChange};
use serde::{Deserialize, Serialize};

use crate::describing;
use crate::held::Held;
use crate::refusal::Refusal;

/// How many lines are told: past them the part is read again rather than its
/// changes.
const MOST_TOLD: usize = 20;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartTold {
    pub steps: Vec<StepTold>,
    /// A digest of the part through where the model works, the variables and
    /// the scale included: what changed is further on when it is the same.
    pub here: u64,
}

/// One thing done to the part: the number the part gave it, its line in the
/// words of `read_part`, a digest of all it holds, and whether it is undone. The
/// line only names it: it says the same of a point wherever that one goes, and
/// may change with a later step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StepTold(pub u32, pub String, pub u64, pub bool);

/// What is told besides the lines themselves.
#[derive(Debug, thiserror::Error)]
enum Told {
    #[error("undone: {0}")]
    Undone(String),
    /// Left of a task the user took some of.
    #[error("kept: {0}")]
    Kept(String),
    #[error("{0} more")]
    More(usize),
    /// Of the file of another program, which has no step.
    #[error("the file, and none of its steps")]
    NoStep,
}

/// What someone else did since, by the lines of the history.
pub(crate) enum Changed {
    Nothing,
    /// After the step the model holds, whose work feels none of it.
    FurtherOn(Vec<String>),
    /// Where the model works, or before: what it was told may be of other things.
    InTheWay(Vec<String>),
}

/// A step without its line: what tells it from another.
type Entry = (u32, u64, bool);

impl PartTold {
    pub fn of(part: &PartDocument, held: Option<&Held>) -> Self {
        let every_place = 0..part.history.operations().len();
        let lines = describing::lines_between(part, every_place, held);
        let steps = entries(part).into_iter().zip(lines);
        Self {
            steps: steps
                .map(|((number, digest, undone), line)| StepTold(number, line, digest, undone))
                .collect(),
            here: digest_through(part, held.and_then(|held| held.works_after(part))),
        }
    }

    /// What was done to `part` since this was told, to a model that holds
    /// `held` there.
    pub(crate) fn since(&self, part: &PartDocument, held: Option<&Held>) -> Changed {
        let was: BTreeSet<Entry> = self.steps.iter().map(StepTold::entry).collect();
        let is: BTreeSet<Entry> = entries(part).into_iter().collect();
        // The file of another program has nothing but its body to tell it by.
        if was == is && (!is.is_empty() || self.here == digest_through(part, None)) {
            return Changed::Nothing;
        }
        let now = Self::of(part, held);
        let in_effect = |StepTold(number, _, digest, _): &StepTold, steps: &BTreeSet<Entry>| {
            steps.contains(&(*number, *digest, false))
        };
        let undone = self.steps.iter().rev();
        let undone = undone.filter(|step| !step.3 && !in_effect(step, &is));
        let undone: Vec<&StepTold> = undone.collect();
        let is_done = |step: &&StepTold| !was.contains(&step.entry()) && !in_effect(step, &was);
        let left_of_some = beside_what_was_taken_back(part, undone.iter().map(|step| step.0));
        let steps = now.steps.iter();
        let kept = steps.filter(|step| left_of_some.contains(&step.0) && !is_done(step));
        let mut lines: Vec<String> = undone
            .iter()
            .map(|step| Told::Undone(step.1.clone()).to_string())
            .chain(now.steps.iter().filter(is_done).map(|step| step.1.clone()))
            .chain(kept.map(|step| Told::Kept(step.1.clone()).to_string()))
            .collect();
        if lines.is_empty() {
            lines.push(Told::NoStep.to_string());
        }
        let left_out = lines.len().saturating_sub(MOST_TOLD);
        if left_out > 0 {
            lines.truncate(MOST_TOLD);
            lines.push(Told::More(left_out).to_string());
        }
        match held {
            Some(Held::Steps(_)) if self.here == now.here => Changed::FurtherOn(lines),
            _ => Changed::InTheWay(lines),
        }
    }
}

impl StepTold {
    fn entry(&self) -> Entry {
        (self.0, self.2, self.3)
    }
}

/// What is in effect of the tasks those of `gone` were taken back from.
fn beside_what_was_taken_back(
    part: &PartDocument,
    gone: impl Iterator<Item = u32>,
) -> BTreeSet<u32> {
    let history = &part.history;
    let is =
        |number: &u32, says: &dyn Fn(usize) -> bool| history.position_of(*number).is_some_and(says);
    let taken_back = |number: &u32| is(number, &|at| history.is_taken_back(at));
    let taken_back: BTreeSet<u32> = gone.filter(taken_back).collect();
    let tasks = history.tasks().iter().map(|task| &task.operations);
    let some_gone = tasks.filter(|task| task.iter().any(|one| taken_back.contains(one)));
    let left = some_gone.flatten().copied();
    left.filter(|number| is(number, &|at| !history.is_undone(at)))
        .collect()
}

fn entries(part: &PartDocument) -> Vec<Entry> {
    let history = &part.history;
    let numbered = history.operations().iter().enumerate();
    numbered
        .filter(|(position, _)| !history.is_forgotten(*position))
        .filter_map(|(position, operation)| {
            let undone = history.is_undone(position);
            Some((history.number_at(position)?, digest(operation), undone))
        })
        .collect()
}

/// Why the model holds nothing any more, with what changed on the part since it
/// was `told` of it: one refusal says both.
pub fn with_what_changed(unheld: Refusal, told: Option<&PartTold>, part: &PartDocument) -> Refusal {
    match told.map(|told| told.since(part, None)) {
        None | Some(Changed::Nothing) => unheld,
        Some(Changed::FurtherOn(changed) | Changed::InTheWay(changed)) => {
            Refusal::UnheldAndChanged {
                unheld: Box::new(unheld),
                version: part.version(),
                changed: changed.join("; "),
            }
        }
    }
}

/// Of the operations through that key step, or of them all, each as it now
/// stands. A variable written again may move anything; one added moves nothing.
fn digest_through(part: &PartDocument, key_step: Option<usize>) -> u64 {
    let mut here = DefaultHasher::new();
    part.scale().to_bits().hash(&mut here);
    part.digest_of_the_reference().hash(&mut here);
    let built = match key_step {
        Some(key_step) => part.operations_through(key_step),
        None => part.history.replay_order(),
    };
    for (number, operation) in built {
        (number, digest(operation)).hash(&mut here);
    }
    for (_, operation) in part.history.in_effect() {
        if let Operation::Variable(VariableChange::Edited { .. } | VariableChange::Erased { .. }) =
            operation
        {
            digest(operation).hash(&mut here);
        }
    }
    here.finish()
}

/// The same for the same operation in both processes, which are one build, and
/// once read back from its file, which holds it in the same words.
fn digest(operation: &Operation) -> u64 {
    if let Operation::Import(import) = operation {
        return import.digest();
    }
    let mut written = Digested(DefaultHasher::new());
    // Nothing of an operation fails to be written but an import.
    let _ = serde_json::to_writer(&mut written, operation);
    written.0.finish()
}

struct Digested(DefaultHasher);

impl io::Write for Digested {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.write(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
