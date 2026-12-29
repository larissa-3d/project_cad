//! What the window keeps of each server beside the part it shows: the part as
//! that model was last told of it, and what it held that was taken back from it
//! and it was not told of yet. What it holds is on the part itself.
//!
//! All of it is of the part shown: another one shown, or none, forgets it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use larissa_mcp::{Beside, Done, Held, Refusal, Selected};
use larissa_part::{Holder, PartDocument};

use super::callers::Callers;
use crate::screens::OpenPart;

#[derive(Default)]
pub(super) struct WhatEachKnows {
    of: PathBuf,
    models: BTreeMap<u64, Known>,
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
    /// was stopped gives back what it held.
    pub fn follow(&mut self, part: Option<&mut OpenPart>, callers: &Callers) {
        let path = part.as_ref().map(|part| part.path.as_path());
        let path = path.unwrap_or(Path::new(""));
        if self.of != path {
            self.of = path.to_path_buf();
            self.models.clear();
        }
        self.models.retain(|server, _| callers.is_there(*server));
        let Some(part) = part else {
            return;
        };
        for holder in part.doc.holders() {
            let Holder(server) = holder;
            if callers.is_at_work(server) {
                continue;
            }
            if callers.is_there(server) {
                self.models.entry(server).or_default().taken_back = Held::of(&part.doc, holder);
            }
            part.doc.release(holder);
        }
    }

    /// A session that held something in the file, or in an application gone
    /// since, holds it here too. What cannot be is told as taken back.
    pub fn holds_here_too(&mut self, server: u64, held: Option<Held>, part: &mut PartDocument) {
        let known = self.models.entry(server).or_default();
        let by = Holder(server);
        let Some(held) = held else {
            return;
        };
        let is_news = known.taken_back.is_none() && part.held_by(by).is_none();
        if is_news && held.laid_on(part, by).is_err() {
            known.taken_back = Some(held);
        }
    }

    /// The part as it was seen is given with a hold alone: what the user does
    /// refuses nothing to a model that holds nothing, until the screen has the
    /// words of a hold.
    pub fn of(&self, server: u64, part: &PartDocument) -> Known {
        let known = self.models.get(&server).cloned().unwrap_or_default();
        Known {
            seen: known
                .seen
                .filter(|_| part.held_by(Holder(server)).is_some()),
            ..known
        }
    }

    /// What that server is answered was made of the part as it was `on`.
    pub fn is_told(&mut self, server: u64, on: &PartDocument, made: &Result<Done, Refusal>) {
        match made {
            Ok(_) => self.has_seen(server, on),
            Err(Refusal::ChangedSince { .. }) => {
                self.models.entry(server).or_default().seen = Some(on.clone());
            }
            Err(Refusal::TakenBack(_)) => {
                self.models.entry(server).or_default().taken_back = None;
            }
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

    /// What a command of that server left held, laid on the part shown. What
    /// another model took meanwhile is told as taken back.
    pub fn holds_now(&mut self, server: u64, held: Option<&Held>, part: &mut PartDocument) {
        let by = Holder(server);
        part.release(by);
        if let Some(held) = held
            && held.laid_on(part, by).is_err()
        {
            self.models.entry(server).or_default().taken_back = Some(held.clone());
        }
    }
}
