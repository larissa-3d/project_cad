//! What the user selected on the screen, and the name `selected`, which stands
//! for it wherever a command takes the name of a thing. It is replaced by the
//! names of what is selected before the command is carried out, which then says
//! itself what does not suit it.

use larissa_part::{Operation, PartDocument};
use larissa_sketch::Selection;
use serde_json::{Map, Value, json};

use crate::body_names;
use crate::names;
use crate::part_read::PartRead;
use crate::pictures::Thing;
use crate::refusal::Refusal;
use crate::steps;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Selected {
    #[default]
    Nothing,
    /// Faces, edges and corners, in the order they were picked.
    OfThePart(Vec<Thing>),
    /// `sketch` is a rank among [`PartDocument::sketches`].
    InASketch { sketch: usize, of: Vec<Selection> },
    /// Selected, and no longer there since.
    Gone,
}

/// Why `selected` names nothing usable, as a model reads it.
#[derive(Debug, thiserror::Error)]
pub enum NotSelected {
    #[error("nothing is selected: the user selects with a click, on the part or in a sketch")]
    Nothing,
    #[error("what was selected is no longer there: ask the user to select again")]
    Gone,
    #[error("what is selected comes after the step you hold: release it first, or name another")]
    ComesLater,
    #[error("nothing is known to be selected: the part is not open in the application")]
    NotOnTheScreen,
    #[error("{0} are selected, and one thing alone goes there: give its name")]
    Several(String),
    #[error("{0} is not of a sketch: a line, a point or another thing drawn goes there")]
    NotDrawn(String),
    #[error("{names} is selected in sketch {of}, and the command is about sketch {asked}")]
    InAnotherSketch { names: String, of: u32, asked: u32 },
    #[error("no such edge as {edge} before step {step}: use describe_body with before_step")]
    NotBefore { edge: String, step: usize },
}

mod since;

const SELECTED: &str = "selected";

/// The arguments that take the name of a thing, one or a list. Any other holds
/// a size, a variable or a word, where `selected` is no more than itself.
const OF_A_THING: [&str; 21] = [
    "at",
    "axis",
    BETWEEN,
    "centre",
    "corners",
    "curve",
    "cut",
    "cuts",
    "dimension",
    "direction",
    "dropped",
    "edges",
    "elements",
    "face",
    "kept",
    "line",
    "of",
    "on",
    ONLY,
    "point",
    "tangent_to",
];

/// The two sides of a corner: each is one name, though they come in a list.
const BETWEEN: &str = "between";

/// What goes on a picture, where a face goes beside the dimensions of a sketch.
const ONLY: &str = "only";

/// Whether these arguments name what is selected.
pub(crate) fn is_named_in(arguments: &Value) -> bool {
    names_it("", arguments)
}

fn names_it(argument: &str, value: &Value) -> bool {
    match value {
        Value::Array(items) => items.iter().any(|item| names_it(argument, item)),
        Value::Object(fields) => fields.iter().any(|(name, value)| names_it(name, value)),
        _ => is_selected(argument, value),
    }
}

fn is_selected(argument: &str, value: &Value) -> bool {
    OF_A_THING.contains(&argument) && value.as_str().is_some_and(|name| name.trim() == SELECTED)
}

/// The same arguments with the names of what is selected in its place.
pub(crate) fn named_in(
    arguments: &Value,
    selected: &Selected,
    read: &PartRead<'_>,
) -> Result<Value, Refusal> {
    let part = &*read.here;
    let names = names_there(selected, read)?;
    let names = match (what_is_meant(arguments, part)?, selected) {
        (Meant::Sketch(asked), Selected::InASketch { sketch, .. }) if asked != *sketch => {
            return Err(NotSelected::InAnotherSketch {
                names: names.join(", "),
                of: names::sketch_number(part, *sketch),
                asked: names::sketch_number(part, asked),
            }
            .into());
        }
        (Meant::Sketch(_), Selected::OfThePart(_)) if arguments.get(ONLY).is_none() => {
            return Err(NotSelected::NotDrawn(names.join(", ")).into());
        }
        (Meant::PartBefore { step, number }, Selected::OfThePart(things)) => {
            names_before(part, (step, number), things, names)?
        }
        _ => names,
    };
    Ok(replaced("", arguments, &names)?)
}

/// What the names a command is given are of.
enum Meant {
    PartAsItStands,
    PartBefore { step: usize, number: u32 },
    Sketch(usize),
}

