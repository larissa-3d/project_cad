//! What someone else did to the part since the model last saw it, told by the
//! lines of its history, and whether the names the model was given still hold.

use larissa_part::{Operation, PartDocument, VariableChange};

use crate::describing;
use crate::held::Held;

/// How many lines are told: past them the part is read again rather than its
/// changes.
const MOST_TOLD: usize = 20;

/// What is told besides the lines themselves.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Told {
    #[error("undone: {0}")]
    Undone(String),
    #[error("{0} more")]
    More(usize),
    /// Of a file that changed and whose steps are what they were: another
    /// picture, or a step undone that can no longer be redone.
    #[error("the file, and none of its steps")]
    NoStep,
    #[error("{0} is gone, and you hold nothing any more")]
    HeldIsGone(String),
}

pub(crate) enum Changed {
    Nothing,
    /// After the step the model holds, whose work feels none of it.
    FurtherOn(Vec<String>),
    /// Where the model works, or before: what it was told may be of other things.
    InTheWay(Vec<String>),
}

pub(crate) fn since(seen: &PartDocument, now: &PartDocument, held: Option<&Held>) -> Changed {
    let (was, is) = (done_to(seen), done_to(now));
    let same = was
        .iter()
        .zip(&is)
        .take_while(|(was, is)| was == is)
        .count();
    if same == was.len() && same == is.len() {
        return Changed::Nothing;
    }
    let undone = describing::lines_between(seen, same..was.len(), held);
    let mut lines: Vec<String> = undone
        .into_iter()
        .rev()
        .map(|line| Told::Undone(line).to_string())
        .collect();
    lines.extend(describing::lines_between(now, same..is.len(), held));
    let left_out = lines.len().saturating_sub(MOST_TOLD);
    if left_out > 0 {
        lines.truncate(MOST_TOLD);
        lines.push(Told::More(left_out).to_string());
    }
    let mut changes = was[same..].iter().chain(&is[same..]);
    let is_felt = changes.any(|(_, done)| changes_a_variable(done));
    match held {
        Some(held) if !is_felt && stands_alike(seen, now, held) => Changed::FurtherOn(lines),
        _ => Changed::InTheWay(lines),
    }
}

fn done_to(part: &PartDocument) -> Vec<(Option<u32>, &Operation)> {
    let done = part.history.applied_operations().iter().enumerate();
    done.map(|(position, done)| (part.history.number_at(position), done))
        .collect()
}

/// A variable written again may move anything; one added moves nothing.
fn changes_a_variable(done: &Operation) -> bool {
    matches!(
        done,
        Operation::Variable(VariableChange::Edited { .. } | VariableChange::Erased { .. })
    )
}

/// Whether the part is the same up to where the model works.
fn stands_alike(seen: &PartDocument, now: &PartDocument, held: &Held) -> bool {
    let (Some(was), Some(is)) = (held.works_after(seen), held.works_after(now)) else {
        return false;
    };
    seen.scale() == now.scale() && seen.operations_through(was) == now.operations_through(is)
}
