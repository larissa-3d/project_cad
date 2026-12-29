//! A model at work beside the driver's application: a real session of the
//! server on the real disk, over the real socket, on a thread of its own, as
//! the process has it. The test's thread draws the frames until it answers, and
//! never waits without a limit.
//!
//! What it asks of the application, slice 3 of #1369:
//!
//! ```text
//! impl CaoApp {
//!     /// Heard at that address by the models from now on; `ctx` is woken when
//!     /// one speaks. Taken by another application, it is reached by none, and
//!     /// says nothing of it. Never called, nothing listens: that is the driver's.
//!     pub fn be_reached_at(&mut self, at: &Address, ctx: &egui::Context);
//!     /// How long a command waits for the user's hand: 20 seconds, on the
//!     /// clock and not in frames, unless this is called.
//!     pub fn wait_for_the_hand_at_most(&mut self, at_most: Duration);
//!     /// How long a command waits for the window itself, which a dialog of the
//!     /// system's holds with no frame drawn: 20 seconds unless this is called.
//!     /// Past it the answer is `Busy::InADialog`, from another thread than the
//!     /// window's, and the command never lands. A command that computes while
//!     /// frames are drawn does not wait for the window.
//!     pub fn wait_for_the_window_at_most(&mut self, at_most: Duration);
//!     /// `test-support`: called on the thread that computes a command, before
//!     /// each time it is tried on a copy of the part.
//!     pub fn before_each_try(&mut self, called: impl Fn() + Send + Sync + 'static);
//! }
//! ```
//!
//! While a command computes or waits, no frame is asked for: the driver's `run`
//! would never end. The thread that computes wakes the window. A window held by
//! a dialog is one whose frames the test does not draw.

#![allow(dead_code)]

pub mod held;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

use egui_kittest::kittest::{NodeT as _, Queryable as _};
use glam::{DVec2, DVec3};
use larissa_app::adapters::files::DiskFiles;
use larissa_app::adapters::local_socket::TheApplication;
use larissa_app::app::this_version;
use larissa_mcp::{Command, Session};
use larissa_part::{Operation, PartDocument};
use serde_json::{Value, json};

use crate::driver::{self, App};
use crate::meeting::Meeting;

/// Past this something hangs, however slow the machine.
const WITHIN: Duration = Duration::from_secs(60);

/// What a model reads: the report, or the sentence of the refusal.
type Read = Result<Value, String>;

pub struct AModel {
    to_do: Sender<ToDo>,
}

struct ToDo {
    command: Command,
    answer: Sender<Read>,
    is_called_off: Arc<AtomicBool>,
}

/// A command given and not answered yet.
pub struct Given {
    name: String,
    answer: Receiver<Read>,
    is_called_off: Arc<AtomicBool>,
}

/// The application of `app` reached at that address, as `main` does it.
pub fn reached(mut app: App, at: &Meeting) -> App {
    let ctx = app.ctx.clone();
    app.state_mut().be_reached_at(&at.address(), &ctx);
    app
}

impl AModel {
    /// Dropped, its process is gone and its socket with it.
    pub fn beside(at: &Meeting) -> Self {
        let way = TheApplication::at(&at.address());
        let folder = at.folder().join("parts");
        let (to_do, given) = mpsc::channel::<ToDo>();
        thread::spawn(move || {
            let mut session = Session::new(DiskFiles, chrono::Utc::now, Some(folder))
                .with_application(way, this_version());
            for ToDo {
                command,
                answer,
                is_called_off,
            } in given
            {
                let called_off = move || is_called_off.load(Ordering::SeqCst);
                let read = session
                    .carry_out_unless(called_off, command)
                    .map(|report| serde_json::to_value(report).expect("a report is written"))
                    .map_err(|refusal| refusal.to_string());
                let _ = answer.send(read);
            }
        });
        Self { to_do }
    }

    /// The same, working on the part of the screen.
    pub fn at_work_on_the_screen(app: &mut App, at: &Meeting) -> Self {
        let model = Self::beside(at);
        model.done(app, "open_part", json!({}));
        model
    }

    /// Gives the command and does not wait.
    pub fn gives(&self, name: &str, arguments: Value) -> Given {
        let command = Command::read(name, arguments)
            .unwrap_or_else(|refusal| panic!("{name} is not read: {refusal}"));
        let (sender, answer) = mpsc::channel();
        let is_called_off = Arc::new(AtomicBool::new(false));
        self.to_do
            .send(ToDo {
                command,
                answer: sender,
                is_called_off: is_called_off.clone(),
            })
            .expect("the model is still there");
        Given {
            name: name.to_string(),
            answer,
            is_called_off,
        }
    }

    pub fn asks(&self, app: &mut App, name: &str, arguments: Value) -> Read {
        answered(app, self.gives(name, arguments))
    }

