//! The models at work on the part of the screen: what their servers ask, taken
//! at the top of a frame, done on a copy of the part away from the window, and
//! put on the screen when the user is in the middle of nothing.
//!
//! With no model there, nothing is done and no frame is asked for: one thread
//! waits for a server, and that is all.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use larissa_mcp::{Answer, Busy, Command, Done, PartOnScreen, Question, Refusal};

use crate::adapters::files::DiskFiles;
use crate::adapters::local_socket::{Address, Listening, NotListening, listen};
use crate::app::this_version;
use crate::commands;
use crate::lang::Catalogue;
use crate::ports::models::{Heard, Reply, Said};
use crate::screens::selected_by_hand::SelectedByHand;
use crate::screens::{OpenPart, busy::busy};

mod computing;
mod stopping;

use computing::{BeforeEachTry, Computing, Job, Tried};

/// Once, then done again twice on the part as the user made it meanwhile.
const TIMES_TRIED: usize = 3;

const FOR_THE_HAND_AT_MOST: Duration = Duration::from_secs(20);

pub(crate) struct ModelsAtWork {
    reached: Option<Reached>,
    /// The servers that gave a command, until each is gone.
    servers: BTreeMap<u64, Server>,
    /// The commands not answered yet, in the order they were given.
    given: Vec<Given>,
    last_rank: u64,
    computing: Option<Computing>,
    waits_at_most: Duration,
    before_each_try: Option<BeforeEachTry>,
}

struct Reached {
    heard: Receiver<Heard>,
    ctx: egui::Context,
    _listening: Listening,
}

#[derive(Default)]
struct Server {
    is_stopped: bool,
}

/// A command given. Let go of, it is no longer wanted by the thread that
/// computes it, and nothing of it lands.
struct Given {
    rank: u64,
    server: u64,
    path: PathBuf,
    command: Command,
    reply: Reply,
    progress: Progress,
    tries: usize,
    /// Since when it waits for the hand of the user.
    waits_since: Option<Instant>,
    wanted: Arc<()>,
}

enum Progress {
    ToDo,
    Computing,
    Computed(Box<Tried>),
}

/// Where one step further leaves a change.
enum Step {
    Waits(Given),
    Answered,
    /// Put on the screen. The answer waits for the file: a model told that it is
    /// done finds it there.
    Landed(Answer, Reply),
}

impl Default for ModelsAtWork {
    fn default() -> Self {
        Self {
            reached: None,
            servers: BTreeMap::new(),
            given: Vec::new(),
            last_rank: 0,
            computing: None,
            waits_at_most: FOR_THE_HAND_AT_MOST,
            before_each_try: None,
        }
    }
}

