//! A command called off while it runs: it goes on computing to its end, and
//! nothing of it is written nor kept.

use std::path::Path;

use larissa_part::{FileError, Files};

/// Whether the command being carried out is no longer wanted.
pub(crate) type CalledOff = Box<dyn Fn() -> bool + Send>;

/// The files, which take nothing more once the command is called off: asked at
/// the last moment, whatever writes.
pub(crate) struct WhileWanted<'a, F> {
    pub files: &'a F,
    pub called_off: &'a CalledOff,
}

impl<F: Files> Files for WhileWanted<'_, F> {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        self.files.read(path)
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        match (self.called_off)() {
            true => Err(FileError::Interrupted(path.to_path_buf())),
            false => self.files.write(path, bytes),
        }
    }

    fn exists(&self, path: &Path) -> bool {
        self.files.exists(path)
    }

    fn is_same_file(&self, one: &Path, other: &Path) -> bool {
        self.files.is_same_file(one, other)
    }
}