    pub fn done(&self, app: &mut App, name: &str, arguments: Value) -> Value {
        self.asks(app, name, arguments)
            .unwrap_or_else(|said| panic!("{name} was refused: {said}"))
    }

    pub fn refused(&self, app: &mut App, name: &str, arguments: Value) -> String {
        match self.asks(app, name, arguments) {
            Err(said) => said,
            Ok(report) => panic!("{name} was carried out: {report}"),
        }
    }
}

impl Given {
    pub fn is_answered(&self) -> Option<Read> {
        match self.answer.try_recv() {
            Ok(read) => Some(read),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => panic!("{}: the session is gone", self.name),
        }
    }

    /// The client of the model cancels it.
    pub fn call_off(&self) {
        self.is_called_off.store(true, Ordering::SeqCst);
    }

    /// The answer that comes while the window draws nothing, held by a dialog.
    pub fn answered_with_no_frame(&self) -> Read {
        let answered = self.answer.recv_timeout(WITHIN);
        answered.unwrap_or_else(|_| panic!("{} waits for the window", self.name))
    }
}

/// One frame, and a moment left to the other threads.
pub fn a_frame(app: &mut App) {
    app.step();
    thread::sleep(Duration::from_millis(2));
}

/// Frame after frame until there is something; the driver's canvas is held
/// again, whatever the chrome became.
pub fn frames_until<T>(
    app: &mut App,
    what: &str,
    mut found: impl FnMut(&mut App) -> Option<T>,
) -> T {
    let deadline = Instant::now() + WITHIN;
    loop {
        if let Some(found) = found(app) {
            app.run();
            driver::hold_the_canvas(app);
            return found;
        }
        assert!(
            Instant::now() < deadline,
            "nothing for {WITHIN:?}, waiting for {what}, showing {:?}",
            driver::on_screen(app)
        );
        a_frame(app);
    }
}

/// The frames go on until it is answered.
pub fn answered(app: &mut App, given: Given) -> Read {
    let what = format!("the answer to {}", given.name);
    frames_until(app, &what, |_| given.is_answered())
}

pub fn frames_for(app: &mut App, time: Duration) {
    let until = Instant::now() + time;
    while Instant::now() < until {
        a_frame(app);
    }
}

/// Frames enough for a command to be heard, carried out and answered several
/// times over: it is not, since it waits.
pub fn still_waits(app: &mut App, given: &Given) {
    let until = Instant::now() + Duration::from_millis(400);
    while Instant::now() < until {
        a_frame(app);
        if let Some(read) = given.is_answered() {
            panic!("{} did not wait: {read:?}", given.name);
        }
    }
}

/// Holds the thread that computes a command, before each time it is tried,
/// until the test lets it go.
#[derive(Clone, Default)]
pub struct Gate(Arc<(Mutex<Tries>, Condvar)>);

#[derive(Default)]
struct Tries {
    begun_on: Vec<ThreadId>,
    let_go: usize,
    let_go_alone: BTreeSet<usize>,
}

impl Gate {
    pub fn on(app: &mut App) -> Self {
        let gate = Self::default();
        let held = gate.clone();
        app.state_mut().before_each_try(move || held.hold());
        gate
    }

    fn hold(&self) {
        let (tries, told) = &*self.0;
        let mut tries = tries.lock().expect("no test panicked holding it");
        tries.begun_on.push(thread::current().id());
        let rank = tries.begun_on.len();
        let held = told.wait_timeout_while(tries, WITHIN, |tries| {
            tries.let_go < rank && !tries.let_go_alone.contains(&rank)
        });
        drop(held);
    }

    pub fn begun_on(&self) -> Vec<ThreadId> {
        let tries = self.0.0.lock().expect("no test panicked holding it");
        tries.begun_on.clone()
    }

    /// The frames go on until the command is tried for the `rank`th time.
    pub fn wait_for_try(&self, app: &mut App, rank: usize) {
        frames_until(app, "the command to be tried", |_| {
            (self.begun_on().len() >= rank).then_some(())
        });
    }

    /// Lets go the first `count` tries, held or to come.
    pub fn let_go(&self, count: usize) {
        self.0.0.lock().expect("no test panicked holding it").let_go = count;
        self.0.1.notify_all();
    }

    /// Lets go the `rank`th try, those before it still held.
    pub fn let_go_alone(&self, rank: usize) {
        let mut tries = self.0.0.lock().expect("no test panicked holding it");
        tries.let_go_alone.insert(rank);
        drop(tries);
        self.0.1.notify_all();
    }

    pub fn let_go_of_all(&self) {
        self.let_go(usize::MAX);
    }
}

/// How big the block of `a_block_open` is, from the origin.
pub const BLOCK: DVec3 = DVec3::new(100.0, 60.0, 40.0);

