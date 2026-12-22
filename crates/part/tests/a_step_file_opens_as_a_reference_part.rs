//! A STEP file opened as a part: read through the `Files` port into a part of
//! no history, named after the file, its body the solid the file holds — a
//! reference that is never written, to the file it came from or beside it.
//!
//! Closes #1185 — the kernel's half is transcribed in
//! `crates/solid/tests/a_part_read_from_step.rs`; these are the bullets the
//! part document holds.
//! - A STEP exported by Larissa 3D opens, with the same volume and face count —
//!   the document a STEP Larissa wrote opens as is named after the file, holds
//!   no history, says it is a reference, and its body is the exported one's,
//!   of the same volume, faces and bounds —
//!   `a_step_file_larissa_wrote_opens_as_a_reference_part_named_after_it_with_its_body`
//! - A STEP with a B-spline face is declined, and the message names the face —
//!   the part file error carries the reader's case, which names the face —
//!   `a_step_file_the_reader_declines_comes_back_as_a_part_file_error_carrying_its_case`;
//!   the message is the interface's
//! - An imported body cannot be edited and the interface says so — a
//!   reference part's save and put-away write nothing, to the STEP file it
//!   came from or anywhere else, while a part of its own is written as before —
//!   `a_reference_part_is_never_written_whether_saved_or_put_away`; that no
//!   command edits it and the notice saying so are the interface's
//! - found in review: nothing done to a reference part through the document
//!   changes its history, its variables, its sketches or its body — an
//!   operation applied or inserted, a step of matter changed, a variable
//!   added, an undo, a redo, a rewind, a compaction —
//!   `nothing_done_to_a_reference_part_changes_its_history_its_variables_or_its_body`;
//!   laying a rule in a dimension's place needs a sketch, which a reference
//!   part never has
//!
//! Closes #1216 — the part's half of the first slice; the reader's half is
//! transcribed in `crates/solid/tests/a_step_file_of_several_solids.rs`, what
//! is drawn, picked, measured, sectioned and framed in
//! `crates/app/tests/measuring_and_sectioning_an_imported_part.rs`, and the
//! export in `crates/solid/tests/a_part_written_to_step.rs`.
//! - A STEP of two solids opens as two reference bodies — the document holds
//!   one body for each, in the file's order, has no history and is a
//!   reference —
//!   `a_step_file_of_two_solids_opens_as_a_reference_part_of_two_bodies`
//! - what must not break, #1185: an imported part is never written —
//!   `a_reference_part_of_two_bodies_is_never_written`; and no change reaches
//!   its bodies — `nothing_done_to_a_reference_part_of_two_bodies_changes_them`
//! - what must not break: a file of one solid opens as before, and a part
//!   drawn here or new holds the one body it shows —
//!   `a_part_of_one_solid_holds_one_body_the_one_it_shows`
//!
//! Closes #1215 — the part's half; the whole transcription is in
//! `crates/solid/tests/a_step_file_of_several_solids.rs`.
//! - A STEP whose solid is placed by an `ITEM_DEFINED_TRANSFORMATION` opens
//!   where the file places it — each body of the reference part stands at its
//!   place —
//!   `a_step_file_that_places_a_solid_opens_with_each_body_at_its_place`

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use glam::{DVec2, DVec3};
use larissa_part::history::{ExtrusionMode, Operation, PointRef};
use larissa_part::{FileError, Files, Formula, PartDocument, PartFileError, VariableChange};
use larissa_sketch::WorkPlane;
use larissa_solid::step::{self, Unread};
use larissa_solid::{Body, stl};

/// Files that never leave the process, and every path anything was written
/// to, in order.
#[derive(Default)]
struct Memory {
    files: RefCell<BTreeMap<PathBuf, Vec<u8>>>,
    written: RefCell<Vec<PathBuf>>,
}

impl Memory {
    fn holding(path: &Path, text: &str) -> Memory {
        let memory = Memory::default();
        memory
            .files
            .borrow_mut()
            .insert(path.to_path_buf(), text.as_bytes().to_vec());
        memory
    }

