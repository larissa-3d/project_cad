//! What the window keeps of each server, by the part it is of: the part as that
//! model was last told of it, and what the user took back from it. It outlives
//! the part being closed, and ends with the server.
//!
//! What a model holds is on the part itself, and what its session believes it
//! holds comes with each command. The two are held against each other there: a
//! hold the session took in the file is laid, and one that was laid before and is
//! not there any more was taken back, or went with the part it was on.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use larissa_mcp::{Beside, Done, Held, HoldLost, Refusal, Selected, with_what_changed};
use larissa_part::{Holder, PartDocument};

use super::callers::{Callers, Session};
use crate::screens::OpenPart;

#[derive(Default)]
pub(super) struct WhatEachKnows {
    /// Where the part shown is.
    of: PathBuf,
    models: BTreeMap<(u64, PathBuf), Known>,
}

#[derive(Clone, Default)]
pub(super) struct Known {
    seen: Option<PartDocument>,
    /// Until the session says no more that it holds it: an answer that tells it
    /// may be lost.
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
            self.of = path.to_path_buf();
        }
        self.models
            .retain(|(server, _), _| callers.is_there(*server));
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

    /// Gives the user what that model holds, which its next command tells it.
    /// Hands back what it was.
    pub fn takes_back(&mut self, by: Holder, part: &mut PartDocument) -> Option<Held> {
        let held = Held::of(part, by)?;
        part.release(by);
        self.here(by.0).taken_back = Some(held.clone());
        Some(held)
    }

    /// Takes in what a session says of itself with a command on the part shown,
    /// and lays what it holds; or says, once, why it holds nothing any more.
    pub fn hears(
        &mut self,
        server: u64,
        Session { held, laid, known }: Session,
        part: &mut OpenPart,
    ) -> Result<(), Refusal> {
        let here = self.here(server);
        if known.is_some() {
            here.seen = known;
        }
        if held.is_none() || !laid {
            here.taken_back = None;
        }
        let by = Holder(server);
        let is_known = here.taken_back.is_some() || part.doc.held_by(by).is_some();
        let Some(held) = held.filter(|_| !is_known) else {
            return Ok(());
        };
        let lost = if laid {
            HoldLost::PartClosed.into()
        } else if is_open_under(&held, part, &part.doc) {
            HoldLost::OpenOnTheScreen.into()
        } else {
            match held.laid_on(&mut part.doc, by) {
                Ok(()) => return Ok(()),
                Err(why) => Held::lost(&part.doc, why),
            }
        };
        let was = here.seen.replace(part.doc.clone());
        Err(with_what_changed(lost, was.as_ref(), &part.doc))
    }

    pub fn of(&self, server: u64) -> Known {
        let here = self.models.get(&(server, self.of.clone()));
        here.cloned().unwrap_or_default()
    }

    /// What that server is answered was made of the part as it was `on`.
    pub fn is_told(&mut self, server: u64, on: &PartDocument, made: &Result<Done, Refusal>) {
        if let Ok(_) | Err(Refusal::ChangedSince { .. } | Refusal::UnheldAndChanged { .. }) = made {
            self.has_seen(server, on);
        }
    }

    pub fn has_seen(&mut self, server: u64, part: &PartDocument) {
        self.here(server).seen = Some(part.clone());
    }

    /// What is kept of that server for the part shown.
    fn here(&mut self, server: u64) -> &mut Known {
        self.models.entry((server, self.of.clone())).or_default()
    }
}

/// Whether the user is in a step that would be held with it, `after` being the
/// part it would be held on: the sketch open, or what a panel was reopened on.
pub(super) fn is_open_under(held: &Held, part: &OpenPart, after: &PartDocument) -> bool {
    let sketch = part.editor.active_sketch();
    let section = part.viewport.section().and_then(|section| section.editing);
    let matter = part.extrusion.reopened.as_ref();
    let steps = [
        sketch.and_then(|sketch| after.step_of_sketch(sketch)),
        section.and_then(|section| after.step_of_section(section)),
        matter.map(|reopened| reopened.raised_by),
        part.blend.reopened,
    ];
    let mut open = steps.into_iter().flatten();
    open.any(|step| held.covers(after, step))
}
