//! An import made a part of its own: the STEP file another program wrote is
//! the first step of a part, kept in it byte for byte, and what is done next
//! stands on the body that file gives.
//!
//! Closes #1196 — the part document's half; the whole transcription is in
//! `crates/app/tests/making_an_import_editable.rs`, where the bullets the
//! interface alone can hold name their tests.
//! - An imported part made editable is saved as an `.lpart` whose first step is
//!   the import, and reopening it gives the same body: the same volume and face
//!   count — made editable, the part is no reference any more, and its history
//!   is the import alone, named by its file, which replayed gives the body the
//!   file holds —
//!   `an_import_made_editable_is_a_part_whose_first_step_is_the_import`; saved
//!   and opened again, with the geometry it was showing or without —
//!   `an_import_saved_and_reopened_gives_the_same_volume_and_the_same_faces`;
//!   where it is saved is asked by the interface
//! - A sketch on a face of the imported body, extruded, gives the expected
//!   volume — `a_square_raised_on_a_face_of_an_import_adds_its_volume`,
//!   `a_square_cut_in_a_face_of_an_import_takes_its_volume`
//! - A version-1 part opens unchanged — a part with no import is still written
//!   as version 1, and only one that has an import says 2 —
//!   `a_part_with_an_import_says_version_2_and_one_without_says_version_1`; a
//!   file of version 1 written before this issue is opened in
//!   `a_part_saved_by_an_older_zip_opens.rs`
//! - a part with an import step is refused by name by a reader of version 1 —
//!   no test: that reader is an application already released, which nothing
//!   here runs. It refuses any version but 1 by its number, and the bullet above
//!   holds that such a part says 2; the sentence it is told with is held in
//!   `crates/app/src/wording/part_file/tests.rs`
//! - The interface marks the import and the steps on it as experimental — no
//!   test: here; held in `crates/app/tests/making_an_import_editable.rs` by
//!   `the_import_and_every_step_on_it_say_they_are_experimental`. What the
//!   interface asks to know it, the name of the file a part stands on, is held
//!   by the first bullet
//!
//! What the issue says must not break:
//! - #1185: an imported part that was not made editable stays read-only and is
//!   never written — no test: held as it was in
//!   `a_step_file_opens_as_a_reference_part.rs`, left untouched
//! - Old `.lpart` files open unchanged — no test: held as it was in
//!   `a_part_saved_by_an_older_zip_opens.rs`, left untouched
//!
//! From the issue's "What it does", and from the design written on it:
//! - the `.step` it came from is never written —
//!   `a_part_is_never_written_over_a_file_that_is_not_an_lpart`
//! - `design/import-0/` holds the STEP file verbatim and its original name —
//!   `the_archive_holds_the_step_file_byte_for_byte_and_its_name`,
//!   `a_file_name_that_climbs_out_of_its_folder_is_only_a_label`,
//!   `a_part_on_an_import_renamed_keeps_its_step_file`
//! - the import is always the first step —
//!   `an_import_out_of_first_place_or_in_a_version_1_part_is_a_broken_design`,
//!   `compacting_a_part_on_an_import_keeps_the_import_first`; undone past or
//!   dropped by what is drawn after an undo, it would leave a part that has
//!   lost its STEP file —
//!   `an_import_is_neither_undone_nor_rewound_past`,
//!   `a_step_undone_then_another_drawn_leaves_the_import_first`,
//!   `a_part_undone_to_its_import_then_saved_still_holds_its_step_file`;
//!   put in further down, it would leave a file that does not open again, over
//!   the one that did —
//!   `an_import_applied_to_a_part_already_begun_is_not_taken`,
//!   `an_import_put_in_after_a_step_is_not_taken`,
//!   `an_import_recorded_in_a_history_already_begun_is_not_taken`,
//!   `a_step_is_not_rewritten_as_an_import`,
//!   `a_gesture_holding_an_import_is_not_taken`; and a part with nothing done
//!   to it takes one as its first step, being from then on a part of version 2 —
//!   `an_import_applied_to_a_part_with_no_step_is_its_first_step`
//! - opening the part reads the STEP text again —
//!   `a_part_whose_step_file_is_missing_or_damaged_refuses_to_open_and_says_why`;
//!   up to a length, past which a file is neither made a part nor read from
//!   one, so that no part is written that would not open again —
//!   `a_step_file_too_long_for_a_part_is_not_made_editable`,
//!   `a_part_whose_step_file_is_too_long_does_not_open`
//! - `geometry.json` caches the result as for any part —
//!   `a_step_file_changed_in_the_archive_leaves_the_cache_behind`; that a part
//!   opened on its cache has not read the file again, and that a replay reads
//!   it once, are held in `crates/part/src/history/import/tests.rs`, and that a
//!   file the reader no longer takes is kept by a part opened on its cache in
//!   `crates/part/src/document/tests.rs`
//! - the steps after the import build on its body — an edge of it is chamfered,
//!   `an_edge_of_an_import_is_chamfered`; the first length typed does not
//!   rescale it,
//!   `the_first_length_typed_on_an_import_moves_the_drawing_and_not_the_scale`;
//!   a step on it is undone and redone, or raised again when a variable
//!   changes, on the face it was drawn on —
//!   `a_square_raised_on_a_face_of_an_import_is_undone_and_redone`,
//!   `a_variable_changed_raises_again_what_stands_on_an_import`;
//!   and an import whose corner stands off its own edges, as another CAD
//!   program may write it, is cut and reopened like any other —
//!   `an_import_off_its_own_edges_is_cut_and_reopened_with_the_same_faces`.
//!   Each holds live, then reopened with no geometry in the archive, then with
//!   it. All find the faces of the import by number: that the reader gives a
//!   file the same numbers at each reading is held in
//!   `crates/solid/tests/a_part_read_from_step.rs`
//! - a file in another unit is a part in millimetres, its scale set by the
//!   import — `a_file_in_inches_made_editable_measures_the_same_in_millimetres`
//! - a file of several bodies, out of the issue's scope, and a mesh, which is
//!   no STEP file, are not made editable, and the answer says which it is —
//!   `an_import_of_two_bodies_or_a_mesh_says_why_it_is_not_made_editable`
//! - the part is written at the path chosen, under the name of its file; a path
//!   that is no `.lpart`'s, a file already there, an import that cannot be made
//!   editable and a write that fails are each told apart, and none of them
//!   writes a part — no test: here; held in
//!   `crates/part/src/document/tests/made_editable_in.rs`, over files kept in
//!   memory

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use glam::{DVec2, DVec3};
use larissa_part::history::{
    BlendShape, ExtrusionMode, FaceAnchor, Operation, PointRef, Step, StepKind,
};
use larissa_part::{
    DimensionOutcome, Entry, FileError, Files, Folders, Formula, NotEditable, Outcome,
    PartDocument, PartFileError, PartState, VariableChange, VariableId, library,
};
use larissa_sketch::{DimensionTarget, LengthOutcome, SegmentId, WorkPlane};
use larissa_solid::{Body, EdgeName, step, stl};
use serde_json::{Value, json};

/// FreeCAD's box of 40 by 30 by 20 mm, bored through along Z by a hole of
/// radius 6: six planes and a cylinder.
const BOX_WITH_A_HOLE: &[u8] =
    include_bytes!("../../solid/tests/fixtures/a_box_with_a_hole_exported_by_freecad.step");

const BOX_WITH_A_HOLE_VOLUME: f64 = 40.0 * 30.0 * 20.0 - PI * 6.0 * 6.0 * 20.0;

