//! A model's side of a session, with the disk in memory: it gives commands by
//! name and arguments, as the protocol does, and reads back what the model
//! would read, then what the file holds.
//!
//! A command refused is held to the promise of the crate: the part in memory,
//! what can be redone and the bytes of the file are what they were.

#![allow(dead_code)]

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use glam::DVec2;
use larissa_mcp::{Command, Refusal, Report, Session};
use larissa_part::{
    Entry, FileError, Files, Folders, Holder, InMemoryFiles, Operation, PartDocument, PointRef,
};
use serde_json::{Value, json};

pub const FOLDER: &str = "/parts";

/// What happened, in order: `read` and `written`, of any file, and `asked`, an
/// application being asked what is open.
pub type Journal = Arc<Mutex<Vec<&'static str>>>;

struct Inner {
    journal: Journal,
    files: InMemoryFiles,
    refusing_writes: Cell<bool>,
    writes: Cell<usize>,
    once_read: RefCell<Option<(PathBuf, Vec<u8>)>>,
    each_read: RefCell<Option<(PathBuf, [Vec<u8>; 2])>>,
    links: RefCell<Vec<(PathBuf, PathBuf)>>,
}

/// One disk, shared by every model at work on it, and by the test.
#[derive(Clone)]
pub struct Disk(Rc<Inner>);

impl Disk {
    pub fn empty() -> Self {
        Self(Rc::new(Inner {
            journal: Journal::default(),
            files: InMemoryFiles::default(),
            refusing_writes: Cell::new(false),
            writes: Cell::new(0),
            once_read: RefCell::default(),
            each_read: RefCell::default(),
            links: RefCell::default(),
        }))
    }

    /// `link` leads to the file at `path` from now on, as another spelling of
    /// it, a relative path or a link would.
    pub fn link(&self, link: &str, path: &Path) {
        let named = (PathBuf::from(link), path.to_path_buf());
        self.0.links.borrow_mut().push(named);
    }

    fn led_to(&self, path: &Path) -> PathBuf {
        let links = self.0.links.borrow();
        let found = links.iter().find(|(link, _)| link == path);
        found.map_or(path, |(_, to)| to).to_path_buf()
    }

    pub fn refuse_writes(&self, refusing: bool) {
        self.0.refusing_writes.set(refusing);
    }

    /// How many times a file was written, whichever it was.
    pub fn writes(&self) -> usize {
        self.0.writes.get()
    }

    pub fn journal(&self) -> Journal {
        self.0.journal.clone()
    }

    fn note(&self, what: &'static str) {
        let mut journal = self.0.journal.lock().expect("the journal");
        journal.push(what);
    }

    /// The next read of `path` finds what is there, and something else writes
    /// `bytes` over it right after: a file changed while a command computes.
    pub fn change_once_read(&self, path: &Path, bytes: Vec<u8>) {
        self.0.once_read.replace(Some((path.to_path_buf(), bytes)));
    }

    /// The same after every read of `path`, something else writing the one then
    /// the other of `bytes`, until `is_left_alone`.
    pub fn change_at_each_read(&self, path: &Path, bytes: [Vec<u8>; 2]) {
        self.0.each_read.replace(Some((path.to_path_buf(), bytes)));
    }

    pub fn is_left_alone(&self) {
        self.0.each_read.replace(None);
    }
}

impl Files for Disk {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        self.note("read");
        let led_to = self.led_to(path);
        let path = led_to.as_path();
        let found = self.0.files.read(path)?;
        let waiting = self.0.once_read.take();
        match waiting {
            Some((changed, bytes)) if changed == path => self.0.files.write(path, &bytes)?,
            other => drop(self.0.once_read.replace(other)),
        }
        if let Some((changed, [next, after])) = &mut *self.0.each_read.borrow_mut()
            && changed == path
        {
            self.0.files.write(path, next)?;
            std::mem::swap(next, after);
        }
        Ok(found)
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        match self.0.refusing_writes.get() {
            true => Err(FileError::Refused(path.to_path_buf())),
            false => {
                self.note("written");
                self.0.writes.set(self.0.writes.get() + 1);
                self.0.files.write(&self.led_to(path), bytes)
            }
        }
    }

    fn exists(&self, path: &Path) -> bool {
        self.0.files.exists(&self.led_to(path))
    }

    fn is_same_file(&self, one: &Path, other: &Path) -> bool {
        self.led_to(one) == self.led_to(other)
    }
}

impl Folders for Disk {
    fn entries(&self, folder: &Path) -> Result<Vec<Entry>, FileError> {
        self.0.files.entries(folder)
    }

