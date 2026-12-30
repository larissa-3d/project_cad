//! The part and its history, step by step.

use std::collections::BTreeSet;

use larissa_part::history::StepKind;
use larissa_part::{ExtrusionMode, Formula, Operation, PartDocument, RevolutionAxis};
use larissa_sketch::{Element, WorkPlane};
use serde_json::{Map, Value, json};

use super::kinds;
use super::sections::sections;
use crate::names;
use crate::part_read::PartRead;
use crate::steps;

/// The part whole: what comes after the step held is said `later`.
pub(crate) fn part(read: &PartRead<'_>) -> Value {
    let document = read.whole;
    let mut steps = steps(document);
    steps.retain(|(position, _)| !document.history.operations()[*position].takes_no_line());
    let is_later = |step: Option<u32>| step.is_some_and(|step| read.is_later(step));
    for (position, said) in &mut steps {
        let number = document.history.number_at(*position);
        if is_later(number.and_then(|number| document.step_of(number))) {
            said["later"] = json!(true);
        }
    }
    let mut sections = sections(document);
    for (said, kept) in sections.iter_mut().zip(document.sections()) {
        if is_later(document.step_of_section(kept.id)) {
            said["later"] = json!(true);
        }
    }
    let steps: Vec<Value> = steps.into_iter().map(|(_, said)| said).collect();
    json!({
        "name": document.name(),
        "reference": document.is_reference(),
        "millimeters_per_unit": document.has_scale().then(|| document.scale()),
        "steps": steps,
        "sections": sections,
    })
}

/// What was done to the part, undone or not, each with its place in the list:
/// the lines of the history, and between them what takes none. What the user
/// undid and can no longer redo is not told.
pub(super) fn steps(document: &PartDocument) -> Vec<(usize, Value)> {
    let broken = document.broken_steps();
    let mut started = 0;
    let mut steps = Vec::new();
    for (position, operation) in document.history.operations().iter().enumerate() {
        let opens_a_sketch = StepKind::opened_by(operation) == Some(StepKind::Sketch);
        let sketch = match opens_a_sketch {
            true => Some(started),
            false => operation.edits(),
        };
        started += usize::from(opens_a_sketch);
        let number = document.history.number_at(position);
        if let Some(number) = number.filter(|_| !document.history.is_forgotten(position)) {
            let undone = document.history.is_undone(position);
            let line = Line {
                document,
                number,
                undone,
            };
            let said = line.read(operation, sketch, &broken);
            steps.push((position, Value::Object(said)));
        }
    }
    steps
}

/// One step as the history shows it.
struct Line<'a> {
    document: &'a PartDocument,
    number: u32,
    undone: bool,
}

impl Line<'_> {
    fn read(
        &self,
        recorded: &Operation,
        sketch: Option<usize>,
        broken: &BTreeSet<u32>,
    ) -> Map<String, Value> {
        let document = self.document;
        // A step of matter changed since stands as its latest change.
        let operation = document.raised_as(self.number).unwrap_or(recorded);
        let mut said = Map::new();
        let mut say = |field: &str, value: Value| said.insert(field.to_string(), value);
        say("step", json!(steps::of(document, self.number)));
        say("kind", json!(kinds::of(operation)));
        say("undone", json!(self.undone));
        if let Some(sketch) = sketch {
            say("sketch", json!(names::sketch_number(document, sketch)));
        }
        match operation {
            Operation::CreateSketch { plane, on } => {
                let on = match on {
                    Some(_) => "face",
                    None => of_plane(plane),
                };
                say("on", json!(on));
            }
            Operation::CreateSketchOnSection { .. } => {
                say("on", json!("section"));
            }
            Operation::EditMatter { raised_by, .. } => {
                say("changes_step", json!(steps::of(document, *raised_by)));
            }
            _ => {}
        }
        let is_broken = broken.contains(&self.number) && !document.is_declined(self.number);
        match matter(document, operation) {
            Some(matter) => {
                said.extend(matter);
                if let Some(reduced) = document.reduced_at(self.number) {
                    said.insert("taken".to_string(), json!(reduced.taken));
                }
                // One undone was not computed: nothing is known of it.
                if !self.undone {
                    let built = !document.is_declined(self.number);
                    said.insert("built".to_string(), json!(built));
                    said.insert("broken".to_string(), json!(is_broken));
                }
            }
            None if is_broken => {
                said.insert("broken".to_string(), json!(true));
            }
            None => {}
        }
        said
    }
}

pub(super) fn of_plane(plane: &WorkPlane) -> &'static str {
    match plane {
        plane if *plane == WorkPlane::XY => "xy",
        plane if *plane == WorkPlane::XZ => "xz",
        plane if *plane == WorkPlane::YZ => "yz",
        _ => "plane",
    }
}

/// What a step of matter was asked with; nothing for any other step.
fn matter(document: &PartDocument, operation: &Operation) -> Option<Map<String, Value>> {
    let (mut said, measure, size) = match operation {
        Operation::Extrude {
            sketch,
            distance,
            mode,
            ..
        } => (raised(document, *sketch, *mode), "distance", distance),
        Operation::Revolve {
            sketch,
            axis,
            angle,
            mode,
            ..
        } => {
            let mut said = raised(document, *sketch, *mode);
            said.insert("axis".to_string(), json!(of_axis(*axis)));
            (said, "angle", angle)
        }
        Operation::Blend { edges, size, .. } => {
            let edges = ("edges".to_string(), json!(edges.len()));
            (Map::from_iter([edges]), "size", size)
        }
        _ => return None,
    };
    said.extend(sized(document, measure, size));
    Some(said)
}

fn raised(document: &PartDocument, sketch: usize, mode: ExtrusionMode) -> Map<String, Value> {
    let mode = match mode {
        ExtrusionMode::Add => "add",
        ExtrusionMode::Cut => "cut",
    };
    let sketch = names::sketch_number(document, sketch);
    Map::from_iter([
        ("sketch".to_string(), json!(sketch)),
        ("mode".to_string(), json!(mode)),
    ])
}

fn of_axis(axis: RevolutionAxis) -> String {
    match axis {
        RevolutionAxis::Sketch(axis) => names::of_axis(axis),
        RevolutionAxis::Segment(line) => names::of_element(Element::Segment(line)),
    }
}

fn sized(
    document: &PartDocument,
    measure: &str,
    size: &Formula,
) -> impl Iterator<Item = (String, Value)> {
    let variables = document.variables();
    let value = json!(size.value(&variables.values()));
    let formula = size
        .as_number()
        .is_none()
        .then(|| ("formula".to_string(), json!(variables.written(size))));
    std::iter::once((measure.to_string(), value)).chain(formula)
}
