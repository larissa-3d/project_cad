//! A part looked at without being opened: what it holds and the picture it
//! carries, out of one read of its archive.

use std::io::Cursor;
use std::path::Path;

use super::{
    METADATA_ENTRY, PartDocument, PartMetadata, StepCounts, design, picture_entries, read_entry,
};
use crate::errors::PartFileError;
use crate::file_name;
use crate::picture::Picture;
use crate::ports::Files;

/// What a line listing a part shows of it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Glance {
    /// Nothing when the index of its design cannot be read.
    pub held: Option<StepCounts>,
    /// Nothing when it carries none, or a damaged one.
    pub picture: Option<Picture>,
}

impl PartDocument {
    /// The picture a part carries, pulled out of the archive on its own.
    ///
    /// Opening the part would replay its whole history — the cost the picture
    /// exists to avoid. A panel listing a folder must not pay it once a row.
    pub fn picture_in(files: &impl Files, path: &Path) -> Option<Picture> {
        picture_entries::read(&mut archive_in(files, path)?)
    }

    /// What `step_counts_in` and `picture_in` say, out of one read of the
    /// file: a panel listing parts reads each one once.
    pub fn glance_in(files: &impl Files, path: &Path) -> Glance {
        let Some(mut archive) = archive_in(files, path) else {
            return Glance::default();
        };
        Glance {
            held: design::index_in(&mut archive)
                .ok()
                .map(|index| StepCounts::of(&index)),
            picture: picture_entries::read(&mut archive),
        }
    }

    /// Whether what a part was written as reads back, asked before it goes over
    /// a file that does. Its design alone is read, and nothing replayed: a
    /// number that is not finite is written as nothing, and stops it there.
    pub fn reads_back(bytes: &[u8]) -> Result<(), PartFileError> {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
        let _: PartMetadata = serde_json::from_str(&read_entry(&mut archive, METADATA_ENTRY)?)?;
        design::read(&mut archive).map(drop)
    }
}

/// The archive at `path`, opened to look at an entry or two without reading the
/// part; nothing when there is no archive there. Only a part's file is read: a
/// STEP is listed beside the parts, holds no archive and may be large.
pub(super) fn archive_in(
    files: &impl Files,
    path: &Path,
) -> Option<zip::ZipArchive<Cursor<Vec<u8>>>> {
    if !file_name::is_a_part(path) {
        return None;
    }
    zip::ZipArchive::new(Cursor::new(files.read(path).ok()?)).ok()
}
