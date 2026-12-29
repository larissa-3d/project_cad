//! What app · export.rs is held to.
//!
//! Closes #580.
//! - a body the triangles cannot cover at the level asked is not written, and
//!   the message says so — no place is asked and nothing is written —
//!   `a_declined_export_asks_no_destination_writes_nothing_and_says_so`; the
//!   level suggested is one that is written —
//!   `a_level_refused_suggests_only_a_level_that_is_written`; and when none
//!   is, the message says no level fits —
//!   `a_body_no_level_covers_is_told_that_no_level_fits`
//!
//! Closes #581.
//! - to try it: each part opens in FreeCAD — the file the command writes is
//!   the exact solid, where the user chose, under the part's name —
//!   `a_step_export_writes_the_exact_solid_where_the_user_chose_and_says_where`;
//!   a dialog closed writes nothing —
//!   `a_step_save_dialog_closed_writes_nothing_and_leaves_no_message`; a file
//!   the system refuses fills the error bar —
//!   `a_step_file_the_system_refuses_is_handed_back_as_an_error`, the bar
//!   having become the title bar's pill in #726, where it is said is held in
//!   `crates/app/tests/title_bar.rs`
//! - a drawing in units other than millimetres is written in millimetres: the
//!   part's own millimetres per unit is the one handed to the writer —
//!   `a_step_export_of_a_part_drawn_at_a_scale_is_written_at_its_millimetres_per_unit`
//!
//! Closes #1186 — the whole transcription is in
//! `crates/solid/tests/a_part_read_from_stl.rs`; this is a bullet the review
//! found.
//! - found in review: a mesh opened from an STL file is exported as its own
//!   triangles, where the message said they did not cover the part at any
//!   level — `an_opened_mesh_is_exported_as_its_own_triangles`
//!
//! Closes #1216 — the application's half of the export of a part of several
//! bodies; the writer's half is transcribed in
//! `crates/solid/tests/a_part_written_to_step.rs`.
//! - STEP export of such a part writes every body, and the file reads back as
//!   the same bodies, in the same order —
//!   `a_step_export_of_an_imported_part_of_two_bodies_writes_both_as_they_were_read`
//! - STL export of such a part writes every body —
//!   `an_stl_export_of_an_imported_part_of_two_bodies_writes_the_triangles_of_both`
//! - a body the triangles cannot cover declines the whole export rather than
//!   writing the others, and no level is suggested that does not write them
//!   all — `a_body_of_an_imported_part_no_level_covers_declines_the_whole_export`;
//!   a STEP body the writer declines — no test: every body a STEP file is read
//!   into is exact, so no imported part holds one; the writer's own refusal is
//!   held in `crates/solid/tests/a_part_written_to_step.rs`
//! - what must not break: a part of one body is exported as before — no test:
//!   `an_export_writes_the_bytes_where_the_user_chose_clears_the_last_message_and_says_where`
//!   and `a_step_export_writes_the_exact_solid_where_the_user_chose_and_says_where`
//!   only hold that the file holds what the writer writes of the body, byte for
//!   byte, not that those bytes are the ones written before this change
//!
//! Closes #1329 — the whole transcription is in
//! `crates/solid/tests/a_step_solid_with_no_face_is_refused_read_or_written.rs`;
//! this is the application's half of the export of an empty part.
//! - A test exports an empty body and is told so, with no file left behind — a
//!   new part, and one a cut took everything from: no place is asked, nothing is
//!   written, and the message says why —
//!   `a_step_export_of_a_part_holding_nothing_asks_no_destination_writes_nothing_and_says_so`
//!
//! What a model's `export_step` and `export_stl` write is what these write, of
//! the same part at the same level, a part of #1367 transcribed in
//! `crates/app/tests/serving_a_model.rs` —
//! `an_export_by_command_is_that_of_the_application`

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use chrono::Utc;
use glam::DVec2;
use larissa_part::{
    Entry, ExtrusionMode, FileError, Files, Folders, InMemoryFiles, Operation, PartDocument,
    PointRef,
};
use larissa_prefs::Command;
use larissa_sketch::{DimensionTarget, SegmentId, WorkPlane};
use larissa_solid::step::Unwritten;