const BOX_WITH_A_HOLE_FACES: usize = 7;

/// Open CASCADE's box of 52.4 by 31.7 by 12.3 mm, bored through along Z by a
/// hole of radius 4.35, its numbers written in inches.
const BOX_WITH_A_HOLE_IN_INCHES: &[u8] = include_bytes!(
    "../../solid/tests/fixtures/a_box_with_a_hole_written_the_way_open_cascade_writes_it_in_inches.step"
);

/// How far apart two measures of one exact body may stand, relative to their
/// size: a billionth, the kernel's own.
const EXACT: f64 = 1e-9;

/// Where the parts below are written.
const PART: &str = "/parts/Bracket.lpart";

const METADATA_ENTRY: &str = "part.json";
const INDEX_ENTRY: &str = "design/history.json";
const OPENING_ENTRY: &str = "design/import-0/steps.json";
const SOURCE_ENTRY: &str = "design/import-0/source.step";
const GEOMETRY_ENTRY: &str = "geometry.json";

/// One byte more than the longest STEP file a part takes, 256 MiB.
const TOO_LONG: usize = 256 * 1024 * 1024 + 1;

/// Files that never leave the process.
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
            .paths()
            .into_iter()
            .filter(|path| path.parent() == Some(folder))
            .map(|path| Entry {
                path,
                folder: false,
            })
            .collect())
    }

    fn create(&self, folder: &Path) -> Result<(), FileError> {
        panic!("a part is only renamed here, and {folder:?} was about to be made")
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<(), FileError> {
        let bytes = self.read(from)?;
        self.0.borrow_mut().remove(from);
        self.write(to, &bytes)
    }

    fn discard(&self, path: &Path) -> Result<(), FileError> {
        panic!("a part is only renamed here, and {path:?} was about to be discarded")
    }
}

impl Memory {
    fn paths(&self) -> Vec<PathBuf> {
        self.0.borrow().keys().cloned().collect()
    }
}

fn at(text: &str) -> DateTime<Utc> {
    text.parse().expect("a date")
}

/// The part a STEP file of that name opens as.
fn imported(file: &str, bytes: &[u8]) -> PartDocument {
    let path = Path::new("/imports").join(file);
    let files = Memory::default();
    files.write(&path, bytes).expect("the file is laid down");
    PartDocument::imported(&files, &path, at("2026-12-23T09:00:00Z"))
        .unwrap_or_else(|error| panic!("{file} does not open: {error:?}"))
}

fn made_editable(import: &PartDocument) -> PartDocument {
    import
        .made_editable(at("2026-12-23T10:00:00Z"))
        .unwrap_or_else(|why| panic!("{} is not made editable: {why:?}", import.name()))
}

/// The part made of FreeCAD's box, the import its only step.
fn on_the_box_with_a_hole() -> PartDocument {
    made_editable(&imported("box_with_a_hole.step", BOX_WITH_A_HOLE))
}

/// The faces a body answers to: each number a step gave that a face of it
/// still carries, and each piece a cut parted from a face.
fn faces(body: &Body) -> usize {
    let numbered = (0..body.faces_end())
        .filter(|&face| body.has_face(face))
        .count();
    numbered + body.pieces().len()
}

fn assert_is_the_box_with_a_hole(body: &Body, when: &str) {
    assert!(
        (body.volume() - BOX_WITH_A_HOLE_VOLUME).abs() <= EXACT * BOX_WITH_A_HOLE_VOLUME,
        "{when}, the part holds {} mm³, not the {BOX_WITH_A_HOLE_VOLUME} mm³ of the box imported",
        body.volume()
    );
    assert_eq!(
        faces(body),
        BOX_WITH_A_HOLE_FACES,
        "{when}, the part does not answer to the faces of the box imported"
    );
}

fn step_kinds(part: &PartDocument) -> Vec<StepKind> {
    part.history.steps().iter().map(Step::kind).collect()
}

fn a_sketch_on(plane: WorkPlane) -> Operation {
    Operation::CreateSketch { plane, on: None }
}

/// A sketch on the ground and a rectangle in it: two operations.
fn draw_a_rectangle(part: &mut PartDocument) {
    part.apply(a_sketch_on(WorkPlane::XY));
    part.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::new(30.0, 20.0)),
        construction: false,
    });
}

#[test]
fn an_import_made_editable_is_a_part_whose_first_step_is_the_import() {
    let import = imported("box_with_a_hole.step", BOX_WITH_A_HOLE);

    let part = made_editable(&import);

    assert!(
        !part.is_reference(),
        "a part made editable is still a reference, which nothing edits or writes"
    );
    assert_eq!(
        step_kinds(&part),
        [StepKind::Import],
        "the import is not the one step of the part"
    );
    assert_eq!(
        part.stands_on_an_import(),
        Some("box_with_a_hole.step"),
        "the part does not name the file it stands on"
    );
    assert_eq!(
        PartDocument::new("Bracket", at("2026-12-23T09:00:00Z")).stands_on_an_import(),
        None,
        "a part drawn here is taken for one that stands on an import"
    );
    assert_is_the_box_with_a_hole(part.body(), "made editable");
    assert_is_the_box_with_a_hole(
        &PartState::rebuild(&part.history).body,
        "replayed from its history",
    );
}

#[test]
fn a_file_in_inches_made_editable_measures_the_same_in_millimetres() {
    let expected = (52.4 * 31.7 - PI * 4.35 * 4.35) * 12.3;

    let part = made_editable(&imported("box_in_inches.step", BOX_WITH_A_HOLE_IN_INCHES));

    assert!(
        part.has_scale(),
        "the scale is left to the first length typed, which would resize the body imported"
    );
    let millimetres_per_unit = part.to_millimeters(1.0);
    let measured = part.body().volume() * millimetres_per_unit.powi(3);
    assert!(
        (measured - expected).abs() <= EXACT * expected,
        "the box in inches measures {measured} mm³, not {expected} mm³, \
         at {millimetres_per_unit} mm to the unit"
    );
    assert!(
        (millimetres_per_unit - 1.0).abs() <= EXACT,
        "a unit of the part is worth {millimetres_per_unit} mm"
    );
}

#[test]
fn an_import_of_two_bodies_or_a_mesh_says_why_it_is_not_made_editable() {
    let now = at("2026-12-23T10:00:00Z");
    let one = imported("box_with_a_hole.step", BOX_WITH_A_HOLE);
    let other = imported("box_in_inches.step", BOX_WITH_A_HOLE_IN_INCHES);
    let text = step::of_bodies(&[one.body().clone(), other.body().clone()], 1.0)
        .expect("the two boxes are written to one STEP file");
    let two_bodies = imported("two_boxes.step", text.as_bytes());
    assert_eq!(two_bodies.bodies().len(), 2, "a file of two solids");

    let files = Memory::default();
    let path = Path::new("/imports/box_with_a_hole.stl");
    let triangles = stl::of(one.body(), 0.02, 1.0).expect("the box is written to STL");
    files
        .write(path, &triangles)
        .expect("the mesh is laid down");
    let mesh = PartDocument::imported_stl(&files, path, 1.0, now)
        .unwrap_or_else(|error| panic!("the box's STL does not open: {error:?}"));

    assert_eq!(
        two_bodies.made_editable(now).err(),
        Some(NotEditable::SeveralBodies(2))
    );
    assert_eq!(mesh.made_editable(now).err(), Some(NotEditable::Triangles));
}

