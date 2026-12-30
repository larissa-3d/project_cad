//! Every STEP file of the fixtures opens as the body it did before faces on
//! B-spline surfaces were read, or is declined by the name it was.
//!
//! Closes #1457 — the whole transcription is in
//! `crates/solid/tests/a_b_spline_face_read_from_step.rs`; this is what must
//! not break.
//! - every STEP file that opens today opens as the same body: its solids, their
//!   faces, their volume, their area and their box, as read at the commit
//!   before the issue; every other decline keeps its name —
//!   `every_step_fixture_opens_as_the_body_it_was_or_is_declined_by_the_same_name`

use std::collections::BTreeMap;
use std::path::Path;

use larissa_solid::{Body, step};

/// How far apart two readings of one file may stand, relative to their size:
/// more than a sine rounded otherwise on another machine brings, and less than
/// any surface moved.
const EXACT: f64 = 1e-9;

/// What a solid of a file was read as: its faces, its volume, its area and the
/// two corners of its box.
type Was = (usize, f64, f64, [f64; 6]);

/// A line a file: its name, then what each solid was read as, or what the file
/// was declined as.
const WERE: &str = include_str!("fixtures/what_the_step_fixtures_open_as.txt");

fn written(was: &[Was]) -> String {
    let each: Vec<String> = (was.iter())
        .map(|(faces, volume, area, spans)| format!("{faces} {volume:?} {area:?} {spans:?}"))
        .collect();
    each.join("; ")
}

fn parsed(line: &str) -> Option<Vec<Was>> {
    (line.split(';'))
        .map(|solid| {
            let numbers: Vec<f64> = (solid.split([' ', ',', '[', ']']))
                .filter(|each| !each.is_empty())
                .map(|each| each.parse().ok())
                .collect::<Option<_>>()?;
            let &[faces, volume, area, ref spans @ ..] = numbers.as_slice() else {
                return None;
            };
            Some((faces as usize, volume, area, spans.try_into().ok()?))
        })
        .collect()
}

fn read_as(body: &Body) -> Was {
    let faces: Vec<usize> = (0..body.faces_end())
        .filter(|&face| body.has_face(face))
        .collect();
    let area = (faces.iter())
        .map(|&face| body.area_of(face).expect("an exact face has an area"))
        .sum();
    let (low, high) = body.bounds().expect("the body holds matter");
    (
        faces.len(),
        body.volume(),
        area,
        [low.x, low.y, low.z, high.x, high.y, high.z],
    )
}

fn is_the_same(read: &Was, was: &Was) -> bool {
    let reach = (was.3.iter()).fold(0.0_f64, |reach, each| reach.max(each.abs()));
    read.0 == was.0
        && (read.1 - was.1).abs() <= EXACT * was.1
        && (read.2 - was.2).abs() <= EXACT * was.2
        && (read.3.iter().zip(&was.3)).all(|(read, was)| (read - was).abs() <= EXACT * reach)
}

#[test]
fn every_step_fixture_opens_as_the_body_it_was_or_is_declined_by_the_same_name() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut files: Vec<String> = (std::fs::read_dir(&folder).expect("the fixtures' folder"))
        .map(|entry| entry.expect("an entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".step") || name.ends_with(".stp"))
        .collect();
    files.sort();
    let were: BTreeMap<&str, &str> = (WERE.lines())
        .map(|line| line.split_once(": ").expect("a name, then what it was"))
        .collect();
    assert_eq!(
        files,
        were.keys().copied().collect::<Vec<_>>(),
        "a fixture is held to nothing, or a line names none"
    );

    let mut changed = Vec::new();
    for (file, was) in were {
        let text = std::fs::read_to_string(folder.join(file)).expect("the fixture is there");
        let (said, same) = match step::read(&text, 1.0) {
            Ok(bodies) => {
                let read: Vec<Was> = bodies.iter().map(read_as).collect();
                let same = parsed(was).is_some_and(|was| {
                    read.len() == was.len()
                        && read
                            .iter()
                            .zip(&was)
                            .all(|(read, was)| is_the_same(read, was))
                });
                (written(&read), same)
            }
            Err(unread) => {
                let said = format!("{unread:?}");
                let same = said == was;
                (said, same)
            }
        };
        if !same {
            changed.push(format!("{file}: {said}"));
        }
    }
    assert!(
        changed.is_empty(),
        "read otherwise than they were:\n{}",
        changed.join("\n")
    );
}
