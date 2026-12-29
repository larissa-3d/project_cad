//! What the window keeps of each server beside the part it shows: the part as
//! that model was last told of it, what it held that was taken back from it
//! and it was not told of yet, and why what it held is not held here. What it
//! holds is on the part itself.
//!
//! All of it is of the part shown: another one shown, or none, forgets it, but
//! for which models held something there as it went away.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use larissa_mcp::{Beside, Done, Held, HoldLost, Refusal, Selected};
use larissa_part::{Holder, PartDocument};

use super::callers::Callers;
use crate::screens::OpenPart;

#[derive(Default)]
pub(super) struct WhatEachKnows {
    of: PathBuf,
    models: BTreeMap<u64, Known>,
    /// What a server is refused with at its next command, once.
    lost: BTreeMap<u64, Refusal>,
    /// The servers that hold something on the part shown.
    holding: BTreeSet<u64>,
    /// The part each server held something of as it was closed.
    closed: BTreeMap<u64, PathBuf>,
}

#[derive(Clone, Default)]
pub(super) struct Known {
    seen: Option<PartDocument>,
    taken_back: Option<Held>,
}

impl Known {
    pub fn beside<'a>(&'a self, server: u64, selected: &'a Selected) -> Beside<'a> {
        Beside {
            selected,
            by: Holder(server),
            seen: self.seen.as_ref(),
            taken_back: self.taken_back.as_ref(),
        }
    }
}

impl WhatEachKnows {
    /// At the top of a frame: a server gone holds nothing any more, and one that
    /// was stopped gives back what it held. Says whether another part is shown
    /// than before.
    pub fn follow(&mut self, part: Option<&mut OpenPart>, callers: &Callers) -> bool {
        let path = part.as_ref().map(|part| part.path.as_path());
        let path = path.unwrap_or(Path::new(""));
        let is_another = self.of != path;
        if is_another {
            let was = std::mem::replace(&mut self.of, path.to_path_buf());
            let holding = std::mem::take(&mut self.holding).into_iter();
            self.closed
                .extend(holding.map(|server| (server, was.clone())));
            self.models.clear();
            self.lost.clear();
        }
        self.models.retain(|server, _| callers.is_there(*server));
        self.lost.retain(|server, _| callers.is_there(*server));
        self.closed.retain(|server, _| callers.is_there(*server));
        let Some(part) = part else {
            return is_another;
        };
        for holder in part.doc.holders() {
            let Holder(server) = holder;
            if !callers.is_there(server) {
                part.doc.release(holder);
            } else if !callers.is_at_work(server) {
                self.takes_back(holder, &mut part.doc);
            }
        }
        is_another
    }

    /// Once the commands of the frame are carried on with: only the user takes
    /// something back until the next.
    pub fn remembers_who_holds(&mut self, part: &PartDocument) {
        let holders = part.holders().into_iter();
        self.holding = holders.map(|Holder(server)| server).collect();
    }

    /// Gives the user what that model holds, which it is told by its next
    /// command unless [`Self::is_told_of_it`] first. Hands back what it was.
    pub fn takes_back(&mut self, by: Holder, part: &mut PartDocument) -> Option<Held> {
        let held = Held::of(part, by)?;
        part.release(by);
        self.holding.remove(&by.0);
        self.models.entry(by.0).or_default().taken_back = Some(held.clone());
        Some(held)
    }

    pub fn is_told_of_it(&mut self, server: u64) {
        self.models.entry(server).or_default().taken_back = None;
    }

    /// A session that held something in the file, or in an application gone
    /// since, holds it here too, or is told once why it holds nothing any more.
    /// What it held here as the part was closed does not come back by itself.
    pub fn holds_here_too(
        &mut self,
        server: u64,
        held: Option<Held>,
        part: &mut OpenPart,
    ) -> Result<(), Refusal> {
        let closed = self.closed.remove(&server);
        if let Some(lost) = self.lost.remove(&server) {
            return Err(lost);
        }
        let by = Holder(server);
        let is_told_already = self
            .models
            .get(&server)
            .is_some_and(|known| known.taken_back.is_some());
        let is_news = !is_told_already && part.doc.held_by(by).is_none();
        let Some(held) = held.filter(|_| is_news) else {
            return Ok(());
        };
        if closed.is_some_and(|path| path == part.path) {
            return Err(HoldLost::PartClosed.into());
        }
        if is_open_under(&held, part, &part.doc) {
            return Err(HoldLost::OpenOnTheScreen.into());
        }
        let laid = held.laid_on(&mut part.doc, by);
        laid.map_err(|why| Held::lost(&part.doc, why))
    }

    pub fn of(&self, server: u64) -> Known {
        self.models.get(&server).cloned().unwrap_or_default()
    }

    /// What that server is answered was made of the part as it was `on`. What
    /// was taken back from it since is still to be told.
    pub fn is_told(&mut self, server: u64, on: &PartDocument, made: &Result<Done, Refusal>) {
        let known = self.models.entry(server).or_default();
        match made {
            Ok(done) => {
                known.seen = Some(on.clone());
                if on.held_by(Holder(server)).is_none() || done.held.is_none() {
                    known.taken_back = None;
                }
            }
            Err(Refusal::ChangedSince { .. }) => known.seen = Some(on.clone()),
            Err(Refusal::TakenBack(_)) => known.taken_back = None,
            Err(_) => {}
        }
    }

    /// A command of that server is answered, the part being so.
    pub fn has_seen(&mut self, server: u64, part: &PartDocument) {
        let known = self.models.entry(server).or_default();
        *known = Known {
            seen: Some(part.clone()),
            taken_back: None,
        };
    }

    /// What a command of that server left held, laid on the part shown. When it
    /// cannot be, another model having taken it meanwhile, the next command is
    /// refused for it.
    pub fn holds_now(&mut self, server: u64, held: Option<&Held>, part: &mut PartDocument) {
        let by = Holder(server);
        part.release(by);
        if let Some(held) = held
            && let Err(why) = held.laid_on(part, by)
        {
            self.lost.insert(server, Held::lost(part, why));
        }
    }
}

/// Whether the sketch open on the screen would be held with it, `after` being
/// the part it would be held on.
pub(super) fn is_open_under(held: &Held, part: &OpenPart, after: &PartDocument) -> bool {
    let open = part.editor.active_sketch();
    let step = open.and_then(|sketch| after.step_of_sketch(sketch));
    step.is_some_and(|step| held.covers(after, step))
}