/// The middle of its top, which the view looks down on.
pub const ON_THE_TOP: DVec3 = DVec3::new(50.0, 30.0, 40.0);

/// The middles of two edges of its top, both in sight: over the front, and over
/// the right side.
pub const OVER_THE_FRONT: DVec3 = DVec3::new(50.0, 0.0, 40.0);
pub const OVER_THE_RIGHT: DVec3 = DVec3::new(100.0, 30.0, 40.0);

/// A window tall enough for no line of the history to be scrolled out.
const TALL: egui::Vec2 = egui::vec2(1280.0, 1600.0);

fn at(text: &str) -> chrono::DateTime<chrono::Utc> {
    text.parse().expect("a date")
}

pub fn the_block() -> PartDocument {
    driver::step_files::a_block_from(DVec2::ZERO, DVec2::new(BLOCK.x, BLOCK.y), BLOCK.z)
}

/// The application on « Bloc », opened from its file with its history unfolded,
/// and « Autre », an empty part, among the recent parts.
pub fn a_block_open(test: &str) -> App {
    open_on(test, the_block())
}

/// The same on that part, named « Bloc » too.
pub fn open_on(test: &str, part: PartDocument) -> App {
    let another = PartDocument::new("Autre", at("2026-12-29T08:00:00Z"));
    let recent = |part: PartDocument| driver::RecentPart {
        lies_at: PathBuf::from(format!("{}.lpart", part.name())),
        part,
        opened_at: at("2026-12-29T10:00:00Z"),
    };
    let parts = vec![recent(part), recent(another)];
    let mut app = driver::open_on_remembering_parts(test, TALL, parts);
    driver::open_the_recent_part(&mut app, "Bloc");
    driver::open_the_history(&mut app);
    app
}

/// The part of that name as its file holds it now, what is undone put aside.
pub fn in_the_file(test: &str, named: &str) -> PartDocument {
    let path = driver::the_part_s_file(test, named);
    PartDocument::load(&DiskFiles, &path)
        .unwrap_or_else(|error| panic!("the part at {path:?} does not open: {error:?}"))
}

/// What stands in the file, in order: what each step is, and whether a model
/// made it.
pub fn what_stands(test: &str, named: &str) -> Vec<(&'static str, bool)> {
    let part = in_the_file(test, named);
    let steps = part.history.applied_operations().iter().enumerate();
    steps
        .map(|(position, step)| (called(step), part.history.is_by_a_model(position)))
        .collect()
}

fn called(step: &Operation) -> &'static str {
    match step {
        Operation::CreateSketch { .. } => "sketch",
        Operation::AddRectangle { .. } => "rectangle",
        Operation::AddSegment { .. } => "line",
        Operation::Extrude { .. } => "extrusion",
        Operation::Blend { .. } => "blend",
        Operation::EraseMany { .. } => "erased",
        Operation::Gesture(steps) => steps.first().map_or("nothing", called),
        _ => "something else",
    }
}

/// The three steps of the block, then those.
pub fn the_block_then(steps: &[(&'static str, bool)]) -> Vec<(&'static str, bool)> {
    let block = [
        ("sketch", false),
        ("rectangle", false),
        ("extrusion", false),
    ];
    block.iter().chain(steps).copied().collect()
}

/// The user lays an empty sketch on the top of the block: one step.
pub fn a_sketch_by_hand(app: &mut App) {
    open_a_sketch_on_the_top(app);
    driver::finish_the_sketch(app);
}

pub fn open_a_sketch_on_the_top(app: &mut App) {
    driver::bring_into_the_ribbon(app, "Nouvelle esquisse");
    driver::click(app, "Nouvelle esquisse");
    driver::click_at_world_point(app, ON_THE_TOP);
    assert!(
        driver::a_sketch_is_open(app),
        "the fixture lays a sketch on the top of the block, showing {:?}",
        driver::on_screen(app)
    );
}

/// A sketch of the model's on a plane no other test step uses: one step, that
/// any part takes at any moment.
pub fn a_sketch_of_the_model_s() -> Value {
    json!({"plane": "xz"})
}

/// Each line of the history, and whether « modèle » is read on it.
pub fn lines_and_their_mark(app: &App) -> Vec<(String, bool)> {
    let texts: Vec<(egui::Rect, String)> = app
        .get_all_by(|_| true)
        .filter_map(|node| {
            let read = node.accesskit_node();
            let text = read.label().or_else(|| read.value())?;
            Some((node.rect(), text))
        })
        .collect();
    driver::steps(app)
        .into_iter()
        .map(|line| {
            let row = driver::the_row(app, &line).expect("a line").rect();
            let is_marked = texts.iter().any(|(at, text)| {
                *text != line && row.contains(at.center()) && text.contains("modèle")
            });
            (line, is_marked)
        })
        .collect()
}
