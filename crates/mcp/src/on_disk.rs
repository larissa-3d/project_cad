//! The open part beside its file, and what that file was last seen to hold.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use larissa_part::{FileError, Files, NotMade, PartDocument, PartFileError};

use crate::file_words::FileWhy;
use crate::refusal::Refusal;

pub(crate) struct OnDisk {
    document: PartDocument,
    path: PathBuf,
    seen: Vec<u8>,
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
        })
    }

    pub fn read(files: &impl Files, path: PathBuf) -> Result<Self, PartFileError> {
        let watched = Watched::over(files);
        let document = PartDocument::load(&watched, &path)?;
        Ok(Self {
            document,
            path,
            seen: watched.seen(),
        })
    }

    /// A STEP or an STL file another program wrote, held as a reference that
    /// nothing changes nor saves; `mm_per_unit` is asked of an STL alone.
    pub fn import(
        files: &impl Files,
        path: PathBuf,
        mm_per_unit: Option<f64>,
        now: DateTime<Utc>,
    ) -> Result<Self, PartFileError> {
        let watched = Watched::over(files);
        let document = match mm_per_unit {
            Some(unit) => PartDocument::imported_stl(&watched, &path, unit, now)?,
            None => PartDocument::imported(&watched, &path, now)?,
        };
        Ok(Self {
            document,
            path,
            seen: watched.seen(),
        })
    }

    /// The part made of the reference this is, written at `path`.
    pub fn made_editable(
        &self,
        files: &impl Files,
        path: PathBuf,
        now: DateTime<Utc>,
    ) -> Result<Self, NotMade> {
        let watched = Watched::over(files);
        let document = self.document.made_editable_in(&watched, &path, now)?;
        Ok(Self {
            document,
            path,
            seen: watched.seen(),
        })
    }

    pub fn document(&self) -> &PartDocument {
        &self.document
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Refuses when the file is not what was last read or written here, the
    /// application having saved the same part, say. The part is then read
    /// again, so that the next command works on what is there.
    pub fn as_last_seen(&mut self, files: &impl Files) -> Result<(), Refusal> {
        let found = files
            .read(&self.path)
            .map_err(|error| Refusal::LostOnDisk(FileWhy::Disk(error)))?;
        if found == self.seen {
            return Ok(());
        }
        *self = Self::read(files, self.path.clone())
            .map_err(|error| Refusal::LostOnDisk(error.into()))?;
        Err(Refusal::ChangedOnDisk)
    }

    /// Writes `document` in place of the part, which stays as it was when the
    /// disk refuses.
    pub fn save(
        &mut self,
        files: &impl Files,
        document: PartDocument,
        now: DateTime<Utc>,
    ) -> Result<(), PartFileError> {
        let watched = Watched::over(files);
        document.save(&watched, &self.path, now)?;
        self.seen = watched.seen();
        self.document = document;
        Ok(())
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
