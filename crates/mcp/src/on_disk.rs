//! The open part beside its file, and what that file was last seen to hold.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use larissa_part::{FileError, Files, NotMade, PartDocument, PartFileError, Picture, is_a_step};

use crate::changed_since::{self, Changed, Told};
use crate::file_words::FileWhy;
use crate::not_made_editable::NotMadeEditable;
use crate::refusal::Refusal;
use crate::report::Note;

pub(crate) struct OnDisk {
    document: PartDocument,
    path: PathBuf,
    seen: Vec<u8>,
    mm_per_unit: Option<f64>,
    /// Whether the part was read again, the file having changed, and no report
    /// has said so yet.
    read_again: bool,
    /// Whether the part was changed here since its picture was last looked to.
    to_picture: bool,
}

impl OnDisk {
    pub fn create(
        files: &impl Files,
        folder: &Path,
        name: &str,
        now: DateTime<Utc>,
    ) -> Result<Self, PartFileError> {
        let watched = Watched::over(files);
        let (document, path) = PartDocument::create_in(&watched, folder, name, now)?;
        Ok(Self {
            document,
            path,
            seen: watched.seen(),
            mm_per_unit: None,
            read_again: false,
            to_picture: false,
        })
    }

    /// A part's own file, or one another program wrote, a STEP or an STL told by
    /// its extension: a reference that nothing changes nor saves. `mm_per_unit`
    /// is asked of an STL alone.
    pub fn open(
        files: &impl Files,
        path: PathBuf,
        mm_per_unit: Option<f64>,
        now: DateTime<Utc>,
    ) -> Result<Self, PartFileError> {
        let watched = Watched::over(files);
        let document = match mm_per_unit {
            Some(unit) => PartDocument::imported_stl(&watched, &path, unit, now)?,
            None if is_a_step(&path) => PartDocument::imported(&watched, &path, now)?,
            None => PartDocument::load(&watched, &path)?,
        };
        Ok(Self {
            document,
            path,
            seen: watched.seen(),
            mm_per_unit,
            read_again: false,
            to_picture: false,
        })
    }

    /// The part made of the reference this is, its import signed as a model's,
    /// written at `path` with the geometry it shows and what `pictured` takes
    /// of it.
    pub fn made_editable(
        &self,
        files: &impl Files,
        path: PathBuf,
        now: DateTime<Utc>,
        pictured: impl FnOnce(&PartDocument) -> Option<Picture>,
    ) -> Result<Self, Refusal> {
        let made = self.document.made_editable_for(files, &path, now);
        let mut document = made.map_err(NotMadeEditable::from)?;
        document.history.sign_as_a_model(0);
        document.set_picture(pictured(&document));
        let aside = Aside::default();
        document.put_away(&aside, Path::new(NAMED_AS_A_PART), now)?;
        let bytes = aside.read_back()?;
        files
            .write(&path, &bytes)
            .map_err(|error| NotMadeEditable::from(NotMade::File(error.into())))?;
        Ok(Self {
            document,
            path,
            seen: bytes,
            mm_per_unit: None,
            read_again: false,
            to_picture: false,
        })
    }

