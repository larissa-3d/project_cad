//! The blocks of the history: what each reads, and what the hand did to them.

use std::collections::BTreeSet;

use larissa_part::history;
use larissa_part::{KeptOff, PartDocument};
use larissa_prefs::Command;

use super::super::{held, mark};
use super::ticks::{Ticked, Ticks};
use crate::lang::Catalogue;
use crate::screens::interruption::GoingBack;

/// What a model did in one go, as the list shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub task: u32,
    pub title: String,
    pub lines: Vec<BlockLine>,
    /// « réservé », when a model holds one of its steps, or the one it follows.
    pub mark: Option<String>,
    pub can_be_taken_back: bool,
    pub can_be_put_back: bool,
}

/// One of its lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockLine {
    /// Its place in `History::lines`.
    pub place: usize,
    /// The number of its operation.
    pub operation: u32,
    pub in_effect: bool,
}

impl Block {
    /// What has no line is counted when it has nothing else to count.
    pub(super) fn of(
        document: &PartDocument,
        block: &history::Block,
        kept: &KeptOff,
        lang: &Catalogue,
    ) -> Self {
        let done = &document.history;
        let count = match block.lines.len() {
            0 => done
                .task(block.task)
                .map_or(0, |task| task.operations.len()),
            lines => lines,
        };
        let key = match count {
            1 => "part_tree.block.actions_one",
            _ => "part_tree.block.actions_many",
        };
        Self {
            task: block.task,
            title: lang.t_with(key, &[("count", &count.to_string())]),
            lines: (block.lines.iter())
                .filter_map(|line| {
                    Some(BlockLine {
                        place: line.number - 1,
                        operation: done.number_at(line.position)?,
                        in_effect: !line.undone,
                    })
                })
                .collect(),
            mark: mark([held_with(document, block.task, kept, lang)]),
            can_be_taken_back: done.can_take_back(block.task),
            can_be_put_back: block.can_be_put_back,
        }
    }
}

fn held_with(
    document: &PartDocument,
    task: u32,
    kept: &KeptOff,
    lang: &Catalogue,
) -> Option<String> {
    let done = &document.history;
    let task = done.task(task)?;
    let mut steps = task.operations.iter().chain(&task.after);
    steps.find_map(|step| held(lang, document, kept, done.position_of(*step)?))
}

/// Which blocks stand unfolded, and the one selected, by the numbers of their
/// tasks; and which of their lines are ticked, to be kept.
///
/// The one selected is let go once the user records anything, by whatever door, or
/// undoes something of their own: undo and redo are then theirs.
#[derive(Default)]
pub struct Blocks {
    unfolded: BTreeSet<u32>,
    selected: Option<Chosen>,
    ticks: Ticks,
}

#[derive(Clone, Copy)]
struct Chosen {
    task: u32,
    /// What the next operation recorded was to be given, as it was selected.
    next: u32,
}

impl Blocks {
    /// A click on the title unfolds the block and selects it; another folds it.
    /// Either way no other stays selected. Folded, it forgets what was ticked.
    pub fn click(&mut self, document: &PartDocument, task: u32) {
        let folded = self.unfolded.remove(&task);
        if folded {
            self.ticks.forget(task);
        }
        self.selected = (!folded).then(|| Chosen {
            task,
            next: document.history.mark(),
        });
        self.unfolded
            .extend(self.selected.map(|chosen| chosen.task));
    }

    pub fn let_go(&mut self) {
        self.selected = None;
    }

    /// Nobody sees them any more: undo acts on none, and nothing stays ticked.
    pub fn out_of_sight(&mut self) {
        self.let_go();
        self.ticks.forget_all();
    }

    pub fn is_unfolded(&self, task: u32) -> bool {
        self.unfolded.contains(&task)
    }

    pub fn selected(&self, document: &PartDocument) -> Option<u32> {
        let chosen = self.selected?;
        let gone_on = document.history.is_gone_on_with_by_the_user(chosen.next);
        (!gone_on).then_some(chosen.task)
    }

    /// Ticks the line of that operation, or no more.
    pub fn tick(&mut self, document: &PartDocument, task: u32, line: u32) {
        self.ticks.click(document, task, line);
    }

    /// What was not kept is gone: nothing is ticked any more, and undo is the
    /// user's own again when some of the task was.
    pub fn taken_back(&mut self, document: &PartDocument, task: u32) {
        self.ticks.forget(task);
        if document.history.can_take_back(task) {
            self.let_go();
        }
    }

    pub fn keep_up_with(&mut self, document: &PartDocument) {
        self.ticks.keep_up_with(document);
    }

    /// The lines of that block ticked by hand, by their operations.
    pub fn ticked(&self, task: u32) -> BTreeSet<u32> {
        self.ticks.by_hand(task)
    }

    pub fn box_of(&self, task: u32, line: u32) -> Ticked {
        self.ticks.box_of(task, line)
    }

    /// Whether every line of that block is ticked, or needed by one that is.
    pub fn keeps_all(&self, document: &PartDocument, task: u32) -> bool {
        self.ticks.keep_all(document, task)
    }

    pub fn selection(&self, document: &PartDocument) -> Option<Selected> {
        self.selected(document).map(|task| Selected {
            task,
            keeps_all: self.keeps_all(document, task),
        })
    }
}

/// The block selected, by the number of its task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selected {
    pub task: u32,
    /// Nothing is left of it to take back, for the user keeps all of it.
    pub keeps_all: bool,
}

/// What an undo or a redo does to the block selected; nothing when none is, or
/// when nothing of it is to move: they are then the user's own.
pub fn moved_by(
    command: Command,
    selected: Option<Selected>,
    document: &PartDocument,
) -> Option<GoingBack> {
    let Selected { task, keeps_all } = selected?;
    match command {
        Command::Undo if !keeps_all && document.history.can_take_back(task) => {
            Some(GoingBack::TakeBack(task))
        }
        Command::Redo if document.history.can_put_back(task) => Some(GoingBack::PutBack(task)),
        _ => None,
    }
}