    fn contents(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        self.files.borrow().clone()
    }
}

impl Files for Memory {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        self.files
            .borrow()
            .get(path)
            .cloned()
            .ok_or_else(|| FileError::Absent(path.to_path_buf()))
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        self.written.borrow_mut().push(path.to_path_buf());
        self.files
            .borrow_mut()
            .insert(path.to_path_buf(), bytes.to_vec());
        Ok(())
    }

    fn exists(&self, path: &Path) -> bool {
        self.files.borrow().contains_key(path)
    }
}

fn at(text: &str) -> DateTime<Utc> {
    text.parse().expect("a date")
}

const IMPORTED: &str = "/imports/bracket.step";

/// A part drawn the way the application draws one: a rectangle of 30 by 20
/// on the ground, raised 10.
fn bracket() -> PartDocument {
    let mut document = PartDocument::new("Bracket", at("2026-12-09T09:00:00Z"));
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::new(30.0, 20.0)),
        construction: false,
    });
    let areas = document.areas_at(0, &[DVec2::new(15.0, 10.0)]);
    document.apply(Operation::Extrude {
        sketch: 0,
        areas,
        distance: 10.0.into(),
        mode: ExtrusionMode::Add,
    });
    document
}

/// A part of one block of 10 by 10 raised 5, standing apart from the bracket.
fn spacer() -> PartDocument {
    let mut document = PartDocument::new("Spacer", at("2026-12-09T09:00:00Z"));
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::new(40.0, 0.0)),
        opposite: PointRef::New(DVec2::new(50.0, 10.0)),
        construction: false,
    });
    let areas = document.areas_at(0, &[DVec2::new(45.0, 5.0)]);
    document.apply(Operation::Extrude {
        sketch: 0,
        areas,
        distance: 5.0.into(),
        mode: ExtrusionMode::Add,
    });
    document
}

/// The STEP of the bracket and that of the spacer written as one file, the
/// spacer's instances numbered past the bracket's, each solid in a
/// representation of its own.
fn bracket_and_spacer() -> String {
    const APART: usize = 100_000;
    let written = |part: &PartDocument| step::of(part.body(), 1.0).expect("the part is written");
    let (first, second) = (written(&bracket()), written(&spacer()));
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
    format!("{before}{renumbered}ENDSEC;{after}")
}

fn opened(files: &Memory) -> PartDocument {
    PartDocument::imported(files, Path::new(IMPORTED), at("2026-12-09T10:00:00Z"))
        .unwrap_or_else(|error| panic!("the STEP does not open: {error:?}"))
}

/// A body's volume, its faces and its box.
type Measured = (f64, usize, Option<(DVec3, DVec3)>);

/// What tells each body of a part apart.
fn measured(part: &PartDocument) -> Vec<Measured> {
    (part.bodies().iter())
        .map(|body| (body.volume(), faces(body), body.bounds()))
        .collect()
}

/// Whether a body is the one a drawn part holds: its faces, and its volume
/// and box within what rounding stays under.
fn is_the_body_of(body: &Body, drawn: &PartDocument) -> bool {
    let expected = drawn.body();
    let (Some((low, high)), Some((expected_low, expected_high))) =
        (body.bounds(), expected.bounds())
    else {
        return false;
    };
    let reach = expected_low.abs().max(expected_high.abs()).max_element();
    faces(body) == faces(expected)
        && (body.volume() - expected.volume()).abs() <= EXACT * expected.volume()
        && (low - expected_low).abs().max_element() <= EXACT * reach
        && (high - expected_high).abs().max_element() <= EXACT * reach
}

/// How far apart two measures of one exact body may stand, relative to their
/// size: a billionth, the kernel's own, which rounding stays under and any
/// surface moved, or any corner, does not.
const EXACT: f64 = 1e-9;

/// The faces a body answers to: each number a step gave that a face of it
/// still carries, and each piece a cut parted from a face.
fn faces(body: &Body) -> usize {
    let numbered = (0..body.faces_end())
        .filter(|&face| body.has_face(face))
        .count();
    numbered + body.pieces().len()
}

