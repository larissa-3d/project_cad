//! What a part without a free-form face is cut into and written as, held to
//! what it was at the commit before sections of free-form parts were filled.
//!
//! Closes #1469 — the whole transcription is in
//! `crates/solid/tests/the_section_of_a_part_with_a_b_spline_face_is_filled.rs`;
//! this is what must not break.
//! - sections and exports of parts without a free-form face are the same: for
//!   every STEP file of the fixtures that opens, what is left behind three
//!   planes, exact or a drawing left open, its faces, volume and area —
//!   `every_section_of_a_part_without_a_free_form_is_as_it_was`; and, where the
//!   kernel declines the cut, the drawing's own triangles clipped, bit for bit —
//!   `a_section_declined_without_a_free_form_is_the_drawing_clipped_to_the_bit`
//! - the text each is written as, its entities in order and its numbers —
//!   `every_part_without_a_free_form_is_written_as_it_was`

use std::collections::BTreeMap;
use std::path::Path;

use glam::DVec3;
use larissa_solid::{Body, step};

/// How far apart two readings of one figure may stand, relative to the size it
/// is told by: more than a sine rounded otherwise on another machine brings.
const EXACT: f64 = 1e-8;

/// A line a fixture and a question: `file | question: ` and the figures.
const WERE: &str = include_str!("fixtures/what_the_step_fixtures_are_cut_and_written_as.txt");

/// The planes each part is cut along, by its box: its middle, square to an axis
/// and at two slants.
fn planes(body: &Body) -> [(&'static str, DVec3, f64); 3] {
    let (low, high) = body.bounds().expect("the body holds matter");
    let through = |share: f64| low + (high - low) * share;
    let plane = |what, normal: DVec3, share| {
        let normal = normal.normalize();
        (what, normal, normal.dot(through(share)))
    };
    [
        plane("level", DVec3::Z, 0.43),
        plane("slant", DVec3::new(1.0, 0.3, 0.2), 0.52),
        plane("steep", DVec3::new(-0.2, 1.0, 0.45), 0.61),
    ]
}

/// Every fixture that opens, by its name, with its solids.
fn opened() -> Vec<(String, Vec<Body>)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut opened: Vec<(String, Vec<Body>)> = (std::fs::read_dir(&folder).expect("the folder"))
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|kind| kind == "step" || kind == "stp")
        })
        .filter_map(|path| {
            let text = std::fs::read_to_string(&path).expect("the fixture is there");
            let name = path.file_name()?.to_string_lossy().into_owned();
            Some((name, step::read(&text, 1.0).ok()?))
        })
        .collect();
    opened.sort_by(|one, other| one.0.cmp(&other.0));
    opened
}

/// What is told of a question: words that are the same or not, and figures each
/// beside the size it is told by.
struct Told {
    words: String,
    figures: Vec<(f64, f64)>,
}

impl Told {
    fn written(&self) -> String {
        let figures: Vec<String> = (self.figures.iter())
            .map(|(figure, size)| format!("{figure:?}/{size:?}"))
            .collect();
        format!("{} = {}", self.words, figures.join(" "))
    }

    fn is(&self, was: &str) -> bool {
        let Some((words, figures)) = was.split_once(" = ") else {
            return false;
        };
        let figures: Vec<f64> = (figures.split_whitespace())
            .filter_map(|each| each.split_once('/')?.0.parse().ok())
            .collect();
        words == self.words
            && figures.len() == self.figures.len()
            && (figures.iter().zip(&self.figures))
                .all(|(was, (is, size))| (was - is).abs() <= EXACT * size)
    }
}

fn sectioned(body: &Body, normal: DVec3, offset: f64) -> Told {
    let left = body.behind(normal, offset);
    let size = body
        .bounds()
        .map_or(1.0, |(low, high)| (high - low).length());
    if !left.is_exact() {
        let triangles = left.triangles();
        let area = |[a, b, c]: &[DVec3; 3]| (*b - *a).cross(*c - *a).length() / 2.0;
        // The drawing itself is held elsewhere; its size, loosely, here.
        let drawn: f64 = triangles.iter().map(area).sum();
        return Told {
            words: format!("drawing closed {}", left.is_closed()),
            figures: vec![(drawn, 1e5 * size * size)],
        };
    }
    let faces: Vec<usize> = (0..left.faces_end())
        .chain(left.pieces())
        .filter(|&face| left.has_face(face))
        .collect();
    let area = faces.iter().filter_map(|&face| left.area_of(face)).sum();
    Told {
        words: format!("exact {} faces", faces.len()),
        figures: vec![(left.volume(), size.powi(3)), (area, size.powi(2))],
    }
}

