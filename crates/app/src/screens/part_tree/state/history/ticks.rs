//! The lines of a block the user ticked, to keep them when the rest of the task is
//! taken back.

use std::collections::{BTreeMap, BTreeSet};

use larissa_part::PartDocument;

/// Each line ticked by hand, by the number of its operation, with all that stays
/// of the task for it to hold.
type Kept = BTreeMap<u32, BTreeSet<u32>>;

/// The ticks of each block, by the number of its task. What a line needs is worked
/// out at the click that ticks it, and again once the part changed: for all of them
/// at once, for each time takes a rebuild of the part.
#[derive(Default)]
pub struct Ticks {
    of: BTreeMap<u32, Kept>,
    version: u64,
}

/// How the box of a line stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ticked {
    pub is_ticked: bool,
    /// The first line ticked by hand that needs it, which keeps it ticked.
    pub needed_by: Option<u32>,
}

impl Ticks {
    /// Ticks that line by hand, or no more.
    pub(super) fn click(&mut self, document: &PartDocument, task: u32, line: u32) {
        self.keep_up_with(document);
        let mut lines = self.by_hand(task);
        if !lines.remove(&line) {
            lines.insert(line);
        }
        match lines.is_empty() {
            true => self.of.remove(&task),
            false => self.of.insert(task, document.staying_for(task, &lines)),
        };
    }

    pub(super) fn forget(&mut self, task: u32) {
        self.of.remove(&task);
    }

    pub(super) fn forget_all(&mut self) {
        self.of.clear();
    }

    /// Follows the part once it changed: a line that is out of effect is not
    /// kept, and one kept may need something else.
    pub(super) fn keep_up_with(&mut self, document: &PartDocument) {
        if std::mem::replace(&mut self.version, document.version()) == document.version() {
            return;
        }
        for (task, kept) in &mut self.of {
            let lines = std::mem::take(kept).into_keys().collect();
            *kept = document.staying_for(*task, &lines);
            kept.retain(|line, staying| staying.contains(line));
        }
        self.of.retain(|_, kept| !kept.is_empty());
    }

    /// The lines of that block ticked by hand.
    pub(super) fn by_hand(&self, task: u32) -> BTreeSet<u32> {
        let kept = self.of.get(&task).into_iter().flatten();
        kept.map(|(line, _)| *line).collect()
    }

    pub(super) fn box_of(&self, task: u32, line: u32) -> Ticked {
        let Some(kept) = self.of.get(&task) else {
            return Ticked::default();
        };
        let mut needing = kept.iter();
        let needing = needing.find(|(by, staying)| **by != line && staying.contains(&line));
        let needed_by = needing.map(|(by, _)| *by);
        Ticked {
            is_ticked: needed_by.is_some() || kept.contains_key(&line),
            needed_by,
        }
    }

    /// Whether those ticked keep all that is in effect of that task.
    pub(super) fn keep_all(&self, document: &PartDocument, task: u32) -> bool {
        let Some(kept) = self.of.get(&task) else {
            return false;
        };
        let mut all = in_effect(document, task).into_iter();
        all.all(|number| kept.values().any(|staying| staying.contains(&number)))
    }
}

fn in_effect(document: &PartDocument, task: u32) -> BTreeSet<u32> {
    document.rest_of(task, &BTreeSet::new())
}
