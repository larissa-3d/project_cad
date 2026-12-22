//! A part read from a STEP or an STL file: the bodies another program drew,
//! held as they were read.

use std::path::Path;

use chrono::{DateTime, Utc};
use larissa_solid::{Body, step, stl};

use super::PartDocument;
use crate::errors::PartFileError;
use crate::ports::Files;

impl PartDocument {
    /// The solids the STEP file at `path` holds, a body each, as a part of no
    /// history named after the file, or the reader's reason for declining it.
    ///
    /// Bytes that are not text are left for the reader to decline: an
    /// exporter writing a name in another encoding has still written solids.
    pub fn imported(
        files: &impl Files,
        path: &Path,
        now: DateTime<Utc>,
    ) -> Result<Self, PartFileError> {
        let bytes = files.read(path)?;
        let bodies =
            step::read(&String::from_utf8_lossy(&bytes), 1.0).map_err(PartFileError::Unread)?;
        Ok(Self::of_bodies(path, bodies, now))
    }

    /// The mesh the STL file at `path` holds, each of its numbers a unit
    /// worth `millimetres_per_unit` millimetres, as a part of no history
    /// named after the file, or the reader's case for refusing it.
    pub fn imported_stl(
        files: &impl Files,
        path: &Path,
        millimetres_per_unit: f64,
        now: DateTime<Utc>,
    ) -> Result<Self, PartFileError> {
        let body = stl::read(&files.read(path)?, 1.0).map_err(PartFileError::UnreadStl)?;
        let mut document = Self::of_bodies(path, vec![body], now);
        document.state.millimeters_per_unit = Some(millimetres_per_unit);
        Ok(document)
    }

    /// Whether the part is bodies read from another program's file, which
    /// nothing here edits or writes.
    pub fn is_reference(&self) -> bool {
        self.reference.is_some()
    }

    /// The matter of the part, as one surface: what modelling works on. Of a
    /// reference, which nothing models, the first of its bodies.
    pub fn body(&self) -> &Body {
        &self.bodies()[0]
    }

    /// Every body of the part, never none: each one a reference was read
    /// with, or the one a part of one's own holds.
    pub fn bodies(&self) -> &[Body] {
        (self.reference.as_deref()).unwrap_or(std::slice::from_ref(&self.state.body))
    }

    /// A part of no history holding `bodies`, at least one, named after the
    /// file at `path`.
    fn of_bodies(path: &Path, bodies: Vec<Body>, now: DateTime<Utc>) -> Self {
        let name = path.file_stem().map_or_else(
            || path.display().to_string(),
            |stem| stem.to_string_lossy().into_owned(),
        );
        let mut document = Self::new(name, now);
        document.reference = Some(bodies);
        document
    }
}
