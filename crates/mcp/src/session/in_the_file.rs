//! The commands carried out on the part in its file, and those about the files
//! there are.

use std::path::{Path, PathBuf};

use larissa_part::library::{self, Folder};
use larissa_part::{Files, Folders, PartDocument, is_an_stl, part_file_in};
use serde_json::json;

use super::{Open, Session, thumbnail};
use crate::application::Unanswered;
use crate::attempt::Attempt;
use crate::called_off::OnceLet;
use crate::ceilings::within_reach;
use crate::messages::PartOnScreen;
use crate::not_exported::NotExported;
use crate::not_made_editable::NotMadeEditable;
use crate::on_disk::OnDisk;
use crate::pictures::Pictures;
use crate::refusal::Refusal;
use crate::report::{Note, Report, Where};
use crate::selection::NotSelected;
use crate::workplace::{Export, Workplace, changeable, tried};

impl<F: Files + Folders> Workplace for Session<F> {
    /// What `work` did is saved at once; the disk may refuse it, or the
    /// application, which opened the part meanwhile.
    fn change(
        &mut self,
        work: impl FnOnce(&mut Attempt<'_>) -> Result<Report, Refusal>,
    ) -> Result<Report, Refusal> {
        let now = (self.clock)();
        self.read_from_its_file()?;
        let open = in_its_file(&mut self.open)?;
        changeable(open.document())?;
        open.as_last_seen(&self.files, now)?;
        let (document, mut report) = tried(open.document(), work)?;
        let path = open.path().to_path_buf();
        let application = &mut self.application;
        let lets_write = || application.lets_write_the_part(&self.files, &path, &self.called_off);
        let files = OnceLet::over(&self.files, &self.called_off, lets_write);
        let saved = open.save(&files, document, now);
        saved.map_err(|refusal| files.why(refusal))?;
        report.notes.extend(open.say_it_was_read_again());
        Ok(done_here(report))
    }

    /// A file something else changed is read again first, and the report says
    /// so; one that is gone, or no longer reads, refuses it as it refuses a
    /// change.
    fn look_with(
        &mut self,
        work: impl FnOnce(&PartDocument, &mut dyn Pictures) -> Result<Report, Refusal>,
    ) -> Result<Report, Refusal> {
        let now = (self.clock)();
        self.read_from_its_file()?;
        let open = in_its_file(&mut self.open)?;
        open.read_again_if_changed(&self.files, now)?;
        let mut report = work(open.document(), self.pictures.as_mut())?;
        report.notes.extend(open.say_it_was_read_again());
        Ok(done_here(report))
    }

    /// The part is written as its file holds it, read again first when
    /// something else changed it.
    fn export(
        &mut self,
        to: Export<'_>,
        work: impl FnOnce(&PartDocument) -> Result<Vec<u8>, NotExported>,
    ) -> Result<Report, Refusal> {
        let now = (self.clock)();
        self.read_from_its_file()?;
        let open = in_its_file(&mut self.open)?;
        to.may_be_written(&self.files, open.path())?;
        open.read_again_if_changed(&self.files, now)?;
        let bytes = work(open.document())?;
        let application = &mut self.application;
        let lets_write =
            || application.lets_write_the_part(&self.files, open.path(), &self.called_off);
        let files = OnceLet::over(&self.files, &self.called_off, lets_write);
        let written = files.write(to.path, &bytes);
        written.map_err(|error| files.why(error.into()))?;
        let mut report = Report::answering(json!({ "path": to.path }));
        report.notes.extend(open.say_it_was_read_again());
        Ok(done_here(report))
    }

    fn selection(&mut self) -> Result<Report, Refusal> {
        match self.open {
            Some(_) => Err(NotSelected::NotOnTheScreen.into()),
            None => Err(Refusal::NoPartOpen),
        }
    }

    fn create(&mut self, name: String, folder: Option<PathBuf>) -> Result<Report, Refusal> {
        let folder = folder
            .or_else(|| self.folder.clone())
            .ok_or(Refusal::NowhereToSave)?;
        let lets_write = || self.application.lets_write(&self.called_off);
        let files = OnceLet::over(&self.files, &self.called_off, lets_write);
        let made = OnDisk::create(&files, &folder, &name, (self.clock)());
        let made = made.map_err(|error| files.why(error.into()))?;
        let mut report = self.now_open(made);
        if self.document().is_some_and(|part| part.name() != name) {
            report.notes.push(Note::NameTaken { asked: name });
        }
        Ok(report)
    }

    /// A part's own file, or one of another program's told by its extension:
    /// an STL says no unit, and asks for `mm_per_unit`, which no other takes.
    /// The part on the screen is not read from its file, which may be behind.
    fn open(&mut self, path: Option<PathBuf>, mm_per_unit: Option<f64>) -> Result<Report, Refusal> {
        let shown = match &path {
            None => Some(self.application.the_part_shown()?),
            Some(path) => self.application.shows(&self.files, path),
        };
        if let Some(shown) = shown.cloned() {
            return self.open_on_the_screen(shown, mm_per_unit);
        }
        let path = path.ok_or(Unanswered::NothingShown)?;
        match (is_an_stl(&path), mm_per_unit) {
            (true, None) => return Err(Refusal::NoUnit),
            (true, Some(unit)) if unit <= 0.0 => return Err(Refusal::NoSuchUnit(unit)),
            (true, Some(unit)) => drop(within_reach(unit)?),
            (false, Some(_)) => return Err(Refusal::UnitSaidAlready),
            _ => {}
        }
        // The same part again: its picture goes in the file before it is read.
        let is_the_open_one = |open: &Open| self.files.is_same_file(open.path(), &path);
        if self.open.as_ref().is_some_and(is_the_open_one) {
            self.leave();
        }
        let read = OnDisk::open(&self.files, path, mm_per_unit, (self.clock)())?;
        self.is_still_wanted()?;
        Ok(self.now_open(read))
    }

    /// Makes a part of the import that is open and opens it in its place, once
    /// it is on the disk.
    fn make_editable(&mut self, path: Option<PathBuf>) -> Result<Report, Refusal> {
        self.read_from_its_file()?;
        let open = in_its_file(&mut self.open)?;
        let document = open.document();
        if !document.is_reference() {
            return Err(NotMadeEditable::AlreadySo.into());
        }
        let path = path
            .or_else(|| part_file_in(self.folder.as_deref()?, document.name()))
            .ok_or(NotMadeEditable::NoPath)?;
        let lets_write = || self.application.lets_write(&self.called_off);
        let files = OnceLet::over(&self.files, &self.called_off, lets_write);
        let now = (self.clock)();
        let pictured = thumbnail(self.pictures.as_mut(), &mut self.cannot_picture);
        let made = open.made_editable(&files, path, now, pictured);
        let made = made.map_err(|refusal| files.why(refusal))?;
        Ok(self.now_open(made))
    }

    fn part_on_the_screen(&self) -> Option<(String, PathBuf)> {
        let shown = self.application.the_part_on_the_screen()?;
        Some((shown.name.clone(), shown.path.clone()))
    }

    fn is_on_the_screen(&self, path: &Path) -> bool {
        self.application.shows(&self.files, path).is_some()
    }

    /// The parts of a folder and of those under it, by default the folder a new
    /// part goes in.
    fn library(&self, folder: Option<PathBuf>) -> Result<Folder, Refusal> {
        let folder = folder
            .or_else(|| self.folder.clone())
            .ok_or(Refusal::NowhereToSave)?;
        Ok(library::read(&self.files, &folder)?)
    }
}

impl<F: Files> Session<F> {
    /// The part is on the screen no more: the application wrote its file on the
    /// way out, and that is no change made behind the model's back.
    fn read_from_its_file(&mut self) -> Result<(), Refusal> {
        if let Some(Open::OnTheScreen { path, mm_per_unit }) = &self.open {
            let read = OnDisk::open(&self.files, path.clone(), *mm_per_unit, (self.clock)())
                .map_err(|error| Refusal::LostOnDisk(error.into()))?;
            self.open = Some(Open::InItsFile(Box::new(read)));
        }
        Ok(())
    }

