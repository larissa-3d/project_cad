//! The patterns and the mirrors of a sketch, each by the step it was laid in
//! and with the values it stands with, for a later command to name.

use larissa_part::history::{MirrorAsked, PatternChange, RepeatsAsked};
use larissa_part::{Formula, Operation, PartDocument};
use larissa_sketch::Element;
use serde_json::{Map, Value, json};

use super::rules;
use crate::names::of_element;
use crate::steps;

/// Every operation in effect with the step it is in, one folded with others
/// included.
fn laid(document: &PartDocument) -> impl Iterator<Item = (usize, &Operation)> {
    document
        .history
        .in_effect()
        .flat_map(|(position, operation)| {
            let number = document.history.number_at(position);
            let read = number.and_then(|number| document.read_as(number));
            let operation = read.unwrap_or(operation);
            let parts = match operation {
                Operation::Gesture(parts) => parts.as_slice(),
                alone => std::slice::from_ref(alone),
            };
            let step = document.history.line_after(position + 1);
            parts.iter().map(move |part| (step, part))
        })
}

/// What is still drawn of what was copied, by name.
fn originals(document: &PartDocument, sketch: usize, elements: &[Element]) -> Vec<String> {
    document.sketches()[sketch]
        .still_taken(elements.to_vec())
        .into_iter()
        .map(of_element)
        .collect()
}

pub(super) fn patterns(document: &PartDocument, sketch: usize) -> Vec<Value> {
    let round = document.patterns_of(sketch).into_iter().filter_map(|id| {
        let at = steps::of(document, id);
        let standing = document.pattern_as_it_stands(id)?;
        Some((at, circular(document, id, at, &standing)))
    });
    let in_rows = laid(document).filter_map(|(at, operation)| match operation {
        Operation::RectangularPattern {
            sketch: of,
            elements,
            direction,
            along,
            across,
        } if *of == sketch => Some((
            at,
            json!({
                "step": at,
                "pattern": "rectangular",
                "elements": originals(document, sketch, elements),
                "direction": rules::axis(*direction),
                "along": run(document, along),
                "across": run(document, across),
            }),
        )),
        _ => None,
    });
    let mut listed: Vec<(usize, Value)> = round.chain(in_rows).collect();
    listed.sort_by_key(|(at, _)| *at);
    listed.into_iter().map(|(_, said)| said).collect()
}

fn circular(document: &PartDocument, id: u32, at: usize, standing: &PatternChange) -> Value {
    let mut said = sizes(
        document,
        [
            ("count", &standing.count),
            ("angle_between", &standing.degrees),
        ],
    );
    if let Some(capped) = document.capped_at(id) {
        said.insert("count".to_string(), json!(capped.laid));
    }
    for (key, value) in [
        ("step", json!(at)),
        ("pattern", json!("circular")),
        (
            "elements",
            json!(originals(document, standing.sketch, &standing.elements)),
        ),
        ("centre", json!(of_element(Element::Point(standing.centre)))),
    ] {
        said.insert(key.to_string(), value);
    }
    Value::Object(said)
}

fn run(document: &PartDocument, run: &RepeatsAsked) -> Value {
    Value::Object(sizes(
        document,
        [("count", &run.count), ("step", &run.step)],
    ))
}

/// What each size comes to, and how it was written when that is a formula.
fn sizes(document: &PartDocument, named: [(&str, &Formula); 2]) -> Map<String, Value> {
    let values = document.variables().values();
    let mut said = Map::new();
    let mut formulas = Map::new();
    for (name, size) in named {
        let value = match name {
            "count" => json!(size.whole(&values)),
            _ => json!(size.value(&values)),
        };
        said.insert(name.to_string(), value);
        if size.as_number().is_none() {
            let written = document.variables().written(size);
            formulas.insert(name.to_string(), json!(written));
        }
    }
    if !formulas.is_empty() {
        said.insert("formulas".to_string(), Value::Object(formulas));
    }
    said
}

pub(super) fn mirrors(document: &PartDocument, sketch: usize) -> Vec<Value> {
    laid(document)
        .filter_map(|(at, operation)| match operation {
            Operation::HeldMirror(MirrorAsked {
                sketch: of,
                elements,
                axis,
            }) if *of == sketch => Some((at, elements, axis)),
            _ => None,
        })
        .map(|(at, elements, axis)| {
            json!({
                "step": at,
                "elements": originals(document, sketch, elements),
                "axis": rules::axis(*axis),
            })
        })
        .filter(|mirror| mirror["elements"] != json!([]))
        .collect()
}
