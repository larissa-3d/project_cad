//! What the bar draws a button from: the part, and the block of the history
//! selected, which undo and redo act on first.

use std::ops::Deref;

use larissa_prefs::Command;

use super::state::{Context, any_entry_enabled, enabled};
use crate::screens::part_tree::state::{Selected, moved_by};

pub(super) struct Answering<'a> {
    pub(super) context: Context<'a>,
    pub(super) block: Option<Selected>,
}

impl Answering<'_> {
    pub(super) fn is_enabled(&self, command: Command) -> bool {
        enabled(command, self) || moved_by(command, self.block, self.document).is_some()
    }

    pub(super) fn is_any_enabled(&self, entries: &[Command]) -> bool {
        let moves_the_block = |entry: &Command| moved_by(*entry, self.block, self.document);
        any_entry_enabled(entries, self)
            || entries.iter().any(|entry| moves_the_block(entry).is_some())
    }
}

impl<'a> Deref for Answering<'a> {
    type Target = Context<'a>;

    fn deref(&self) -> &Self::Target {
        &self.context
    }
}