    fn now_open(&mut self, part: OnDisk) -> Report {
        self.leave();
        let document = part.document();
        let report = opened(document.name(), part.path(), document.is_reference());
        self.open = Some(Open::InItsFile(Box::new(part)));
        done_here(report)
    }

    fn open_on_the_screen(
        &mut self,
        shown: PartOnScreen,
        asked: Option<f64>,
    ) -> Result<Report, Refusal> {
        match (asked, shown.mm_per_unit) {
            (Some(_), None) => return Err(Refusal::UnitSaidAlready),
            (Some(asked), Some(unit)) if asked != unit => {
                return Err(Unanswered::OtherUnit(unit).into());
            }
            _ => {}
        }
        self.leave();
        let mut report = opened(&shown.name, &shown.path, shown.reference);
        report.done = Some(Where::OnTheScreen);
        self.open = Some(Open::OnTheScreen {
            path: shown.path,
            mm_per_unit: shown.mm_per_unit,
        });
        Ok(report)
    }
}

fn in_its_file(open: &mut Option<Open>) -> Result<&mut OnDisk, Refusal> {
    match open {
        Some(Open::InItsFile(open)) => Ok(open),
        _ => Err(Refusal::NoPartOpen),
    }
}

fn opened(name: &str, path: &Path, reference: bool) -> Report {
    Report::answering(json!({ "name": name, "path": path, "reference": reference }))
}

fn done_here(report: Report) -> Report {
    Report {
        done: Some(Where::InTheFile),
        ..report
    }
}
