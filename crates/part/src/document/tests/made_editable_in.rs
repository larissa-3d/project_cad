//! Closes #1196 — the whole transcription is in
//! `crates/part/tests/an_import_is_made_a_part_of_its_own.rs` and
//! `crates/app/tests/making_an_import_editable.rs`; this is what is held of the
//! file a part made from an import is written in.
//! - An imported part made editable is saved as an `.lpart` whose first step is
//!   the import: at the path chosen, under the name of its file —
//!   `an_import_made_editable_is_written_where_it_is_asked_and_named_after_its_file`,
//!   `an_import_is_made_editable_in_a_part_file_in_capitals`
//! - the `.step` it came from is never written, nor any file that is not a
//!   part's — `an_import_is_never_made_editable_in_a_file_that_is_not_an_lpart`
//! - no part of the user's is lost to it —
//!   `an_import_made_editable_never_replaces_a_file_already_there`
//! - a file of several bodies, or a mesh, leaves no part behind it —
//!   `an_import_that_cannot_be_made_editable_writes_nothing`
//! - a write that fails is told apart from all of these, and leaves no part —
//!   `an_import_whose_part_cannot_be_written_says_so_and_leaves_no_part`
//! - an import refused stays the import it was, to be made editable at the next
//!   place chosen, which
//!   `an_import_whose_part_cannot_be_written_says_so_and_leaves_no_part` does;
//!   and each test above holds that the import it asks is as it was read

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use larissa_solid::{step, stl};

use super::{BOX_WITH_A_HOLE, at};
use crate::history::StepKind;
use crate::{FileError, Files, InMemoryFiles, NotEditable, NotMade, PartDocument, PartFileError};

const THE_STEP_FILE: &str = "/imports/box_with_a_hole.step";

const READ_AT: &str = "2026-12-23T09:00:00Z";
const MADE_AT: &str = "2026-12-23T10:00:00Z";

/// Files that note each write asked of them, and refuse them all once `full`.
#[derive(Default)]
struct Disk {
    files: InMemoryFiles,
    full: bool,
    writes: RefCell<Vec<PathBuf>>,
}

impl Files for Disk {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        self.files.read(path)
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        self.writes.borrow_mut().push(path.to_path_buf());
        if self.full {
            return Err(FileError::Interrupted(path.to_path_buf()));
        }
        self.files.write(path, bytes)
    }

    fn exists(&self, path: &Path) -> bool {
        self.files.exists(path)
    }
}

/// A disk that holds `bytes` at `path`, laid there before the test.
fn a_disk_holding(path: &Path, bytes: &[u8]) -> Disk {
    let disk = Disk::default();
    disk.files.write(path, bytes).expect("the file is laid");
    disk
}

/// The box with a hole, read from the STEP file `disk` holds.
fn the_import_on(disk: &Disk) -> PartDocument {
    PartDocument::imported(disk, Path::new(THE_STEP_FILE), at(READ_AT))
        .unwrap_or_else(|error| panic!("the STEP file does not open: {error:?}"))
}

fn the_step_file() -> (Disk, PartDocument) {
    let disk = a_disk_holding(Path::new(THE_STEP_FILE), BOX_WITH_A_HOLE);
    let import = the_import_on(&disk);
    (disk, import)
}

/// What `import` answers when it is made editable at `path`, once it is seen to
/// be, whatever the answer, as it was read.
fn made_editable_at(
    disk: &Disk,
    import: &PartDocument,
    path: &Path,
) -> Result<PartDocument, NotMade> {
    let before = format!("{import:?}");
    let outcome = import.made_editable_in(disk, path, at(MADE_AT));
    assert!(
        import.is_reference() && format!("{import:?}") == before,
        "asked to be made editable at {path:?}, the import is no longer as it was read"
    );
    outcome
}

fn assert_stands_on_the_box(part: &PartDocument, named: &str, which: &str) {
    let steps: Vec<StepKind> = part
        .history
        .steps()
        .iter()
        .map(|step| step.kind())
        .collect();
    assert_eq!(
        (
            part.name(),
            part.is_reference(),
            steps.as_slice(),
            part.stands_on_an_import(),
            part.metadata.schema_version,
        ),
        (
            named,
            false,
            [StepKind::Import].as_slice(),
            Some("box_with_a_hole.step"),
            2,
        ),
        "{which} is not the box imported, as (its name, whether it is read-only, its steps, \
         the file it stands on, its version)"
    );
}

#[test]
fn an_import_made_editable_is_written_where_it_is_asked_and_named_after_its_file() {
    for (file, named) in [
        ("Console.lpart", "Console"),
        ("Console v1.2.lpart", "Console v1.2"),
    ] {
        let (disk, import) = the_step_file();
        let path = Path::new("/parts/brackets").join(file);

        let part = made_editable_at(&disk, &import, &path)
            .unwrap_or_else(|why| panic!("the box is not made editable in {file}: {why:?}"));

        assert_eq!(
            *disk.writes.borrow(),
            std::slice::from_ref(&path),
            "making a part in {file} does not write that file once, and it alone"
        );
        let opened = PartDocument::load(&disk, &path)
            .unwrap_or_else(|error| panic!("the part in {file} does not open: {error:?}"));
        assert_stands_on_the_box(&part, named, "the part given back");
        assert_stands_on_the_box(&opened, named, "the part in the file");
        assert_eq!(
            opened.metadata.id, part.metadata.id,
            "the part given back is not the one {file} holds"
        );
        assert_eq!(
            (opened.metadata.created_at, opened.metadata.modified_at),
            (at(MADE_AT), at(MADE_AT)),
            "{file} is not stamped with the hour it was made at"
        );
    }
}

