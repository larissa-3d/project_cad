//! A command given to do on the part shown, until it is answered.

use std::path::PathBuf;
use std::time::Instant;

use larissa_mcp::{Command, PartTold};
use larissa_part::Holder;

use super::callers::{Came, Session};
use super::computing::Tried;
use super::selected_as_it_came::SelectedAsItCame;
use crate::screens::OpenPart;

pub(super) struct Given {
    pub rank: u64,
    pub by: Holder,
    pub path: PathBuf,
    pub command: Command,
    /// The part as the model was last told of it.
    pub told: Option<PartTold>,
    pub selected: SelectedAsItCame,
    pub progress: Progress,
    pub tries: usize,
    /// Since when it waits for the hand of the user.
    pub waits_since: Option<Instant>,
}

pub(super) enum Progress {
    ToDo,
    Computing,
    Computed(Box<Tried>),
}

impl Given {
    pub fn on(part: &OpenPart, came: Came) -> (Self, Session) {
        let Came {
            rank,
            server,
            path,
            command,
            session,
            told,
        } = came;
        let given = Self {
            rank,
            by: Holder(server),
            path,
            command,
            told,
            selected: SelectedAsItCame::on(part),
            progress: Progress::ToDo,
            tries: 0,
            waits_since: None,
        };
        (given, session)
    }
}