#[test]
fn a_step_file_larissa_wrote_opens_as_a_reference_part_named_after_it_with_its_body() {
    let exported = bracket();
    let text = step::of(exported.body(), 1.0).expect("the bracket is written to STEP");
    let files = Memory::holding(Path::new(IMPORTED), &text);

    let imported = PartDocument::imported(&files, Path::new(IMPORTED), at("2026-12-09T10:00:00Z"))
        .unwrap_or_else(|error| panic!("the bracket's STEP does not open: {error:?}"));

    assert_eq!(
        imported.name(),
        "bracket",
        "the part is named after the file"
    );
    assert!(
        imported.history.is_empty(),
        "an imported part has no history"
    );
    assert!(
        imported.is_reference(),
        "an imported part is not a reference"
    );
    assert!(
        !exported.is_reference(),
        "a part drawn here is taken for a reference"
    );
    let body = imported.body();
    assert!(
        body.is_exact(),
        "the imported body is on the flats, not exact"
    );
    let (low, high) = exported.body().bounds().expect("the bracket holds matter");
    let reach = high.abs().max(low.abs()).max_element();
    assert!(
        (body.volume() - exported.body().volume()).abs() <= EXACT * exported.body().volume(),
        "the imported body encloses {}, the bracket {}",
        body.volume(),
        exported.body().volume()
    );
    assert_eq!(
        faces(body),
        faces(exported.body()),
        "the imported body answers to {} faces, the bracket to {}",
        faces(body),
        faces(exported.body())
    );
    let (read_low, read_high) = body.bounds().expect("the imported body holds matter");
    assert!(
        (read_low - low).abs().max_element() <= EXACT * reach
            && (read_high - high).abs().max_element() <= EXACT * reach,
        "the imported body spans {read_low} to {read_high}, the bracket {low} to {high}"
    );
}

/// The file `step::of` writes for the bracket, its first face named 'Top'
/// and laid on a B-spline surface rather than its plane: a face the reader
/// declines. Handed back with that face's number.
fn bracket_with_a_b_spline_face() -> (String, usize) {
    let text = step::of(bracket().body(), 1.0).expect("the bracket is written to STEP");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let number_of = |line: &str| -> usize {
        let (number, _) = line.split_once('=').expect("an instance line");
        number
            .trim_start_matches('#')
            .parse()
            .expect("an instance number")
    };
    let at_face = (lines.iter())
        .position(|line| line.contains("=ADVANCED_FACE('',"))
        .expect("the file holds a face");
    let face = number_of(&lines[at_face]);
    let (_, after_bounds) = lines[at_face]
        .split_once("),#")
        .expect("the face names its surface");
    let surface: usize = after_bounds[..after_bounds.find(',').expect("then its sense")]
        .parse()
        .expect("a surface number");
    lines[at_face] = lines[at_face].replace("=ADVANCED_FACE('',", "=ADVANCED_FACE('Top',");
    let at_surface = (lines.iter())
        .position(|line| line.starts_with(&format!("#{surface}=PLANE(")))
        .expect("the face stands on a plane");
    let (_, placement) = lines[at_surface]
        .split_once(",#")
        .expect("the plane's placement");
    let placement: usize = placement
        .trim_end_matches(");")
        .parse()
        .expect("a placement");
    let origin = (lines.iter())
        .find(|line| line.starts_with(&format!("#{placement}=AXIS2_PLACEMENT_3D(")))
        .and_then(|line| line.split_once(",#"))
        .and_then(|(_, rest)| rest.split(',').next())
        .expect("the placement's origin")
        .to_owned();
    lines[at_surface] = format!(
        "#{surface}=B_SPLINE_SURFACE_WITH_KNOTS('',1,1,((#{origin},#{origin}),(#{origin},#{origin})),\
         .UNSPECIFIED.,.F.,.F.,.F.,(2,2),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.);"
    );
    (lines.join("\n") + "\n", face)
}