#[test]
fn an_import_is_made_editable_in_a_part_file_in_capitals() {
    let (disk, import) = the_step_file();
    let path = Path::new("/parts/CONSOLE.LPART");

    made_editable_at(&disk, &import, path)
        .unwrap_or_else(|why| panic!("a part file in capitals is refused: {why:?}"));

    let opened = PartDocument::load(&disk, path)
        .unwrap_or_else(|error| panic!("the part in capitals does not open: {error:?}"));
    assert_stands_on_the_box(&opened, "CONSOLE", "the part in the file");
}

#[test]
fn an_import_is_never_made_editable_in_a_file_that_is_not_an_lpart() {
    for path in [
        THE_STEP_FILE,
        "/parts/Console.step",
        "/parts/Console.stl",
        "/parts/Console.lpart.zip",
        "/parts/Console",
        "/parts/.lpart",
    ] {
        let (disk, import) = the_step_file();
        let path = Path::new(path);

        let outcome = made_editable_at(&disk, &import, path);

        assert!(
            matches!(&outcome, Err(NotMade::NotAPart(at)) if at == path),
            "made editable in {path:?}, the import answers {outcome:?}"
        );
        assert_eq!(
            *disk.writes.borrow(),
            [] as [PathBuf; 0],
            "{path:?} is refused, and a file is written all the same"
        );
        assert!(
            disk.read(Path::new(THE_STEP_FILE)).expect("it is there") == BOX_WITH_A_HOLE,
            "{path:?} is refused, and the STEP file is no longer what it was"
        );
    }
}

#[test]
fn an_import_made_editable_never_replaces_a_file_already_there() {
    let (disk, import) = the_step_file();
    let (_, path) =
        PartDocument::create_in(&disk.files, Path::new("/parts"), "Console", at(READ_AT))
            .unwrap_or_else(|error| panic!("the part already there is not laid: {error:?}"));
    let already_there = disk.read(&path).expect("the part already there");

    let outcome = made_editable_at(&disk, &import, &path);

    assert!(
        matches!(&outcome, Err(NotMade::Taken(at)) if *at == path),
        "made editable where a part already stands, the import answers {outcome:?}"
    );
    assert_eq!(
        *disk.writes.borrow(),
        [] as [PathBuf; 0],
        "the place is taken, and a file is written all the same"
    );
    assert!(
        disk.read(&path).expect("it is still there") == already_there,
        "the part already there is no longer what it was"
    );
}

#[test]
fn an_import_that_cannot_be_made_editable_writes_nothing() {
    let (_, the_box) = the_step_file();
    let body = the_box.body();
    let two_boxes = step::of_bodies(&[body.clone(), body.clone()], 1.0)
        .expect("two boxes are written to one STEP file");
    let triangles = stl::of(body, 0.02, 1.0).expect("the box is written to STL");
    let stl_file = Path::new("/imports/box_with_a_hole.stl");
    let path = Path::new("/parts/Console.lpart");

    let on_two_bodies = a_disk_holding(Path::new(THE_STEP_FILE), two_boxes.as_bytes());
    let two_bodies = the_import_on(&on_two_bodies);
    let on_a_mesh = a_disk_holding(stl_file, &triangles);
    let mesh = PartDocument::imported_stl(&on_a_mesh, stl_file, 1.0, at(READ_AT))
        .unwrap_or_else(|error| panic!("the STL file does not open: {error:?}"));

    for (disk, import, expected) in [
        (on_two_bodies, two_bodies, NotEditable::SeveralBodies(2)),
        (on_a_mesh, mesh, NotEditable::Triangles),
    ] {
        let outcome = made_editable_at(&disk, &import, path);

        assert!(
            matches!(&outcome, Err(NotMade::NotEditable(why)) if *why == expected),
            "an import refused for {expected:?} answers {outcome:?}"
        );
        assert_eq!(
            *disk.writes.borrow(),
            [] as [PathBuf; 0],
            "an import refused for {expected:?} writes a file all the same"
        );
    }
}

#[test]
fn an_import_whose_part_cannot_be_written_says_so_and_leaves_no_part() {
    let (mut disk, import) = the_step_file();
    disk.full = true;
    let path = Path::new("/parts/Console.lpart");

    let outcome = made_editable_at(&disk, &import, path);

    assert!(
        matches!(
            &outcome,
            Err(NotMade::File(PartFileError::File(FileError::Interrupted(at)))) if at == path
        ),
        "made editable on a full disk, the import answers {outcome:?}"
    );
    assert_eq!(
        *disk.writes.borrow(),
        [path],
        "the part is not tried once, where it was asked"
    );
    assert!(
        !disk.exists(path),
        "a full disk is left a part all the same"
    );

    disk.full = false;
    let part = made_editable_at(&disk, &import, path)
        .unwrap_or_else(|why| panic!("with room again, the box is not made editable: {why:?}"));
    assert_stands_on_the_box(&part, "Console", "the part made once there is room");
}
