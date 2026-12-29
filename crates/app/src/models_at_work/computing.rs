//! The thread that carries out the commands, on a copy of the part each: the
//! window never waits for one. It begins with the first command and ends once
//! no server is left.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Weak};
use std::thread;

use larissa_mcp::{Command, Done, Refusal, Selected, carry_out_on_the_screen};
use larissa_part::PartDocument;

use crate::picture::Photographer;

/// What the main thread has, in bytes, where a thread left to itself gets a
/// quarter of it: a part is computed as deep here as there.
const ROOM_TO_COMPUTE: usize = 8 * 1024 * 1024;

/// Called before a command is tried on a copy of the part, by the tests that
/// hold it there.
pub(super) type BeforeEachTry = Arc<dyn Fn() + Send + Sync>;

pub(super) struct Job {
    pub rank: u64,
    pub part: PartDocument,
    pub selected: Selected,
    pub command: Command,
    /// Dead once the command is no longer wanted.
    pub wanted: Weak<()>,
    pub before: Option<BeforeEachTry>,
}

/// What a command made, and the copy it was tried on.
pub(super) struct Tried {
    pub on: PartDocument,
    pub made: Result<Done, Refusal>,
}

pub(super) struct Computing {
    jobs: Sender<Job>,
    done: Receiver<(u64, Tried)>,
}

impl Computing {
    /// Nothing when the system has no thread to give.
    pub fn begin(ctx: egui::Context) -> Option<Self> {
        let (jobs, to_do) = mpsc::channel::<Job>();
        let (told, done) = mpsc::channel();
        thread::Builder::new()
            .stack_size(ROOM_TO_COMPUTE)
            .spawn(move || {
                let mut pictures = Photographer::new();
                for job in to_do {
                    let rank = job.rank;
                    if told.send((rank, tried(job, &mut pictures))).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            })
            .ok()?;
        Some(Self { jobs, done })
    }

    pub fn takes(&self, job: Job) -> bool {
        self.jobs.send(job).is_ok()
    }

    pub fn done(&self) -> impl Iterator<Item = (u64, Tried)> + '_ {
        self.done.try_iter()
    }
}

/// A command that panics was working on a copy: the part shown is whole.
fn tried(job: Job, pictures: &mut Photographer) -> Tried {
    let Job {
        part,
        selected,
        command,
        wanted,
        before,
        ..
    } = job;
    if let Some(before) = before {
        before();
    }
    let called_off = move || wanted.strong_count() == 0;
    let carried_out = AssertUnwindSafe(|| {
        carry_out_on_the_screen(&part, &selected, command, pictures, called_off)
    });
    let made = catch_unwind(carried_out).unwrap_or(Err(Refusal::Crashed));
    Tried { on: part, made }
}
