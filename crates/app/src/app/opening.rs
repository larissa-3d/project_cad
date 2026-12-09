//! How a part comes to be open: made, read from its own file, or imported
//! from a STEP file another program wrote.

use std::path::PathBuf;

use larissa_part::PartDocument;

use super::CaoApp;
use crate::adapters::files::DiskFiles;
use crate::autosave::Autosave;
use crate::screens::extrusion::ExtrusionState;
use crate::screens::ribbon::Ribbon;
use crate::screens::sketch::SketchEditor;
use crate::screens::viewport::ViewportState;
use crate::screens::{self, OpenPart, Screen};
use crate::wording;

/// What a STEP file is named with, whichever program wrote it.
const STEP_EXTENSIONS: [&str; 2] = ["step", "stp"];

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

    /// The STEP file the system's dialog names, opened as a reference part.
    /// Left out of the recent parts, which list what this application keeps.
    pub(super) fn import_step(&mut self) {
        let Some(path) = self.file_dialogs.open_from(&STEP_EXTENSIONS) else {
            return;
        };
        match PartDocument::imported(&DiskFiles, &path, chrono::Utc::now()) {
            Ok(doc) => self.open_unremembered(doc, path),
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
