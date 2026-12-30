//! The servers that call, as known to the threads that hear them: what is open
//! is told, a command called off and a stop answered, with no frame of the
//! window, which a dialog of the system's holds for as long as it is open.
//!
//! The window takes its commands from here at the top of a frame. A command is
//! answered once, by whoever comes first; nothing lands of one that is answered
//! already.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use larissa_mcp::{
    Answer, Busy, Command, Held, PartOnScreen, PartTold, Question, Refusal, RefusedInARow,
};

use crate::app::this_version;
use crate::ports::models::{Heard, Reply, Said};
use crate::screens::model_pill::Standing;

mod refused;

use super::refusing::Why;

const FOR_THE_WINDOW_AT_MOST: Duration = Duration::from_secs(20);

/// How often the window is looked to while a command is not answered.
const LOOKED_TO_EVERY: Duration = Duration::from_millis(50);

pub(super) struct Callers(Mutex<Known>);

struct Known {
    /// What is on the screen, as the last frame left it.
    shown: Option<PartOnScreen>,
    /// The servers that gave a command, or that were stopped before this
    /// application was started, until each is gone.
    servers: BTreeMap<u64, Server>,
    /// The commands not answered yet, by their rank.
    awaited: BTreeMap<u64, Awaited>,
    last_rank: u64,
    came: Vec<Came>,
    last_frame: Instant,
    waits_at_most: Duration,
    is_watched: bool,
}

#[derive(Default)]
struct Server {
    is_stopped: bool,
    refused: RefusedInARow,
    /// Why the last refusal counted was.
    why: Why,
}

struct Awaited {
    server: u64,
    only_looks: bool,
    reply: Reply,
    /// Since when it is the window's turn: nothing while a thread computes it.
    for_the_window_since: Option<Instant>,
}

/// A command given, which the window has not seen yet.
pub(super) struct Came {
    pub rank: u64,
    pub server: u64,
    pub path: PathBuf,
    pub command: Command,
    pub session: Session,
    /// The part as the model was last told of it, by its session.
    pub told: Option<PartTold>,
}

/// What a server says that its session holds, with a command.
pub(super) struct Session {
    pub held: Option<Held>,
    /// Whether an application was given that hold before.
    pub laid: bool,
}

impl Default for Callers {
    fn default() -> Self {
        Self(Mutex::new(Known {
            shown: None,
            servers: BTreeMap::new(),
            awaited: BTreeMap::new(),
            last_rank: 0,
            came: Vec::new(),
            last_frame: Instant::now(),
            waits_at_most: FOR_THE_WINDOW_AT_MOST,
            is_watched: false,
        }))
    }
}

/// On a thread of the way between the two processes.
impl Callers {
    pub fn hear(self: &Arc<Self>, Heard { server, said }: Heard, ctx: &egui::Context) {
        match said {
            Said::Asked(Question::Open { stopped, .. }, reply) => {
                let mut known = self.known();
                if stopped && !known.servers.contains_key(&server) {
                    known.servers.insert(
                        server,
                        Server {
                            is_stopped: true,
                            ..Server::default()
                        },
                    );
                    ctx.request_repaint();
                }
                let answer = Answer::Open {
                    version: this_version().to_string(),
                    part: known.shown.clone(),
                    stopped: known.is_stopped(server),
                };
                drop(known);
                reply.with(answer);
            }
            Said::Asked(
                Question::Do {
                    path,
                    command,
                    held,
                    laid,
                    told,
                },
                reply,
            ) => {
                let came = Came {
                    rank: 0,
                    server,
                    path,
                    command,
                    session: Session { held, laid },
                    told,
                };
                self.take(came, reply, ctx);
                ctx.request_repaint();
            }
            // Told as `Said::CalledOff`, and answered by nothing.
            Said::Asked(Question::CallOff, _) => {}
            Said::CalledOff => {
                self.call_off(server);
                ctx.request_repaint();
            }
            Said::Gone => {
                let mut known = self.known();
                known.servers.remove(&server);
                known.awaited.retain(|_, given| given.server != server);
                drop(known);
                ctx.request_repaint();
            }
        }
    }

    fn take(self: &Arc<Self>, came: Came, reply: Reply, ctx: &egui::Context) {
        let server = came.server;
        let mut known = self.known();
        known.servers.entry(server).or_default();
        let only_looks = came.command.only_looks();
        if let Some(refusal) = known.lets_change(server).err().filter(|_| !only_looks) {
            drop(known);
            return reply.with(refusal.into());
        }
        known.last_rank += 1;
        let rank = known.last_rank;
        let given = Awaited {
            server,
            only_looks,
            reply,
            for_the_window_since: Some(Instant::now()),
        };
        known.awaited.insert(rank, given);
        known.came.push(Came { rank, ..came });
        if !known.is_watched {
            let (callers, ctx) = (self.clone(), ctx.clone());
            let watching = thread::Builder::new().spawn(move || callers.watch(&ctx));
            // With no thread to be had, it waits for the window all the same.
            known.is_watched = watching.is_ok();
        }
    }

