use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use glam::DVec2;
use larissa_sketch::{Area, Sketch};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::errors::PartFileError;
use crate::file_name;
use crate::history::{History, Import, StepKind};
use crate::picture::Picture;
use crate::ports::Files;
use crate::state::PartState;

mod design;
mod doing_again;
mod geometry_cache;
mod glance;
mod guard;
mod holds;
mod insertion;
mod keeping;
mod kept_off;
mod matter;
mod patterns;
mod picture_entries;
mod reading;
mod recording;
mod reference;
mod resting;
mod rule_in_place;
mod sections;
mod since;
mod standing_on;
mod step_counts;
mod taking_back;
mod typed_value;
mod variables;

pub use glance::Glance;
use holds::Holds;
pub use holds::{HeldOff, Hold, Holder, NotHeld};
pub use kept_off::KeptOff;
use reference::Reference;
pub use reference::{NotEditable, NotMade};
pub use resting::RestsOn;
use sections::SectionChoices;
pub use since::{AreasSince, Since};
pub use step_counts::StepCounts;
pub use taking_back::NotMoved;
pub use typed_value::{TypedValue, same_value};
pub use variables::{Refused, Use};

/// The latest layout of a saved part, bumped whenever it changes: that of a part
/// with something out of effect that an application before it would show.
pub const SCHEMA_VERSION: u32 = 3;

/// The layout of a part standing on an import, and the one every other part is
/// still written in.
const VERSION_WITH_AN_IMPORT: u32 = 2;
const VERSION_WITH_NO_IMPORT: u32 = 1;

const METADATA_ENTRY: &str = "part.json";

/// What a write of the archive is for.
#[derive(Clone, Copy, PartialEq)]
enum Writing {
    /// The end of a gesture: the design alone.
    AtRest,
    /// The end of the session with the part: the geometry it is showing goes
    /// with it.
    PuttingAway,
}

/// What a part is, as opposed to what has been done to it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartMetadata {
    pub id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    pub schema_version: u32,
}

/// A part in memory: what it is, everything done to it, and the geometry that
/// follows from replaying that history.
///
/// A part file is an archive rather than one JSON blob: metadata, history and —
/// later — thumbnails or exported meshes are separate concerns with different
/// lifetimes, and one file per concern keeps a change to one from rewriting the
/// others.
#[derive(Debug, Clone)]
pub struct PartDocument {
    pub metadata: PartMetadata,
    pub history: History,
    state: PartState,
    picture: Option<Picture>,
    /// Whether each kept section's eye was opened or shut by hand, by section.
    /// No step of the history: undo leaves it alone.
    section_choices: SectionChoices,
    /// None for a part of one's own.
    reference: Option<Reference>,
    /// What the models hold, and how many changes the part went through: in
    /// memory alone, and nothing that tells two parts apart.
    holds: Holds,
    version: u64,
}

impl PartDocument {
    pub fn new(name: impl Into<String>, now: DateTime<Utc>) -> Self {
        Self {
            metadata: PartMetadata {
                id: Uuid::new_v4(),
                name: name.into(),
                created_at: now,
                modified_at: now,
                schema_version: VERSION_WITH_NO_IMPORT,
            },
            history: History::default(),
            state: PartState::default(),
            picture: None,
            section_choices: SectionChoices::new(),
            reference: None,
            holds: Holds::default(),
            version: 0,
        }
    }

    /// What the part looked like when it was last put away, if anybody has
    /// taken its picture. Read by a panel listing a folder, which must not
    /// replay a history to show a row.
    pub fn picture(&self) -> Option<&Picture> {
        self.picture.as_ref()
    }

    pub fn set_picture(&mut self, picture: impl Into<Option<Picture>>) {
        self.picture = picture.into();
    }

    pub fn name(&self) -> &str {
        &self.metadata.name
    }

    pub fn sketches(&self) -> &[Sketch] {
        &self.state.sketches
    }

