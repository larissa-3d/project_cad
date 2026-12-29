//! A part read from a STEP or an STL file: the bodies another program drew,
//! held as they were read.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use chrono::{DateTime, Utc};
use larissa_solid::{Body, stl};

use super::PartDocument;
use crate::errors::PartFileError;
use crate::file_name::{is_a_part, name_of};
use crate::history::{Import, Operation};
use crate::ports::Files;

/// The bodies another program drew, with no history to replay them from, and
/// never written: not over the file they were read from, nor beside it.
/// Nothing changes them once read.
#[derive(Clone, Debug)]
pub(super) struct Reference {
    bodies: Vec<Body>,
    /// The STEP file they were read from; nothing for an STL file.
    source: Option<Import>,
    digest: Arc<OnceLock<u64>>,
}

impl Reference {
    /// Of its STEP file, or of its triangles, made at the first call and kept.
    fn digest(&self) -> u64 {
        *self.digest.get_or_init(|| match &self.source {
            Some(source) => source.digest(),
            None => {
                let mut digest = DefaultHasher::new();
                let triangles = self.bodies.iter().flat_map(Body::triangles);
                for corner in triangles.flatten() {
                    corner.to_array().map(f64::to_bits).hash(&mut digest);
                }
                digest.finish()
            }
        })
    }

    /// The file and the body a part made from it stands on, or why none does.
    fn stood_on(&self) -> Result<(&Import, &Body), NotEditable> {
        let source = self.source.as_ref().ok_or(NotEditable::Triangles)?;
        if source.is_too_long() {
            return Err(NotEditable::TooLong);
        }
        match self.bodies.as_slice() {
            [body] => Ok((source, body)),
            bodies => Err(NotEditable::SeveralBodies(bodies.len())),
        }
    }
}

/// Why a reference is not made a part of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotEditable {
    /// It was read from an STL file, whose triangles no step takes.
    Triangles,
    /// Its STEP file is longer than a part keeps, which would not open again.
    TooLong,
    /// Its STEP file holds that many bodies, and a part stands on one.
    SeveralBodies(usize),
}

/// Why a reference is not made a part of its own in the file asked for.
#[derive(Debug)]
pub enum NotMade {
    /// The file is not named as a part's.
    NotAPart(PathBuf),
    /// Something is already there, which is never written over.
    Taken(PathBuf),
    NotEditable(NotEditable),
    /// The part could not be written.
    File(PartFileError),
}

impl PartDocument {
    /// The solids the STEP file at `path` holds, a body each, as a part of no
    /// history named after the file, or the reader's reason for declining it.
    pub fn imported(
        files: &impl Files,
        path: &Path,
        now: DateTime<Utc>,
    ) -> Result<Self, PartFileError> {
        let name = path.file_name().unwrap_or(path.as_os_str());
        let source = Import::new(name.to_string_lossy(), files.read(path)?);
        let bodies = source.bodies().map_err(PartFileError::Unread)?;
        Ok(Self::of_bodies(path, bodies, Some(source), now))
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
        let mut document = Self::of_bodies(path, vec![body], None, now);
        document.state.millimeters_per_unit = Some(millimetres_per_unit);
        Ok(document)
    }

    /// Whether the part is bodies read from another program's file, which
    /// nothing here edits or writes.
    pub fn is_reference(&self) -> bool {
        self.reference.is_some()
    }

    /// What tells a reference from the same one read from a file written since:
    /// no step does. Nothing for a part of one's own.
    pub fn digest_of_the_reference(&self) -> Option<u64> {
        self.reference.as_ref().map(Reference::digest)
    }

    /// Why `made_editable` would refuse the part, asked without making it.
    pub fn why_not_editable(&self) -> Option<NotEditable> {
        self.reference.as_ref()?.stood_on().err()
    }

    /// The reference made a part of its own, whose first step is the import of
    /// the STEP file it was read from, or why it is not made one. A part of
    /// one's own is given back as it is.
    pub fn made_editable(&self, now: DateTime<Utc>) -> Result<Self, NotEditable> {
        let Some(reference) = &self.reference else {
            return Ok(self.clone());
        };
        let (source, body) = reference.stood_on()?;
        let mut part = Self::new(self.name(), now);
        part.apply(Operation::Import(source.clone().read_as(body.clone())));
        Ok(part)
    }

    /// The part `made_editable` gives, named after the file at `path` and
    /// written there with the geometry it shows, or why it is not.
    pub fn made_editable_in(
        &self,
        files: &impl Files,
        path: &Path,
        now: DateTime<Utc>,
    ) -> Result<Self, NotMade> {
        let part = self.made_editable_for(files, path, now)?;
        part.put_away(files, path, now).map_err(NotMade::File)?;
        Ok(part)
    }

    /// The same part, not written yet: for whoever puts more in the file.
    pub fn made_editable_for(
        &self,
        files: &impl Files,
        path: &Path,
        now: DateTime<Utc>,
    ) -> Result<Self, NotMade> {
        if !is_a_part(path) {
            return Err(NotMade::NotAPart(path.to_path_buf()));
        }
        if files.exists(path) {
            return Err(NotMade::Taken(path.to_path_buf()));
        }
        let mut part = self.made_editable(now).map_err(NotMade::NotEditable)?;
        part.metadata.name = name_of(path);
        Ok(part)
    }

    /// The name of the STEP file the part stands on, when its first step is an
    /// import.
    pub fn stands_on_an_import(&self) -> Option<&str> {
        self.history.import().map(Import::name)
    }

    /// The matter of the part, as one surface: what modelling works on. Of a
    /// reference, which nothing models, the first of its bodies.
    pub fn body(&self) -> &Body {
        &self.bodies()[0]
    }

    /// Every body of the part, never none: each one a reference was read
    /// with, or the one a part of one's own holds.
    pub fn bodies(&self) -> &[Body] {
        match &self.reference {
            Some(reference) => &reference.bodies,
            None => std::slice::from_ref(&self.state.body),
        }
    }

    /// A part of no history holding `bodies`, at least one, named after the
    /// file at `path`, which `source` is when it is a STEP file.
    fn of_bodies(
        path: &Path,
        bodies: Vec<Body>,
        source: Option<Import>,
        now: DateTime<Utc>,
    ) -> Self {
        let name = path.file_stem().map_or_else(
            || path.display().to_string(),
            |stem| stem.to_string_lossy().into_owned(),
        );
        let mut document = Self::new(name, now);
        document.reference = Some(Reference {
            bodies,
            source,
            digest: Arc::default(),
        });
        document
    }
}
