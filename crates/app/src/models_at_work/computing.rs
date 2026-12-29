//! The threads that carry out the commands, on a copy of the part each: the
//! window never waits for one. What changes the part has a thread, and what
//! only looks another. Each begins with its first command and ends once no
//! server is left.
//!
//! A command cannot be cut short: one that is no longer wanted is left behind
//! with its thread, which ends with it, and a new thread takes over.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use larissa_mcp::{
    Answer, Beside, Command, Done, Held, PartTold, Refusal, Selected, carry_out_on_the_screen,
};
use larissa_part::{Holder, PartDocument};

use super::broken_by_a_model::broken_between;
use super::callers::Callers;
use crate::picture::Photographer;

/// What the main thread has, in bytes, where a thread left to itself gets a
/// quarter of it: a part is computed as deep here as there.
const ROOM_TO_COMPUTE: usize = 8 * 1024 * 1024;

/// How many commands are computed at once, those left behind included: each has
/// a part of its own in memory. What comes past them waits for one to end.
const AT_ONCE: usize = 8;

/// Called before a command is tried on a copy of the part, by the tests that
/// hold it there.
pub(super) type BeforeEachTry = Arc<dyn Fn() + Send + Sync>;

pub(super) struct Job {
    pub rank: u64,
    pub part: PartDocument,
    pub by: Holder,
    pub selected: Selected,
    pub told: Option<PartTold>,
    pub taken_back: Option<Held>,
    pub command: Command,
    pub before: Option<BeforeEachTry>,
}

/// What a command made, and the copy it was tried on.
pub(super) struct Tried {
    pub on: PartDocument,
    pub made: Result<Done, Refusal>,
    /// The steps of the user's that the part it made leaves broken.
    pub broke: Vec<u32>,
}

/// What that server is answered of it, tried `on` that copy.
pub(super) fn answer_of(made: Result<Done, Refusal>, on: &PartDocument, by: Holder) -> Answer {
    match made {
        Ok(done) => done.into(),
        Err(refusal) => Answer::refused(refusal, on, by),
    }
}

pub(super) struct Computing {
    callers: Arc<Callers>,
    ctx: egui::Context,
    changing: Option<Worker>,
    looking: Option<Worker>,
    at_work: Arc<AtomicUsize>,
    told: Sender<(u64, Tried)>,
    done: Receiver<(u64, Tried)>,
}

struct Worker {
    jobs: Sender<Job>,
    /// The command it was given, until what it made is taken.
    has: Option<u64>,
}

impl Computing {
    pub fn new(callers: Arc<Callers>, ctx: egui::Context) -> Self {
        let (told, done) = mpsc::channel();
        Self {
            callers,
            ctx,
            changing: None,
            looking: None,
            at_work: Arc::default(),
            told,
            done,
        }
    }

    /// Whether a command would begin at once. The end of any that is under way
    /// wakes the window.
    pub fn has_room_for(&self, command: &Command) -> bool {
        let worker = match command.changes_the_part() {
            true => &self.changing,
            false => &self.looking,
        };
        let given = worker.as_ref().and_then(|worker| worker.has);
        let is_free = given.is_none_or(|rank| !self.callers.is_awaited(rank));
        is_free && self.at_work.load(Ordering::SeqCst) < AT_ONCE
    }

    /// Computes it, on a new thread when the one there was is left behind with
    /// what it has. False when the system has no thread to give.
    pub fn takes(&mut self, job: Job) -> bool {
        let rank = job.rank;
        let changes = job.command.changes_the_part();
        let worker = match changes {
            true => &mut self.changing,
            false => &mut self.looking,
        };
        let idle = worker.take().filter(|worker| worker.has.is_none());
        let Some(mut taking) = idle.or_else(|| self.begin()) else {
            return false;
        };
        self.callers.is_being_computed(rank);
        self.at_work.fetch_add(1, Ordering::SeqCst);
        if taking.jobs.send(job).is_err() {
            self.at_work.fetch_sub(1, Ordering::SeqCst);
            return false;
        }
        taking.has = Some(rank);
        match changes {
            true => self.changing = Some(taking),
            false => self.looking = Some(taking),
        }
        true
    }

    fn begin(&self) -> Option<Worker> {
        let (jobs, to_do) = mpsc::channel::<Job>();
        let (told, at_work) = (self.told.clone(), self.at_work.clone());
        let (callers, ctx) = (self.callers.clone(), self.ctx.clone());
        thread::Builder::new()
            .stack_size(ROOM_TO_COMPUTE)
            .spawn(move || {
                let mut pictures = Photographer::new();
                for job in to_do {
                    let rank = job.rank;
                    let made = tried(job, &callers, &mut pictures);
                    callers.is_computed(rank);
                    // With nobody to hear it, the application is closing.
                    let _ = told.send((rank, made));
                    at_work.fetch_sub(1, Ordering::SeqCst);
                    ctx.request_repaint();
                }
            })
            .ok()?;
        Some(Worker { jobs, has: None })
    }

    /// What was made since this was last called.
    pub fn done(&mut self) -> Vec<(u64, Tried)> {
        let done: Vec<(u64, Tried)> = self.done.try_iter().collect();
        for worker in [&mut self.changing, &mut self.looking] {
            let Some(worker) = worker else { continue };
            worker.has = worker
                .has
                .filter(|has| done.iter().all(|(rank, _)| rank != has));
        }
        done
    }

    /// No server is left: the threads end, each with what it has.
    pub fn rest(&mut self) {
        (self.changing, self.looking) = (None, None);
    }
}

/// A command that panics was working on a copy: the part shown is whole.
fn tried(job: Job, callers: &Arc<Callers>, pictures: &mut Photographer) -> Tried {
    let Job {
        rank,
        part,
        by,
        selected,
        told,
        taken_back,
        command,
        before,
    } = job;
    if let Some(before) = before {
        before();
    }
    let callers = callers.clone();
    let called_off = move || !callers.is_awaited(rank);
    let carried_out = AssertUnwindSafe(|| {
        let beside = Beside {
            selected: &selected,
            by,
            told: told.as_ref(),
            taken_back: taken_back.as_ref(),
        };
        let done = carry_out_on_the_screen(&part, &beside, command, pictures, called_off)?;
        let after = done.part.as_ref();
        let broke = after.map_or_else(Vec::new, |after| broken_between(&part, after));
        Ok((done, broke))
    });
    let (made, broke) = match catch_unwind(carried_out).unwrap_or(Err(Refusal::Crashed)) {
        Ok((done, broke)) => (Ok(done), broke),
        Err(refusal) => (Err(refusal), Vec::new()),
    };
    Tried {
        on: part,
        made,
        broke,
    }
}
