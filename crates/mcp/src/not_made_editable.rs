//! Why no part is made of the import that is open, as a model reads it.

use std::path::PathBuf;

use larissa_part::history::LONGEST_IMPORT;
use larissa_part::{NotEditable, NotMade};

use crate::file_words::FileWhy;

const MOST: u64 = LONGEST_IMPORT / (1024 * 1024);

#[derive(Debug, thiserror::Error)]
pub enum NotMadeEditable {
    #[error("the part open is already one that can be changed")]
    AlreadySo,
    #[error("there is no folder to put the part in, or no name for its file: give path")]
    NoPath,
    #[error("{0} is not named as a part file: give a path ending in .lpart")]
    NotAPartPath(PathBuf),
    #[error("{0} is already there, and is not written over: give another path")]
    AlreadyThere(PathBuf),
    #[error("an STL file holds triangles, and is only looked at: a STEP can be made a part")]
    Triangles,
    #[error("the file is longer than {MOST} MiB, the most a part can keep a copy of")]
    TooLong,
    #[error("the file holds {0} bodies, and only a file of one can be made a part one changes")]
    SeveralBodies(usize),
    #[error(transparent)]
    File(FileWhy),
}

impl From<NotMade> for NotMadeEditable {
    fn from(refused: NotMade) -> Self {
        match refused {
            NotMade::NotAPart(path) => Self::NotAPartPath(path),
            NotMade::Taken(path) => Self::AlreadyThere(path),
            NotMade::NotEditable(NotEditable::Triangles) => Self::Triangles,
            NotMade::NotEditable(NotEditable::TooLong) => Self::TooLong,
            NotMade::NotEditable(NotEditable::SeveralBodies(count)) => Self::SeveralBodies(count),
            NotMade::File(error) => Self::File(error.into()),
        }
    }
}
