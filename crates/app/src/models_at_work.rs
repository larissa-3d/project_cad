//! The models at work on the part of the screen: what their servers ask, taken
//! at the top of a frame, done on a copy of the part away from the window, and
//! put on the screen when the user is in the middle of nothing.
//!
//! What does not need the window is answered without it, by the threads that hear
//! the servers: see `callers`.
//!
//! With no model there, nothing is done and no frame is asked for: one thread
//! waits for a server, and that is all.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use larissa_mcp::{
    Answer, Busy, Command, Done, FileWhy, Held, Note, PartOnScreen, Refusal, Report,
};
use larissa_part::PartFileError;

use crate::adapters::files::DiskFiles;
use crate::adapters::local_socket::{Address, Listening, NotListening, listen};
use crate::commands;
use crate::lang::Catalogue;
use crate::ports::models::Reply;
use crate::screens::selected_by_hand::SelectedByHand;
use crate::screens::{OpenPart, busy::busy};
use crate::wording;

mod callers;
mod computing;
mod selected_as_it_came;
mod stopping;
mod what_each_knows;

use callers::{Callers, Came};
use computing::{BeforeEachTry, Computing, Job, Tried, answer_of};
use selected_as_it_came::SelectedAsItCame;
use what_each_knows::WhatEachKnows;

/// Once, then done again twice on the part as the user made it meanwhile.
const TIMES_TRIED: usize = 3;

const FOR_THE_HAND_AT_MOST: Duration = Duration::from_secs(20);

pub(crate) struct ModelsAtWork {
    callers: Arc<Callers>,
    reached: Option<Reached>,
    /// The commands to carry out, in the order they were given.
    given: Vec<Given>,
    known: WhatEachKnows,
    waits_at_most: Duration,
    before_each_try: Option<BeforeEachTry>,
}

struct Reached {
    ctx: egui::Context,
    computing: Computing,
    _listening: Listening,
}

struct Given {
    rank: u64,
    server: u64,
    path: PathBuf,
    command: Command,
    selected: SelectedAsItCame,
    progress: Progress,
    tries: usize,
    /// Since when it waits for the hand of the user.
    waits_since: Option<Instant>,
}

enum Progress {
    ToDo,
    Computing,
    Computed(Box<Tried>),
}

/// Where one step further leaves a command.
enum Step {
    Waits(Given),
    Answered,
    /// Put on the screen. The answer waits for the file: a model told that it is
    /// done finds it there, or is told that it is not.
    Landed(Report, Option<Held>, Reply),
}

impl Default for ModelsAtWork {
    fn default() -> Self {
        Self {
            callers: Arc::default(),
            reached: None,
            given: Vec::new(),
            known: WhatEachKnows::default(),
            waits_at_most: FOR_THE_HAND_AT_MOST,
            before_each_try: None,
        }
    }
}

impl ModelsAtWork {
    /// Heard at that address from now on, unless another application is. What
    /// is shown is known before the first question, which may come before the
    /// first frame.
    pub fn be_reached_at(&mut self, at: &Address, shown: Option<&OpenPart>, ctx: &egui::Context) {
        self.callers.a_frame_shows(shown.map(on_screen));
        let (callers, woken) = (self.callers.clone(), ctx.clone());
        match listen(at, move |heard| callers.hear(heard, &woken)) {
            Ok(listening) => {
                self.reached = Some(Reached {
                    ctx: ctx.clone(),
                    computing: Computing::new(self.callers.clone(), ctx.clone()),
                    _listening: listening,
                });
            }
            Err(NotListening::Taken) => {}
            // The application works without: nobody but a developer is told.
            Err(NotListening::Failed(error)) => eprintln!("{error}"),
        }
    }

    pub fn wait_for_the_hand_at_most(&mut self, at_most: Duration) {
        self.waits_at_most = at_most;
    }

    pub fn wait_for_the_window_at_most(&mut self, at_most: Duration) {
        self.callers.wait_for_the_window_at_most(at_most);
    }

    /// Told before the file is read, which may take long: a model that writes
    /// it meanwhile would be written over. The end of the frame says what came
    /// of it.
    pub fn is_opening(&self, path: &Path) {
        let name = path.file_stem().unwrap_or_default();
        self.callers.a_frame_shows(Some(PartOnScreen {
            path: path.to_path_buf(),
            name: name.to_string_lossy().into_owned(),
            reference: false,
            mm_per_unit: None,
        }));
    }