#[test]
fn an_import_is_neither_undone_nor_rewound_past() {
    let mut part = on_the_box_with_a_hole();

    assert!(
        !part.history.can_undo(),
        "undo is offered on the import alone"
    );
    assert!(!part.undo(), "the import is undone");
    assert_is_the_box_with_a_hole(part.body(), "undone with the import alone");

    part.rewind_to(0);
    assert_is_the_box_with_a_hole(part.body(), "rewound to the start");

    draw_a_rectangle(&mut part);
    assert_eq!(
        [part.undo(), part.undo(), part.undo()],
        [true, true, false],
        "undo takes back a sketch and its rectangle, and stops at the import"
    );
    assert!(part.sketches().is_empty(), "the sketch is not undone");
    assert_is_the_box_with_a_hole(part.body(), "undone down to the import");
    assert!(
        part.history.can_redo(),
        "the sketch undone cannot be redone"
    );
}

#[test]
fn a_step_undone_then_another_drawn_leaves_the_import_first() {
    type WayBack = fn(&mut PartDocument);
    let ways_back: [(&str, WayBack); 2] = [
        ("undone as far as it goes", |part| while part.undo() {}),
        ("rewound to the start", |part| part.rewind_to(0)),
    ];
    for (way, back) in ways_back {
        let mut part = on_the_box_with_a_hole();
        draw_a_rectangle(&mut part);
        back(&mut part);

        part.apply(a_sketch_on(WorkPlane::XZ));

        assert_eq!(
            step_kinds(&part),
            [StepKind::Import, StepKind::Sketch],
            "{way}, then another sketch drawn"
        );
        assert_eq!(
            part.stands_on_an_import(),
            Some("box_with_a_hole.step"),
            "{way}, the part has lost the file it stands on"
        );
        assert_eq!(
            part.sketches().len(),
            1,
            "{way}, the sketch undone is still there"
        );
        assert_is_the_box_with_a_hole(
            &PartState::rebuild(&part.history).body,
            &format!("{way}, then another sketch drawn"),
        );
    }
}

/// One way of writing a part.
type Writing = fn(&PartDocument, &Memory, &Path) -> Result<(), PartFileError>;

const SAVED: Writing = |part, files, path| part.save(files, path, at("2026-12-23T11:00:00Z"));

const PUT_AWAY: Writing =
    |part, files, path| part.put_away(files, path, at("2026-12-23T11:00:00Z"));

/// At the end of a gesture, with no geometry to open on, and on the way out,
/// with it.
const WRITINGS: [(&str, Writing); 2] = [("saved", SAVED), ("put away", PUT_AWAY)];

/// The one file `part` makes, at [`PART`].
fn written(part: &PartDocument, writing: Writing) -> Memory {
    let files = Memory::default();
    writing(part, &files, Path::new(PART))
        .unwrap_or_else(|error| panic!("{} is not written: {error:?}", part.name()));
    files
}

fn opened(files: &Memory, when: &str) -> PartDocument {
    PartDocument::load(files, Path::new(PART))
        .unwrap_or_else(|error| panic!("{when}, the part does not open: {error:?}"))
}

fn refused(files: &Memory, when: &str) -> PartFileError {
    match PartDocument::load(files, Path::new(PART)) {
        Ok(part) => panic!(
            "{when}, the part opens, holding {} mm³",
            part.body().volume()
        ),
        Err(error) => error,
    }
}

/// What an archive holds, by the name of each entry.
type Entries = BTreeMap<String, Vec<u8>>;

fn entries_of(files: &Memory) -> Entries {
    let bytes = files.read(Path::new(PART)).expect("the part was written");
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("a part file is an archive");
    (0..archive.len())
        .map(|rank| {
            let mut entry = archive.by_index(rank).expect("an entry of the archive");
            let name = entry.name().expect("a name that reads").into_owned();
            let mut content = Vec::new();
            entry.read_to_end(&mut content).expect("the entry reads");
            (name, content)
        })
        .collect()
}

/// Writes the archive again as a hand other than a save would leave it.
fn altered(files: &Memory, alter: impl FnOnce(&mut Entries)) {
    let mut entries = entries_of(files);
    alter(&mut entries);
    let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, content) in entries {
        archive.start_file(name, options).expect("an entry");
        archive.write_all(&content).expect("the entry is written");
    }
    let bytes = archive.finish().expect("the archive closes").into_inner();
    files
        .write(Path::new(PART), &bytes)
        .expect("the archive is laid back down");
}

fn json_in(entries: &Entries, name: &str) -> Value {
    let content = entries
        .get(name)
        .unwrap_or_else(|| panic!("the archive holds no {name}: {:?}", entries.keys()));
    serde_json::from_slice(content).unwrap_or_else(|error| panic!("{name} is no JSON: {error}"))
}

fn alter_json(entries: &mut Entries, name: &str, alter: impl FnOnce(&mut Value)) {
    let mut held = json_in(entries, name);
    alter(&mut held);
    let content = serde_json::to_vec_pretty(&held).expect("JSON writes out");
    entries.insert(name.to_owned(), content);
}

fn assert_holds_the_step_file(files: &Memory, expected: &[u8], when: &str) {
    let entries = entries_of(files);
    let held = entries.get(SOURCE_ENTRY).unwrap_or_else(|| {
        panic!(
            "{when}, the archive holds no {SOURCE_ENTRY}: {:?}",
            entries.keys()
        )
    });
    assert!(
        held == expected,
        "{when}, the archive holds {} bytes that are not the {} of the STEP file imported",
        held.len(),
        expected.len()
    );
}

/// The corners of each flat face, by the number the face answers to.
fn flat_faces(body: &Body) -> Vec<(usize, DVec3, Vec<DVec3>)> {
    (0..body.faces_end())
        .filter_map(|face| {
            let plane = body.plane_of(face)?;
            Some((face, plane.normal, plane.corners))
        })
        .collect()
}

fn assert_same_flat_faces(read: &Body, expected: &Body, when: &str) {
    let (read, expected) = (flat_faces(read), flat_faces(expected));
    assert!(expected.len() >= 6, "the box imported has six planes");
    let same = read.len() == expected.len()
        && read.iter().zip(&expected).all(|(read, expected)| {
            read.0 == expected.0
                && read.1.abs_diff_eq(expected.1, EXACT)
                && read.2.len() == expected.2.len()
                && (read.2.iter().zip(&expected.2))
                    .all(|(one, other)| one.abs_diff_eq(*other, EXACT))
        });
    assert!(
        same,
        "{when}, a face no longer answers to the number it had: {read:?} for {expected:?}"
    );
}

#[test]
fn an_import_saved_and_reopened_gives_the_same_volume_and_the_same_faces() {
    let part = on_the_box_with_a_hole();
    for (way, writing) in WRITINGS {
        let reopened = opened(&written(&part, writing), way);

        assert!(
            !reopened.is_reference(),
            "{way}, the part comes back as a reference"
        );
        assert!(
            reopened.history == part.history,
            "{way}, the part comes back with another history: {:?}",
            reopened.history
        );
        assert_eq!(step_kinds(&reopened), [StepKind::Import], "{way}");
        assert_eq!(
            reopened.stands_on_an_import(),
            Some("box_with_a_hole.step"),
            "{way}, the part does not name the file it stands on"
        );
        assert!(
            reopened.has_scale() && (reopened.to_millimeters(1.0) - 1.0).abs() <= EXACT,
            "{way}, a unit of the part is no longer worth a millimetre"
        );
        assert!(
            !reopened.history.can_undo(),
            "{way}, the import can be undone once the part is reopened"
        );
        let replayed = PartState::rebuild(&reopened.history).body;
        for (body, when) in [
            (reopened.body(), format!("{way} and reopened")),
            (&replayed, format!("{way}, reopened and replayed")),
        ] {
            assert_is_the_box_with_a_hole(body, &when);
            assert_same_flat_faces(body, part.body(), &when);
        }
    }
}

