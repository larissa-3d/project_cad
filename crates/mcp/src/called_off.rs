//! A command called off while it runs: it goes on computing to its end, and
//! nothing of it is written nor kept.

use std::cell::RefCell;
use std::path::Path;

use larissa_part::{FileError, Files};

use crate::refusal::Refusal;

/// Whether the command being carried out is no longer wanted.
pub(crate) type CalledOff = Box<dyn Fn() -> bool + Send>;

/// The files, which take nothing before `lets_write` has let it: asked at the
/// last moment, once the bytes are ready, whatever writes.
pub(crate) struct OnceLet<'a, F, L> {
    files: &'a F,
    called_off: &'a CalledOff,
    lets_write: RefCell<L>,
    refused: RefCell<Option<Refusal>>,
}

impl<'a, F, L: FnMut() -> Result<(), Refusal>> OnceLet<'a, F, L> {
    pub fn over(files: &'a F, called_off: &'a CalledOff, lets_write: L) -> Self {
        Self {
            files,
            called_off,
            lets_write: RefCell::new(lets_write),
            refused: RefCell::default(),
        }
    }

    /// Why nothing was written, where a file can only say that it was not.
    pub fn why(&self, refusal: Refusal) -> Refusal {
        self.refused.take().unwrap_or(refusal)
    }

    fn is_let(&self) -> Result<(), Refusal> {
        (self.lets_write.borrow_mut())()?;
        match (self.called_off)() {
            true => Err(Refusal::CalledOff),
            false => Ok(()),
        }
    }
}

impl<F: Files, L: FnMut() -> Result<(), Refusal>> Files for OnceLet<'_, F, L> {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        self.files.read(path)
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        if let Err(refusal) = self.is_let() {
            self.refused.replace(Some(refusal));
            return Err(FileError::Interrupted(path.to_path_buf()));
        }
        self.files.write(path, bytes)
    }

    fn exists(&self, path: &Path) -> bool {
        self.files.exists(path)
    }

    fn is_same_file(&self, one: &Path, other: &Path) -> bool {
        self.files.is_same_file(one, other)
    }
}