use super::{step, stl};
use crate::export::export_request;
use crate::lang::Catalogue;
use crate::screens::SketchContext;
use crate::screens::extrusion::ExtrusionState;
use crate::screens::sketch::SketchEditor;
use crate::wording;

fn a_block() -> PartDocument {
    let mut document = PartDocument::new("Platine", Utc::now());
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::new(10.0, 20.0)),
        construction: false,
    });
    raised(document, DVec2::new(5.0, 10.0))
}

/// A disc of `radius` millimetres, 10 high: past a radius of 1062 mm the 1024
/// chords a turn holds leave « Fine » behind, past 21 m « Grossière » too.
fn a_disc(radius: f64) -> PartDocument {
    a_disc_about(DVec2::ZERO, radius)
}

fn a_disc_about(center: DVec2, radius: f64) -> PartDocument {
    let mut document = PartDocument::new("Disque", Utc::now());
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::New(center),
        radius,
        rim: Vec::new(),
        construction: false,
    });
    raised(document, center)
}

fn raised(mut document: PartDocument, inside: DVec2) -> PartDocument {
    document.apply(Operation::Extrude {
        sketch: 0,
        areas: document.areas_at(0, &[inside]),
        distance: 10.0.into(),
        mode: ExtrusionMode::Add,
    });
    assert!(!document.body().is_empty(), "the part holds matter");
    document
}

/// The message and the error the export hands back, an older message standing
/// before it.
struct Said {
    message: Option<String>,
    error: Option<String>,
}

fn exported(
    document: &mut PartDocument,
    level: Command,
    files: &impl Files,
    destination: impl FnOnce(&str) -> Option<PathBuf>,
) -> Said {
    let request = export_request(level, document).expect("a level asks for an export");
    let mut editor = SketchEditor {
        message: Some("left by the last command".into()),
        ..SketchEditor::default()
    };
    let mut extrusion = ExtrusionState::default();
    let lang = Catalogue::french();
    let mut error = None;
    let mut part = SketchContext {
        document,
        editor: &mut editor,
        extrusion: &mut extrusion,
        lang: &lang,
    };

    stl(level, request, &mut part, files, destination, &mut error);

    Said {
        message: editor.message,
        error,
    }
}

fn never_asked(_: &str) -> Option<PathBuf> {
    panic!("a place to write to is asked for a file that will not be written")
}

struct RefusingFiles;

impl Files for RefusingFiles {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        Err(FileError::Absent(path.to_path_buf()))
    }

    fn write(&self, path: &Path, _: &[u8]) -> Result<(), FileError> {
        Err(FileError::Refused(path.to_path_buf()))
    }

    fn exists(&self, _: &Path) -> bool {
        false
    }
}

#[test]
fn a_declined_export_asks_no_destination_writes_nothing_and_says_so() {
    let files = InMemoryFiles::default();

    let said = exported(
        &mut a_disc(2000.0),
        Command::ExportStlFine,
        &files,
        never_asked,
    );

    let message = said.message.expect("the status line says why");
    assert!(
        message.contains("n'a pas été écrit"),
        "the status line says no file was written: {message}"
    );
    assert_eq!(said.error, None);
}

#[test]
fn a_level_refused_suggests_only_a_level_that_is_written() {
    let lang = Catalogue::french();
    let mut disc = a_disc(2000.0);

    let said = exported(
        &mut disc,
        Command::ExportStlFine,
        &InMemoryFiles::default(),
        never_asked,
    );

    let message = said.message.expect("the status line says why");
    let suggested = [Command::ExportStlNormal, Command::ExportStlCoarse]
        .into_iter()
        .find(|level| {
            message == wording::export::uncovered(&lang, Command::ExportStlFine, Some(*level))
        })
        .unwrap_or_else(|| panic!("no coarser level is suggested: {message}"));
    let files = InMemoryFiles::default();
    let path = PathBuf::from("/exports/Disque.stl");
    let written = exported(&mut disc, suggested, &files, |_| Some(path.clone()));
    assert!(
        files.exists(&path),
        "{suggested:?} was suggested and writes nothing: {:?}",
        written.message
    );
}

