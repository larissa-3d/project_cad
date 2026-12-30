//! A STEP file whose solid bulges on B-spline surfaces, opened as a reference
//! part, then made a part of its own, saved and reopened: the same body each
//! time, read again from its file or from the geometry kept beside it.
//!
//! Closes #1457 — the whole transcription is in
//! `crates/solid/tests/a_b_spline_face_read_from_step.rs`; these are the
//! bullets the part document holds.
//! - The part is saved and reopened: opened as a reference, with no history —
//!   `a_step_file_with_b_spline_faces_opens_as_a_reference_part`; made
//!   editable, saved with its geometry or without, and reopened —
//!   `a_part_standing_on_b_spline_faces_is_the_same_body_once_saved_and_reopened`

#[path = "../../solid/tests/patches/mod.rs"]
mod patches;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use glam::DVec3;
use larissa_part::{FileError, Files, PartDocument, PartFileError, PartState};
use larissa_solid::Body;

use patches::draft::Unit;
use patches::{
    BULGE_AREA, BULGING_BOX_VOLUME, ROUND_AREA, ROUNDED_BOX_VOLUME, bulging_box, rounded_box,
    the_round,
};

const EXACT: f64 = 1e-9;

const PART: &str = "/parts/Bulge.lpart";

/// Files that never leave the process.
#[derive(Default)]
struct Memory(RefCell<BTreeMap<PathBuf, Vec<u8>>>);

impl Files for Memory {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        (self.0.borrow().get(path).cloned()).ok_or_else(|| FileError::Absent(path.to_path_buf()))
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

fn at(text: &str) -> DateTime<Utc> {
    text.parse().expect("a date")
}

fn imported(text: &str) -> PartDocument {
    let path = Path::new("/imports/bulge.step");
    let files = Memory::default();
    files
        .write(path, text.as_bytes())
        .expect("the file is laid down");
    PartDocument::imported(&files, path, at("2026-12-30T09:00:00Z"))
        .unwrap_or_else(|error| panic!("the file does not open: {error:?}"))
}

/// A solid's file, its faces, its volume, the area of the one on a rational or
/// polynomial patch listed first, and the box it spans.
struct Held {
    text: String,
    faces: usize,
    volume: f64,
    patch: (usize, f64),
    spans: (DVec3, DVec3),
}

fn solids() -> [Held; 2] {
    [
        Held {
            text: bulging_box(),
            faces: 6,
            volume: BULGING_BOX_VOLUME,
            patch: (2, BULGE_AREA),
            spans: (DVec3::new(0.0, 0.0, -1.25), DVec3::new(30.0, 20.0, 11.25)),
        },
        Held {
            text: rounded_box(Unit::Millimetres, &the_round()),
            faces: 7,
            volume: ROUNDED_BOX_VOLUME,
            patch: (1, ROUND_AREA),
            spans: (DVec3::ZERO, DVec3::new(30.0, 20.0, 10.0)),
        },
    ]
}

#[track_caller]
fn is_the_body(body: &Body, held: &Held, when: &str) {
    let areas: Vec<f64> = (0..body.faces_end())
        .filter(|&face| body.has_face(face))
        .map(|face| body.area_of(face).expect("a face has an area"))
        .collect();
    let (count, area) = held.patch;
    let bulging = (areas.iter())
        .filter(|&&read| (read - area).abs() <= EXACT * area)
        .count();
    let (low, high) = body.bounds().expect("the body holds matter");
    assert!(
        body.is_exact()
            && areas.len() == held.faces
            && bulging == count
            && (body.volume() - held.volume).abs() <= EXACT * held.volume
            && low.distance(held.spans.0) <= 1e-6
            && high.distance(held.spans.1) <= 1e-6,
        "{when}, the body has faces of {areas:?} mm², encloses {} mm³ and spans {low} to {high}",
        body.volume()
    );
}

#[test]
fn a_step_file_with_b_spline_faces_opens_as_a_reference_part() {
    for held in solids() {
        let part = imported(&held.text);

        assert!(
            part.is_reference() && part.history.is_empty(),
            "the part imported is no reference, or has a history"
        );
        is_the_body(part.body(), &held, "imported");
    }
}

type Writing = fn(&PartDocument, &Memory, &Path) -> Result<(), PartFileError>;

/// At the end of a gesture, with no geometry to open on, and on the way out,
/// with it.
const WRITINGS: [(&str, Writing); 2] = [
    ("saved", |part, files, path| {
        part.save(files, path, at("2026-12-30T11:00:00Z"))
    }),
    ("put away", |part, files, path| {
        part.put_away(files, path, at("2026-12-30T11:00:00Z"))
    }),
];

#[test]
fn a_part_standing_on_b_spline_faces_is_the_same_body_once_saved_and_reopened() {
    for held in solids() {
        let part = imported(&held.text)
            .made_editable(at("2026-12-30T10:00:00Z"))
            .unwrap_or_else(|why| panic!("the import is not made editable: {why:?}"));
        for (way, write) in WRITINGS {
            let files = Memory::default();
            write(&part, &files, Path::new(PART))
                .unwrap_or_else(|error| panic!("the part is not {way}: {error:?}"));
            let reopened = PartDocument::load(&files, Path::new(PART))
                .unwrap_or_else(|error| panic!("{way}, the part does not open: {error:?}"));

            is_the_body(reopened.body(), &held, &format!("{way} and reopened"));
            is_the_body(
                &PartState::rebuild(&reopened.history).body,
                &held,
                &format!("{way}, reopened and replayed"),
            );
        }
    }
}