    /// Refuses what waits for a window that a dialog holds, until nothing is
    /// left to answer. A window at rest draws no frame either, so it is woken
    /// long before it is taken for one that is held.
    fn watch(&self, ctx: &egui::Context) {
        loop {
            thread::sleep(LOOKED_TO_EVERY);
            let mut known = self.known();
            if known.awaited.is_empty() {
                known.is_watched = false;
                return;
            }
            let (last_frame, at_most) = (known.last_frame, known.waits_at_most);
            let waited = |given: &Awaited| {
                let since = given.for_the_window_since;
                since.map_or(Duration::ZERO, |since| since.max(last_frame).elapsed())
            };
            if known.awaited.values().any(|by| waited(by) >= at_most / 2) {
                ctx.request_repaint();
            }
            let held = known.taken(|given| waited(given) >= at_most);
            drop(known);
            for reply in held {
                reply.with(Refusal::UserBusy(Busy::InADialog).into());
            }
        }
    }
}

/// From the window, and from the threads that compute.
impl Callers {
    /// A frame is drawn, and shows that part.
    pub fn a_frame_shows(&self, part: Option<PartOnScreen>) {
        let mut known = self.known();
        known.shown = part;
        known.last_frame = Instant::now();
    }

    pub fn wait_for_the_window_at_most(&self, at_most: Duration) {
        self.known().waits_at_most = at_most;
    }

    /// The commands given since this was last called.
    pub fn came(&self) -> Vec<Came> {
        std::mem::take(&mut self.known().came)
    }

    pub fn is_awaited(&self, rank: u64) -> bool {
        self.known().awaited.contains_key(&rank)
    }

    /// The way to answer that command, which nobody else answers from then on.
    pub fn answered_by_me(&self, rank: u64) -> Option<Reply> {
        self.known().awaited.remove(&rank).map(|given| given.reply)
    }

    pub fn answer(&self, rank: u64, answer: Answer) {
        if let Some(reply) = self.answered_by_me(rank) {
            reply.with(answer);
        }
    }

    /// A thread has that command from now on, and the window has it back once
    /// it `is_computed`.
    pub fn is_being_computed(&self, rank: u64) {
        self.waits_for_the_window(rank, None);
    }

    pub fn is_computed(&self, rank: u64) {
        self.waits_for_the_window(rank, Some(Instant::now()));
    }

    fn waits_for_the_window(&self, rank: u64, since: Option<Instant>) {
        if let Some(given) = self.known().awaited.get_mut(&rank) {
            given.for_the_window_since = since;
        }
    }

    pub fn is_there(&self, server: u64) -> bool {
        self.known().servers.contains_key(&server)
    }

    /// Whether that server is there, neither stopped nor blocked.
    pub fn is_at_work(&self, server: u64) -> bool {
        let known = self.known();
        known.servers.contains_key(&server) && known.lets_change(server).is_ok()
    }

    pub fn is_stopped(&self, server: u64) -> bool {
        self.known().is_stopped(server)
    }

    pub fn is_any_there(&self) -> bool {
        !self.known().servers.is_empty()
    }

    /// Of them all, but for those that are blocked.
    pub fn stand(&self) -> Option<Standing> {
        let known = self.known();
        let mut servers = known.servers.values();
        if servers.any(Server::is_at_work) {
            return Some(Standing::AtWork);
        }
        let mut servers = known.servers.values();
        let is_stopped = servers.any(|server| server.is_stopped);
        is_stopped.then_some(Standing::Stopped)
    }

    /// What was made stays; what is under way is called off, and every change
    /// is refused from now on.
    pub fn stop(&self) {
        for server in self.known().servers.values_mut() {
            server.is_stopped = true;
        }
        self.refuse(|given| !given.only_looks, || Refusal::Stopped);
    }

    /// Those that were stopped.
    pub fn let_go_on(&self) {
        let mut known = self.known();
        for server in known
            .servers
            .values_mut()
            .filter(|server| server.is_stopped)
        {
            server.is_stopped = false;
            server.is_let_go_on();
        }
    }

    /// One the window has not seen yet is taken from it, and answered as not
    /// done: what its session holds was laid nowhere.
    fn call_off(&self, server: u64) {
        let mut known = self.known();
        let unseen = known.came.extract_if(.., |came| came.server == server);
        let unseen: Vec<u64> = unseen.map(|came| came.rank).collect();
        let untaken = known
            .awaited
            .extract_if(.., |rank, _| unseen.contains(rank));
        let untaken: Vec<Awaited> = untaken.map(|(_, given)| given).collect();
        drop(known);
        for given in untaken {
            given.reply.with(Answer::NotOpen { laid: false });
        }
        self.refuse(|given| given.server == server, || Refusal::CalledOff);
    }

    /// Answers every command that `is_refused` picks.
    fn refuse(&self, is_refused: impl Fn(&Awaited) -> bool, why: impl Fn() -> Refusal) {
        let refused = self.known().taken(is_refused);
        for reply in refused {
            reply.with(why().into());
        }
    }

    /// Nothing is left half done by a thread that panics holding it.
    fn known(&self) -> MutexGuard<'_, Known> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Known {
    fn taken(&mut self, is_taken: impl Fn(&Awaited) -> bool) -> Vec<Reply> {
        let taken = self.awaited.extract_if(.., |_, given| is_taken(given));
        taken.map(|(_, given)| given.reply).collect()
    }

    fn is_stopped(&self, server: u64) -> bool {
        self.servers
            .get(&server)
            .is_some_and(|server| server.is_stopped)
    }
}
