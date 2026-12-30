//! The application as the server meets it, without its window: a part on a
//! screen, what is selected there, and a user who closes, stops or goes away at
//! a chosen moment. It does what the adapter of slice 3 is to do: the commands
//! it is given go through `carry_out_on_the_screen`, on the part it shows, and
//! every question and every answer goes through its text, one line of JSON.
//!
//! What a model knows of the part comes with each command, and nothing of it is
//! kept here. Of the one server it knows it keeps what the user took back, until
//! the session says no more that it holds it. The hold itself is on the part
//! shown. One the session says was laid on a screen before, and that is not on
//! the part shown, went with the part it was on: it is not laid again, and is
//! told to be lost.

#![allow(dead_code)]

pub mod by_hand;
pub mod either_place;
pub mod picked;
pub mod pictured;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use chrono::Utc;
use larissa_mcp::{
    Answer, Asked, Beside, Command, Done, Held, HoldLost, NoAnswer, NoPicture, PartOnScreen,
    PartTold, Pictures, Question, Refusal, Report, RunningApplication, Selected, Taken,
    carry_out_on_the_screen, with_what_changed,
};
use larissa_part::{Holder, Operation, PartDocument, Picture};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::a_model_at_work::{Disk, FOLDER, Journal, Model};
use pictured::{Noting, Orders};

/// The build both sides are of, unless a test says otherwise.
pub const VERSION: &str = "2.4.0";

/// The server beside the application, and one that may be beside it too.
pub const THE_MODEL: Holder = Holder(1);
pub const ANOTHER_MODEL: Holder = Holder(2);

pub struct Screen {
    pub path: PathBuf,
    pub part: PartDocument,
    pub mm_per_unit: Option<f64>,
}

/// What becomes of the next command given, instead of being done.
pub enum Next {
    Refused(Refusal),
    /// The user closed the part as it came: its file is what it was.
    NoLongerOpen,
    /// The same once the window had taken it, and what the session holds with
    /// it: it was computing.
    LeftOnceTaken,
    /// The application goes away without having done it.
    GoneBefore,
    /// It goes away with it done on the screen, and has not said so.
    GoneOnceDone,
    /// It is done on the screen, and nothing is said of it within the time a
    /// question is given; the application still runs.
    SilentOnceDone,
}

type Meanwhile = Box<dyn FnOnce(&mut Window) + Send>;

pub struct Window {
    pub is_running: bool,
    pub version: String,
    pub screen: Option<Screen>,
    pub selected: Selected,
    pub is_stopped: bool,
    /// Whether it answers in words of another build, which nobody here reads.
    pub is_unreadable: bool,
    /// What comes instead of an answer when it is asked what is open.
    pub says_nothing: Option<NoAnswer>,
    pub next: Option<Next>,
    /// The names of the commands it was given, whatever became of each.
    pub given: Vec<String>,
    /// What the user does just before the question that many questions from now
    /// on what is open.
    meanwhile: Option<(usize, Meanwhile)>,
    /// Whether this server spoke to it already: what the first question says of
    /// a stop is news to it, and later ones are not.
    knows_the_server: bool,
    /// What the user took back, until the session says no more that it holds it.
    taken_back: Option<Held>,
    /// Whether that went by « Arrêter »: the first command after it is refused,
    /// a look included.
    went_by_a_stop: bool,
    /// How long the longest question it was asked is, in bytes on the wire.
    pub longest_question: usize,
    /// What was asked of the one who draws, for the part on the screen.
    pub orders: Orders,
    journal: Journal,
}

/// A handle on it, for the server and for the test.
#[derive(Clone)]
pub struct AnApplication(Arc<Mutex<Window>>);

impl AnApplication {
    pub fn with_nothing_open() -> Self {
        Self(Arc::new(Mutex::new(Window {
            is_running: true,
            version: VERSION.to_string(),
            screen: None,
            selected: Selected::default(),
            is_stopped: false,
            is_unreadable: false,
            says_nothing: None,
            next: None,
            given: Vec::new(),
            meanwhile: None,
            knows_the_server: false,
            taken_back: None,
            went_by_a_stop: false,
            longest_question: 0,
            orders: Orders::default(),
            journal: Journal::default(),
        })))
    }

