//! One model at work on one part: every command it gives is tried apart, then
//! kept and saved, or dropped whole.

use std::path::PathBuf;

use chrono::{DateTime, Utc};
use larissa_part::{Files, PartDocument};
use serde_json::json;

use crate::attempt::Attempt;
use crate::command::Command;
use crate::on_disk::OnDisk;
use crate::refusal::Refusal;
use crate::report::{Note, Report};

pub struct Session<F> {
    files: F,
    clock: fn() -> DateTime<Utc>,
    folder: Option<PathBuf>,
    open: Option<OnDisk>,
}

impl<F: Files> Session<F> {
    /// `folder` is where a part goes when the model names none; nothing when
    /// the platform offers nowhere.
    pub fn new(files: F, clock: fn() -> DateTime<Utc>, folder: Option<PathBuf>) -> Self {
        Self {
            files,
            clock,
            folder,
            open: None,
        }
    }

    /// Does what is asked and saves it, or says why not and leaves the part,
    /// what can be redone and the file as they were.
    pub fn carry_out(&mut self, command: Command) -> Result<Report, Refusal> {
        command.carried_out(self)
    }

    /// The part being worked on, as it was last read or saved.
    pub fn document(&self) -> Option<&PartDocument> {
        self.open.as_ref().map(OnDisk::document)
    }

    pub(crate) fn create(
        &mut self,
        name: String,
        folder: Option<PathBuf>,
    ) -> Result<Report, Refusal> {
        let folder = folder
            .or_else(|| self.folder.clone())
            .ok_or(Refusal::NowhereToSave)?;
        let made = OnDisk::create(&self.files, &folder, &name, (self.clock)())?;
        let mut report = self.now_open(made);
        if self.document().is_some_and(|part| part.name() != name) {
            report.notes.push(Note::NameTaken { asked: name });
        }
        Ok(report)
    }

    pub(crate) fn open(&mut self, path: PathBuf) -> Result<Report, Refusal> {
        let read = OnDisk::read(&self.files, path)?;
        Ok(self.now_open(read))
    }

    fn now_open(&mut self, part: OnDisk) -> Report {
        let answer = json!({ "name": part.document().name(), "path": part.path() });
        self.open = Some(part);
        Report::answering(answer)
    }

    /// Answers from the part as it stands, changing nothing: not the part,
    /// what can be redone, nor the file.
    pub(crate) fn look(
        &self,
        work: impl FnOnce(&PartDocument) -> Result<Report, Refusal>,
    ) -> Result<Report, Refusal> {
        work(self.document().ok_or(Refusal::NoPartOpen)?)
    }

    /// Tries `work` on a copy of the part. What it did is one step of the
    /// history, saved at once; a refusal, its own or the disk's, drops the
    /// copy.
    pub(crate) fn change(
        &mut self,
        work: impl FnOnce(&mut Attempt<'_>) -> Result<Report, Refusal>,
    ) -> Result<Report, Refusal> {
        let open = self.open.as_mut().ok_or(Refusal::NoPartOpen)?;
        open.as_last_seen(&self.files)?;
        let mut attempt = Attempt::on(open.document());
        let mut report = work(&mut attempt)?;
        let (document, notes) = attempt.kept();
        report.notes.extend(notes);
        open.save(&self.files, document, (self.clock)())?;
        Ok(report)
    }
}