    fn create(&self, folder: &Path) -> Result<(), FileError> {
        self.0.files.create(folder)
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<(), FileError> {
        self.0.files.rename(from, to)
    }

    fn discard(&self, path: &Path) -> Result<(), FileError> {
        self.0.files.discard(path)
    }
}

fn long_ago() -> DateTime<Utc> {
    DateTime::from_timestamp(1_700_000_000, 0).expect("a date that exists")
}

/// What a part is, in memory and in its file, to tell it from what it was;
/// what can be redone is of the model's.
#[derive(Debug, PartialEq)]
pub struct Standing {
    pub operations: Vec<Operation>,
    pub in_effect: usize,
    pub can_redo: bool,
    pub bytes: Vec<u8>,
}

pub struct Model {
    session: Session<Disk>,
    pub disk: Disk,
    path: Option<PathBuf>,
    /// What `open_part` takes to open the part again.
    opened: Option<Value>,
    /// Whether the session is one of `session_on` alone, which another can take
    /// the place of.
    is_plain: bool,
}

impl Model {
    /// A session with nothing open, on an empty disk.
    pub fn new() -> Self {
        Self::on(Disk::empty())
    }

    pub fn on(disk: Disk) -> Self {
        Self {
            is_plain: true,
            ..Self::served_by(Self::session_on(&disk), disk)
        }
    }

    /// A session at work on that disk, for a test that gives it more.
    pub fn session_on(disk: &Disk) -> Session<Disk> {
        Session::new(disk.clone(), long_ago, Some(PathBuf::from(FOLDER)))
    }

    pub fn served_by(session: Session<Disk>, disk: Disk) -> Self {
        Self {
            session,
            disk,
            path: None,
            opened: None,
            is_plain: false,
        }
    }

    /// A part called Bracket, open.
    pub fn with_a_part() -> Self {
        let mut model = Self::new();
        model.done("create_part", json!({"name": "Bracket"}));
        model
    }

    /// A part with one sketch on the xy plane, which is sketch 1.
    pub fn with_a_sketch() -> Self {
        let mut model = Self::with_a_part();
        model.done("start_sketch", json!({"plane": "xy"}));
        model
    }

    /// Another model, at work on the same disk with nothing open yet.
    pub fn beside(&self) -> Self {
        Self::on(self.disk.clone())
    }

    pub fn ask(&mut self, name: &str, arguments: Value) -> Result<Report, Refusal> {
        let command = Command::read(name, arguments.clone())?;
        let report = self.session.carry_out(command)?;
        let opens = ["create_part", "open_part", "make_import_editable"].contains(&name);
        if let Some(path) = report
            .answer
            .as_ref()
            .filter(|_| opens)
            .and_then(|answer| answer["path"].as_str())
        {
            self.path = Some(PathBuf::from(path));
            self.opened = Some(match name {
                "open_part" => arguments,
                _ => json!({ "path": path }),
            });
        }
        Ok(report)
    }

    /// The same part as its file holds it now, in a file of its own that is
    /// open for another model: what is tried there leaves this one alone.
    pub fn copy(&self) -> Self {
        let path = PathBuf::from(FOLDER).join("Copy.lpart");
        let disk = Disk::empty();
        disk.write(&path, &self.disk_bytes())
            .expect("the copy is laid");
        let mut other = Self::on(disk);
        other.done("open_part", json!({"path": path}));
        other
    }

    /// The report of a command that is carried out.
    pub fn done(&mut self, name: &str, arguments: Value) -> Report {
        self.ask(name, arguments)
            .unwrap_or_else(|refusal| panic!("{name} was refused: {refusal}"))
    }

    /// The sentence of a command that is refused, after checking that it left
    /// the part, what can be redone and the file as they were.
    pub fn refused(&mut self, name: &str, arguments: Value) -> String {
        let before = self.standing();
        let refusal = match self.ask(name, arguments.clone()) {
            Err(refusal) => refusal,
            Ok(report) => panic!("{name} {arguments} was carried out: {report:?}"),
        };
        assert_eq!(
            before,
            self.standing(),
            "{name} was refused with {refusal:?}, and left something changed"
        );
        let said = refusal.to_string();
        assert!(
            !said.starts_with("there is no command named") || name == "fly_to_the_moon",
            "{name} is not a command yet: {said}"
        );
        self.goes_on_as_another();
        said
    }

    /// A model refused three times in a row is blocked (#1371): what is held
    /// here of each refusal alone goes on in another session on the same file.
    fn goes_on_as_another(&mut self) {
        if !self.is_plain {
            return;
        }
        self.session = Self::session_on(&self.disk);
        if let Some(arguments) = self.opened.clone() {
            self.done("open_part", arguments);
        }
    }