#[test]
fn a_step_file_the_reader_declines_comes_back_as_a_part_file_error_carrying_its_case() {
    let (text, top) = bracket_with_a_b_spline_face();
    let files = Memory::holding(Path::new(IMPORTED), &text);

    let opened = PartDocument::imported(&files, Path::new(IMPORTED), at("2026-12-09T10:00:00Z"));

    match opened {
        Err(PartFileError::Unread(Unread::UnheldSurface {
            face,
            name,
            keyword,
        })) => {
            assert_eq!(face, top, "the face declined is not the one on a B-spline");
            assert_eq!(
                name, "Top",
                "the face declined is not named as the file names it"
            );
            assert_eq!(keyword, "B_SPLINE_SURFACE_WITH_KNOTS");
        }
        Err(other) => panic!("the STEP is declined, but not by the reader's case: {other:?}"),
        Ok(_) => panic!("a STEP with a face on a B-spline opens"),
    }
}

#[test]
fn a_reference_part_is_never_written_whether_saved_or_put_away() {
    let exported = bracket();
    let text = step::of(exported.body(), 1.0).expect("the bracket is written to STEP");
    let files = Memory::holding(Path::new(IMPORTED), &text);
    let imported = PartDocument::imported(&files, Path::new(IMPORTED), at("2026-12-09T10:00:00Z"))
        .unwrap_or_else(|error| panic!("the bracket's STEP does not open: {error:?}"));
    let before = files.contents();
    let later = at("2026-12-09T11:00:00Z");
    let beside = Path::new("/imports/bracket.lpart");

    for path in [Path::new(IMPORTED), beside] {
        assert!(
            imported.save(&files, path, later).is_ok(),
            "saving a reference part to {} is an error",
            path.display()
        );
        assert!(
            imported.put_away(&files, path, later).is_ok(),
            "putting a reference part away to {} is an error",
            path.display()
        );
    }

    assert_eq!(
        files.written.borrow().as_slice(),
        &[] as &[PathBuf],
        "a reference part was written"
    );
    assert!(
        files.contents() == before,
        "the files changed under a reference part"
    );
    exported
        .save(&files, beside, later)
        .expect("the bracket drawn here is saved");
    assert_eq!(
        files.written.borrow().as_slice(),
        &[beside.to_path_buf()],
        "a part drawn here is no longer written where it is saved"
    );
}

/// Something done to a part through the document, and what it is called.
type Attempt = (&'static str, fn(&mut PartDocument));

/// A sketch on the ground: what every attempt below would add to a part.
fn a_sketch() -> Operation {
    Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    }
}

/// Everything that changes a part of one's own through the document.
fn attempts() -> [Attempt; 8] {
    [
        ("apply", |part| {
            part.apply(a_sketch());
        }),
        ("insert_after", |part| {
            part.insert_after(0, a_sketch());
        }),
        ("apply of a changed step of matter", |part| {
            part.apply(Operation::EditMatter {
                raised_by: 0,
                to: Box::new(a_sketch()),
            });
        }),
        ("change_variable", |part| {
            let _ = part.change_variable(VariableChange::Added {
                name: "width".into(),
                formula: Formula::from(120.0),
            });
        }),
        ("undo", |part| {
            part.undo();
        }),
        ("redo", |part| {
            part.redo();
        }),
        ("rewind_to", |part| part.rewind_to(0)),
        ("compact_history", |part| part.compact_history()),
    ]
}

#[test]
fn nothing_done_to_a_reference_part_changes_its_history_its_variables_or_its_body() {
    let text = step::of(bracket().body(), 1.0).expect("the bracket is written to STEP");
    let files = Memory::holding(Path::new(IMPORTED), &text);
    let imported = || {
        PartDocument::imported(&files, Path::new(IMPORTED), at("2026-12-09T10:00:00Z"))
            .unwrap_or_else(|error| panic!("the bracket's STEP does not open: {error:?}"))
    };
    let (volume, faces_read) = {
        let reference = imported();
        (reference.body().volume(), faces(reference.body()))
    };
    let mut changed = Vec::new();
    for (attempt, done) in attempts() {
        let mut part = imported();
        done(&mut part);
        part.undo();
        let body = part.body();
        let kept = part.history.is_empty()
            && part.variables().live().next().is_none()
            && part.sketches().is_empty()
            && (body.volume() - volume).abs() <= EXACT * volume
            && faces(body) == faces_read;
        if !kept {
            changed.push(format!(
                "{attempt}: {} steps, {} variables, {} sketches, {} mm³",
                part.history.operations().len(),
                part.variables().live().count(),
                part.sketches().len(),
                body.volume()
            ));
        }
    }

    assert!(
        changed.is_empty(),
        "a reference part of {volume} mm³ is changed by {changed:#?}"
    );
}