#[test]
fn the_archive_holds_the_step_file_byte_for_byte_and_its_name() {
    let author = BOX_WITH_A_HOLE
        .windows(b"'Author'".len())
        .position(|window| window == b"'Author'")
        .expect("FreeCAD writes an author in the header");
    let mut bytes = BOX_WITH_A_HOLE.to_vec();
    bytes.splice(author..author + b"'Author'".len(), *b"'Andr\xe9'");
    assert!(
        std::str::from_utf8(&bytes).is_err(),
        "the file is to hold a name written in Latin-1"
    );
    let file = "bracket n° 2 \"left\", v1.0.step";
    let part = made_editable(&imported(file, &bytes));

    let files = written(&part, SAVED);
    let entries = entries_of(&files);
    let index = json_in(&entries, INDEX_ENTRY);
    assert_eq!(
        index["steps"][0]["kind"], "import",
        "the index does not open on the import: {index}"
    );
    let folder = json_in(&entries, OPENING_ENTRY);
    assert_eq!(
        folder["opening"],
        json!({ "opens": "import", "name": file }),
        "the folder of the import does not name its file"
    );
    assert_holds_the_step_file(&files, &bytes, "saved");

    let path = Path::new(PART);
    SAVED(&part, &files, path).expect("the part is saved again");
    assert_holds_the_step_file(&files, &bytes, "saved twice");
    PUT_AWAY(&part, &files, path).expect("the part is put away");
    assert_holds_the_step_file(&files, &bytes, "put away");

    let reopened = opened(&files, "put away");
    assert_eq!(
        reopened.stands_on_an_import(),
        Some(file),
        "the part reopened gives its file another name"
    );
    for (way, writing) in WRITINGS {
        let again = written(&reopened, writing);
        assert_holds_the_step_file(&again, &bytes, &format!("reopened, then {way}"));
    }
}

#[test]
fn a_part_with_an_import_says_version_2_and_one_without_says_version_1() {
    let version_of = |files: &Memory| json_in(&entries_of(files), METADATA_ENTRY);
    let drawn_here = PartDocument::new("Bracket", at("2026-12-23T09:00:00Z"));
    for (mut part, version) in [(drawn_here, 1), (on_the_box_with_a_hole(), 2)] {
        draw_a_rectangle(&mut part);
        for (way, writing) in WRITINGS {
            let files = written(&part, writing);
            assert_eq!(
                version_of(&files)["schema_version"],
                version,
                "{way}, a part of version {version} says another"
            );

            let reopened = opened(&files, way);
            assert_eq!(reopened.metadata.schema_version, version, "{way}, reopened");
            assert_eq!(
                version_of(&written(&reopened, writing))["schema_version"],
                version,
                "a part of version {version} reopened, then {way} again"
            );
        }

        for unknown in [0, 3] {
            let files = written(&part, SAVED);
            altered(&files, |entries| {
                alter_json(entries, METADATA_ENTRY, |metadata| {
                    metadata["schema_version"] = json!(unknown);
                });
            });
            let error = refused(&files, &format!("said to be of version {unknown}"));
            assert!(
                matches!(error, PartFileError::UnsupportedVersion(said) if said == unknown),
                "a part of version {unknown} is refused as {error:?}"
            );
        }
    }
}

#[test]
fn a_part_whose_step_file_is_missing_or_damaged_refuses_to_open_and_says_why() {
    let one = imported("box_with_a_hole.step", BOX_WITH_A_HOLE);
    let other = imported("box_in_inches.step", BOX_WITH_A_HOLE_IN_INCHES);
    let two_solids = step::of_bodies(&[one.body().clone(), other.body().clone()], 1.0)
        .expect("the two boxes are written to one STEP file");
    let half = &BOX_WITH_A_HOLE[..BOX_WITH_A_HOLE.len() / 2];

    type Reason = fn(&PartFileError) -> bool;
    let missing: Reason =
        |error| matches!(error, PartFileError::MissingEntry(entry) if entry == SOURCE_ENTRY);
    let unread: Reason = |error| matches!(error, PartFileError::Unread(_));
    let broken: Reason = |error| matches!(error, PartFileError::BrokenDesign);
    let damages: [(&str, Option<&[u8]>, Reason); 5] = [
        ("its STEP file taken out", None, missing),
        ("its STEP file emptied", Some(b""), unread),
        ("its STEP file cut in half", Some(half), unread),
        (
            "a picture in place of its STEP file",
            Some(b"\x89PNG\r\n"),
            unread,
        ),
        (
            "two solids in its STEP file",
            Some(two_solids.as_bytes()),
            broken,
        ),
    ];

    let mut part = on_the_box_with_a_hole();
    draw_a_rectangle(&mut part);
    for (way, writing) in WRITINGS {
        for (damage, content, reason) in &damages {
            let when = format!("{way}, {damage}");
            let files = written(&part, writing);
            altered(&files, |entries| {
                entries.remove(SOURCE_ENTRY);
                if let Some(content) = content {
                    entries.insert(SOURCE_ENTRY.to_owned(), content.to_vec());
                }
            });
            let error = refused(&files, &when);
            assert!(reason(&error), "{when}, the part is refused as {error:?}");
        }

        let when = format!("{way}, a byte of its STEP file changed on the disk");
        let files = written(&part, writing);
        flip_a_byte_of_the_step_file(&files);
        let error = refused(&files, &when);
        assert!(
            matches!(error, PartFileError::Archive(_)),
            "{when}, the part is refused as {error:?}"
        );
    }
}

/// Changes a byte of the entry as the archive holds it, its checksum left as
/// it was.
fn flip_a_byte_of_the_step_file(files: &Memory) {
    let path = Path::new(PART);
    let mut bytes = files.read(path).expect("the part was written");
    let middle = {
        let mut archive =
            zip::ZipArchive::new(Cursor::new(&bytes)).expect("a part file is an archive");
        let entry = archive.by_name(SOURCE_ENTRY).expect("the STEP file");
        let start = entry.data_start().expect("where the entry starts");
        usize::try_from(start + entry.compressed_size() / 2).expect("a place in memory")
    };
    bytes[middle] ^= 0xff;
    files
        .write(path, &bytes)
        .expect("the part is laid back down");
}