    /// Whether there is a sketch of that rank: one out of effect keeps its rank
    /// with nothing there.
    pub fn has_sketch(&self, sketch: usize) -> bool {
        sketch < self.state.sketches.len() && !self.history.is_out(StepKind::Sketch, sketch)
    }

    /// The number a sketch bears, the « n » it is named by.
    pub fn sketch_number(&self, sketch: usize) -> Option<u32> {
        self.history.sketch_number(sketch)
    }

    /// The areas of a drawing these places fall in, each named by the curves
    /// that bound it — what a click on them means.
    pub fn areas_at(&self, sketch: usize, places: &[DVec2]) -> Vec<Area> {
        self.state.areas_at(sketch, places)
    }

    /// Which areas of a drawing these names answer to, in the order given,
    /// with the ones the drawing no longer encloses left out.
    ///
    /// Answered the way the replay answers it, and by the same code: a panel
    /// working it out for itself is a panel that reads "fine" while the step
    /// raises nothing.
    pub fn areas_standing(&self, sketch: usize, areas: &[Area]) -> Vec<usize> {
        let Some(drawing) = self.state.sketches.get(sketch) else {
            return Vec::new();
        };
        let regions = drawing.shared_regions();
        areas
            .iter()
            .filter_map(|area| self.state.area_rank(sketch, area, &regions))
            .collect()
    }

    /// Whether a drawing has lost the face it was laid on, and is sitting on
    /// the plane it last had rather than on anything the part still holds.
    pub fn is_adrift(&self, sketch: usize) -> bool {
        self.state.adrift.contains(&sketch)
    }

    pub fn scale(&self) -> f64 {
        self.state.scale()
    }

    pub fn has_scale(&self) -> bool {
        self.state.has_scale()
    }

    pub fn to_millimeters(&self, units: f64) -> f64 {
        self.state.to_millimeters(units)
    }

    /// What the geometry measures for a dimension target, right now.
    pub fn measured(&self, sketch: usize, target: larissa_sketch::DimensionTarget) -> Option<f64> {
        self.state.measured(sketch, target)
    }

    /// Whether a value on this target is kept as a readout rather than driving
    /// the drawing: what a click would record, asked before it.
    pub fn lays_as_readout(&self, sketch: usize, target: larissa_sketch::DimensionTarget) -> bool {
        self.state.lays_as_readout(sketch, target)
    }

    /// Creates a new part and writes it to `dir/<name>.lpart`.
    pub fn create_in(
        files: &impl Files,
        dir: &Path,
        name: impl Into<String>,
        now: DateTime<Utc>,
    ) -> Result<(Self, PathBuf), PartFileError> {
        let mut doc = Self::new(name, now);
        let (free, path) = file_name::free_in(files, dir, doc.name())?;
        doc.metadata.name = free;
        doc.save(files, &path, now)?;
        Ok((doc, path))
    }

    /// Writes the part at the end of a gesture, its design alone. `now` goes
    /// into the file and nowhere else: what a part carries in memory is still
    /// the hour it was built with.
    pub fn save(
        &self,
        files: &impl Files,
        path: &Path,
        now: DateTime<Utc>,
    ) -> Result<(), PartFileError> {
        self.write(files, path, now, Writing::AtRest)
    }

    /// Writes the part on the way out of it, with the geometry it is showing.
    ///
    /// Nothing more is coming to make that geometry stale, which is what a
    /// gesture could never say: the cache exists to save the replay at the
    /// next open, and writing it again at every stroke would cost more than
    /// the replay it saves.
    pub fn put_away(
        &self,
        files: &impl Files,
        path: &Path,
        now: DateTime<Utc>,
    ) -> Result<(), PartFileError> {
        self.write(files, path, now, Writing::PuttingAway)
    }