    pub fn document(&self) -> &PartDocument {
        &self.document
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// What the file held when it was last read or written here; nothing of a
    /// reference, which nobody changes.
    pub fn known(&self) -> Option<Vec<u8>> {
        (!self.document.is_reference()).then(|| self.seen.clone())
    }

    /// Refuses when the file is not what was last read or written here, the
    /// application having saved the same part, say. The part is then read
    /// again, so that the next command works on what is there.
    fn as_last_seen(&mut self, files: &impl Files, now: DateTime<Utc>) -> Result<(), Refusal> {
        let Some(was) = self.brought_up_to_date(files, now)? else {
            return Ok(());
        };
        let changed = match changed_since::since(&was, &self.document, None) {
            Changed::Nothing => vec![Told::NoStep.to_string()],
            Changed::FurtherOn(changed) | Changed::InTheWay(changed) => changed,
        };
        Err(Refusal::ChangedSince {
            version: self.document.version(),
            changed: changed.join("; "),
        })
    }

    /// The next report is to say so.
    pub fn was_read_again(&mut self) {
        self.read_again = true;
    }

    /// The note that the part was read again, once.
    pub fn say_it_was_read_again(&mut self) -> Option<Note> {
        std::mem::take(&mut self.read_again).then_some(Note::ReadAgain)
    }

    /// Reads the part again when the file is not what was last seen, and gives
    /// it back as it was; its version goes on.
    pub fn brought_up_to_date(
        &mut self,
        files: &impl Files,
        now: DateTime<Utc>,
    ) -> Result<Option<PartDocument>, Refusal> {
        let found = files
            .read(&self.path)
            .map_err(|error| Refusal::LostOnDisk(FileWhy::Disk(error)))?;
        if found == self.seen {
            return Ok(None);
        }
        let mut read = Self::open(files, self.path.clone(), self.mm_per_unit, now)
            .map_err(|error| Refusal::LostOnDisk(error.into()))?;
        read.document.take_holds_of(&self.document);
        Ok(Some(std::mem::replace(self, read).document))
    }

    /// Writes `document` in place of the part, which stays as it was when the
    /// disk refuses, when the design would not read back, or when the file
    /// changed since it was last seen: a command may have computed for long.
    /// Its picture is of the part before: it goes without until it is left,
    /// and a session killed leaves no library a shape that is no longer so.
    pub fn save(
        &mut self,
        files: &impl Files,
        mut document: PartDocument,
        now: DateTime<Utc>,
    ) -> Result<(), Refusal> {
        document.set_picture(None);
        self.write(files, document, now)?;
        self.to_picture = true;
        Ok(())
    }

    /// Puts in the file what `pictured` takes of the part, when it was changed
    /// here since the last time. A part is whole without its picture: what
    /// keeps it out of the file is no failure, and what something else wrote
    /// there is left alone. One that `files` did not take is left for the next
    /// time.
    pub fn picture_what_changed(
        &mut self,
        files: &impl Files,
        now: DateTime<Utc>,
        pictured: impl FnOnce(&PartDocument) -> Option<Picture>,
    ) {
        if !std::mem::take(&mut self.to_picture) {
            return;
        }
        if let Some(picture) = pictured(&self.document) {
            let mut document = self.document.clone();
            document.set_picture(picture);
            let written = self.write(files, document, now);
            self.read_again |= matches!(written, Err(Refusal::ChangedSince { .. }));
            self.to_picture = matches!(written, Err(Refusal::File(_)));
        }
    }

    /// Nothing is left to build nor to read when `files` is given the bytes:
    /// that is where the application is asked for the last time.
    fn write(
        &mut self,
        files: &impl Files,
        mut document: PartDocument,
        now: DateTime<Utc>,
    ) -> Result<(), Refusal> {
        let bytes = bytes_that_read_back(&document, now)?;
        self.as_last_seen(files, now)?;
        files.write(&self.path, &bytes)?;
        self.seen = bytes;
        document.take_holds_of(&self.document);
        self.document = document;
        Ok(())
    }
}

/// What the file of that part would hold; refused when it would not read back.
pub(crate) fn bytes_that_read_back(
    document: &PartDocument,
    now: DateTime<Utc>,
) -> Result<Vec<u8>, Refusal> {
    let aside = Aside::default();
    document.save(&aside, Path::new(NAMED_AS_A_PART), now)?;
    aside.read_back()
}

/// The part a file of those bytes holds; nothing when it does not read.
pub fn part_in(bytes: Vec<u8>) -> Option<PartDocument> {
    let aside = Aside(RefCell::new(bytes));
    PartDocument::load(&aside, Path::new(NAMED_AS_A_PART)).ok()
}

/// A part is only written under the name of one, and goes nowhere here.
const NAMED_AS_A_PART: &str = "aside.lpart";

/// Where a part is written before its file is touched, and one that came
/// without its file is read.
#[derive(Default)]
struct Aside(RefCell<Vec<u8>>);

impl Aside {
    fn read_back(self) -> Result<Vec<u8>, Refusal> {
        let bytes = self.0.into_inner();
        PartDocument::reads_back(&bytes).map_err(|_| Refusal::WouldNotReadBack)?;
        Ok(bytes)
    }
}

impl Files for Aside {
    fn read(&self, _: &Path) -> Result<Vec<u8>, FileError> {
        Ok(self.0.borrow().clone())
    }

    fn write(&self, _: &Path, bytes: &[u8]) -> Result<(), FileError> {
        self.0.replace(bytes.to_vec());
        Ok(())
    }

    fn exists(&self, _: &Path) -> bool {
        false
    }
}

/// The files, keeping the bytes that last went through: those a part was read
/// from or written as, which it does not hand back.
struct Watched<'a, F> {
    files: &'a F,
    seen: RefCell<Vec<u8>>,
}

impl<'a, F: Files> Watched<'a, F> {
    fn over(files: &'a F) -> Self {
        Self {
            files,
            seen: RefCell::default(),
        }
    }

    fn seen(self) -> Vec<u8> {
        self.seen.into_inner()
    }
}

impl<F: Files> Files for Watched<'_, F> {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        let bytes = self.files.read(path)?;
        self.seen.replace(bytes.clone());
        Ok(bytes)
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        self.files.write(path, bytes)?;
        self.seen.replace(bytes.to_vec());
        Ok(())
    }

    fn exists(&self, path: &Path) -> bool {
        self.files.exists(path)
    }

    fn is_same_file(&self, one: &Path, other: &Path) -> bool {
        self.files.is_same_file(one, other)
    }
}

#[cfg(test)]
mod tests;