#[test]
fn an_import_out_of_first_place_or_in_a_version_1_part_is_a_broken_design() {
    type Alteration = fn(&mut Entries);
    let alterations: [(&str, Alteration); 5] = [
        ("said to be of version 1", |entries| {
            alter_json(entries, METADATA_ENTRY, |metadata| {
                metadata["schema_version"] = json!(1);
            });
        }),
        ("its import listed after a sketch", |entries| {
            alter_json(entries, INDEX_ENTRY, |index| {
                index["steps"].as_array_mut().expect("steps").swap(0, 1);
            });
        }),
        ("its import done after a sketch", |entries| {
            alter_json(entries, INDEX_ENTRY, |index| {
                index["steps"][0]["operations"] = json!([3]);
                index["steps"][1]["operations"] = json!([1, 2]);
            });
        }),
        ("its import undone", |entries| {
            alter_json(entries, INDEX_ENTRY, |index| index["applied"] = json!(0));
        }),
        ("a second import in it", |entries| {
            for entry in ["steps.json", "source.step"] {
                let held = entries[&format!("design/import-0/{entry}")].clone();
                entries.insert(format!("design/import-1/{entry}"), held);
            }
            alter_json(entries, INDEX_ENTRY, |index| {
                let steps = index["steps"].as_array_mut().expect("steps");
                let mut second = steps[0].clone();
                second["operations"] = json!([4]);
                steps.push(second);
                index["applied"] = json!(4);
                index["last_operation_number"] = json!(4);
            });
        }),
    ];

    let mut part = on_the_box_with_a_hole();
    draw_a_rectangle(&mut part);
    for (way, writing) in WRITINGS {
        let files = written(&part, writing);
        altered(&files, |_| {});
        assert_is_the_box_with_a_hole(
            opened(&files, "laid back as it was").body(),
            "laid back as it was",
        );

        for (alteration, alter) in alterations {
            let when = format!("{way}, {alteration}");
            let files = written(&part, writing);
            altered(&files, alter);
            let error = refused(&files, &when);
            assert!(
                matches!(error, PartFileError::BrokenDesign),
                "{when}, the part is refused as {error:?}"
            );
        }
    }
}

#[test]
fn a_file_name_that_climbs_out_of_its_folder_is_only_a_label() {
    for name in [
        "../../x.step",
        "/etc/x.step",
        "..\\..\\x.step",
        "C:\\x.step",
        "../history.json",
        "",
    ] {
        let files = written(&on_the_box_with_a_hole(), SAVED);
        altered(&files, |entries| {
            alter_json(entries, OPENING_ENTRY, |folder| {
                folder["opening"]["name"] = json!(name);
            });
        });

        let when = format!("its import named {name:?}");
        let part = opened(&files, &when);
        assert_is_the_box_with_a_hole(part.body(), &when);
        let label = part.stands_on_an_import();
        assert!(
            label.is_some_and(|label| name.ends_with(label)),
            "{when}, the part says it stands on {label:?}"
        );

        SAVED(&part, &files, Path::new(PART)).expect("the part is saved again");
        assert_eq!(
            files.paths(),
            [Path::new(PART)],
            "{when}, another file than the part is written"
        );
        let entries = entries_of(&files);
        assert_eq!(
            entries.keys().collect::<Vec<_>>(),
            [INDEX_ENTRY, SOURCE_ENTRY, OPENING_ENTRY, METADATA_ENTRY],
            "{when}, the archive is laid out another way"
        );
        assert_holds_the_step_file(&files, BOX_WITH_A_HOLE, &when);
    }
}

#[test]
fn a_part_is_never_written_over_a_file_that_is_not_an_lpart() {
    let mut drawn_here = PartDocument::new("Bracket", at("2026-12-23T09:00:00Z"));
    draw_a_rectangle(&mut drawn_here);
    let parts = [
        ("a part drawn here", drawn_here),
        ("a part on an import", on_the_box_with_a_hole()),
    ];
    for (which, part) in &parts {
        for (way, writing) in WRITINGS {
            for file in [
                "bracket.step",
                "bracket.STP",
                "bracket.stl",
                "bracket",
                "bracket.lpart.step",
            ] {
                let path = Path::new("/imports").join(file);
                let files = Memory::default();
                files
                    .write(&path, BOX_WITH_A_HOLE)
                    .expect("the file is laid down");

                let outcome = writing(part, &files, &path);

                assert!(
                    files.read(&path).expect("the file is there") == BOX_WITH_A_HOLE,
                    "{which}, {way}, is written over {file}, and says {outcome:?}"
                );
                assert!(
                    matches!(&outcome, Err(PartFileError::UnsupportedExtension(at)) if *at == path),
                    "{which}, {way} to {file}, says {outcome:?}"
                );
                assert_eq!(files.paths(), [path], "{which}, {way} to {file}");
            }

            let files = Memory::default();
            writing(part, &files, Path::new("/parts/BRACKET.LPART")).unwrap_or_else(|error| {
                panic!("{which} is not {way} to a part file in capitals: {error:?}")
            });
        }
    }
}

#[test]
fn a_part_on_an_import_renamed_keeps_its_step_file() {
    for (way, writing) in WRITINGS {
        let files = written(&on_the_box_with_a_hole(), writing);

        let renamed = library::rename_part(&files, &files, Path::new(PART), "Console")
            .unwrap_or_else(|error| panic!("{way}, the part is not renamed: {error:?}"));

        assert_eq!(
            files.paths(),
            std::slice::from_ref(&renamed),
            "{way}, then renamed"
        );
        files
            .rename(&renamed, Path::new(PART))
            .expect("the file is moved back by hand");
        let when = format!("{way}, renamed, then moved by hand");
        assert_holds_the_step_file(&files, BOX_WITH_A_HOLE, &when);
        let reopened = opened(&files, &when);
        assert_eq!(reopened.name(), "Console", "{when}");
        assert_eq!(reopened.metadata.schema_version, 2, "{when}");
        assert_eq!(
            reopened.stands_on_an_import(),
            Some("box_with_a_hole.step"),
            "{when}, the part does not name the file it stands on"
        );
        assert_is_the_box_with_a_hole(reopened.body(), &when);
    }
}

#[test]
fn a_part_undone_to_its_import_then_saved_still_holds_its_step_file() {
    type Gesture = fn(&mut PartDocument);
    let gestures: [(&str, Gesture); 3] = [
        ("undone as far as it goes", |part| while part.undo() {}),
        ("rewound to the start", |part| part.rewind_to(0)),
        ("undone, then another sketch drawn", |part| {
            while part.undo() {}
            part.apply(a_sketch_on(WorkPlane::XZ));
        }),
    ];
    for (way, writing) in WRITINGS {
        for (gesture, make) in gestures {
            let when = format!("{gesture}, then {way}");
            let mut part = on_the_box_with_a_hole();
            draw_a_rectangle(&mut part);
            make(&mut part);

            let files = written(&part, writing);

            assert_holds_the_step_file(&files, BOX_WITH_A_HOLE, &when);
            let mut reopened = opened(&files, &when);
            assert!(
                reopened.history == part.history,
                "{when}, the part comes back with another history: {:?}",
                reopened.history
            );
            assert_is_the_box_with_a_hole(reopened.body(), &when);

            while reopened.undo() {}
            reopened.apply(a_sketch_on(WorkPlane::XZ));
            let files = written(&reopened, writing);
            let when = format!("{when}, reopened, undone again and drawn on");
            assert_holds_the_step_file(&files, BOX_WITH_A_HOLE, &when);
            let reopened = opened(&files, &when);
            assert_eq!(
                step_kinds(&reopened),
                [StepKind::Import, StepKind::Sketch],
                "{when}"
            );
            assert_is_the_box_with_a_hole(reopened.body(), &when);
        }
    }
}

fn the_import_under(part: &PartDocument) -> Operation {
    let first = part.history.operations().first();
    first.expect("a part with an import").clone()
}

fn a_part_drawn_here() -> PartDocument {
    PartDocument::new("Bracket", at("2026-12-23T09:00:00Z"))
}

