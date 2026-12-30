//! Why a model is not let go on as it does: it asks for what the user undid, or
//! was refused too many times in a row.

use larissa_part::{Operation, PartDocument, VariableChange};

use crate::command::Command;
use crate::describing::kind_of;
use crate::its_own_doing::is_its_own_doing;
use crate::refusal::Refusal;
use crate::steps;

/// How many refusals in a row block a model, in words.
pub(crate) const MOST: &str = "three";

#[derive(Debug, thiserror::Error)]
pub enum NotAgain {
    /// `number` is that of the operation the user took out.
    #[error("the user undid your {what}: try no way round, {}", Ask::ToAllowIt)]
    Undone { what: String, number: u32 },
    #[error("{0}; one more refusal in a row and you are blocked")]
    OneMore(Box<Refusal>),
    #[error("{0}; {no_more}", no_more = NotAgain::Blocked)]
    Last(Box<Refusal>),
    #[error("refused {MOST} times in a row, you are blocked: {}", Ask::ToLetGoOn)]
    Blocked,
}

/// What the user alone can do of it.
#[derive(Debug, thiserror::Error)]
enum Ask {
    #[error("ask them to allow it, in the application with the part open there")]
    ToAllowIt,
    #[error("ask the user to let you go on, in the application with the part open there")]
    ToLetGoOn,
}

/// What the user undid, as a model knows it.
#[derive(Debug, thiserror::Error)]
enum Undone {
    #[error("extrusion of sketch {0}")]
    Extrusion(u32),
    #[error("revolution of sketch {0}")]
    Revolution(u32),
    #[error("change of step {0}")]
    MatterChange(usize),
    #[error("variable {0}")]
    Variable(String),
    #[error("deletion of variable {0}")]
    VariableDeletion(String),
    #[error("{kind} in sketch {sketch}")]
    InASketch { kind: String, sketch: u32 },
    #[error("{0}")]
    Other(String),
}

impl Undone {
    fn of(document: &PartDocument, operation: &Operation) -> Self {
        let sketch = |rank| document.sketch_number(rank).unwrap_or_default();
        let kind = kind_of(operation).replace('_', " ");
        match operation {
            Operation::Extrude { sketch: from, .. } => Self::Extrusion(sketch(*from)),
            Operation::Revolve { sketch: from, .. } => Self::Revolution(sketch(*from)),
            Operation::EditMatter { raised_by, .. } => {
                Self::MatterChange(steps::of(document, *raised_by))
            }
            Operation::Variable(change) => match change {
                VariableChange::Added { name, .. } | VariableChange::Edited { name, .. } => {
                    Self::Variable(name.clone())
                }
                VariableChange::Erased { variable } => {
                    let erased = document.variables().get(*variable);
                    let name = erased.map(|erased| erased.name().to_string());
                    Self::VariableDeletion(name.unwrap_or_default())
                }
            },
            _ => match operation.edits() {
                Some(rank) => Self::InASketch {
                    kind,
                    sketch: sketch(rank),
                },
                None => Self::Other(kind),
            },
        }
    }
}

/// Refuses what was recorded in `document` from the number `since` on when it does
/// again what the user undid of a model's work, and did not allow.
pub(crate) fn is_not_done_again(document: &PartDocument, since: u32) -> Result<(), Refusal> {
    let Some(number) = document.does_again(since) else {
        return Ok(());
    };
    let history = &document.history;
    let undone = history.position_of(number);
    let undone = undone.map(|at| Undone::of(document, &history.operations()[at]));
    Err(NotAgain::Undone {
        what: undone.map_or_else(String::new, |undone| undone.to_string()),
        number,
    }
    .into())
}

/// The refusals a model was given in a row, where it works.
#[derive(Clone, Copy, Debug, Default)]
pub struct RefusedInARow(usize);

impl RefusedInARow {
    /// How many in a row block it.
    pub const AT_MOST: usize = 3;

    /// Counts a refusal of that command, and hands it back as the model is to read
    /// it, warned before the last and told at the last that it is blocked.
    pub fn counts(&mut self, command: &Command, refusal: Refusal) -> Refusal {
        if !is_counted(command) || !is_its_own_doing(&refusal) {
            return refusal;
        }
        self.0 += 1;
        match Self::AT_MOST.saturating_sub(self.0) {
            0 => NotAgain::Last(Box::new(refusal)).into(),
            1 => NotAgain::OneMore(Box::new(refusal)).into(),
            _ => refusal,
        }
    }

    /// That command was done: what comes next is in a row no more.
    pub fn starts_again_after(&mut self, command: &Command) {
        if is_counted(command) {
            self.0 = 0;
        }
    }

    pub fn is_blocked(&self) -> bool {
        self.0 >= Self::AT_MOST
    }
}

/// Only what would change the part, a hold aside.
fn is_counted(command: &Command) -> bool {
    command.changes_the_part() && !command.takes_a_hold() && !command.releases()
}