#[test]
fn a_body_no_level_covers_is_told_that_no_level_fits() {
    let lang = Catalogue::french();
    let mut disc = a_disc(25_000.0);

    for level in [
        Command::ExportStlCoarse,
        Command::ExportStlNormal,
        Command::ExportStlFine,
    ] {
        let said = exported(&mut disc, level, &InMemoryFiles::default(), never_asked);

        assert_eq!(
            said.message,
            Some(wording::export::uncovered(&lang, level, None)),
            "a disc 50 m across fits no level, asked {level:?}"
        );
    }
}

#[test]
fn an_export_writes_the_bytes_where_the_user_chose_clears_the_last_message_and_says_where() {
    let mut document = a_block();
    let files = InMemoryFiles::default();
    let path = PathBuf::from("/exports/plaque.stl");
    let offered = Cell::new(String::new());

    let said = exported(&mut document, Command::ExportStlNormal, &files, |name| {
        offered.set(name.to_string());
        Some(path.clone())
    });

    let request = export_request(Command::ExportStlNormal, &document).expect("an export");
    let bytes = larissa_solid::stl::of(document.body(), request.gap, request.millimetres_per_unit)
        .expect("a block is covered");
    assert_eq!(
        files.read(&path).ok(),
        Some(bytes),
        "the file holds the part"
    );
    assert!(
        offered.take().contains("Platine"),
        "the place asked for is offered under the part's name"
    );
    let message = said.message.expect("the status line says where");
    assert!(
        message.contains(&path.display().to_string()) && !message.contains("left by"),
        "the status line says where the file went, and only that: {message}"
    );
    assert_eq!(said.error, None);
}

#[test]
fn a_save_dialog_closed_writes_nothing_and_leaves_no_message() {
    let files = InMemoryFiles::default();

    let said = exported(&mut a_block(), Command::ExportStlNormal, &files, |_| None);

    assert_eq!(said.message, None, "a cancelled export says nothing");
    assert_eq!(said.error, None);
    assert!(
        !files.exists(Path::new("/")),
        "nothing was written anywhere"
    );
}

#[test]
fn a_file_the_system_refuses_is_handed_back_as_an_error() {
    let path = PathBuf::from("/locked/plaque.stl");

    let said = exported(
        &mut a_block(),
        Command::ExportStlNormal,
        &RefusingFiles,
        |_| Some(path.clone()),
    );

    let error = said
        .error
        .expect("the export hands back that the write failed");
    assert!(
        error.contains(&path.display().to_string()),
        "the error names the file refused: {error}"
    );
}

/// A block 10 by 20 units raised 10, its first side typed 25 mm before
/// anything is raised: a part drawn at 2.5 mm a unit.
fn a_block_drawn_at_a_scale() -> PartDocument {
    let mut document = PartDocument::new("Platine", Utc::now());
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::new(10.0, 20.0)),
        construction: false,
    });
    document.apply(Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Length(SegmentId(0)),
        value: 25.0.into(),
        placement: None,
    });
    raised(document, DVec2::new(5.0, 10.0))
}

fn exported_to_step(
    document: &mut PartDocument,
    files: &impl Files,
    destination: impl FnOnce(&str) -> Option<PathBuf>,
) -> Said {
    let mut editor = SketchEditor {
        message: Some("left by the last command".into()),
        ..SketchEditor::default()
    };
    let mut extrusion = ExtrusionState::default();
    let lang = Catalogue::french();
    let mut error = None;
    let mut part = SketchContext {
        document,
        editor: &mut editor,
        extrusion: &mut extrusion,
        lang: &lang,
    };

    step(&mut part, files, destination, &mut error);

    Said {
        message: editor.message,
        error,
    }
}

#[test]
fn a_step_export_writes_the_exact_solid_where_the_user_chose_and_says_where() {
    let mut document = a_block();
    let files = InMemoryFiles::default();
    let path = PathBuf::from("/exports/plaque.step");
    let offered = Cell::new(String::new());

    let said = exported_to_step(&mut document, &files, |name| {
        offered.set(name.to_string());
        Some(path.clone())
    });

    let text =
        larissa_solid::step::of(document.body(), document.scale()).expect("a block is exact");
    assert_eq!(
        files.read(&path).ok(),
        Some(text.into_bytes()),
        "the file holds the part's exact solid"
    );
    assert!(
        offered.take().contains("Platine"),
        "the place asked for is offered under the part's name"
    );
    let message = said.message.expect("the status line says where");
    assert!(
        message.contains(&path.display().to_string()) && !message.contains("left by"),
        "the status line says where the file went, and only that: {message}"
    );
    assert_eq!(said.error, None);
}

