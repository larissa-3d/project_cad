//! What a part file is from version 1 of the format on: a `.lpart`, written at
//! version 1, and nothing else opened as one.
//!
//! Closes #1148.
//! - A part is saved and read as `.lpart`, at version 1 —
//!   `a_new_part_is_written_as_lpart_and_opens_from_there`,
//!   `a_part_is_written_at_version_1_of_the_format`; and the library lists a
//!   folder's `.lpart` files as its parts —
//!   `the_library_lists_the_lpart_files_of_a_folder_as_its_parts`
//! - A file with another extension, or a version above the current one, is
//!   refused with a named error —
//!   `a_part_file_under_another_extension_is_refused_naming_its_path`,
//!   `a_part_from_a_later_version_of_the_format_is_refused_naming_that_version`
//! - The migration crate exists with its chain and a test that migrates a
//!   hand-written file through a stub step — no test: here; held by
//!   `a_hand_written_version_1_file_is_brought_to_version_2_through_a_stub_step`,
//!   in `crates/migrate/tests/a_file_is_brought_to_the_current_version.rs`,
//!   where the criterion is transcribed again with the rest of the chain's
//!   behaviour
//! - The documents name `.lpart` and `.lassem`; none names `.caopart` — no
//!   test: a sweep of the documents, checked by grep; nothing an assertion
//!   here reaches
//! - `cargo test --workspace` is green — no test: it is the CI's run of the
//!   whole workspace on the pushed branch, not an assertion
//! - found in review: the guards that hold the format as written on disk,
//!   whatever its version, are written again on files of version 1 — the face
//!   numbers a blend of several edges writes, and a part written by the `zip`
//!   crate still opening after a bump of it — no test: here; held in
//!   `crates/part/tests/a_part_with_a_blend_of_several_edges_opens.rs` and
//!   `crates/part/tests/a_part_saved_by_an_older_zip_opens.rs`, beside their
//!   fixtures
//! - found in review: a step of the chain that hands back no JSON object is
//!   refused by name — no test: here; held in
//!   `crates/migrate/tests/a_file_is_brought_to_the_current_version.rs`
//! - found in review: the sentence for a file refused for its extension names
//!   its path — no test: here; held in
//!   `crates/app/src/wording/part_file/tests.rs`, where the interface's
//!   sentences are read

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use larissa_part::{Entry, FileError, Files, Folders, PartDocument, PartFileError, SCHEMA_VERSION};

#[derive(Default)]
struct Memory(RefCell<BTreeMap<PathBuf, Vec<u8>>>);

impl Files for Memory {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        self.0
            .borrow()
            .get(path)
            .cloned()
            .ok_or_else(|| FileError::Absent(path.to_path_buf()))
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        self.0
            .borrow_mut()
            .insert(path.to_path_buf(), bytes.to_vec());
        Ok(())
    }

    fn exists(&self, path: &Path) -> bool {
        self.0.borrow().contains_key(path)
    }
}

impl Folders for Memory {
    fn entries(&self, folder: &Path) -> Result<Vec<Entry>, FileError> {
        Ok(self
            .0
            .borrow()
            .keys()
            .filter(|path| path.parent() == Some(folder))
            .map(|path| Entry {
                path: path.clone(),
                folder: false,
            })
            .collect())
    }

    fn create(&self, folder: &Path) -> Result<(), FileError> {
        panic!("the library is only read here, and {folder:?} was about to be made")
    }

    fn rename(&self, from: &Path, _to: &Path) -> Result<(), FileError> {
        panic!("the library is only read here, and {from:?} was about to be renamed")
    }

    fn discard(&self, path: &Path) -> Result<(), FileError> {
        panic!("the library is only read here, and {path:?} was about to be discarded")
    }
}

fn at_nine() -> chrono::DateTime<chrono::Utc> {
    "2026-12-09T09:00:00Z".parse().expect("a date")
}

fn a_part_written_at(files: &Memory, path: &Path) {
    PartDocument::new("Support", at_nine())
        .save(files, path, at_nine())
        .expect("the part is written");
}

#[test]
fn a_new_part_is_written_as_lpart_and_opens_from_there() {
    let files = Memory::default();

    let (created, path) =
        PartDocument::create_in(&files, Path::new("/parts"), "Support", at_nine())
            .expect("a new part is written");
    let reopened =
        PartDocument::load(&files, &path).expect("the new part opens from where it was written");

    assert_eq!(path, Path::new("/parts/Support.lpart"));
    assert_eq!(
        reopened.metadata.id, created.metadata.id,
        "{path:?} opened as another part than the one written there",
    );
}

#[test]
fn a_part_is_written_at_version_1_of_the_format() {
    let files = Memory::default();
    let path = Path::new("/parts/Support.lpart");
    a_part_written_at(&files, path);

    let reopened = PartDocument::load(&files, path).expect("the part opens");

    assert_eq!(
        reopened.metadata.schema_version, 1,
        "a part is written at version {} of the format, not 1",
        reopened.metadata.schema_version,
    );
}

#[test]
fn the_library_lists_the_lpart_files_of_a_folder_as_its_parts() {
    let files = Memory::default();
    a_part_written_at(&files, Path::new("/parts/Support.lpart"));
    a_part_written_at(&files, Path::new("/parts/Bride.lpart"));
    files
        .write(Path::new("/parts/notes.txt"), b"not a part")
        .expect("a note is laid beside the parts");

    let library =
        larissa_part::library::read(&files, Path::new("/parts")).expect("the folder reads");
    let parts: Vec<(&str, &Path)> = library
        .parts
        .iter()
        .map(|part| (part.name.as_str(), part.path.as_path()))
        .collect();

    assert_eq!(
        parts,
        [
            ("Bride", Path::new("/parts/Bride.lpart")),
            ("Support", Path::new("/parts/Support.lpart")),
        ],
    );
}

#[test]
fn a_part_file_under_another_extension_is_refused_naming_its_path() {
    let files = Memory::default();
    let written = Path::new("/parts/Support.lpart");
    a_part_written_at(&files, written);
    let renamed = Path::new("/parts/Support.zip");
    files
        .write(renamed, &files.read(written).expect("the part was written"))
        .expect("the part is copied under another extension");

    let refused = PartDocument::load(&files, renamed).map(|part| part.name().to_owned());

    assert!(
        matches!(&refused, Err(PartFileError::UnsupportedExtension(path)) if path == renamed),
        "a part file named {renamed:?} came back as {refused:?}",
    );
}

#[test]
fn a_part_from_a_later_version_of_the_format_is_refused_naming_that_version() {
    let files = Memory::default();
    let path = Path::new("/parts/Support.lpart");
    a_part_written_at(&files, path);
    let mut later = PartDocument::load(&files, path).expect("the part opens");
    later.metadata.schema_version = SCHEMA_VERSION + 1;
    later
        .save(&files, path, at_nine())
        .expect("the part is written again, at the version after the current one");

    let refused = PartDocument::load(&files, path).map(|part| part.name().to_owned());

    assert!(
        matches!(refused, Err(PartFileError::UnsupportedVersion(version)) if version == SCHEMA_VERSION + 1),
        "a part at version {} of the format, the current one being {SCHEMA_VERSION}, came back as \
         {refused:?}",
        SCHEMA_VERSION + 1,
    );
}