    pub fn path(&self) -> &Path {
        self.path.as_deref().expect("a part was opened or created")
    }

    pub fn disk_bytes(&self) -> Vec<u8> {
        self.disk.read(self.path()).expect("the file is there")
    }

    pub fn standing(&self) -> Option<Standing> {
        let history = &self.session.document()?.history;
        Some(Standing {
            operations: history.operations().to_vec(),
            in_effect: history.in_effect().count(),
            can_redo: a_model_can_redo(self.session.document()?),
            bytes: self.disk_bytes(),
        })
    }

    /// The part as its file holds it, read again.
    pub fn in_the_file(&self) -> PartDocument {
        PartDocument::load(&self.disk, self.path()).expect("the file opens")
    }

    /// The operations in effect in the file.
    pub fn steps_in_the_file(&self) -> Vec<Operation> {
        self.in_the_file()
            .history
            .in_effect()
            .map(|(_, operation)| operation.clone())
            .collect::<Vec<_>>()
    }
}

fn a_model_can_redo(part: &PartDocument) -> bool {
    let copy = part.copy_to_work_on_as(Holder(1));
    copy.history.can_redo()
}

pub fn line(from: (f64, f64), to: (f64, f64)) -> Value {
    json!({
        "sketch": 1,
        "from": {"x": from.0, "y": from.1},
        "to": {"x": to.0, "y": to.1},
    })
}

pub fn at(x: f64, y: f64) -> Value {
    json!({"x": x, "y": y})
}

impl Model {
    /// What `describe_sketch` answers for that sketch.
    pub fn describe(&mut self, sketch: u32) -> Value {
        self.done("describe_sketch", json!({"sketch": sketch}))
            .answer
            .expect("describe_sketch answers with the sketch")
    }

    /// The last step in effect in the file.
    pub fn last_step(&self) -> Operation {
        self.steps_in_the_file()
            .pop()
            .expect("the file holds a step")
    }

    /// What the last step lays, one operation at a time: a step folded from
    /// several is read as the several.
    pub fn last_step_parts(&self) -> Vec<Operation> {
        match self.last_step() {
            Operation::Gesture(parts) => parts,
            alone => vec![alone],
        }
    }
}

/// What the description of a sketch holds under a kind (`points`, `lines`,
/// `circles`, `arcs`, `ellipses`), the entry of that name.
pub fn entry<'a>(sketch: &'a Value, kind: &str, name: &str) -> &'a Value {
    sketch[kind]
        .as_array()
        .unwrap_or_else(|| panic!("the description has no list of {kind}: {sketch}"))
        .iter()
        .find(|entry| entry["name"] == name)
        .unwrap_or_else(|| panic!("no {name} among the {kind} of {sketch}"))
}

/// Where a point of the description stands, in millimetres.
pub fn place_of(sketch: &Value, point: &str) -> DVec2 {
    let entry = entry(sketch, "points", point);
    DVec2::new(
        entry["x"].as_f64().expect("a point has an x"),
        entry["y"].as_f64().expect("a point has a y"),
    )
}

/// The two places a line of the description runs between.
pub fn ends_of(sketch: &Value, line: &str) -> [DVec2; 2] {
    let entry = entry(sketch, "lines", line);
    ["from", "to"].map(|end| {
        place_of(
            sketch,
            entry[end].as_str().expect("a line names its two ends"),
        )
    })
}

pub fn is_near(one: f64, other: f64) -> bool {
    (one - other).abs() < 1e-6
}

pub fn same_place(one: DVec2, other: DVec2) -> bool {
    one.distance(other) < 1e-6
}

/// The place of a point an operation lays new, in the open.
pub fn laid_at(point: &PointRef) -> DVec2 {
    match point {
        PointRef::New(place) => *place,
        other => panic!("the point is not laid new in the open: {other:?}"),
    }
}

/// The notes of a report, each as the model reads it.
pub fn notes_of(report: &Report) -> Vec<Value> {
    serde_json::to_value(&report.notes)
        .expect("notes are written")
        .as_array()
        .expect("a list of notes")
        .clone()
}

pub fn texts(list: &Value) -> Vec<&str> {
    list.as_array()
        .unwrap_or_else(|| panic!("not a list: {list}"))
        .iter()
        .map(|item| item.as_str().expect("a name"))
        .collect()
}

pub mod a_drawing;
pub mod copies;
pub mod corners;
pub mod imports;
pub mod matter;
pub mod read_text;
pub mod rich_part;
pub mod sections;
pub mod steps;
pub mod variables;