#[test]
fn a_step_file_of_two_solids_opens_as_a_reference_part_of_two_bodies() {
    let files = Memory::holding(Path::new(IMPORTED), &bracket_and_spacer());

    let imported = opened(&files);

    assert_eq!(
        imported.name(),
        "bracket",
        "the part is named after the file"
    );
    assert!(
        imported.history.is_empty(),
        "an imported part has no history"
    );
    assert!(
        imported.is_reference(),
        "an imported part is not a reference"
    );
    assert_eq!(imported.bodies().len(), 2, "a file of two solids");
    for (body, drawn) in imported.bodies().iter().zip([bracket(), spacer()]) {
        assert!(
            body.is_exact() && is_the_body_of(body, &drawn),
            "the body of {} is read as {} mm³ spanning {:?}, not {} mm³ spanning {:?}",
            drawn.name(),
            body.volume(),
            body.bounds(),
            drawn.body().volume(),
            drawn.body().bounds()
        );
    }
}

#[test]
fn a_reference_part_of_two_bodies_is_never_written() {
    let files = Memory::holding(Path::new(IMPORTED), &bracket_and_spacer());
    let imported = opened(&files);
    assert_eq!(imported.bodies().len(), 2, "a file of two solids");
    let before = files.contents();
    let later = at("2026-12-09T11:00:00Z");

    for path in [Path::new(IMPORTED), Path::new("/imports/bracket.lpart")] {
        assert!(
            imported.save(&files, path, later).is_ok(),
            "saving a reference part to {} is an error",
            path.display()
        );
        assert!(
            imported.put_away(&files, path, later).is_ok(),
            "putting a reference part away to {} is an error",
            path.display()
        );
    }

    assert_eq!(
        files.written.borrow().as_slice(),
        &[] as &[PathBuf],
        "a reference part of two bodies was written"
    );
    assert!(
        files.contents() == before,
        "the files changed under a reference part"
    );
}

#[test]
fn nothing_done_to_a_reference_part_of_two_bodies_changes_them() {
    let files = Memory::holding(Path::new(IMPORTED), &bracket_and_spacer());
    let read = measured(&opened(&files));
    assert_eq!(read.len(), 2, "a file of two solids");

    let mut changed = Vec::new();
    for (attempt, done) in attempts() {
        let mut part = opened(&files);
        done(&mut part);
        part.undo();
        let kept = part.history.is_empty()
            && part.variables().live().next().is_none()
            && part.sketches().is_empty()
            && measured(&part) == read;
        if !kept {
            changed.push(format!(
                "{attempt}: {} steps, bodies {:?}",
                part.history.operations().len(),
                measured(&part)
            ));
        }
    }

    assert!(
        changed.is_empty(),
        "a reference part of bodies {read:?} is changed by {changed:#?}"
    );
}