/// A command says its sketch, or the step it changes, which is of one.
fn what_is_meant(arguments: &Value, part: &PartDocument) -> Result<Meant, Refusal> {
    let number_in = |argument: &str| arguments.get(argument).and_then(Value::as_u64);
    if let Some(number) = number_in("sketch").and_then(|number| u32::try_from(number).ok()) {
        return names::sketch(part, number).map(Meant::Sketch);
    }
    let Some(step) = number_in("step").and_then(|step| usize::try_from(step).ok()) else {
        return Ok(Meant::PartAsItStands);
    };
    let number = steps::operation(part, step)?;
    if let Some(pattern) = part.pattern_as_it_stands(number) {
        return Ok(Meant::Sketch(pattern.sketch));
    }
    Ok(match part.raised_as(number) {
        Some(Operation::Blend { .. }) => Meant::PartBefore { step, number },
        Some(Operation::Extrude { sketch, .. } | Operation::Revolve { sketch, .. })
            if part.has_sketch(*sketch) =>
        {
            Meant::Sketch(*sketch)
        }
        _ => Meant::PartAsItStands,
    })
}

/// The same edges by the names the part before a step gives them, which may
/// give theirs of now to others. What is no edge keeps its name.
fn names_before(
    part: &PartDocument,
    (step, number): (usize, u32),
    things: &[Thing],
    names: Vec<String>,
) -> Result<Vec<String>, NotSelected> {
    let before = part.step_reopened(number).body().edge_names();
    let named = |(thing, name): (&Thing, String)| match thing {
        Thing::Edge { edge, .. } => match before.iter().position(|found| found == edge) {
            Some(rank) => Ok(body_names::of_edge(rank)),
            None => Err(NotSelected::NotBefore { edge: name, step }),
        },
        _ => Ok(name),
    };
    things.iter().zip(names).map(named).collect()
}

fn replaced(argument: &str, value: &Value, names: &[String]) -> Result<Value, NotSelected> {
    let replacing = |item: &Value| replaced(argument, item, names);
    Ok(match value {
        Value::Array(items) if argument != BETWEEN => {
            let mut all = Vec::with_capacity(items.len());
            for item in items {
                match is_selected(argument, item) {
                    true => all.extend(names.iter().map(|name| json!(name))),
                    false => all.push(replacing(item)?),
                }
            }
            Value::Array(all)
        }
        Value::Array(items) => items.iter().map(replacing).collect::<Result<_, _>>()?,
        Value::Object(fields) => {
            let field = |(name, value): (&String, &Value)| {
                Ok((name.clone(), replaced(name, value, names)?))
            };
            let fields: Result<Map<String, Value>, NotSelected> =
                fields.iter().map(field).collect();
            Value::Object(fields?)
        }
        name if is_selected(argument, name) => match names {
            [one] => json!(one),
            several => return Err(NotSelected::Several(several.join(", "))),
        },
        other => other.clone(),
    })
}

/// What is selected as `read_selection` answers it.
pub(crate) fn told(selected: &Selected, read: &PartRead<'_>) -> Result<Value, NotSelected> {
    let mut told = json!({ "selected": names_there(selected, read)? });
    if let Selected::InASketch { sketch, .. } = selected {
        told["sketch"] = json!(names::sketch_number(read.whole, *sketch));
    }
    Ok(told)
}

/// The names of the part where the model works: what is selected further on has
/// none there.
fn names_there(selected: &Selected, read: &PartRead<'_>) -> Result<Vec<String>, NotSelected> {
    let is_later = |sketch: usize| {
        let step = read.whole.step_of_sketch(sketch);
        step.is_some_and(|step| read.is_later(step))
    };
    if matches!(selected, Selected::InASketch { sketch, .. } if is_later(*sketch)) {
        return Err(NotSelected::ComesLater);
    }
    match names_of(selected, &read.here) {
        Err(NotSelected::Gone) if names_of(selected, read.whole).is_ok() => {
            Err(NotSelected::ComesLater)
        }
        names => names,
    }
}

/// At least one name, each of something that is still there.
fn names_of(selected: &Selected, part: &PartDocument) -> Result<Vec<String>, NotSelected> {
    let names: Option<Vec<String>> = match selected {
        Selected::Nothing => return Err(NotSelected::Nothing),
        Selected::Gone => None,
        Selected::OfThePart(things) => things.iter().map(|thing| of_thing(part, thing)).collect(),
        Selected::InASketch { of, .. } if of.is_empty() => return Err(NotSelected::Nothing),
        Selected::InASketch { sketch, of } => part.sketches().get(*sketch).and_then(|drawing| {
            of.iter()
                .map(|drawn| names::of_selection(drawing, drawn))
                .collect()
        }),
    };
    match names {
        None => Err(NotSelected::Gone),
        Some(names) if names.is_empty() => Err(NotSelected::Nothing),
        Some(names) => Ok(names),
    }
}

fn of_thing(part: &PartDocument, thing: &Thing) -> Option<String> {
    match thing {
        Thing::Dimension { sketch, target } => {
            let drawing = part.sketches().get(*sketch)?;
            names::of_selection(drawing, &Selection::Dimension(*target))
        }
        of_the_body => body_names::of_thing(part.bodies(), of_the_body),
    }
}
