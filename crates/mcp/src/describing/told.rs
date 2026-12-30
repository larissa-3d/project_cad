//! The whole part as one text, made to be read at a glance: a line for each
//! thing, opened by its name. It says what the descriptions beside it hold, and
//! reads nothing of the part itself.

mod said;

use std::ops::Range;

use larissa_part::PartDocument;
use serde_json::{Value, json};

use super::{body, part, sketch, variables};
use crate::held::Held;
use crate::names;
use crate::part_read::PartRead;
use crate::steps;
use crate::variable_words::DIMENSION;
use said::Said;

/// How many names of a kind are written, here and beside a picture: past that
/// the text would be longer than a model is given of one answer.
pub(crate) const MOST_WRITTEN: usize = 150;

/// What is of the part where a model holds a step is said to be: the matter, its
/// faces and its edges.
pub(crate) fn told(read: &PartRead<'_>) -> String {
    let document = read.whole;
    let part = part(read);
    let steps = each(&part, "steps");
    let mut lines = vec![opening(&part) + &Said::Version(document.version()).to_string()];
    lines.extend(read.works_at().map(|at| Said::WorkingAt(at).to_string()));
    lines.extend(steps.iter().map(step));
    lines.extend(each(&variables(document), "variables").iter().map(variable));
    lines.extend(each(&part, "sections").iter().map(section));
    for rank in names::standing_sketches(document) {
        let sketch = sketch(document, rank);
        lines.push(drawing(&sketch, steps));
        let dimensions = each(&sketch, "dimensions").iter();
        lines.extend(dimensions.map(|laid| dimension(laid, &sketch["sketch"])));
    }
    let body = body(&read.here);
    lines.push(matter(&body));
    lines.extend(some_of(each(&body, "faces"), "faces", face));
    lines.extend(some_of(each(&body, "edges"), "edges", edge));
    lines.join("\n")
}