    #[cfg(feature = "test-support")]
    pub fn before_each_try(&mut self, called: impl Fn() + Send + Sync + 'static) {
        self.before_each_try = Some(Arc::new(called));
    }

    /// Carries on with what the servers gave to do on `part`, the one shown.
    /// Says what went wrong when the file of the part was not written.
    pub fn carry_on(&mut self, part: Option<&mut OpenPart>, lang: &Catalogue) -> Option<String> {
        let mut part = part;
        let reached = self.reached.as_mut()?;
        if let Some(part) = part.as_deref_mut() {
            SelectedByHand::follow(part);
        }
        self.callers.a_frame_shows(part.as_deref().map(on_screen));
        self.known.follow(part.as_deref_mut(), &self.callers);
        for (rank, tried) in reached.computing.done() {
            // One that is no longer wanted is not there any more.
            if let Some(given) = self.given.iter_mut().find(|given| given.rank == rank) {
                given.progress = Progress::Computed(Box::new(tried));
            }
        }
        for came in self.callers.came() {
            match part.as_deref_mut().filter(|part| part.path == came.path) {
                Some(part) => {
                    let held = came.held.clone();
                    self.known.holds_here_too(came.server, held, &mut part.doc);
                    self.given.push(Given::on(part, came));
                }
                None => self.callers.answer(came.rank, Answer::NotOpen),
            }
        }
        self.given
            .retain(|given| self.callers.is_awaited(given.rank));
        let mut failed = None;
        let mut one_changes_the_part = false;
        for given in std::mem::take(&mut self.given) {
            let shown = part.as_deref_mut().filter(|part| part.path == given.path);
            let Some(shown) = shown else {
                self.callers.answer(given.rank, Answer::NotOpen);
                continue;
            };
            let step = match given.command.changes_the_part() {
                false => self.look(given, shown),
                // One at a time: another would be computed on a part about to
                // change.
                true if one_changes_the_part => Step::Waits(given),
                true => {
                    one_changes_the_part = true;
                    self.change(given, shown)
                }
            };
            match step {
                Step::Waits(given) => self.given.push(given),
                Step::Answered => {}
                Step::Landed(mut report, held, reply) => {
                    if let Err(error) = saved(shown) {
                        failed = Some(wording::part_file::say(lang, &error));
                        let why = FileWhy::from(error).to_string();
                        report.notes.push(Note::NotSaved { why });
                    }
                    reply.with(Answer::Done {
                        report,
                        file: None,
                        held,
                    });
                    self.wake();
                }
            }
        }
        if let Some(reached) = &mut self.reached
            && !self.callers.is_any_there()
        {
            reached.computing.rest();
        }
        self.look_again(part.as_deref());
        failed
    }

    /// Tells the servers what the screen shows once the frame is drawn, and asks
    /// for another when a command has nothing left to wait for: the user has just
    /// ended a gesture, or the command before it is answered.
    pub fn look_again(&self, part: Option<&OpenPart>) {
        let Some(reached) = &self.reached else {
            return;
        };
        self.callers.a_frame_shows(part.map(on_screen));
        let Some(part) = part else {
            return;
        };
        let mut awaited = self.given.iter().filter(|given| {
            given.command.changes_the_part() && self.callers.is_awaited(given.rank)
        });
        let could_go_on = awaited.next().is_some_and(|given| match given.progress {
            Progress::ToDo => reached.computing.has_room_for(&given.command),
            Progress::Computing => false,
            Progress::Computed(_) => true,
        });
        if could_go_on && busy(part, reached.ctx.text_edit_focused()).is_none() {
            reached.ctx.request_repaint();
        }
    }

    fn wake(&self) {
        if let Some(reached) = &self.reached {
            reached.ctx.request_repaint();
        }
    }

    /// A command that changes nothing of the part waits for no gesture.
    fn look(&mut self, given: Given, part: &mut OpenPart) -> Step {
        match given.progress {
            Progress::ToDo => self.compute(given, part),
            Progress::Computing => Step::Waits(given),
            Progress::Computed(tried) => {
                // Of what only looks, a release alone leaves nothing held.
                if matches!(&tried.made, Ok(Done { held: None, .. })) {
                    self.known.holds_now(given.server, None, &mut part.doc);
                }
                self.known.is_told(given.server, &tried.on, &tried.made);
                self.callers.answer(given.rank, answer_of(tried.made));
                Step::Answered
            }
        }
    }