    pub fn window(&self) -> MutexGuard<'_, Window> {
        self.0.lock().expect("the window")
    }

    /// A server on that disk with this application running beside it.
    pub fn a_server_on(&self, disk: &Disk) -> Model {
        self.window().journal = disk.journal();
        let session = Model::session_on(disk)
            .with_pictures(Drawer("the server"))
            .with_application(self.clone(), VERSION);
        Model::served_by(session, disk.clone())
    }

    pub fn shows(&self, path: &Path, part: PartDocument) {
        let mut window = self.window();
        window.screen = Some(Screen {
            path: path.to_path_buf(),
            part,
            mm_per_unit: None,
        });
    }

    /// The part on the screen, as it is now.
    pub fn part(&self) -> PartDocument {
        let window = self.window();
        window.screen.as_ref().expect("a part").part.clone()
    }

    /// The user changes the part on the screen, by the way in every gesture
    /// takes.
    pub fn by_hand(&self, change: impl FnOnce(&mut PartDocument)) {
        let mut window = self.window();
        change(&mut window.screen.as_mut().expect("a part").part);
    }

    /// « Reprendre »: what the model holds is the user's again at once.
    pub fn takes_back(&self) {
        let window = &mut *self.window();
        let part = &mut window.screen.as_mut().expect("a part").part;
        let held = Held::of(part, THE_MODEL);
        assert!(held.is_some(), "nothing is held to take back");
        part.release(THE_MODEL);
        (window.taken_back, window.went_by_a_stop) = (held, false);
    }

    /// « Arrêter », which takes back what is held too.
    pub fn stops_the_model(&self) {
        let window = &mut *self.window();
        window.is_stopped = true;
        if let Some(screen) = &mut window.screen {
            let held = Held::of(&screen.part, THE_MODEL);
            screen.part.release(THE_MODEL);
            (window.taken_back, window.went_by_a_stop) = (held, true);
        }
    }

    /// The user opens the part of that file.
    pub fn opens(&self, path: &Path, disk: &Disk) {
        self.shows(path, PartDocument::load(disk, path).expect("it opens"));
    }

    /// The user closes the part, which is saved on the way out.
    pub fn closes_the_part(&self, disk: &Disk) {
        let screen = self.window().screen.take().expect("a part on the screen");
        let saved = screen.part.put_away(disk, &screen.path, Utc::now());
        saved.expect("the part is saved");
    }

    pub fn quits(&self, disk: &Disk) {
        self.closes_the_part(disk);
        let mut window = self.window();
        window.is_running = false;
        window.is_stopped = false;
        window.knows_the_server = false;
        window.taken_back = None;
    }

    /// Another one is started, which knows nothing of what was said to the one
    /// before it, and the user opens the part of that file.
    pub fn starts_again_on(&self, path: &Path, disk: &Disk) {
        self.window().is_running = true;
        self.opens(path, disk);
    }

    /// The user does by hand, on the screen alone, what that command would.
    pub fn is_worked_by_hand(&self, name: &str, arguments: Value) {
        let mut window = self.window();
        let screen = window.screen.as_mut().expect("a part on the screen");
        let mut hand = holding(&screen.part);
        hand.done(name, arguments);
        by_hand::what_was_done_in(&hand.in_the_file())(&mut screen.part);
    }

    /// `what` happens just before the server asks what is open for the
    /// `count`th time from now.
    pub fn before_question(&self, count: usize, what: impl FnOnce(&mut Window) + Send + 'static) {
        self.window().meanwhile = Some((count, Box::new(what)));
    }

    pub fn steps(&self) -> Vec<Operation> {
        let window = self.window();
        let screen = window.screen.as_ref().expect("a part on the screen");
        screen
            .part
            .history
            .in_effect()
            .map(|(_, operation)| operation.clone())
            .collect::<Vec<_>>()
    }

    pub fn given(&self) -> Vec<String> {
        self.window().given.clone()
    }
}

/// A model with that part open in a file of its own, on a disk of its own.
pub fn holding(part: &PartDocument) -> Model {
    let (disk, path) = (Disk::empty(), PathBuf::from(FOLDER).join("Held.lpart"));
    let saved = part.save(&disk, &path, Utc::now());
    saved.expect("the part is saved");
    let mut model = Model::on(disk);
    model.done("open_part", json!({"path": path}));
    model
}