/// The lines of what was done to the part at those places of the list, as they
/// stand in its text; what takes no line there goes by the step it changed.
pub(crate) fn lines_between(
    document: &PartDocument,
    places: Range<usize>,
    held: Option<&Held>,
) -> Vec<String> {
    let done = part::steps(document).into_iter();
    done.filter(|(position, _)| places.contains(position))
        .map(|(position, mut said)| {
            let number = document.history.number_at(position);
            let under = number.and_then(|number| document.step_of(number));
            let is_later = |step| held.is_some_and(|held| held.is_before(step, document));
            if under.is_some_and(is_later) {
                said["later"] = json!(true);
            }
            if !document.history.operations()[position].takes_no_line() {
                return step(&said);
            }
            let under = under.map(|under| steps::name(document, under));
            let kind = text(&said["kind"]).to_string();
            std::iter::once(kind)
                .chain(under)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .collect()
}

fn opening(part: &Value) -> String {
    let mut said = Said::Part(part["name"].to_string()).to_string();
    if part["reference"] == true {
        said += &Said::AReference.to_string();
    } else if part["millimeters_per_unit"].is_null() {
        said += &Said::NoScale.to_string();
    } else {
        said += &Said::Scale(size(&part["millimeters_per_unit"])).to_string();
    }
    said
}

fn step(step: &Value) -> String {
    let kind = text(&step["kind"]);
    let mut said = match &step["sketch"] {
        Value::Null => vec![kind.to_string()],
        number if kind == "sketch" => vec![format!("sketch {number}")],
        number => vec![kind.to_string(), format!("sketch {number}")],
    };
    if let Some(on) = step["on"].as_str() {
        said.push(lies_on(on));
    }
    if let Some(changed) = step["changes_step"].as_u64() {
        said.push(Said::ChangesStep(changed).to_string());
    }
    if let Some(mode) = step["mode"].as_str() {
        said.push(mode.to_string());
    }
    if let Some(axis) = step["axis"].as_str() {
        said.push(format!("about {axis}"));
    }
    if let Some(edges) = step["edges"].as_u64() {
        said.push(format!("{edges} edges"));
    }
    let formula = written_as(step);
    for (measure, unit) in [("distance", ""), ("angle", " degrees"), ("size", "")] {
        if !step[measure].is_null() {
            said.push(format!("{measure} {}{unit}{formula}", size(&step[measure])));
        }
    }
    if !step["taken"].is_null() {
        said.push(Said::TakenAt(size(&step["taken"])).to_string());
    }
    for (is_so, word) in [
        (step["broken"] == true, "broken".to_string()),
        (step["built"] == false, Said::NotBuilt.to_string()),
        (step["undone"] == true, "undone".to_string()),
        (step["later"] == true, LATER.to_string()),
    ] {
        if is_so {
            said.push(word);
        }
    }
    format!("step {}: {}", step["step"], said.join(", "))
}

/// Said of what comes after the step held.
const LATER: &str = "later";

fn lies_on(on: &str) -> String {
    match on {
        "face" | "section" | "plane" => format!("on a {on}"),
        axes => format!("on {axes}"),
    }
}

/// The formula a value was typed as, or nothing for a plain number.
fn written_as(of: &Value) -> String {
    of["formula"]
        .as_str()
        .map(|formula| format!(" ({formula})"))
        .unwrap_or_default()
}

fn variable(variable: &Value) -> String {
    let (name, formula) = (text(&variable["name"]), text(&variable["formula"]));
    let mut said = match &variable["value"] {
        Value::Null => Said::NoNumber(name, formula).to_string(),
        value if formula.parse::<f64>().is_ok() => format!("variable {name}: {}", size(value)),
        value => format!("variable {name}: {} = {formula}", size(value)),
    };
    let uses = texts(&variable["used_by"]);
    if !uses.is_empty() {
        said += &Said::UsedBy(uses.join(", ")).to_string();
    }
    said
}

fn section(section: &Value) -> String {
    let mut said = Said::Section {
        number: count(&section["section"]),
        on: lies_on(text(&section["on"])),
        away: size(&section["distance"]),
        x: size(&section["tilt_about_x"]),
        y: size(&section["tilt_about_y"]),
    }
    .to_string();
    said += &Said::Sides(text(&section["in_front"]), text(&section["behind"])).to_string();
    let lies = match section["broken"] == true {
        true => Said::FaceGone,
        false => Said::Lies(place(&section["origin"]), place(&section["normal"])),
    };
    said += &lies.to_string();
    if section["later"] == true {
        said += &format!(", {LATER}");
    }
    for sketch in each(section, "sketches") {
        said += &Said::UnderSketch(count(sketch)).to_string();
    }
    said
}

/// What a drawing holds, each kind by its plural: "circle 2" would name one.
const DRAWN: [&str; 6] = ["lines", "circles", "arcs", "ellipses", "cuts", "areas"];

fn drawing(sketch: &Value, steps: &[Value]) -> String {
    let started = steps
        .iter()
        .find(|step| step["kind"] == "sketch" && step["sketch"] == sketch["sketch"]);
    let mut said = Vec::new();
    said.extend(started.and_then(|step| step["on"].as_str()).map(lies_on));
    let plane = &sketch["plane"];
    for (what, called) in [
        ("origin", "origin"),
        ("normal", "normal"),
        ("x_axis", "x along"),
    ] {
        said.push(format!("{called} {}", place(&plane[what])));
    }
    for kind in DRAWN {
        let count = each(sketch, kind).len();
        if count > 0 {
            said.push(format!("{kind} {count}"));
        }
    }
    said.push(Said::Freedom(count(&sketch["degrees_of_freedom"])).to_string());
    let grips = count(&sketch["of_which_grips"]);
    if grips != 0 {
        said.push(Said::Grips(grips).to_string());
    }
    if started.is_some_and(|step| step["later"] == true) {
        said.push(LATER.to_string());
    }
    format!("sketch {}: {}", sketch["sketch"], said.join(", "))
}

fn dimension(laid: &Value, sketch: &Value) -> String {
    let kind = text(&laid["dimension"]);
    let unit = match kind {
        "angle" | "sweep" => " degrees",
        _ => "",
    };
    let mut said = Said::Dimension {
        number: text(&laid["name"]).trim_start_matches(DIMENSION).trim(),
        sketch: count(sketch),
        kind,
        of: texts(&laid["of"]).join(" and "),
        value: size(&laid["value"]),
    }
    .to_string();
    said += unit;
    said += &written_as(laid);
    if laid["driven"] == true {
        said += &Said::OnlyRead.to_string();
    }
    said
}

fn matter(body: &Value) -> String {
    if body["size"].is_null() {
        return Said::NoMatter.to_string();
    }
    let mut said = Said::Matter {
        volume: size(&body["volume"]),
        size: place(&body["size"]),
        from: place(&body["from"]),
        to: place(&body["to"]),
    }
    .to_string();
    if body["bodies"].as_u64().is_some_and(|bodies| bodies > 1) {
        said += &format!(", bodies {}", body["bodies"]);
    }
    if body["closed"] == false {
        said += &Said::NotClosed.to_string();
    }
    said
}

fn face(face: &Value) -> String {
    let mut said = Said::Face {
        name: text(&face["name"]),
        kind: face["kind"].as_str().unwrap_or("unknown"),
        at: place(&face["point"]),
        normal: place(&face["normal"]),
        area: size(&face["area"]),
    }
    .to_string();
    if let Some(step) = face["step"].as_u64() {
        said += &format!(", step {step}");
    }
    said
}

fn edge(edge: &Value) -> String {
    let mut said = Said::Edge {
        name: text(&edge["name"]),
        from: place(&edge["from"]),
        to: place(&edge["to"]),
        length: size(&edge["length"]),
    }
    .to_string();
    for face in texts(&edge["faces"]) {
        said += &format!(", {face}");
    }
    said
}

/// The first of a long list, and how many it leaves out.
fn some_of(list: &[Value], kind: &str, told: fn(&Value) -> String) -> Vec<String> {
    let mut lines: Vec<String> = list.iter().take(MOST_WRITTEN).map(told).collect();
    let left_out = list.len().saturating_sub(MOST_WRITTEN);
    if left_out > 0 {
        lines.push(Said::LeftOut(left_out, kind).to_string());
    }
    lines
}

fn each<'a>(of: &'a Value, list: &str) -> &'a [Value] {
    of[list].as_array().map_or(&[], Vec::as_slice)
}

fn count(of: &Value) -> u64 {
    of.as_u64().unwrap_or_default()
}

fn text(of: &Value) -> &str {
    of.as_str().unwrap_or_default()
}

fn texts(of: &Value) -> Vec<&str> {
    of.as_array().into_iter().flatten().map(text).collect()
}

fn place(at: &Value) -> String {
    let [x, y, z] = ["x", "y", "z"].map(|axis| size(&at[axis]));
    format!("({x}, {y}, {z})")
}

/// Under this a number is the rounding of a computation.
const NOTHING: f64 = 1e-6;

/// A number to the micron, a small one to the last digit that means something.
fn size(of: &Value) -> String {
    let Some(value) = of.as_f64() else {
        return "unknown".to_string();
    };
    let written = match value.abs() {
        nothing if nothing < NOTHING => return "0".to_string(),
        small if small < 0.1 => format!("{value:.6}"),
        _ => format!("{value:.3}"),
    };
    written
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}