#[test]
fn a_part_of_one_solid_holds_one_body_the_one_it_shows() {
    let new = PartDocument::new("New", at("2026-12-09T09:00:00Z"));
    assert_eq!(new.bodies().len(), 1, "a new part");
    assert!(
        new.bodies()[0].bounds().is_none(),
        "a new part holds matter"
    );

    let mut drawn = bracket();
    assert_eq!(drawn.bodies().len(), 1, "a part drawn here");
    assert!(
        is_the_body_of(&drawn.bodies()[0], &bracket()),
        "the body of a part drawn here is not the one it shows"
    );
    drawn.undo();
    assert_eq!(drawn.bodies().len(), 1, "a part drawn here, undone");
    assert!(
        drawn.bodies()[0].bounds().is_none(),
        "the body of a part whose extrusion is undone still holds matter"
    );

    let text = step::of(bracket().body(), 1.0).expect("the bracket is written to STEP");
    let step_file = Memory::holding(Path::new(IMPORTED), &text);
    let from_step = opened(&step_file);
    let mesh = stl::of(bracket().body(), 0.02, 1.0).expect("the bracket is written to STL");
    let stl_path = Path::new("/imports/bracket.stl");
    let stl_file = Memory::default();
    stl_file
        .write(stl_path, &mesh)
        .expect("the mesh is laid down");
    let from_stl = PartDocument::imported_stl(&stl_file, stl_path, 1.0, at("2026-12-09T10:00:00Z"))
        .unwrap_or_else(|error| panic!("the bracket's STL does not open: {error:?}"));

    assert_eq!(from_step.bodies().len(), 1, "a STEP of one solid");
    assert!(
        is_the_body_of(&from_step.bodies()[0], &bracket()),
        "a STEP of one solid opens as another body than it was written from"
    );
    assert_eq!(from_stl.bodies().len(), 1, "an STL file");
    assert!(
        (from_stl.bodies()[0].volume() - 6000.0).abs() <= 1e-3,
        "the mesh of the bracket encloses {} mm³",
        from_stl.bodies()[0].volume()
    );
}

/// The bracket and the spacer as one file, the spacer's representation placed
/// in another: turned a quarter about Z, then moved by (0, 100, 25).
fn bracket_and_spacer_moved() -> String {
    let text = bracket_and_spacer();
    let held = "ADVANCED_BREP_SHAPE_REPRESENTATION('',(";
    let (before, after) = text.rsplit_once(held).expect("the spacer is held");
    let (_, representation) = before.rsplit_once('#').expect("its number");
    let representation = representation.trim_end_matches('=');
    let (items, rest) = after.split_once("),#").expect("then its context");
    let (context, rest) = rest.split_once(");").expect("it closes");
    let text = format!("{before}{held}#900001,{items}),#{context});{rest}");
    let (before, after) = text.rsplit_once("ENDSEC;").expect("the data closes");
    format!(
        "{before}\
         #900001=AXIS2_PLACEMENT_3D('',#900002,$,$);\n\
         #900002=CARTESIAN_POINT('',(0.,0.,0.));\n\
         #900003=AXIS2_PLACEMENT_3D('',#900004,$,#900005);\n\
         #900004=CARTESIAN_POINT('',(0.,100.,25.));\n\
         #900005=DIRECTION('',(0.,1.,0.));\n\
         #900006=SHAPE_REPRESENTATION('',(#900003),#{context});\n\
         #900007=ITEM_DEFINED_TRANSFORMATION('','',#900001,#900003);\n\
         #900008=(REPRESENTATION_RELATIONSHIP('','',#{representation},#900006)\
         REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#900007)\
         SHAPE_REPRESENTATION_RELATIONSHIP());\n\
         ENDSEC;{after}"
    )
}

#[test]
fn a_step_file_that_places_a_solid_opens_with_each_body_at_its_place() {
    let files = Memory::holding(Path::new(IMPORTED), &bracket_and_spacer_moved());

    let imported = opened(&files);

    let bodies = imported.bodies();
    assert_eq!(bodies.len(), 2, "a file of two solids");
    assert!(
        is_the_body_of(&bodies[0], &bracket()),
        "the bracket, which nothing places, has moved: {:?}",
        bodies[0].bounds()
    );
    let (low, high) = bodies[1].bounds().expect("the spacer holds matter");
    let within = EXACT * 150.0;
    assert!(
        (low - DVec3::new(-10.0, 140.0, 25.0)).abs().max_element() <= within
            && (high - DVec3::new(0.0, 150.0, 30.0)).abs().max_element() <= within
            && (bodies[1].volume() - 500.0).abs() <= EXACT * 500.0,
        "the spacer stands from {low} to {high}, holding {} mm³",
        bodies[1].volume()
    );
}
