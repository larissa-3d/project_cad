//! One model at work on one part: every command it gives is tried apart, then
//! kept and saved, or dropped whole.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use larissa_part::library::{self, Folder};
use larissa_part::{Files, Folders, NotEditable, PartDocument, is_an_stl, part_file_in};
use serde_json::json;

use crate::attempt::Attempt;
use crate::called_off::{CalledOff, WhileWanted};
use crate::ceilings::within_reach;
use crate::command::Command;
use crate::not_exported::NotExported;
use crate::not_made_editable::NotMadeEditable;
use crate::on_disk::OnDisk;
use crate::pictures::{NothingToDrawWith, Pictures};
use crate::refusal::Refusal;
use crate::report::{Note, Report};

pub struct Session<F> {
    files: F,
    clock: fn() -> DateTime<Utc>,
    folder: Option<PathBuf>,
    open: Option<OnDisk>,
    /// Whether the command being carried out is no longer wanted.
    called_off: CalledOff,
    pictures: Box<dyn Pictures + Send>,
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
            called_off: Box::new(|| false),
            pictures: Box::new(NothingToDrawWith),
        }
    }

    /// The same, with something to draw the part with. Without it, a session
    /// answers as one where there is no graphics processor.
    pub fn with_pictures(self, pictures: impl Pictures + Send + 'static) -> Self {
        Self {
            pictures: Box::new(pictures),
            ..self
        }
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
        let files = WhileWanted {
            files: &self.files,
            called_off: &self.called_off,
        };
        let made = OnDisk::create(&files, &folder, &name, (self.clock)())?;
        let mut report = self.now_open(made);
        if self.document().is_some_and(|part| part.name() != name) {
            report.notes.push(Note::NameTaken { asked: name });
        }
        Ok(report)
    }

    /// A part's own file, or one of another program's told by its extension:
    /// an STL says no unit, and asks for `mm_per_unit`, which no other takes.
    pub(crate) fn open(
        &mut self,
        path: PathBuf,
        mm_per_unit: Option<f64>,
    ) -> Result<Report, Refusal> {
        match (is_an_stl(&path), mm_per_unit) {
            (true, None) => return Err(Refusal::NoUnit),
            (true, Some(unit)) if unit <= 0.0 => return Err(Refusal::NoSuchUnit(unit)),
            (true, Some(unit)) => drop(within_reach(unit)?),
            (false, Some(_)) => return Err(Refusal::UnitSaidAlready),
            _ => {}
        }
        let read = OnDisk::open(&self.files, path, mm_per_unit, (self.clock)())?;
        if (self.called_off)() {
            return Err(Refusal::CalledOff);
        }
        Ok(self.now_open(read))
    }

    /// Makes a part of the import that is open and opens it in its place, once
    /// it is on the disk.
    pub(crate) fn make_editable(&mut self, path: Option<PathBuf>) -> Result<Report, Refusal> {
        let open = self.open.as_ref().ok_or(Refusal::NoPartOpen)?;
        let document = open.document();
        if !document.is_reference() {
            return Err(NotMadeEditable::AlreadySo.into());
        }
        let path = path
            .or_else(|| part_file_in(self.folder.as_deref()?, document.name()))
            .ok_or(NotMadeEditable::NoPath)?;
        let files = WhileWanted {
            files: &self.files,
            called_off: &self.called_off,
        };
        let now = (self.clock)();
        let mut made = open
            .made_editable(&files, path, now)
            .map_err(NotMadeEditable::from)?;
        let mut pictured = made.document().clone();
        if let Some(picture) = self.pictures.thumbnail(&pictured) {
            pictured.set_picture(picture);
            // The part is made and on the disk: a picture it goes without is
            // no reason to say it is not.
            let _ = made.save(&files, pictured, now);
        }
        Ok(self.now_open(made))
    }

    /// Writes what `work` makes of the part at `path`, for another program:
    /// never over the file the open part was read from, and over another only
    /// when asked. The part is written as its file holds it, read again first
    /// when something else changed it.
    pub(crate) fn export(
        &mut self,
        path: &Path,
        overwrite: bool,
        work: impl FnOnce(&PartDocument) -> Result<Vec<u8>, NotExported>,
    ) -> Result<Report, Refusal> {
        let now = (self.clock)();
        let open = self.open.as_mut().ok_or(Refusal::NoPartOpen)?;
        if self.files.is_same_file(open.path(), path) {
            return Err(NotExported::OverTheOpenFile(path.to_path_buf()).into());
        }
        if self.files.exists(path) && !overwrite {
            return Err(NotExported::AlreadyThere(path.to_path_buf()).into());
        }
        open.read_again_if_changed(&self.files, now)?;
        let bytes = work(open.document())?;
        let files = WhileWanted {
            files: &self.files,
            called_off: &self.called_off,
        };
        files.write(path, &bytes)?;
        let mut report = Report::answering(json!({ "path": path }));
        report.notes.extend(open.say_it_was_read_again());
        Ok(report)
    }

    fn now_open(&mut self, part: OnDisk) -> Report {
        let document = part.document();
        let answer = json!({
            "name": document.name(),
            "path": part.path(),
            "reference": document.is_reference(),
        });
        self.open = Some(part);
        Report::answering(answer)
    }

    /// Answers from the part as it stands, changing nothing: not the part,
    /// what can be redone, nor the file. A file something else changed is read
    /// again first, and the report says so; one that is gone, or no longer
    /// reads, refuses it as it refuses a change.
    pub(crate) fn look(
        &mut self,
        work: impl FnOnce(&PartDocument) -> Result<Report, Refusal>,
    ) -> Result<Report, Refusal> {
        self.look_with(|document, _| work(document))
    }

    /// The same, with what draws the part.
    pub(crate) fn look_with(
        &mut self,
        work: impl FnOnce(&PartDocument, &mut dyn Pictures) -> Result<Report, Refusal>,
    ) -> Result<Report, Refusal> {
        let now = (self.clock)();
        let open = self.open.as_mut().ok_or(Refusal::NoPartOpen)?;
        open.read_again_if_changed(&self.files, now)?;
        let mut report = work(open.document(), self.pictures.as_mut())?;
        report.notes.extend(open.say_it_was_read_again());
        Ok(report)
    }

    /// Tries `work` on a copy of the part. What it did is one step of the
    /// history, saved at once; a refusal, its own or the disk's, drops the
    /// copy. A reference is refused before anything is looked at.
    pub(crate) fn change(
        &mut self,
        work: impl FnOnce(&mut Attempt<'_>) -> Result<Report, Refusal>,
    ) -> Result<Report, Refusal> {
        let open = self.open.as_mut().ok_or(Refusal::NoPartOpen)?;
        if open.document().is_reference() {
            return Err(match open.document().why_not_editable() {
                Some(NotEditable::Triangles) => Refusal::ReferenceMesh,
                _ => Refusal::ReferencePart,
            });
        }
        let now = (self.clock)();
        open.as_last_seen(&self.files, now)?;
        let mut attempt = Attempt::on(open.document());
        let mut report = work(&mut attempt)?;
        let (mut document, besides) = attempt.kept();
        report.notes.extend(besides.notes);
        if let Some(volume) = besides.volume {
            report.answer_also("volume", volume);
        }
        if let Some(picture) = self.pictures.thumbnail(&document) {
            document.set_picture(picture);
        }
        let files = WhileWanted {
            files: &self.files,
            called_off: &self.called_off,
        };
        open.save(&files, document, now)?;
        report.notes.extend(open.say_it_was_read_again());
        Ok(report)
    }
}

impl<F: Files + Folders> Session<F> {
    /// Does what is asked and saves it, or says why not and leaves the part,
    /// what can be redone and the file as they were.
    pub fn carry_out(&mut self, command: Command) -> Result<Report, Refusal> {
        self.carry_out_unless(|| false, command)
    }

    /// The same, for a command that may be called off meanwhile. One called off
    /// before it is saved is refused, and leaves everything as any refusal does.
    pub fn carry_out_unless(
        &mut self,
        called_off: impl Fn() -> bool + Send + 'static,
        command: Command,
    ) -> Result<Report, Refusal> {
        if called_off() {
            return Err(Refusal::CalledOff);
        }
        self.called_off = Box::new(called_off);
        command.carried_out(self)
    }

    /// The parts of a folder and of those under it, by default the folder a new
    /// part goes in.
    pub(crate) fn library(&self, folder: Option<PathBuf>) -> Result<Folder, Refusal> {
        let folder = folder
            .or_else(|| self.folder.clone())
            .ok_or(Refusal::NowhereToSave)?;
        Ok(library::read(&self.files, &folder)?)
    }
}