#[test]
fn a_step_export_of_a_part_drawn_at_a_scale_is_written_at_its_millimetres_per_unit() {
    let mut document = a_block_drawn_at_a_scale();
    assert!(
        (document.scale() - 2.5).abs() < 1e-9,
        "{}",
        document.scale()
    );
    let files = InMemoryFiles::default();
    let path = PathBuf::from("/exports/plaque.step");

    exported_to_step(&mut document, &files, |_| Some(path.clone()));

    let in_millimetres = larissa_solid::step::of(document.body(), 2.5).expect("a block is exact");
    let in_units = larissa_solid::step::of(document.body(), 1.0).expect("a block is exact");
    let written = files.read(&path).expect("the file is written");
    assert_eq!(
        written,
        in_millimetres.into_bytes(),
        "the file is written at the part's 2.5 mm a unit"
    );
    assert_ne!(written, in_units.into_bytes(), "the scale changes the file");
}

#[test]
fn a_step_save_dialog_closed_writes_nothing_and_leaves_no_message() {
    let files = InMemoryFiles::default();

    let said = exported_to_step(&mut a_block(), &files, |_| None);

    assert_eq!(said.message, None, "a cancelled export says nothing");
    assert_eq!(said.error, None);
    assert!(
        !files.exists(Path::new("/")),
        "nothing was written anywhere"
    );
}

#[test]
fn a_step_file_the_system_refuses_is_handed_back_as_an_error() {
    let path = PathBuf::from("/locked/plaque.step");

    let said = exported_to_step(&mut a_block(), &RefusingFiles, |_| Some(path.clone()));

    let error = said
        .error
        .expect("the export hands back that the write failed");
    assert!(
        error.contains(&path.display().to_string()),
        "the error names the file refused: {error}"
    );
}

/// The block of [`a_block`], cut twice as deep as it is high.
fn a_block_cut_away_whole() -> PartDocument {
    let mut document = a_block();
    document.apply(Operation::Extrude {
        sketch: 0,
        areas: document.areas_at(0, &[DVec2::new(5.0, 10.0)]),
        distance: 20.0.into(),
        mode: ExtrusionMode::Cut,
    });
    document
}

#[test]
fn a_step_export_of_a_part_holding_nothing_asks_no_destination_writes_nothing_and_says_so() {
    let refused = wording::export::unwritten(&Catalogue::french(), Unwritten::Empty);

    for (what, mut document) in [
        ("a new part", PartDocument::new("Platine", Utc::now())),
        ("a block cut away whole", a_block_cut_away_whole()),
    ] {
        assert!(document.body().is_empty(), "{what} holds matter");
        let files = InMemoryFiles::default();

        let said = exported_to_step(&mut document, &files, never_asked);

        assert_eq!(said.message.as_ref(), Some(&refused), "{what}");
        assert_eq!(said.error, None, "{what}");
        assert!(
            !files.exists(Path::new("/")),
            "{what} is written somewhere all the same"
        );
    }
}

#[test]
fn an_opened_mesh_is_exported_as_its_own_triangles() {
    let files = InMemoryFiles::default();
    let opened = PathBuf::from("/imports/platine.stl");
    let file = larissa_solid::stl::of(a_block().body(), 0.02, 1.0).expect("a block is covered");
    files.write(&opened, &file).expect("the file is laid");
    let mut document =
        PartDocument::imported_stl(&files, &opened, 1.0, Utc::now()).expect("the mesh opens");
    let path = PathBuf::from("/exports/platine.stl");

    let said = exported(&mut document, Command::ExportStlFine, &files, |_| {
        Some(path.clone())
    });

    let written = files.read(&path).unwrap_or_else(|_| {
        panic!(
            "the opened mesh is not written, the status line saying {:?}",
            said.message
        )
    });
    let triangles = |bytes: &[u8]| {
        larissa_solid::stl::read(bytes, 1.0)
            .expect("the file is read")
            .triangles()
    };
    assert_eq!(
        triangles(&written),
        triangles(&file),
        "the opened mesh is written as other triangles than its own"
    );
    assert_eq!(said.error, None);
}

