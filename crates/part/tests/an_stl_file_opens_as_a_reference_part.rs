//! An STL file opened as a part: read through the `Files` port into a part of
//! no history, named after the file, its body the mesh the file holds,
//! measured in the unit chosen on opening — a reference that is never
//! written, whose body says whether that mesh is closed.
//!
//! Closes #1186 — the whole transcription is in
//! `crates/solid/tests/a_part_read_from_stl.rs`, the kernel's half of the
//! second criterion in
//! `crates/solid/tests/an_open_mesh_is_told_from_a_closed_one.rs`; these are
//! the bullets the part document holds.
//! - A part exported to STL and imported back has the same bounding box, and a
//!   volume within the export's fineness — the document an STL file opens as
//!   is named after the file, holds no history, says it is a reference, and
//!   its body is the file's triangles, a mesh rather than an exact solid,
//!   spanning the exported part's box and enclosing its volume —
//!   `an_stl_file_opens_as_a_reference_part_named_after_it_with_the_mesh_it_holds`
//! - An open mesh shows the alert — the file of a mesh with a hole still
//!   opens, and the body of its part says it is open, where the part of a
//!   closed mesh says it is closed —
//!   `an_stl_file_of_a_mesh_with_a_hole_opens_and_its_part_says_the_mesh_is_open`;
//!   the alert is `larissa_app`'s, in `crates/app/tests/importing_an_stl_file.rs`
//! - A file with a corrupt header is refused with a named error — the part
//!   file error carries the reader's case —
//!   `an_stl_file_the_reader_refuses_comes_back_as_a_part_file_error_carrying_its_case`;
//!   the message is the interface's
//! - from the issue's "What it does", units are asked once on opening,
//!   millimetres by default: a file opened in inches measures 25.4 times its
//!   numbers in millimetres, its volume 25.4 cubed times —
//!   `an_stl_file_opened_in_inches_measures_twenty_five_point_four_times_its_numbers_in_millimetres`
//! - from the issue's "What it does", a mesh reference body is one no feature
//!   acts on — it is never written, whether saved or put away —
//!   `a_part_opened_from_stl_is_never_written_whether_saved_or_put_away`; the
//!   rest of what a reference part refuses is held for every reference part in
//!   `a_step_file_opens_as_a_reference_part.rs`

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use glam::DVec2;
use larissa_part::history::{ExtrusionMode, Operation, PointRef};
use larissa_part::{FileError, Files, PartDocument, PartFileError};
use larissa_sketch::WorkPlane;
use larissa_solid::stl::{self, Unread};

/// Files that never leave the process, and every path anything was written
/// to, in order.
#[derive(Default)]
struct Memory {
    files: RefCell<BTreeMap<PathBuf, Vec<u8>>>,
    written: RefCell<Vec<PathBuf>>,
}