/// The part `made` left in its file, open on the screen, and a server that was
/// told to open it.
pub fn on_the_screen(made: &Model) -> (Model, AnApplication) {
    let application = AnApplication::with_nothing_open();
    application.shows(made.path(), made.in_the_file());
    let mut model = application.a_server_on(&made.disk);
    model.done("open_part", json!({"path": made.path()}));
    (model, application)
}

/// The same with nothing on the screen of the application that runs.
pub fn in_a_file(made: &Model) -> (Model, AnApplication) {
    let application = AnApplication::with_nothing_open();
    let mut model = application.a_server_on(&made.disk);
    model.done("open_part", json!({"path": made.path()}));
    (model, application)
}

/// The sentence a model reads of a command that has to be refused.
pub fn sentence(model: &mut Model, name: &str, arguments: Value) -> String {
    match model.ask(name, arguments.clone()) {
        Err(refusal) => refusal.to_string(),
        Ok(report) => panic!("{name} {arguments} was carried out: {report:?}"),
    }
}

/// Holds a sentence to those words, whatever stands between them.
pub fn says(said: &str, words: &[&str]) {
    for word in words {
        assert!(said.contains(word), "{word:?} is not said: {said}");
    }
}

/// Where the report says the command was done, as the model reads it.
pub fn done_where(report: &Report) -> Value {
    serde_json::to_value(report).expect("a report is written")["done"].clone()
}

pub fn over_the_wire<T: Serialize + DeserializeOwned>(said: &T) -> T {
    let line = serde_json::to_string(said).expect("it is written");
    assert!(!line.contains('\n'), "a message takes one line: {line}");
    serde_json::from_str(&line).unwrap_or_else(|error| panic!("{error}: {line}"))
}

impl RunningApplication for AnApplication {
    fn ask(
        &mut self,
        question: &Question,
        called_off: &dyn Fn() -> bool,
    ) -> Result<Answer, NoAnswer> {
        let mut window = self.window();
        let written = serde_json::to_value(question).expect("a question is written");
        let length = written.to_string().len();
        window.longest_question = window.longest_question.max(length);
        if let Some(name) = written["do"]["command"]["name"].as_str() {
            window.given.push(name.to_string());
        }
        let answer = window.answer(over_the_wire(question), called_off())?;
        Ok(over_the_wire(&answer))
    }
}

impl Window {
    fn answer(&mut self, question: Question, called_off: bool) -> Result<Answer, NoAnswer> {
        match question {
            Question::Open { stopped, .. } => self.what_is_open(stopped),
            Question::Do {
                path,
                command,
                held,
                laid,
                told,
            } => {
                if !self.is_running {
                    return Err(NoAnswer::NotRunning);
                }
                if !self.screen.as_ref().is_some_and(|open| open.path == path) {
                    return Ok(Answer::NotOpen { laid: false });
                }
                if matches!(self.next, Some(Next::NoLongerOpen)) {
                    (self.next, self.screen) = (None, None);
                    return Ok(Answer::NotOpen { laid: false });
                }
                if let Err(lost) = self.holds_what_the_session_says((held, laid), told.as_ref()) {
                    return Ok(self.refused(lost));
                }
                let given = (command, told);
                match self.next.take() {
                    Some(Next::Refused(refusal)) => Ok(self.refused(refusal)),
                    Some(Next::LeftOnceTaken) => {
                        self.screen = None;
                        Ok(Answer::NotOpen { laid: true })
                    }
                    Some(Next::GoneBefore) => {
                        self.is_running = false;
                        Err(NoAnswer::Gone)
                    }
                    Some(Next::GoneOnceDone) => {
                        self.is_running = false;
                        self.carry_out(given, called_off);
                        Err(NoAnswer::Gone)
                    }
                    Some(Next::SilentOnceDone) => {
                        self.carry_out(given, called_off);
                        Err(NoAnswer::Silent)
                    }
                    Some(Next::NoLongerOpen) | None => Ok(self.carry_out(given, called_off)),
                }
            }
            Question::CallOff => panic!("the adapter says it, not the session"),
        }
    }