    fn write(
        &self,
        files: &impl Files,
        path: &Path,
        now: DateTime<Utc>,
        writing: Writing,
    ) -> Result<(), PartFileError> {
        if self.is_reference() {
            return Ok(());
        }
        if !file_name::is_a_part(path) {
            return Err(PartFileError::UnsupportedExtension(path.to_path_buf()));
        }
        let mut metadata = PartMetadata {
            modified_at: now,
            ..self.metadata.clone()
        };
        if self.history.has_marks() {
            metadata.schema_version = SCHEMA_VERSION;
        }
        let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options: zip::write::SimpleFileOptions = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        archive.start_file(METADATA_ENTRY, options)?;
        archive
            .write_all(serde_json::to_string_pretty(&metadata)?.as_bytes())
            .map_err(zip::result::ZipError::from)?;
        let design = design::laid_out(&self.history, &self.section_choices)?;
        let import = self.history.import();
        design::write(&mut archive, options, &design, import)?;
        if writing == Writing::PuttingAway {
            let texts = design.iter().map(|file| file.text().as_bytes());
            let print: Vec<&[u8]> = texts.chain(import.map(Import::bytes)).collect();
            geometry_cache::write(&mut archive, options, &self.state, &print)?;
        }

        if let Some(picture) = &self.picture {
            picture_entries::write(&mut archive, options, picture)?;
        }

        let bytes = archive.finish()?.into_inner();
        files.write(path, &bytes)?;
        Ok(())
    }

    pub fn load(files: &impl Files, path: &Path) -> Result<Self, PartFileError> {
        if !file_name::is_a_part(path) {
            return Err(PartFileError::UnsupportedExtension(path.to_path_buf()));
        }
        let bytes = files.read(path)?;
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
        let mut metadata: PartMetadata =
            serde_json::from_str(&read_entry(&mut archive, METADATA_ENTRY)?)?;
        if !(VERSION_WITH_NO_IMPORT..=SCHEMA_VERSION).contains(&metadata.schema_version) {
            return Err(PartFileError::UnsupportedVersion(metadata.schema_version));
        }

        let (history, design, section_choices) = design::read(&mut archive)?;
        let import = history.import();
        let least = match import {
            _ if history.has_marks() => SCHEMA_VERSION,
            Some(_) => VERSION_WITH_AN_IMPORT,
            None => VERSION_WITH_NO_IMPORT,
        };
        if metadata.schema_version < least {
            return Err(PartFileError::BrokenDesign);
        }
        // The marks may all be gone by the next save.
        if metadata.schema_version == SCHEMA_VERSION {
            metadata.schema_version = match import {
                Some(_) => VERSION_WITH_AN_IMPORT,
                None => VERSION_WITH_NO_IMPORT,
            };
        }
        let texts = design.iter().map(String::as_bytes);
        let print: Vec<&[u8]> = texts.chain(import.map(Import::bytes)).collect();
        // What is read otherwise than it was recorded is known by replaying.
        let cached = geometry_cache::read(&mut archive, &print);
        let state = match cached.filter(|_| history.is_read_as_recorded()) {
            Some(mut cached) => {
                cached.read_variables(&history);
                cached
            }
            None => {
                import.map(Import::body).transpose()?;
                PartState::rebuild(&history)
            }
        };

        Ok(Self {
            metadata,
            history,
            state,
            picture: picture_entries::read(&mut archive),
            section_choices,
            reference: None,
            holds: Holds::default(),
            version: 0,
        })
    }
}

pub(super) fn read_entry<R: Read + std::io::Seek>(
    archive: &mut zip::ZipArchive<R>,
    name: &str,
) -> Result<String, PartFileError> {
    let mut entry = archive
        .by_name(name)
        .map_err(|_| PartFileError::MissingEntry(name.to_string()))?;
    let mut text = String::new();
    entry
        .read_to_string(&mut text)
        .map_err(zip::result::ZipError::from)?;
    Ok(text)
}

#[cfg(test)]
use crate::history::Operation;
#[cfg(test)]
mod tests;
