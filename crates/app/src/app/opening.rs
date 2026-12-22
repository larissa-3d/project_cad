//! How a part comes to be open: made, read from its own file, or imported
//! from a STEP or an STL file another program wrote.

use std::path::PathBuf;

use larissa_part::{PartDocument, PartFileError};

use super::CaoApp;
use super::unit_question::UnitAsked;
use crate::adapters::files::DiskFiles;
use crate::autosave::Autosave;
use crate::screens::extrusion::ExtrusionState;
use crate::screens::ribbon::Ribbon;
use crate::screens::sketch::SketchEditor;
use crate::screens::viewport::ViewportState;
use crate::screens::{self, OpenPart, Screen};
use crate::wording;

/// What a STEP file is named with, whichever program wrote it, then an STL.
const IMPORTED_EXTENSIONS: [&str; 3] = ["step", "stp", "stl"];

impl CaoApp {
    pub(super) fn create_new_part(&mut self, name: String, folder: PathBuf) {
        if self.remembered.projects_dir().is_none() {
            self.error = Some(wording::storage::nowhere_to_keep_settings(
                self.remembered.lang(),
            ));
            return;
        }
        match PartDocument::create_in(&DiskFiles, &folder, name, chrono::Utc::now()) {
            Ok((doc, path)) => {
                self.explorer.went_stale();
                self.open_document(doc, path)
            }
            Err(err) => self.error = Some(wording::part_file::say(self.remembered.lang(), &err)),
        }
    }

    pub(super) fn open_part(&mut self, path: PathBuf) {
        match PartDocument::load(&DiskFiles, &path) {
            Ok(doc) => self.open_document(doc, path),
            Err(err) => self.error = Some(wording::part_file::say(self.remembered.lang(), &err)),
        }
    }

    /// The STEP or STL file the system's dialog names, told apart by its
    /// extension in either case, opened as a reference part: a STEP at once,
    /// an STL once the unit of its numbers is answered. Left out of the
    /// recent parts, which list what this application keeps.
    pub(super) fn import(&mut self) {
        let Some(path) = self.file_dialogs.open_from(&IMPORTED_EXTENSIONS) else {
            return;
        };
        let is_stl = path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("stl"));
        if is_stl {
            self.unit_asked = Some(UnitAsked::of(path));
            return;
        }
        let imported = PartDocument::imported(&DiskFiles, &path, chrono::Utc::now());
        self.open_imported(imported, path);
    }

    /// The STL file at `path`, each of its numbers worth
    /// `millimetres_per_unit` millimetres, opened as a reference part.
    pub(super) fn import_stl(&mut self, path: PathBuf, millimetres_per_unit: f64) {
        let now = chrono::Utc::now();
        let imported = PartDocument::imported_stl(&DiskFiles, &path, millimetres_per_unit, now);
        self.open_imported(imported, path);
    }

    /// A part of several bodies opens framed on all of them: another program
    /// placed them, and one out of the view would read as missing.
    fn open_imported(&mut self, imported: Result<PartDocument, PartFileError>, path: PathBuf) {
        match imported {
            Ok(doc) => {
                self.open_unremembered(doc, path);
                if let Screen::PartOpened(part) = &mut self.screen {
                    let OpenPart { doc, viewport, .. } = &mut **part;
                    if doc.bodies().len() > 1 {
                        viewport.frame_the_part(doc.bodies());
                    }
                }
            }
            Err(err) => self.error = Some(wording::part_file::say(self.remembered.lang(), &err)),
        }
    }

    fn open_document(&mut self, doc: PartDocument, path: PathBuf) {
        let failure = self
            .remembered
            .remember_part(&path, doc.name(), chrono::Utc::now());
        self.open_unremembered(doc, path);
        let lang = self.remembered.lang();
        self.error = failure.as_ref().map(|err| wording::storage::say(lang, err));
    }

    fn open_unremembered(&mut self, doc: PartDocument, path: PathBuf) {
        self.error = None;
        self.screen = Screen::PartOpened(Box::new(OpenPart {
            doc,
            path,
            autosave: Autosave::default(),
            viewport: ViewportState::default(),
            editor: SketchEditor::default(),
            extrusion: ExtrusionState::default(),
            blend: Default::default(),
            ribbon: Ribbon::new(),
            variables: screens::variables::VariablesPanel::default(),
            title_bar: Default::default(),
        }));
    }
}
