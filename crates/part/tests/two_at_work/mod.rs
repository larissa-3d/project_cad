//! A user and a model at work on one part: each records in the way it does in
//! the application, the model in a copy of its own that then lands, and the part
//! is read by what stands on it rather than by the ranks that name it.

#![allow(dead_code)]

use std::cell::RefCell;
use std::io::{Cursor, Read};
use std::path::Path;

use glam::{DVec2, DVec3};
use larissa_part::{FileError, Files, Holder, Operation, PartDocument, PartFileError, PointRef};
use larissa_sketch::{PointId, SegmentId, Sketch, WorkPlane};
use serde_json::Value;

pub const THE_MODEL: Holder = Holder(1);

const PART: &str = "/parts/Bracket.lpart";

pub fn long_ago() -> chrono::DateTime<chrono::Utc> {
    "2026-12-29T09:00:00Z".parse().expect("a date")
}

pub fn an_empty_part() -> PartDocument {
    PartDocument::new("Bracket", long_ago())
}

/// Records an operation by hand, and says its number.
pub fn by_hand(part: &mut PartDocument, operation: Operation) -> u32 {
    let number = part.history.next_number();
    let what = format!("{operation:?}");
    part.apply(operation);
    let next = part.history.next_number();
    assert_eq!(next, number + 1, "not recorded: {what}");
    number
}

/// The model works in its copy, which then takes the place of the part.
pub fn as_the_model<T>(part: &mut PartDocument, works: impl FnOnce(&mut PartDocument) -> T) -> T {
    as_that_model(part, THE_MODEL, works)
}

pub fn as_that_model<T>(
    part: &mut PartDocument,
    model: Holder,
    works: impl FnOnce(&mut PartDocument) -> T,
) -> T {
    let mut copy = part.copy_to_work_on_as(model);
    let since = copy.history.mark();
    let answer = works(&mut copy);
    copy.history.sign_as_a_model(since);
    copy.take_holds_of(part);
    *part = copy;
    answer
}

pub fn by_a_model(part: &mut PartDocument, operation: Operation) -> u32 {
    as_the_model(part, |copy| by_hand(copy, operation))
}

pub fn the_model_undoes(part: &mut PartDocument) -> bool {
    as_the_model(part, PartDocument::undo)
}

pub fn the_model_redoes(part: &mut PartDocument) -> bool {
    as_the_model(part, PartDocument::redo)
}

/// The numbers of the operations in effect, in the order they were done.
pub fn in_effect(part: &PartDocument) -> Vec<u32> {
    let history = &part.history;
    let numbered = history.in_effect().map(|(position, _)| {
        let number = history.number_at(position);
        number.expect("an operation in effect is in the list")
    });
    numbered.collect()
}

pub fn a_sketch() -> Operation {
    Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    }
}

pub fn a_line_at(sketch: usize, height: f64) -> Operation {
    a_line(sketch, (0.0, height), (30.0, height))
}

pub fn a_line(sketch: usize, start: (f64, f64), end: (f64, f64)) -> Operation {
    Operation::AddSegment {
        sketch,
        start: PointRef::New(start.into()),
        end: PointRef::New(end.into()),
        construction: false,
    }
}

pub fn point_at(part: &PartDocument, sketch: usize, x: f64, y: f64) -> PointId {
    let place = DVec2::new(x, y);
    let mut points = part.sketches()[sketch].live_points();
    let found = points.find(|(_, at)| at.distance(place) < 1e-6);
    found.unwrap_or_else(|| panic!("no point at {place}")).0
}

/// The segment whose middle is there.
pub fn segment_at(part: &PartDocument, sketch: usize, x: f64, y: f64) -> SegmentId {
    let (drawing, place) = (&part.sketches()[sketch], DVec2::new(x, y));
    let mut segments = drawing.live_segments();
    let found = segments.find(|(_, side)| {
        let ends = drawing.points()[side.start.0] + drawing.points()[side.end.0];
        (ends / 2.0).distance(place) < 1e-6
    });
    found
        .unwrap_or_else(|| panic!("no segment about {place}"))
        .0
}

fn flat(at: DVec2) -> String {
    // The sum turns a -0 into a 0.
    format!("({:.4}, {:.4})", at.x + 0.0, at.y + 0.0).replace("-0.0000", "0.0000")
}

pub fn solid(at: DVec3) -> String {
    format!(
        "{} {}",
        flat(DVec2::new(at.x, at.y)),
        flat(DVec2::new(at.z, 0.0))
    )
}

fn sorted(all: impl Iterator<Item = String>) -> Vec<String> {
    let mut all: Vec<String> = all.collect();
    all.sort();
    all
}

/// The words of a debug text, without the ranks and the numbers in it.
fn without_numbers(text: String) -> String {
    text.replace(|letter: char| letter.is_ascii_digit(), "")
}