fn parts_already_begun() -> [(&'static str, PartDocument); 5] {
    let import_alone = on_the_box_with_a_hole();
    let mut raised = import_alone.clone();
    draw_the_square(&mut raised);
    extrude_the_square(&mut raised, 5.0.into(), ExtrusionMode::Add);
    let mut undone = raised.clone();
    assert!(undone.undo(), "the square raised is undone");
    let mut sketch_alone = a_part_drawn_here();
    draw_a_rectangle(&mut sketch_alone);
    let mut variable_alone = a_part_drawn_here();
    variable_alone
        .change_variable(a_height(5.0))
        .unwrap_or_else(|refused| panic!("the height is not added: {refused:?}"));
    [
        ("an import alone", import_alone),
        ("a square raised on an import", raised),
        ("a square raised on an import, then undone", undone),
        ("a rectangle drawn here", sketch_alone),
        ("a variable alone", variable_alone),
    ]
}

fn assert_as_it_was(part: &PartDocument, before: &PartDocument, when: &str) {
    assert!(
        part.history == before.history,
        "{when}, the history is {:?}, not {:?}",
        part.history,
        before.history
    );
    assert_eq!(
        [part.history.can_undo(), part.history.can_redo()],
        [before.history.can_undo(), before.history.can_redo()],
        "{when}, undo and redo do not offer what they offered"
    );
    let (volume, expected) = (part.body().volume(), before.body().volume());
    assert!(
        (volume - expected).abs() <= EXACT * expected,
        "{when}, the part holds {volume} mm³, not {expected} mm³"
    );
    assert_eq!(
        faces(part.body()),
        faces(before.body()),
        "{when}, its faces"
    );
    assert_eq!(
        part.sketches().len(),
        before.sketches().len(),
        "{when}, its sketches"
    );
    assert_eq!(
        part.has_scale(),
        before.has_scale(),
        "{when}, whether its scale is set"
    );
    assert_eq!(
        part.metadata.schema_version, before.metadata.schema_version,
        "{when}, its version"
    );
}

fn assert_no_part_already_begun_takes(put_in: impl Fn(&mut PartDocument, Operation)) {
    let imports = [
        ("the box", the_import_under(&on_the_box_with_a_hole())),
        (
            "another box",
            the_import_under(&made_editable(&imported(
                "box_in_inches.step",
                BOX_WITH_A_HOLE_IN_INCHES,
            ))),
        ),
    ];
    for (which, before) in parts_already_begun() {
        for (what, import) in &imports {
            let when = format!("{which}, then an import of {what}");
            let mut part = before.clone();

            put_in(&mut part, import.clone());

            assert_as_it_was(&part, &before, &when);
            for (way, writing) in WRITINGS {
                let when = format!("{when}, {way} and reopened");
                let reopened = opened(&written(&part, writing), &when);
                assert_as_it_was(&reopened, &before, &when);
            }
        }
    }
}

#[test]
fn an_import_applied_to_a_part_already_begun_is_not_taken() {
    assert_no_part_already_begun_takes(|part, import| {
        part.apply(import);
    });
}

#[test]
fn an_import_put_in_after_a_step_is_not_taken() {
    for key_step in 0..4 {
        assert_no_part_already_begun_takes(|part, import| {
            part.insert_after(key_step, import);
        });
    }
}

#[test]
fn an_import_recorded_in_a_history_already_begun_is_not_taken() {
    assert_no_part_already_begun_takes(|part, import| part.history.push(import));
}

#[test]
fn a_step_is_not_rewritten_as_an_import() {
    assert_no_part_already_begun_takes(|part, import| {
        let openings: Vec<u32> = (part.history.steps().iter())
            .map(|step| step.operations()[0])
            .collect();
        for raised_by in openings {
            part.apply(Operation::EditMatter {
                raised_by,
                to: Box::new(import.clone()),
            });
        }
    });
}

#[test]
fn a_gesture_holding_an_import_is_not_taken() {
    assert_no_part_already_begun_takes(|part, import| {
        part.apply(Operation::Gesture(vec![import]));
    });
    assert_no_part_already_begun_takes(|part, import| {
        let point = Operation::AddPoint {
            sketch: 0,
            position: DVec2::new(1.0, 1.0),
            on: Vec::new(),
        };
        part.apply(Operation::Gesture(vec![point, import]));
    });
}

#[test]
fn an_import_applied_to_a_part_with_no_step_is_its_first_step() {
    type Door = fn(&mut PartDocument, Operation);
    let doors: [(&str, Door); 2] = [
        ("applied", |part, import| {
            part.apply(import);
        }),
        ("put in after a step there is not", |part, import| {
            part.insert_after(0, import);
        }),
    ];
    for (door, put_in) in doors {
        let mut part = a_part_drawn_here();

        put_in(&mut part, the_import_under(&on_the_box_with_a_hole()));

        assert_eq!(step_kinds(&part), [StepKind::Import], "{door}");
        assert!(!part.history.can_undo(), "{door}, the import can be undone");
        assert_is_the_box_with_a_hole(part.body(), door);
        for (way, writing) in WRITINGS {
            let when = format!("{door}, {way}");
            let files = written(&part, writing);
            assert_eq!(
                json_in(&entries_of(&files), METADATA_ENTRY)["schema_version"],
                2,
                "{when}, a part standing on an import says another version"
            );
            let reopened = opened(&files, &when);
            assert!(
                reopened.history == part.history,
                "{when}, the part comes back with another history: {:?}",
                reopened.history
            );
            assert_is_the_box_with_a_hole(reopened.body(), &format!("{when} and reopened"));
        }
    }
}

/// The box with a hole, blanks after it up to `length` bytes: the reader takes
/// it, however long.
fn box_with_a_hole_of(length: usize) -> Vec<u8> {
    let mut bytes = BOX_WITH_A_HOLE.to_vec();
    bytes.resize(length, b' ');
    bytes
}

#[test]
fn a_step_file_too_long_for_a_part_is_not_made_editable() {
    let import = imported("box_with_a_hole.step", &box_with_a_hole_of(TOO_LONG));
    assert_is_the_box_with_a_hole(import.body(), "read from a file too long for a part");

    let outcome = import
        .made_editable(at("2026-12-23T10:00:00Z"))
        .map(|part| step_kinds(&part));

    assert!(
        !matches!(
            outcome,
            Ok(_) | Err(NotEditable::Triangles | NotEditable::SeveralBodies(_))
        ),
        "a file of {TOO_LONG} bytes made editable gives {outcome:?}"
    );
}

#[test]
fn a_part_whose_step_file_is_too_long_does_not_open() {
    let part = on_the_box_with_a_hole();
    for (length, opens) in [(BOX_WITH_A_HOLE.len() + 1000, true), (TOO_LONG, false)] {
        let files = written(&part, SAVED);
        altered(&files, |entries| {
            entries.insert(SOURCE_ENTRY.to_owned(), box_with_a_hole_of(length));
        });
        let when = format!("its STEP file {length} bytes long");
        if opens {
            assert_is_the_box_with_a_hole(opened(&files, &when).body(), &when);
        } else {
            refused(&files, &when);
        }
    }
}

#[test]
fn a_step_file_changed_in_the_archive_leaves_the_cache_behind() {
    let mut block = PartDocument::new("Block", at("2026-12-23T09:00:00Z"));
    draw_a_rectangle(&mut block);
    block.apply(Operation::Extrude {
        sketch: 0,
        areas: block.areas_at(0, &[DVec2::new(15.0, 10.0)]),
        distance: 10.0.into(),
        mode: ExtrusionMode::Add,
    });
    let text = step::of(block.body(), 1.0).expect("the block is written to STEP");

    let files = written(&on_the_box_with_a_hole(), PUT_AWAY);
    altered(&files, |entries| {
        assert!(
            entries.contains_key(GEOMETRY_ENTRY),
            "the part is put away without its geometry"
        );
        entries.insert(SOURCE_ENTRY.to_owned(), text.into_bytes());
    });
    let reopened = opened(&files, "its STEP file changed for a block's");

    let expected = 30.0 * 20.0 * 10.0;
    let measured = reopened.body().volume();
    assert!(
        (measured - expected).abs() <= EXACT * expected,
        "the part holds {measured} mm³, not the {expected} mm³ of the file in its archive"
    );
    assert_eq!(faces(reopened.body()), 6, "a block has six faces");
}

/// The numbers the box's faces come with, in the order its file lists them.
const LEFT: usize = 0;
const FRONT: usize = 1;
const TOP: usize = 2;

/// Two opposite corners of a square 10 by 10 on the top of the box, clear of
/// its hole.
const SQUARE: [DVec3; 2] = [DVec3::new(2.0, 2.0, 20.0), DVec3::new(12.0, 12.0, 20.0)];

/// How close to the length asked for the solver lands a drawing: it stops at a
/// thousandth of a micron.
const DRAWN: f64 = 1e-6;

/// A sketch on the top of the box, and the square in it: two operations.
fn draw_the_square(part: &mut PartDocument) {
    let top = part.body().plane_of(TOP).expect("the top of the box");
    let plane = WorkPlane::from_face(&top.corners, top.normal, DVec3::Y);
    let sketch = part.sketches().len();
    part.apply(Operation::CreateSketch {
        plane,
        on: Some(FaceAnchor {
            face: TOP,
            up: DVec3::Y,
        }),
    });
    let [corner, opposite] = SQUARE.map(|corner| PointRef::New(plane.to_local(corner)));
    part.apply(Operation::AddRectangle {
        sketch,
        corner,
        opposite,
        construction: false,
    });
}

/// Raises the square out of the top of the box, or sinks it by a `distance`
/// below nought.
fn extrude_the_square(part: &mut PartDocument, distance: Formula, mode: ExtrusionMode) {
    let sketch = part.sketches().len() - 1;
    let middle = (SQUARE[0] + SQUARE[1]) / 2.0;
    let areas = part.areas_at(sketch, &[part.sketches()[sketch].plane.to_local(middle)]);
    part.apply(Operation::Extrude {
        sketch,
        areas,
        distance,
        mode,
    });
}

fn assert_encloses(body: &Body, expected: f64, when: &str) {
    assert!(body.is_exact(), "{when}, the part is no longer exact");
    assert!(
        (body.volume() - expected).abs() <= EXACT * expected,
        "{when}, the part holds {} mm³, not {expected} mm³",
        body.volume()
    );
}

/// How high the part stands over the middle of the square.
fn height_over_the_square(body: &Body) -> f64 {
    let middle = (SQUARE[0] + SQUARE[1]) / 2.0;
    let above = middle.with_z(100.0);
    let hit = body.ray_hit(above, DVec3::NEG_Z);
    above.z - hit.expect("a ray falling on the square").distance
}

/// Holds that the box carries a square prism from its top to `level`, over the
/// square as it was drawn.
fn assert_the_square_reaches(part: &PartDocument, level: f64, when: &str) {
    assert_encloses(
        part.body(),
        BOX_WITH_A_HOLE_VOLUME + 100.0 * (level - 20.0),
        when,
    );
    assert_eq!(
        faces(part.body()),
        BOX_WITH_A_HOLE_FACES + 5,
        "{when}, the square does not add its four sides and its end"
    );
    let height = height_over_the_square(part.body());
    assert!(
        (height - level).abs() <= EXACT * level,
        "{when}, the part stands {height} high over the square, not {level}"
    );
}

fn the_edge_between(body: &Body, first: usize, second: usize) -> EdgeName {
    let sides = [first, second].map(|face| vec![u32::try_from(face).expect("a small number")]);
    let mut named = body.edge_names();
    named.retain(|name| name.between == sides);
    assert_eq!(named.len(), 1, "one edge between {first} and {second}");
    named.remove(0)
}

/// What the chamfer below takes off the box: half a square of 2 by 2, along the
/// 20 the edge is high.
const CHAMFERED_OFF: f64 = 40.0;

/// Takes a chamfer of 2 off the upright edge between the left and the front of
/// the box, whatever stands on its top.
fn chamfer_the_upright_edge(part: &mut PartDocument) {
    let edge = the_edge_between(part.body(), LEFT, FRONT);
    let outcome = part.apply(Operation::Blend {
        edges: vec![edge],
        shape: BlendShape::Chamfer,
        size: 2.0.into(),
    });
    assert_eq!(outcome, None, "the upright edge of the box is chamfered");
}

/// Hands `part` to `holds` as it stands, then as it opens from what each way of
/// writing it leaves: with no geometry to open on, then with it.
fn live_and_reopened(part: &PartDocument, holds: &dyn Fn(&PartDocument, &str)) {
    holds(part, "live");
    for (way, writing) in WRITINGS {
        let files = written(part, writing);
        assert_eq!(
            entries_of(&files).contains_key(GEOMETRY_ENTRY),
            way == "put away",
            "a part {way} and the geometry it was showing"
        );
        holds(&opened(&files, way), &format!("{way} and reopened"));
    }
}

#[test]
fn a_square_raised_on_a_face_of_an_import_adds_its_volume() {
    let mut part = on_the_box_with_a_hole();
    draw_the_square(&mut part);
    extrude_the_square(&mut part, 5.0.into(), ExtrusionMode::Add);

    live_and_reopened(&part, &|part, when| {
        assert_eq!(
            step_kinds(part),
            [StepKind::Import, StepKind::Sketch, StepKind::Extrusion],
            "{when}"
        );
        assert_the_square_reaches(part, 25.0, when);
    });
}

#[test]
fn a_square_cut_in_a_face_of_an_import_takes_its_volume() {
    let mut part = on_the_box_with_a_hole();
    draw_the_square(&mut part);
    extrude_the_square(&mut part, (-5.0).into(), ExtrusionMode::Cut);

    live_and_reopened(&part, &|part, when| {
        assert_the_square_reaches(part, 15.0, when);
    });
}

#[test]
fn an_edge_of_an_import_is_chamfered() {
    let mut part = on_the_box_with_a_hole();
    chamfer_the_upright_edge(&mut part);

    let outside = DVec3::new(-10.0, -10.0, 10.0);
    let inwards = DVec3::new(1.0, 1.0, 0.0).normalize();
    let expected = outside.distance(DVec3::new(1.0, 1.0, 10.0));
    live_and_reopened(&part, &|part, when| {
        assert_encloses(part.body(), BOX_WITH_A_HOLE_VOLUME - CHAMFERED_OFF, when);
        assert_eq!(faces(part.body()), BOX_WITH_A_HOLE_FACES + 1, "{when}");
        let hit = part.body().ray_hit(outside, inwards);
        let met = hit.expect("a ray into the edge").distance;
        assert!(
            (met - expected).abs() <= EXACT * expected,
            "{when}, a ray meets the part {met} away where its edge was, not {expected}"
        );
    });
}

#[test]
fn the_first_length_typed_on_an_import_moves_the_drawing_and_not_the_scale() {
    let mut part = on_the_box_with_a_hole();
    draw_the_square(&mut part);
    let side = SegmentId(0);
    let length = part.sketches()[0].segment_length(side);
    assert!(
        (length - 10.0).abs() <= DRAWN,
        "the side of the square is drawn {length} long, not 10"
    );

    let outcome = part.apply(Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Length(side),
        value: 20.0.into(),
        placement: None,
    });

    assert_eq!(
        outcome,
        Some(Outcome::Dimension(DimensionOutcome::Geometry(
            LengthOutcome::Exact
        ))),
        "the first length typed does not move the drawing"
    );
    live_and_reopened(&part, &|part, when| {
        let length = part.sketches()[0].segment_length(side);
        assert!(
            (length - 20.0).abs() <= DRAWN,
            "{when}, the side set to 20 mm is {length} units long"
        );
        assert!(
            (part.to_millimeters(1.0) - 1.0).abs() <= EXACT,
            "{when}, a unit of the part is worth {} mm",
            part.to_millimeters(1.0)
        );
        assert_is_the_box_with_a_hole(part.body(), when);
    });
}

