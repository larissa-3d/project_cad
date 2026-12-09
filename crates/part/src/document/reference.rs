//! A part read from a STEP file: a body another program drew, held as it was
//! read.

use std::path::Path;

use chrono::{DateTime, Utc};
use larissa_solid::step;

use super::PartDocument;
use crate::errors::PartFileError;
use crate::ports::Files;

impl PartDocument {
    /// The solid the STEP file at `path` holds, as a part of no history named
    /// after the file, or the reader's reason for declining it.
    ///
    /// Bytes that are not text are left for the reader to decline: an
    /// exporter writing a name in another encoding has still written a solid.
    pub fn imported(
        files: &impl Files,
        path: &Path,
        now: DateTime<Utc>,
    ) -> Result<Self, PartFileError> {
        let bytes = files.read(path)?;
        let body =
            step::read(&String::from_utf8_lossy(&bytes), 1.0).map_err(PartFileError::Unread)?;
        let name = path.file_stem().map_or_else(
            || path.display().to_string(),
            |stem| stem.to_string_lossy().into_owned(),
        );
        let mut document = Self::new(name, now);
        document.state.body = body;
        document.reference = true;
        Ok(document)
    }

    /// Whether the part is a body read from another program's file, which
    /// nothing here edits or writes.
    pub fn is_reference(&self) -> bool {
        self.reference
    }
}
