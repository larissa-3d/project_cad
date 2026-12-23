//! How a part comes to be open: made, read from its own file, imported from a
//! STEP or an STL file another program wrote, or made from such an import.

use std::path::{Path, PathBuf};

use larissa_part::library::name_of;
use larissa_part::{Files, PartDocument, PartFileError, is_a_part, is_a_step};

use super::CaoApp;
use super::unit_question::UnitAsked;
use crate::adapters::files::DiskFiles;
use crate::autosave::Autosave;
use crate::lang::Catalogue;
use crate::screens::extrusion::ExtrusionState;
use crate::screens::ribbon::Ribbon;
use crate::screens::sketch::SketchEditor;
use crate::screens::viewport::ViewportState;
use crate::screens::{self, OpenPart, Screen};
use crate::wording;

/// What a STEP file is named with, whichever program wrote it, then an STL.
const IMPORTED_EXTENSIONS: [&str; 3] = ["step", "stp", "stl"];
const PART_EXTENSION: &str = "lpart";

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

    /// The file at `path`, wherever it was named from: a STEP is imported, and
    /// any other is read as a part of one's own, which declines what is none.
    pub(super) fn open_part(&mut self, path: PathBuf) {
        if is_a_step(&path) {
            self.import_step(path);
            return;
        }
        match PartDocument::load(&DiskFiles, &path) {
            Ok(doc) => self.open_document(doc, path),
            Err(err) => self.error = Some(wording::part_file::say(self.remembered.lang(), &err)),
        }
    }

    /// The STEP or STL file the system's dialog names, told apart by its
    /// extension in either case, opened as a reference part: a STEP at once,
    /// an STL once the unit of its numbers is answered.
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
        self.import_step(path);
    }

    fn import_step(&mut self, path: PathBuf) {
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
    ///
    /// Remembered only under a name `open_part` imports again: an STL would
    /// have to be asked its unit once more.
    fn open_imported(&mut self, imported: Result<PartDocument, PartFileError>, path: PathBuf) {
        match imported {
            Ok(doc) => {
                if is_a_step(&path) {
                    self.open_document(doc, path);
                } else {
                    self.open_unremembered(doc, path);
                }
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

    /// The import on screen made a part of its own, written where the user
    /// chooses, then opened in its place. The import gives way only once the
    /// part is on the disk: until then a refusal leaves it as it was.
    pub(super) fn make_editable(&mut self) {
        let Screen::PartOpened(part) = &mut self.screen else {
            return;
        };
        let Some(path) = self.file_dialogs.save_to(part.doc.name(), PART_EXTENSION) else {
            return;
        };
        match written_editable(&part.doc, &path, self.remembered.lang()) {
            Ok(doc) => {
                let seen = std::mem::take(&mut part.viewport);
                self.explorer.went_stale();
                self.open_document(doc, path);
                if let Screen::PartOpened(part) = &mut self.screen {
                    part.viewport.stand_as(&seen);
                }
            }
            Err(refusal) => self.error = Some(refusal),
        }
    }

    /// A STEP is remembered by its file's name, whose extension tells it from
    /// a part of one's own called the same.
    fn open_document(&mut self, doc: PartDocument, path: PathBuf) {
        let name = match path.file_name() {
            Some(file) if is_a_step(&path) => file.to_string_lossy(),
            _ => doc.name().into(),
        };
        let failure = self
            .remembered
            .remember_part(&path, &name, chrono::Utc::now());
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

/// The part `import` is made into, named after the file at `path` and written
/// there, or why it is not.
///
/// A file already there is refused even though the system's dialog asked before
/// replacing one: it asked of the name as typed, and the extension added since
/// may have made it another part's.
fn written_editable(
    import: &PartDocument,
    path: &Path,
    lang: &Catalogue,
) -> Result<PartDocument, String> {
    if !is_a_part(path) {
        return Err(wording::making_editable::not_a_part_s_path(lang, path));
    }
    let refused = |err: PartFileError| wording::part_file::say(lang, &err);
    if DiskFiles.exists(path) {
        return Err(refused(PartFileError::NameTaken(path.to_path_buf())));
    }
    let now = chrono::Utc::now();
    let mut part = import
        .made_editable(now)
        .map_err(|why| wording::making_editable::why_not(lang, why))?;
    part.metadata.name = name_of(path);
    part.put_away(&DiskFiles, path, now).map_err(refused)?;
    Ok(part)
}