/// The part opened from a STEP file holding the solid of `first` and then the
/// solid of `second`, each in a representation of its own, the second's
/// instances numbered past the first's.
fn imported_of(first: &PartDocument, second: &PartDocument) -> PartDocument {
    const APART: usize = 100_000;
    let written = |part: &PartDocument| {
        larissa_solid::step::of(part.body(), 1.0).expect("the part is written")
    };
    let (first, second) = (written(first), written(second));
    let (_, data) = second.split_once("DATA;").expect("a data section");
    let (data, _) = data.rsplit_once("ENDSEC;").expect("it closes");
    let mut pieces = data.split('#');
    let mut renumbered = pieces.next().unwrap_or_default().to_owned();
    for piece in pieces {
        let end = piece
            .find(|character: char| !character.is_ascii_digit())
            .expect("a number is followed by something");
        let number: usize = piece[..end].parse().expect("an instance number");
        renumbered += &format!("#{}{}", number + APART, &piece[end..]);
    }
    let (before, after) = first.rsplit_once("ENDSEC;").expect("the data closes");
    let text = format!("{before}{renumbered}ENDSEC;{after}");
    let files = InMemoryFiles::default();
    let path = PathBuf::from("/imports/assembly.step");
    files
        .write(&path, text.as_bytes())
        .expect("the file is laid");
    let document = PartDocument::imported(&files, &path, Utc::now()).expect("the STEP opens");
    assert_eq!(document.bodies().len(), 2, "the part holds both solids");
    document
}

fn a_block_and_a_post() -> PartDocument {
    imported_of(&a_block(), &a_disc_about(DVec2::new(60.0, 10.0), 5.0))
}

#[test]
fn a_step_export_of_an_imported_part_of_two_bodies_writes_both_as_they_were_read() {
    let mut document = a_block_and_a_post();
    let files = InMemoryFiles::default();
    let path = PathBuf::from("/exports/assembly.step");

    let said = exported_to_step(&mut document, &files, |_| Some(path.clone()));

    let written = files.read(&path).expect("the file is written");
    let read = larissa_solid::step::read(&String::from_utf8_lossy(&written), 1.0)
        .expect("the file written is read");
    assert_eq!(
        read.len(),
        2,
        "the file written holds another number of bodies than the part"
    );
    for (rank, (read, held)) in read.iter().zip(document.bodies()).enumerate() {
        let (low, high) = held.bounds().expect("the body holds matter");
        let (read_low, read_high) = read.bounds().expect("the body read holds matter");
        assert_eq!(
            read.faces_end(),
            held.faces_end(),
            "the faces of body {rank}"
        );
        assert!(
            (read.volume() - held.volume()).abs() <= 1e-9 * held.volume(),
            "body {rank} is written holding {}, not {}",
            read.volume(),
            held.volume()
        );
        assert!(
            (read_low - low).abs().max_element() <= 1e-6
                && (read_high - high).abs().max_element() <= 1e-6,
            "body {rank} is written from {read_low} to {read_high}, it stands from {low} to {high}"
        );
    }
    assert_eq!(said.error, None);
}

/// Each triangle of the STL file, told apart, in no particular order.
fn triangles_of(bytes: &[u8]) -> Vec<String> {
    let mut triangles: Vec<String> = larissa_solid::stl::read(bytes, 1.0)
        .expect("the file is read")
        .triangles()
        .iter()
        .map(|triangle| format!("{triangle:?}"))
        .collect();
    triangles.sort_unstable();
    triangles
}