/// The text with its numbers taken out, told by its count of instances and a
/// sum over its characters; and its numbers, summed as they are and each times
/// its rank's own share, so that two of them changing places tell.
fn text_told(text: &str) -> Told {
    let (mut shape, mut plain, mut ranked, mut size) = (0u64, 0.0, 0.0, 0.0);
    let mut numbers = 0u32;
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let starts = first.is_ascii_digit() || first == '-';
        let end = (rest.find(|each: char| !(each.is_ascii_digit() || "-+.E".contains(each))))
            .unwrap_or(rest.len());
        let number = (starts && rest[..end].contains('.'))
            .then(|| rest[..end].parse::<f64>().ok())
            .flatten();
        if let Some(number) = number {
            numbers += 1;
            plain += number;
            ranked += number * f64::from(numbers * 37 % 101) / 101.0;
            size += number.abs();
            rest = &rest[end..];
            continue;
        }
        shape = shape.wrapping_mul(0x0100_0000_01b3) ^ u64::from(first);
        rest = &rest[first.len_utf8()..];
    }
    Told {
        words: format!("{} lines {numbers} numbers {shape:x}", text.lines().count()),
        figures: vec![(plain, size), (ranked, size)],
    }
}

/// Holds what each fixture tells to the lines of the table asking the same.
fn holds(asked: &str, told: Vec<(String, Told)>) {
    let were: BTreeMap<&str, &str> = (WERE.lines())
        .filter_map(|line| line.split_once(": "))
        .filter(|(question, _)| question.contains(asked))
        .collect();
    let mut changed: Vec<String> = (told.iter())
        .filter(|(question, told)| !were.get(question.as_str()).is_some_and(|was| told.is(was)))
        .map(|(question, told)| format!("{question}: {}", told.written()))
        .collect();
    let named = |question: &str| told.iter().any(|(told, _)| told == question);
    changed.extend(
        (were.keys().filter(|question| !named(question)))
            .map(|question| format!("{question} is told no more")),
    );
    assert!(
        changed.is_empty(),
        "told otherwise than they were:\n{}",
        changed.join("\n")
    );
}

#[test]
fn every_section_of_a_part_without_a_free_form_is_as_it_was() {
    let mut told = Vec::new();
    for (name, bodies) in opened() {
        for (rank, body) in bodies.iter().enumerate() {
            for (what, normal, offset) in planes(body) {
                let question = format!("{name} | cut {what} {rank}");
                told.push((question, sectioned(body, normal, offset)));
            }
        }
    }
    holds("| cut ", told);
}

#[test]
fn every_part_without_a_free_form_is_written_as_it_was() {
    let told = (opened().into_iter())
        .map(|(name, bodies)| {
            let text = step::of_bodies(&bodies, 1.0)
                .unwrap_or_else(|unwritten| panic!("{name} is not written: {unwritten:?}"));
            (format!("{name} | written"), text_told(&text))
        })
        .collect();
    holds("| written", told);
}

/// What of a triangle lies behind the plane, each side cut from its first
/// corner to its second, as the drawing was clipped before.
fn clipped(corners: [DVec3; 3], normal: DVec3, offset: f64) -> Vec<[DVec3; 3]> {
    let mut kept = Vec::new();
    for index in 0..3 {
        let (from, to) = (corners[index], corners[(index + 1) % 3]);
        let (here, there) = (from.dot(normal) - offset, to.dot(normal) - offset);
        if here <= 0.0 {
            kept.push(from);
        }
        if here * there < 0.0 {
            kept.push(from + (to - from) * (here / (here - there)));
        }
    }
    (1..kept.len().saturating_sub(1))
        .map(|index| [kept[0], kept[index], kept[index + 1]])
        .collect()
}

#[test]
fn a_section_declined_without_a_free_form_is_the_drawing_clipped_to_the_bit() {
    let mut declined = 0;
    for (name, bodies) in opened() {
        for body in &bodies {
            for (what, normal, offset) in planes(body) {
                let left = body.behind(normal, offset);
                if left.is_exact() {
                    continue;
                }
                declined += 1;
                let expected: Vec<[DVec3; 3]> = (body.triangles().into_iter())
                    .flat_map(|triangle| clipped(triangle, normal, offset))
                    .collect();
                assert!(left.triangles() == expected, "{name}, cut {what}");
                assert!(!left.is_closed(), "{name}, cut {what}, says it is closed");
            }
        }
    }
    assert!(
        declined > 0,
        "the kernel cuts every fixture along every plane: this wants a cut it declines"
    );
}