#[test]
fn a_square_raised_on_a_face_of_an_import_is_undone_and_redone() {
    let mut part = on_the_box_with_a_hole();
    draw_the_square(&mut part);
    extrude_the_square(&mut part, 5.0.into(), ExtrusionMode::Add);

    live_and_reopened(&part, &|part, when| {
        let mut part = part.clone();

        assert!(part.undo(), "{when}, the square raised is not undone");
        live_and_reopened(&part, &|undone, then| {
            let when = format!("{when}, undone, {then}");
            assert_is_the_box_with_a_hole(undone.body(), &when);
            assert_eq!(undone.sketches().len(), 1, "{when}, the sketch is gone");

            let mut redone = undone.clone();
            assert!(redone.redo(), "{when}, nothing is left to redo");
            assert_the_square_reaches(&redone, 25.0, &format!("{when}, redone"));
        });

        while part.undo() {}
        let when = format!("{when}, undone to the import");
        assert_is_the_box_with_a_hole(part.body(), &when);
        assert!(part.sketches().is_empty(), "{when}, a sketch is left");
        while part.redo() {}
        assert_the_square_reaches(&part, 25.0, &format!("{when}, redone"));
    });
}

fn a_height(height: f64) -> VariableChange {
    VariableChange::Added {
        name: "height".to_owned(),
        formula: Formula::Number(height),
    }
}