#[test]
fn an_stl_export_of_an_imported_part_of_two_bodies_writes_the_triangles_of_both() {
    let mut document = a_block_and_a_post();
    let files = InMemoryFiles::default();
    let path = PathBuf::from("/exports/assembly.stl");

    let said = exported(&mut document, Command::ExportStlNormal, &files, |_| {
        Some(path.clone())
    });

    let request = export_request(Command::ExportStlNormal, &document).expect("an export");
    let mut expected: Vec<String> = (document.bodies().iter())
        .flat_map(|body| {
            let alone = larissa_solid::stl::of(body, request.gap, request.millimetres_per_unit)
                .expect("each body is covered");
            triangles_of(&alone)
        })
        .collect();
    expected.sort_unstable();
    let written = triangles_of(&files.read(&path).expect("the file is written"));
    assert_eq!(
        written.len(),
        expected.len(),
        "the file holds another number of triangles than the two bodies take"
    );
    assert!(
        written == expected,
        "the file holds other triangles than the two bodies'"
    );
    assert_eq!(said.error, None);
}

#[test]
fn a_body_of_an_imported_part_no_level_covers_declines_the_whole_export() {
    let lang = Catalogue::french();
    let (small, wide) = (a_block(), a_disc(25_000.0));

    for (first, second) in [(&small, &wide), (&wide, &small)] {
        let mut document = imported_of(first, second);

        let said = exported(
            &mut document,
            Command::ExportStlFine,
            &InMemoryFiles::default(),
            never_asked,
        );

        assert_eq!(
            said.message,
            Some(wording::export::uncovered(
                &lang,
                Command::ExportStlFine,
                None
            )),
            "no level writes both bodies, so none is suggested"
        );
    }
}

/// One disk held by the test and by the model at once.
#[derive(Clone, Default)]
struct SharedDisk(Rc<InMemoryFiles>);

impl Files for SharedDisk {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        self.0.read(path)
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        self.0.write(path, bytes)
    }

    fn exists(&self, path: &Path) -> bool {
        self.0.exists(path)
    }
}

impl Folders for SharedDisk {
    fn entries(&self, folder: &Path) -> Result<Vec<Entry>, FileError> {
        self.0.entries(folder)
    }

    fn create(&self, folder: &Path) -> Result<(), FileError> {
        self.0.create(folder)
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<(), FileError> {
        self.0.rename(from, to)
    }

    fn discard(&self, path: &Path) -> Result<(), FileError> {
        self.0.discard(path)
    }
}

/// What a model's command writes of the part kept at `/parts/part.lpart`.
fn written_by_command(disk: &SharedDisk, name: &str, asked: serde_json::Value) -> Vec<u8> {
    let mut session = larissa_mcp::Session::new(disk.clone(), Utc::now, None);
    let path = PathBuf::from("/exports/by_command");
    let path = path.with_extension(if name == "export_step" { "step" } else { "stl" });
    let mut export = asked;
    export["path"] = serde_json::json!(path);
    export["overwrite"] = serde_json::json!(true);
    for (name, arguments) in [
        (
            "open_part",
            serde_json::json!({"path": "/parts/part.lpart"}),
        ),
        (name, export),
    ] {
        larissa_mcp::Command::read(name, arguments)
            .and_then(|command| session.carry_out(command))
            .unwrap_or_else(|refused| panic!("{name} was refused: {refused}"));
    }
    disk.read(&path).expect("the command wrote its file")
}

#[test]
fn an_export_by_command_is_that_of_the_application() {
    for mut document in [a_disc(20.0), a_block_drawn_at_a_scale()] {
        let disk = SharedDisk::default();
        document
            .save(&disk, Path::new("/parts/part.lpart"), Utc::now())
            .expect("the part is kept");
        let by_hand = Path::new("/exports/by_hand");
        for (level, fineness) in [
            (Command::ExportStlCoarse, "coarse"),
            (Command::ExportStlNormal, "normal"),
            (Command::ExportStlFine, "fine"),
        ] {
            exported(&mut document, level, &disk, |_| Some(by_hand.into()));
            let by_command = written_by_command(
                &disk,
                "export_stl",
                serde_json::json!({"fineness": fineness}),
            );
            assert!(
                disk.read(by_hand).ok() == Some(by_command),
                "{fineness}: the command writes another file than the application"
            );
        }
        exported_to_step(&mut document, &disk, |_| Some(by_hand.into()));
        let by_command = written_by_command(&disk, "export_step", serde_json::json!({}));
        assert!(
            disk.read(by_hand).ok() == Some(by_command),
            "the command writes another STEP file than the application"
        );
    }
}