/// What stands on a drawing, by where it is.
fn drawn_on(sketch: &Sketch) -> Vec<String> {
    let place = |point: PointId| flat(sketch.points()[point.0]);
    let points = sketch
        .live_points()
        .map(|(_, at)| format!("point {}", flat(at)));
    let segments = sketch.live_segments().map(|(_, side)| {
        let mut ends = [place(side.start), place(side.end)];
        ends.sort();
        format!("segment {ends:?} {}", side.construction)
    });
    let circles = sketch.live_circles().map(|(_, circle)| {
        let radius = circle.radius;
        format!("circle {} {radius:.4}", place(circle.center))
    });
    let arcs = sketch.live_arcs().map(|(_, arc)| {
        let [center, start, end] = [arc.center, arc.start, arc.end].map(place);
        format!("arc {center} from {start} to {end}")
    });
    let ellipses = sketch.live_ellipses().map(|(_, ellipse)| {
        let drawn = ellipse.drawn.map(|(from, to)| [place(from), place(to)]);
        format!("ellipse {} {drawn:?}", place(ellipse.center))
    });
    let cuts = sketch
        .live_corner_cuts()
        .map(|(_, cut)| format!("cut {} {:?}", place(cut.corner), cut.shape));
    let sizes = sketch.dimensions().iter().map(|size| {
        let offset = size.offset.map(flat);
        let of = without_numbers(format!("{:?}", size.target));
        format!("size {of} {:.4} {offset:?} {}", size.value, size.driven)
    });
    let rules = sketch
        .constraints()
        .iter()
        .map(|rule| without_numbers(format!("rule {rule:?}")));
    let shapes = points.chain(segments).chain(circles).chain(arcs);
    sorted(shapes.chain(ellipses).chain(cuts).chain(sizes).chain(rules))
}

/// A part by what stands on it: nothing of it says a rank or a number, which
/// something out of the middle leaves shifted.
#[derive(Clone, Debug, PartialEq)]
pub struct Standing {
    pub drawings: Vec<Vec<String>>,
    pub volume: String,
    pub faces: Vec<String>,
    pub edges: usize,
    pub sections: Vec<String>,
    pub variables: Vec<String>,
    pub broken: usize,
}

/// Whether the sketch of that rank is there: one whose making is out keeps its
/// rank and nothing else.
pub fn is_there(part: &PartDocument, sketch: usize) -> bool {
    let step = part.step_of_sketch(sketch);
    step.is_some_and(|step| part.history.has_step(step))
}

pub fn standing(part: &PartDocument) -> Standing {
    let body = part.body();
    let faces = (0..body.faces_end()).filter_map(|face| body.plane_of(face));
    let live = part.variables().live();
    let values = part.variables().values();
    let there = (0..part.sketches().len()).filter(|sketch| is_there(part, *sketch));
    Standing {
        drawings: there
            .map(|sketch| drawn_on(&part.sketches()[sketch]))
            .collect(),
        volume: format!("{:.4}", body.volume()),
        faces: sorted(faces.map(|face| {
            let corners = sorted(face.corners.iter().map(|corner| solid(*corner)));
            format!("{} {corners:?}", solid(face.normal))
        })),
        edges: body.edge_names().len(),
        sections: part
            .sections()
            .iter()
            .map(|section| {
                let on = solid(section.plane.origin);
                format!("{on} {:.4} {}", section.offset, section.broken)
            })
            .collect(),
        variables: live
            .map(|(id, variable)| format!("{} = {:.4}", variable.name(), values[id.0]))
            .collect(),
        broken: part.broken_steps().len(),
    }
}

/// The one file these tests write, never on a disk.
#[derive(Default)]
pub struct OneFile(RefCell<Vec<u8>>);

impl Files for OneFile {
    fn read(&self, _: &Path) -> Result<Vec<u8>, FileError> {
        Ok(self.0.borrow().clone())
    }

    fn write(&self, _: &Path, bytes: &[u8]) -> Result<(), FileError> {
        self.0.replace(bytes.to_vec());
        Ok(())
    }

    fn exists(&self, _: &Path) -> bool {
        !self.0.borrow().is_empty()
    }
}

pub fn saved(part: &PartDocument) -> OneFile {
    let files = OneFile::default();
    part.save(&files, Path::new(PART), long_ago())
        .expect("the part is saved");
    files
}

pub fn opened(files: &OneFile) -> Result<PartDocument, PartFileError> {
    PartDocument::load(files, Path::new(PART))
}

pub fn reopened(part: &PartDocument) -> PartDocument {
    opened(&saved(part)).expect("the part opens again")
}

/// The words of that entry of the saved part.
pub fn entry(files: &OneFile, name: &str) -> String {
    let bytes = files.read(Path::new(PART)).expect("the part is there");
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("a part is a zip");
    let mut held = archive.by_name(name).expect("the entry is there");
    let mut text = String::new();
    held.read_to_string(&mut text).expect("a text");
    text
}

pub fn version_in(files: &OneFile) -> Value {
    let identity: Value = serde_json::from_str(&entry(files, "part.json")).expect("JSON");
    identity["schema_version"].clone()
}