fn set_the_height(part: &mut PartDocument, height: f64, when: &str) {
    part.change_variable(VariableChange::Edited {
        variable: VariableId(0),
        name: "height".to_owned(),
        formula: Formula::Number(height),
    })
    .unwrap_or_else(|refused| panic!("{when}, the height is not changed: {refused:?}"));
}

/// The box, and the square raised on its top as high as the variable `height`,
/// at 5.
fn a_square_as_high_as_a_variable() -> PartDocument {
    let mut part = on_the_box_with_a_hole();
    part.change_variable(a_height(5.0))
        .unwrap_or_else(|refused| panic!("the height is not added: {refused:?}"));
    draw_the_square(&mut part);
    let height = part.variables().read("height").expect("the height reads");
    extrude_the_square(&mut part, height, ExtrusionMode::Add);
    assert_the_square_reaches(&part, 25.0, "as high as the variable");
    part
}

#[test]
fn a_variable_changed_raises_again_what_stands_on_an_import() {
    let mut part = a_square_as_high_as_a_variable();
    chamfer_the_upright_edge(&mut part);
    let holds = |part: &PartDocument, height: f64, when: &str| {
        let expected = BOX_WITH_A_HOLE_VOLUME + 100.0 * height - CHAMFERED_OFF;
        assert_encloses(part.body(), expected, when);
        assert_eq!(faces(part.body()), BOX_WITH_A_HOLE_FACES + 6, "{when}");
        let level = height_over_the_square(part.body());
        assert!(
            (level - (20.0 + height)).abs() <= EXACT * level,
            "{when}, the part stands {level} high over the square raised by {height}"
        );
    };

    set_the_height(&mut part, 8.0, "live");

    live_and_reopened(&part, &|part, when| {
        holds(part, 8.0, when);
        let mut part = part.clone();
        set_the_height(&mut part, 3.0, when);
        holds(&part, 3.0, &format!("{when}, the height changed again"));
    });
}

/// How far along x the corner of the box below is written off the two edges
/// that run to it square to x.
const OFF: f64 = 0.0005;

/// FreeCAD's box with a hole, its corner at (40, 30, 20) written [`OFF`]
/// further along x, and its uncertainty wide enough that the reader does not
/// refuse the edges there for standing off their faces.
fn the_box_with_its_corner_off_its_edges() -> String {
    let text = std::str::from_utf8(BOX_WITH_A_HOLE).expect("FreeCAD writes ASCII");
    let corner = format!("#96 = CARTESIAN_POINT('',({},30.,20.));", 40.0 + OFF);
    [
        ("#96 = CARTESIAN_POINT('',(40.,30.,20.));", corner.as_str()),
        ("LENGTH_MEASURE(1.E-07)", "LENGTH_MEASURE(1.E-04)"),
    ]
    .into_iter()
    .fold(text.to_owned(), |text, (from, to)| {
        assert!(text.contains(from), "the box no longer writes {from}");
        text.replace(from, to)
    })
}

#[test]
fn an_import_off_its_own_edges_is_cut_and_reopened_with_the_same_faces() {
    let text = the_box_with_its_corner_off_its_edges();
    let volume = BOX_WITH_A_HOLE_VOLUME;

    let mut part = made_editable(&imported("box_off_its_edges.step", text.as_bytes()));
    assert_encloses(part.body(), volume, "made editable");
    draw_the_square(&mut part);
    extrude_the_square(&mut part, (-5.0).into(), ExtrusionMode::Cut);

    let cut = part.body().clone();
    live_and_reopened(&part, &|part, when| {
        assert_encloses(part.body(), volume - 500.0, when);
        assert_eq!(faces(part.body()), BOX_WITH_A_HOLE_FACES + 5, "{when}");
        assert_same_flat_faces(part.body(), &cut, when);

        let mut part = part.clone();
        chamfer_the_upright_edge(&mut part);
        let when = format!("{when}, then chamfered");
        assert_encloses(part.body(), volume - 500.0 - CHAMFERED_OFF, &when);
    });
}

#[test]
fn compacting_a_part_on_an_import_keeps_the_import_first() {
    let mut part = a_square_as_high_as_a_variable();
    part.apply(a_sketch_on(WorkPlane::XZ));
    assert!(part.undo(), "the last sketch is undone");

    part.compact_history();

    assert!(
        !part.history.can_redo(),
        "compacted, the part still holds the sketch undone"
    );
    live_and_reopened(&part, &|part, when| {
        let when = format!("compacted, {when}");
        assert_eq!(
            step_kinds(part),
            [StepKind::Import, StepKind::Sketch, StepKind::Extrusion],
            "{when}"
        );
        assert_eq!(
            part.stands_on_an_import(),
            Some("box_with_a_hole.step"),
            "{when}, the part has lost the file it stands on"
        );
        assert_the_square_reaches(part, 25.0, &when);
        assert!(
            (part.to_millimeters(1.0) - 1.0).abs() <= EXACT,
            "{when}, a unit of the part is no longer worth a millimetre"
        );
        for (way, writing) in WRITINGS {
            let when = format!("{when}, then {way}");
            assert_holds_the_step_file(&written(part, writing), BOX_WITH_A_HOLE, &when);
        }

        let mut undone = part.clone();
        while undone.undo() {}
        assert_eq!(
            undone.stands_on_an_import(),
            Some("box_with_a_hole.step"),
            "{when}, undo goes past the import"
        );
        assert_is_the_box_with_a_hole(undone.body(), &format!("{when}, undone to the import"));

        let mut higher = part.clone();
        set_the_height(&mut higher, 8.0, &when);
        assert_the_square_reaches(&higher, 28.0, &format!("{when}, the height changed"));
    });
}