impl ModelsAtWork {
    /// Heard at that address from now on, unless another application is.
    pub fn be_reached_at(&mut self, at: &Address, ctx: &egui::Context) {
        let (sender, heard) = mpsc::channel();
        let woken = ctx.clone();
        let hears = move |said| {
            if sender.send(said).is_ok() {
                woken.request_repaint();
            }
        };
        match listen(at, hears) {
            Ok(listening) => {
                self.reached = Some(Reached {
                    heard,
                    ctx: ctx.clone(),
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

    #[cfg(feature = "test-support")]
    pub fn before_each_try(&mut self, called: impl Fn() + Send + Sync + 'static) {
        self.before_each_try = Some(Arc::new(called));
    }

    /// Hears what the servers said since the last frame, and carries on with
    /// what they gave to do on `part`, the one shown. Says what went wrong when
    /// the file of the part was not written.
    pub fn carry_on(&mut self, part: Option<&mut OpenPart>, lang: &Catalogue) -> Option<String> {
        let ctx = self.reached.as_ref()?.ctx.clone();
        let mut part = part;
        if let Some(part) = part.as_deref_mut() {
            SelectedByHand::follow(part);
        }
        self.hear(part.as_deref());
        if let Some(computing) = &self.computing {
            for (rank, tried) in computing.done() {
                // One that is no longer wanted is not there any more.
                if let Some(given) = self.given.iter_mut().find(|given| given.rank == rank) {
                    given.progress = Progress::Computed(Box::new(tried));
                }
            }
        }
        let mut failed = None;
        let mut one_changes_the_part = false;
        for given in std::mem::take(&mut self.given) {
            let shown = part.as_deref_mut().filter(|part| part.path == given.path);
            let Some(shown) = shown else {
                given.reply.with(Answer::NotOpen);
                continue;
            };
            let left = match given.command.changes_the_part() {
                false => self.look(given, shown),
                // One at a time: another would be computed on a part about to
                // change.
                true if one_changes_the_part => Some(given),
                true => {
                    one_changes_the_part = true;
                    match self.change(given, shown, &ctx) {
                        Step::Waits(given) => Some(given),
                        Step::Answered => None,
                        Step::Landed(answer, reply) => {
                            failed = saved(shown, lang).or(failed.take());
                            reply.with(answer);
                            ctx.request_repaint();
                            None
                        }
                    }
                }
            };
            self.given.extend(left);
        }
        if self.servers.is_empty() {
            self.computing = None;
        }
        self.look_again(part.as_deref());
        failed
    }

    /// Asks for a frame when a command has nothing left to wait for: the user
    /// has just ended a gesture, or the command before it is answered.
    pub fn look_again(&self, part: Option<&OpenPart>) {
        let (Some(reached), Some(part)) = (&self.reached, part) else {
            return;
        };
        let changes = |given: &&Given| given.command.changes_the_part();
        let next = self.given.iter().find(changes);
        let is_computing = next.is_none_or(|given| matches!(given.progress, Progress::Computing));
        if !is_computing && busy(part, reached.ctx.text_edit_focused()).is_none() {
            reached.ctx.request_repaint();
        }
    }

    fn hear(&mut self, part: Option<&OpenPart>) {
        let heard: Vec<Heard> = match &self.reached {
            Some(reached) => reached.heard.try_iter().collect(),
            None => Vec::new(),
        };
        for Heard { server, said } in heard {
            match said {
                Said::Asked(Question::Open { .. }, reply) => {
                    let known = self.servers.get(&server);
                    reply.with(Answer::Open {
                        version: this_version().to_string(),
                        part: part.map(on_screen),
                        stopped: known.is_some_and(|server| server.is_stopped),
                    });
                }
                Said::Asked(Question::Do { path, command }, reply) => {
                    self.give(server, path, command, reply);
                }
                // Told as `Said::CalledOff`, and answered by nothing.
                Said::Asked(Question::CallOff, _) => {}
                Said::CalledOff => {
                    self.refuse(|given| given.server == server, || Refusal::CalledOff)
                }
                Said::Gone => {
                    self.servers.remove(&server);
                    self.given.retain(|given| given.server != server);
                }
            }
        }
    }

    fn give(&mut self, server: u64, path: PathBuf, command: Command, reply: Reply) {
        let known = self.servers.entry(server).or_default();
        if known.is_stopped && !command.only_looks() {
            return reply.with(Refusal::Stopped.into());
        }
        self.last_rank += 1;
        self.given.push(Given {
            rank: self.last_rank,
            server,
            path,
            command,
            reply,
            progress: Progress::ToDo,
            tries: 0,
            waits_since: None,
            wanted: Arc::new(()),
        });
    }

    /// Answers every command that `is_refused` picks, and lets go of it.
    fn refuse(&mut self, is_refused: impl Fn(&Given) -> bool, why: impl Fn() -> Refusal) {
        let (refused, left) = std::mem::take(&mut self.given)
            .into_iter()
            .partition(is_refused);
        self.given = left;
        let refused: Vec<Given> = refused;
        for given in refused {
            given.reply.with(why().into());
        }
    }

    /// A command that changes nothing of the part waits for no gesture.
    fn look(&mut self, given: Given, part: &OpenPart) -> Option<Given> {
        match given.progress {
            Progress::ToDo => self.compute(given, part),
            Progress::Computing => Some(given),
            Progress::Computed(tried) => {
                given.reply.with(answer_of(tried.made).0);
                None
            }
        }
    }

    fn change(&mut self, mut given: Given, part: &mut OpenPart, ctx: &egui::Context) -> Step {
        if matches!(given.progress, Progress::Computing) {
            return Step::Waits(given);
        }
        if let Some(busy) = busy(part, ctx.text_edit_focused()) {
            return self.wait(given, busy, ctx);
        }
        given.waits_since = None;
        match given.progress {
            Progress::Computed(tried) if part.doc.is_unchanged_since(&tried.on) => {
                let (answer, made) = answer_of(tried.made);
                let Some(made) = made else {
                    given.reply.with(answer);
                    return Step::Answered;
                };
                commands::land(part, made);
                SelectedByHand::follow(part);
                Step::Landed(answer, given.reply)
            }
            Progress::Computed(_) if given.tries >= TIMES_TRIED => {
                given.reply.with(Refusal::ChangedMeanwhile.into());
                Step::Answered
            }
            _ => self
                .compute(given, part)
                .map_or(Step::Answered, Step::Waits),
        }
    }

    fn wait(&self, mut given: Given, busy: Busy, ctx: &egui::Context) -> Step {
        let since = *given.waits_since.get_or_insert_with(Instant::now);
        let left = self.waits_at_most.saturating_sub(since.elapsed());
        if left.is_zero() {
            given.reply.with(Refusal::UserBusy(busy).into());
            return Step::Answered;
        }
        // The one frame of the wait, at its end; what the user does draws its
        // own before.
        ctx.request_repaint_after(left);
        Step::Waits(given)
    }

    fn compute(&mut self, mut given: Given, part: &OpenPart) -> Option<Given> {
        if self.computing.is_none() {
            let ctx = self.reached.as_ref()?.ctx.clone();
            self.computing = Computing::begin(ctx);
        }
        given.tries += 1;
        given.progress = Progress::Computing;
        let job = Job {
            rank: given.rank,
            part: part.doc.clone(),
            selected: part.selected.last().clone(),
            command: given.command.clone(),
            wanted: Arc::downgrade(&given.wanted),
            before: self.before_each_try.clone(),
        };
        if self.computing.as_ref().is_some_and(|by| by.takes(job)) {
            return Some(given);
        }
        given.reply.with(Refusal::Crashed.into());
        None
    }
}

/// Written at once, the hand being at rest: a window that is hidden draws no
/// frame that would.
fn saved(part: &mut OpenPart, lang: &Catalogue) -> Option<String> {
    let OpenPart {
        doc,
        path,
        autosave,
        ..
    } = part;
    autosave.write_if_due(&DiskFiles, doc, path, true, lang)
}

fn answer_of(made: Result<Done, Refusal>) -> (Answer, Option<larissa_part::PartDocument>) {
    match made {
        Ok(Done { report, part, file }) => (Answer::Done { report, file }, part),
        Err(refusal) => (refusal.into(), None),
    }
}

fn on_screen(part: &OpenPart) -> PartOnScreen {
    PartOnScreen {
        path: part.path.clone(),
        name: part.doc.name().to_string(),
        reference: part.doc.is_reference(),
        mm_per_unit: part.mm_per_unit,
    }
}