    fn change(&mut self, mut given: Given, part: &mut OpenPart) -> Step {
        if matches!(given.progress, Progress::Computing) {
            return Step::Waits(given);
        }
        let is_typing = |reached: &Reached| reached.ctx.text_edit_focused();
        if let Some(busy) = busy(part, self.reached.as_ref().is_some_and(is_typing)) {
            return self.wait(given, busy);
        }
        given.waits_since = None;
        match given.progress {
            Progress::Computed(tried) if part.doc.is_unchanged_since(&tried.on) => {
                let Tried { on, made } = *tried;
                let Done {
                    mut report,
                    part: made,
                    held,
                    ..
                } = match made {
                    Ok(done) => done,
                    refused => {
                        self.known.is_told(given.server, &on, &refused);
                        self.callers.answer(given.rank, answer_of(refused));
                        return Step::Answered;
                    }
                };
                // Called off or stopped just now, it does not land.
                let Some(reply) = self.callers.answered_by_me(given.rank) else {
                    return Step::Answered;
                };
                if let Some(made) = made {
                    commands::land(part, made);
                    SelectedByHand::follow(part);
                }
                self.known.has_seen(given.server, &part.doc);
                self.known
                    .holds_now(given.server, held.as_ref(), &mut part.doc);
                // An eye opened meanwhile is a change too.
                report.version = Some(part.doc.version());
                Step::Landed(report, held, reply)
            }
            Progress::Computed(_) if given.tries >= TIMES_TRIED => {
                let refusal = Refusal::ChangedMeanwhile;
                self.callers.answer(given.rank, refusal.into());
                Step::Answered
            }
            _ => self.compute(given, part),
        }
    }

    fn wait(&self, mut given: Given, busy: Busy) -> Step {
        let since = *given.waits_since.get_or_insert_with(Instant::now);
        let left = self.waits_at_most.saturating_sub(since.elapsed());
        if left.is_zero() {
            let refusal = Refusal::UserBusy(busy);
            self.callers.answer(given.rank, refusal.into());
            return Step::Answered;
        }
        // The one frame of the wait, at its end; what the user does draws its
        // own before.
        if let Some(reached) = &self.reached {
            reached.ctx.request_repaint_after(left);
        }
        Step::Waits(given)
    }

    fn compute(&mut self, mut given: Given, part: &OpenPart) -> Step {
        let Some(Reached { computing, .. }) = &mut self.reached else {
            return Step::Waits(given);
        };
        given.progress = Progress::ToDo;
        if !computing.has_room_for(&given.command) {
            return Step::Waits(given);
        }
        given.tries += 1;
        given.progress = Progress::Computing;
        let job = Job {
            rank: given.rank,
            part: part.doc.clone(),
            server: given.server,
            known: self.known.of(given.server, &part.doc),
            selected: given.selected.in_the_part_as_it_is(&part.doc),
            command: given.command.clone(),
            before: self.before_each_try.clone(),
        };
        if computing.takes(job) {
            return Step::Waits(given);
        }
        self.callers.answer(given.rank, Refusal::Crashed.into());
        Step::Answered
    }
}

impl Given {
    fn on(part: &OpenPart, came: Came) -> Self {
        let Came {
            rank,
            server,
            path,
            command,
            held: _,
        } = came;
        Self {
            rank,
            server,
            path,
            command,
            selected: SelectedAsItCame::on(part),
            progress: Progress::ToDo,
            tries: 0,
            waits_since: None,
        }
    }
}

/// Written at once, the hand being at rest: a window that is hidden draws no
/// frame that would.
fn saved(part: &mut OpenPart) -> Result<(), PartFileError> {
    let OpenPart {
        doc,
        path,
        autosave,
        ..
    } = part;
    autosave.saved_if_due(&DiskFiles, doc, path)
}

fn on_screen(part: &OpenPart) -> PartOnScreen {
    PartOnScreen {
        path: part.path.clone(),
        name: part.doc.name().to_string(),
        reference: part.doc.is_reference(),
        mm_per_unit: part.mm_per_unit,
    }
}
