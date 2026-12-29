//! A model's side of a session, with the disk in memory: it gives commands by
//! name and arguments, as the protocol does, and reads back what the model
//! would read, then what the file holds.
//!
//! A command refused is held to the promise of the crate: the part in memory,
//! what can be redone and the bytes of the file are what they were.

#![allow(dead_code)]

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use chrono::{DateTime, Utc};
use larissa_mcp::{Command, Refusal, Report, Session};
use larissa_part::{FileError, Files, InMemoryFiles, Operation, PartDocument};
use serde_json::{Value, json};

pub const FOLDER: &str = "/parts";

struct Inner {
    files: InMemoryFiles,
    refusing_writes: Cell<bool>,
}

/// One disk, shared by every model at work on it, and by the test.
#[derive(Clone)]
pub struct Disk(Rc<Inner>);

impl Disk {
    pub fn empty() -> Self {
        Self(Rc::new(Inner {
            files: InMemoryFiles::default(),
            refusing_writes: Cell::new(false),
        }))
    }

    pub fn refuse_writes(&self, refusing: bool) {
        self.0.refusing_writes.set(refusing);
    }
}

impl Files for Disk {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        self.0.files.read(path)
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        match self.0.refusing_writes.get() {
            true => Err(FileError::Refused(path.to_path_buf())),
            false => self.0.files.write(path, bytes),
        }
    }

    fn exists(&self, path: &Path) -> bool {
        self.0.files.exists(path)
    }
}

fn long_ago() -> DateTime<Utc> {
    DateTime::from_timestamp(1_700_000_000, 0).expect("a date that exists")
}

/// What a part is, in memory and in its file, to tell it from what it was.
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
}

impl Model {
    /// A session with nothing open, on an empty disk.
    pub fn new() -> Self {
        Self::on(Disk::empty())
    }

    pub fn on(disk: Disk) -> Self {
        Self {
            session: Session::new(disk.clone(), long_ago, Some(PathBuf::from(FOLDER))),
            disk,
            path: None,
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
        let report =
            Command::read(name, arguments).and_then(|command| self.session.carry_out(command))?;
        if let Some(path) = report
            .answer
            .as_ref()
            .and_then(|answer| answer["path"].as_str())
        {
            self.path = Some(PathBuf::from(path));
        }
        Ok(report)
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
        refusal.to_string()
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
            in_effect: history.applied(),
            can_redo: history.can_redo(),
            bytes: self.disk_bytes(),
        })
    }

    /// The part as its file holds it, read again.
    pub fn in_the_file(&self) -> PartDocument {
        PartDocument::load(&self.disk, self.path()).expect("the file opens")
    }

    /// The operations in effect in the file.
    pub fn steps_in_the_file(&self) -> Vec<Operation> {
        self.in_the_file().history.applied_operations().to_vec()
    }
}

pub fn line(from: (f64, f64), to: (f64, f64)) -> Value {
    json!({
        "sketch": 1,
        "from": {"x": from.0, "y": from.1},
        "to": {"x": to.0, "y": to.1},
    })
}