impl Memory {
    fn holding(path: &Path, bytes: &[u8]) -> Memory {
        let memory = Memory::default();
        memory
            .files
            .borrow_mut()
            .insert(path.to_path_buf(), bytes.to_vec());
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

const OPENED: &str = "/imports/bracket.stl";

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

/// The bracket written to STL at the normal level, in millimetres.
fn bracket_in_stl() -> Vec<u8> {
    stl::of(bracket().body(), 0.02, 1.0).expect("the bracket is written to STL")
}

/// A binary STL with its last facet taken out and its count told so: a mesh
/// with a hole, every byte of it as a reader expects.
fn with_its_last_facet_taken_out(bytes: &[u8]) -> Vec<u8> {
    let count = u32::from_le_bytes(bytes[80..84].try_into().expect("a count"));
    let mut holed = bytes[..bytes.len() - 50].to_vec();
    holed[80..84].copy_from_slice(&(count - 1).to_le_bytes());
    holed
}

fn opened(files: &Memory, millimetres_per_unit: f64) -> PartDocument {
    PartDocument::imported_stl(
        files,
        Path::new(OPENED),
        millimetres_per_unit,
        at("2026-12-09T10:00:00Z"),
    )
    .unwrap_or_else(|error| panic!("the bracket's STL does not open: {error:?}"))
}

/// How far apart two measures of a block whose every corner an `f32` holds
/// may stand, relative to their size.
const EXACT: f64 = 1e-9;

#[test]
fn an_stl_file_opens_as_a_reference_part_named_after_it_with_the_mesh_it_holds() {
    let exported = bracket();
    let bytes = bracket_in_stl();
    let files = Memory::holding(Path::new(OPENED), &bytes);

    let imported = opened(&files, 1.0);

    assert_eq!(
        imported.name(),
        "bracket",
        "the part is named after the file"
    );
    assert!(imported.history.is_empty(), "an opened mesh has a history");
    assert!(imported.is_reference(), "an opened mesh is not a reference");
    let body = imported.body();
    assert!(
        !body.is_exact(),
        "the mesh was turned into the exact kernel's faces"
    );
    assert_eq!(
        body.triangles(),
        stl::read(&bytes, 1.0)
            .expect("the file is read")
            .triangles(),
        "the part's body is not the mesh the file holds"
    );
    let (low, high) = exported.body().bounds().expect("the bracket holds matter");
    let (read_low, read_high) = body.bounds().expect("the opened mesh holds matter");
    assert!(
        (read_low - low).abs().max_element() <= EXACT * high.max_element()
            && (read_high - high).abs().max_element() <= EXACT * high.max_element(),
        "the opened mesh spans {read_low} to {read_high}, the bracket {low} to {high}"
    );
    assert!(
        (body.volume() - exported.body().volume()).abs() <= EXACT * exported.body().volume(),
        "the opened mesh encloses {}, the bracket {}",
        body.volume(),
        exported.body().volume()
    );
}

#[test]
fn an_stl_file_opened_in_inches_measures_twenty_five_point_four_times_its_numbers_in_millimetres() {
    let files = Memory::holding(Path::new(OPENED), &bracket_in_stl());

    let in_inches = opened(&files, 25.4);

    let (low, high) = in_inches
        .body()
        .bounds()
        .expect("the opened mesh holds matter");
    let measured = (high - low)
        .to_array()
        .map(|side| in_inches.to_millimeters(side));
    let expected = [30.0 * 25.4, 20.0 * 25.4, 10.0 * 25.4];
    assert!(
        (0..3).all(|axis| (measured[axis] - expected[axis]).abs() <= EXACT * expected[axis]),
        "a bracket of 30 by 20 by 10 inches measures {measured:?} mm"
    );
    let cubed = in_inches.to_millimeters(1.0).powi(3);
    let volume = 6000.0 * 25.4f64.powi(3);
    assert!(
        (in_inches.body().volume() * cubed - volume).abs() <= EXACT * volume,
        "a bracket of 30 by 20 by 10 inches encloses {} mm³, not {volume}",
        in_inches.body().volume() * cubed
    );
}

#[test]
fn an_stl_file_of_a_mesh_with_a_hole_opens_and_its_part_says_the_mesh_is_open() {
    let bytes = bracket_in_stl();
    let whole = Memory::holding(Path::new(OPENED), &bytes);
    let holed = Memory::holding(Path::new(OPENED), &with_its_last_facet_taken_out(&bytes));

    assert!(
        opened(&whole, 1.0).body().is_closed(),
        "the part of the whole bracket says its mesh is open"
    );
    assert!(
        !opened(&holed, 1.0).body().is_closed(),
        "the part of the bracket with a facet missing says its mesh is closed"
    );
}

#[test]
fn an_stl_file_the_reader_refuses_comes_back_as_a_part_file_error_carrying_its_case() {
    let bytes = bracket_in_stl();
    let cut = &bytes[..bytes.len() - 20];
    let files = Memory::holding(Path::new(OPENED), cut);

    let refused =
        PartDocument::imported_stl(&files, Path::new(OPENED), 1.0, at("2026-12-09T10:00:00Z"));

    match refused {
        Err(PartFileError::UnreadStl(Unread::CountOffItsLength { count, length })) => {
            assert_eq!(
                (count as usize, length),
                ((bytes.len() - 84) / 50, cut.len()),
                "the case does not carry the file's count and length"
            );
        }
        Err(other) => panic!("the STL is refused, but not by the reader's case: {other:?}"),
        Ok(_) => panic!("an STL cut 20 bytes short opens"),
    }
}

#[test]
fn a_part_opened_from_stl_is_never_written_whether_saved_or_put_away() {
    let files = Memory::holding(Path::new(OPENED), &bracket_in_stl());
    let imported = opened(&files, 1.0);
    let before = files.contents();
    let later = at("2026-12-09T11:00:00Z");
    let beside = Path::new("/imports/bracket.lpart");

    for path in [Path::new(OPENED), beside] {
        assert!(
            imported.save(&files, path, later).is_ok(),
            "saving a part opened from STL to {} is an error",
            path.display()
        );
        assert!(
            imported.put_away(&files, path, later).is_ok(),
            "putting a part opened from STL away to {} is an error",
            path.display()
        );
    }

    assert_eq!(
        files.written.borrow().as_slice(),
        &[] as &[PathBuf],
        "a part opened from STL was written"
    );
    assert!(
        files.contents() == before,
        "the files changed under a part opened from STL"
    );
}