    fn what_is_open(&mut self, stopped: bool) -> Result<Answer, NoAnswer> {
        self.journal.lock().expect("the journal").push("asked");
        match self.meanwhile.take() {
            Some((1, what)) => what(self),
            Some((count, what)) => self.meanwhile = Some((count - 1, what)),
            None => {}
        }
        if !self.is_running {
            return Err(NoAnswer::NotRunning);
        }
        if let Some(instead) = self.says_nothing {
            return Err(instead);
        }
        if !std::mem::replace(&mut self.knows_the_server, true) {
            self.is_stopped |= stopped;
        }
        if self.is_unreadable {
            return Err(NoAnswer::Unreadable);
        }
        let part = self.screen.as_ref().map(|open| PartOnScreen {
            path: open.path.clone(),
            name: open.part.name().to_string(),
            reference: open.part.is_reference(),
            mm_per_unit: open.mm_per_unit,
        });
        Ok(Answer::Open {
            version: self.version.clone(),
            part,
            stopped: self.is_stopped,
        })
    }

    /// What a session took in the file is held here too, unless it was on a
    /// screen since.
    fn holds_what_the_session_says(
        &mut self,
        (held, laid): (Option<Held>, bool),
        told: Option<&PartTold>,
    ) -> Result<(), Refusal> {
        if held.is_none() || !laid {
            self.taken_back = None;
        }
        let part = &mut self.screen.as_mut().expect("the part is there").part;
        if let Some(taken) = self.taken_back.as_ref().filter(|_| self.went_by_a_stop) {
            return Err(with_what_changed(taken.taken_back(part), told, part));
        }
        let is_news = self.taken_back.is_none() && Held::of(part, THE_MODEL).is_none();
        if let Some(held) = held.filter(|_| is_news) {
            if laid {
                return Err(with_what_changed(HoldLost::PartClosed.into(), told, part));
            }
            held.laid_on(part, THE_MODEL).expect("nobody else holds it");
        }
        Ok(())
    }

    fn refused(&self, refusal: Refusal) -> Answer {
        let part = &self.screen.as_ref().expect("the part is there").part;
        Answer::refused(refusal, part, THE_MODEL)
    }

    fn carry_out(
        &mut self,
        (command, told): (Command, Option<PartTold>),
        called_off: bool,
    ) -> Answer {
        let screen = self.screen.as_mut().expect("the part is there");
        let mut drawer = Noting {
            drawer: Drawer("the application"),
            orders: self.orders.clone(),
        };
        let beside = Beside {
            selected: &self.selected,
            by: THE_MODEL,
            told: told.as_ref(),
            taken_back: self.taken_back.as_ref(),
        };
        let done =
            carry_out_on_the_screen(&screen.part, &beside, command, &mut drawer, move || {
                called_off
            });
        match done {
            Ok(Done {
                report,
                part,
                file,
                held,
                told,
            }) => {
                if let Some(mut part) = part {
                    part.take_holds_of(&screen.part);
                    screen.part = part;
                }
                // Not let go of in between: it is one hold, and one task.
                match &held {
                    Some(held) => {
                        let laid = held.laid_on(&mut screen.part, THE_MODEL);
                        laid.expect("what it says it holds can be held");
                    }
                    None => screen.part.release(THE_MODEL),
                }
                Answer::Done {
                    report,
                    file,
                    held,
                    told,
                }
            }
            Err(refusal) => self.refused(refusal),
        }
    }
}

/// What stands beside a part nothing was said of yet: that selection alone.
pub fn with_only(selected: &Selected) -> Beside<'_> {
    Beside {
        selected,
        by: THE_MODEL,
        told: None,
        taken_back: None,
    }
}

/// Draws a part as bytes that say who drew it and how many steps it is of.
pub struct Drawer(pub &'static str);

impl Drawer {
    pub fn drawn(&self, part: &PartDocument) -> Vec<u8> {
        format!("{} at {}", self.0, part.history.in_effect().count()).into_bytes()
    }
}

impl Pictures for Drawer {
    fn take(&mut self, asked: &Asked<'_>) -> Result<Vec<Taken>, NoPicture> {
        let names: Vec<String> = asked.names.iter().map(|named| named.name.clone()).collect();
        let drawn = asked.views.iter().map(|view| Taken {
            view: *view,
            png: self.drawn(asked.part),
            written: names.clone(),
            hidden: Vec::new(),
            left_off: Vec::new(),
            not_drawn: Vec::new(),
        });
        Ok(drawn.collect())
    }

    fn thumbnail(&mut self, _: &PartDocument) -> Option<Picture> {
        Picture::new(1, 1, vec![9, 9, 9, 255])
    }
}
