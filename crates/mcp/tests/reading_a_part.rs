//! A model reads the whole part at a glance: `read_part {}` changes nothing and
//! answers with one plain text, `Report::answer` being that string. A thing is
//! one line, which opens with its name and a colon; every place is written
//! `(x, y, z)`, in millimetres, every number to the hundredth at least:
//!
//! ```text
//! part "Bracket", in millimetres, 2 to a unit drawn
//! step 7: extrude, sketch 1, add, distance 20
//! step 15: extrude, sketch 3, add, distance 5, broken
//! step 17: chamfer, 1 edges, size 3, undone
//! variable half: 40 = width / 2, used by dimension 1 of sketch 2
//! sketch 2: on a face, origin (0, 0, 20), normal (0, 0, 1)
//! dimension 1 of sketch 1: length of line 1 = 80 (width)
//! body: volume 90000, size (80, 60, 20)
//! face 3: flat, at (20, 15, 20), normal (0, 0, 1), area 4500, step 7
//! edge 7: (0, 0, 20) to (80, 0, 20), length 80, face 1, face 3
//! ```
//!
//! The kinds of steps are those of `describe_part`, the kinds of faces those of
//! `describe_body`. A line that names something drawn names its sketch too. A
//! step names no face and no edge: they are not those of the part as it stands.
//! `broken`, `not built` and `undone` are said of a step that is. A line may say
//! more than the above.
//!
//! - every thing there is has its line —
//!   `everything_there_is_has_its_line_and_its_name`
//! - a name means the same thing given to a command: a face to `start_sketch`
//!   and `measure`, an edge to `measure` and `blend_edges`, a dimension to
//!   `set_dimension` and `erase`, a step to `go_back_to_step` and
//!   `change_extrusion`, a variable to `set_variable`, on a copy each time —
//!   `a_face_read_is_the_one_a_command_takes`,
//!   `an_edge_read_is_the_one_a_command_takes`,
//!   `a_dimension_read_is_the_one_a_command_takes`,
//!   `a_step_read_is_the_one_a_command_takes`,
//!   `a_variable_read_is_the_one_a_command_takes`
//! - no other name in it is left untried —
//!   `every_name_in_the_text_is_one_a_command_takes`
//! - what is undone and what is broken is said, and of no other step —
//!   `what_is_undone_and_what_is_broken_is_said`
//! - of a part of hundreds of faces and edges, what is left out is counted and
//!   `describe_body` named, which gives them; short of that nothing is —
//!   `what_a_big_part_leaves_out_is_said`
//! - reading changes nothing, and an empty part, an import and no part at all
//!   are answered for — `reading_changes_nothing`,
//!   `an_empty_part_and_an_import_are_read_too`

mod a_model_at_work;

use std::collections::{BTreeMap, BTreeSet};

use a_model_at_work::imports::{a_step_file_open, beside_a_file};
use a_model_at_work::matter::{body, edges, faces, name_of, number, part, vector};
use a_model_at_work::read_text::{after, is_read, lines_of, names_in, places_in, read, said_of};
use a_model_at_work::rich_part::a_rich_part;
use a_model_at_work::variables::{described, entry_of};
use a_model_at_work::{Model, texts};
use glam::{DVec2, DVec3};
use larissa_solid::Body;
use larissa_solid::profile::{Contour, Frame, Loop, Profile};
use serde_json::{Value, json};

const HAIR: f64 = 0.01 + 1e-9;

fn named(list: &[Value]) -> BTreeSet<String> {
    list.iter().map(name_of).collect()
}

fn opening(text: &str, kind: &str) -> BTreeSet<String> {
    lines_of(text, kind)
        .into_iter()
        .map(|(name, _)| name.to_string())
        .collect()
}

#[test]
fn everything_there_is_has_its_line_and_its_name() {
    let mut model = a_rich_part();
    let text = read(&mut model);
    let body = body(&mut model);
    let part = part(&mut model);

    assert!(text.contains("Bracket"), "the part is not named:\n{text}");
    assert_eq!(opening(&text, "face"), named(&faces(&body)), "{text}");
    assert_eq!(opening(&text, "edge"), named(&edges(&body)), "{text}");
    let steps = part["steps"].as_array().expect("a list of steps");
    assert_eq!(steps.len(), 17, "the fixture has 17 steps: {part}");
    for step in steps {
        let said = said_of(&text, &format!("step {}", step["step"]));
        let kind = step["kind"].as_str().expect("a kind");
        assert!(said.starts_with(kind), "a {kind} is said as {said:?}");
    }
    assert_eq!(lines_of(&text, "step").len(), 17, "{text}");
    let variables = ["variable width", "variable half"].map(String::from);
    assert_eq!(opening(&text, "variable"), BTreeSet::from(variables));
    let sketches = ["sketch 1", "sketch 2", "sketch 3"].map(String::from);
    assert_eq!(opening(&text, "sketch"), BTreeSet::from(sketches));
    let dimensions = [
        "dimension 1 of sketch 1",
        "dimension 2 of sketch 1",
        "dimension 1 of sketch 2",
    ];
    assert_eq!(
        opening(&text, "dimension"),
        BTreeSet::from(dimensions.map(String::from))
    );
    let of_the_body = said_of(&text, "body");
    assert!(
        is_read(after(of_the_body, "volume"), number(&body["volume"])),
        "{of_the_body}"
    );
    assert!(
        places_in(of_the_body).contains(&DVec3::new(80.0, 60.0, 20.0)),
        "the size is not said: {of_the_body}"
    );
}

#[test]
fn a_face_read_is_the_one_a_command_takes() {
    let mut model = a_rich_part();
    let text = read(&mut model);
    let body = body(&mut model);
    let mut flat = 0;

    for (name, said) in lines_of(&text, "face") {
        let measured = model
            .done("measure", json!({"of": [name]}))
            .answer
            .expect("measure answers");
        assert!(
            is_read(after(said, "area"), number(&measured["area"])),
            "{name} is said to be {said:?}, and measures {measured}"
        );
        let [at, normal] = places_in(said)[..] else {
            panic!("{name} has not a place and a normal: {said:?}");
        };
        if !said.starts_with("flat") {
            let described = faces(&body)
                .into_iter()
                .find(|face| face["name"] == name)
                .expect("the face is described");
            assert!(said.starts_with(described["kind"].as_str().expect("a kind")));
            assert!(at.distance(vector(&described["point"])) < 2.0 * HAIR);
            continue;
        }
        flat += 1;
        let laid = model
            .copy()
            .done("start_sketch", json!({"face": name}))
            .answer
            .expect("start_sketch answers how the sketch lies");
        let (origin, square) = (vector(&laid["origin"]), vector(&laid["normal"]));
        assert!(
            square.distance(normal) < 2.0 * HAIR && (at - origin).dot(square).abs() < 2.0 * HAIR,
            "{name} is said to be {said:?}, and a sketch on it lies {laid}"
        );
    }
    assert_eq!(flat, 7, "the plate's six and the pocket's bottom:\n{text}");
}

#[test]
fn an_edge_read_is_the_one_a_command_takes() {
    let mut model = a_rich_part();
    let text = read(&mut model);
    let runs_between = |body: &Value, one: DVec3, other: DVec3, length: f64| {
        edges(body).iter().any(|edge| {
            let (from, to) = (vector(&edge["from"]), vector(&edge["to"]));
            let near = |a: DVec3, b: DVec3| a.distance(b) < 2.0 * HAIR;
            is_read(length, number(&edge["length"]))
                && ((near(from, one) && near(to, other)) || (near(from, other) && near(to, one)))
        })
    };
    let mut chamfered = 0;

    for (name, said) in lines_of(&text, "edge") {
        let measured = model
            .done("measure", json!({"of": [name]}))
            .answer
            .expect("measure answers");
        let length = after(said, "length");
        assert!(
            is_read(length, number(&measured["length"])),
            "{name} is said to be {said:?}, and measures {measured}"
        );
        let [from, to] = places_in(said)[..] else {
            panic!("{name} has not two ends: {said:?}");
        };
        let sides: Vec<_> = names_in(said)
            .into_iter()
            .filter(|(kind, _)| kind == "face")
            .collect();
        assert_eq!(sides.len(), 2, "{name} lies between two faces: {said:?}");
        for (_, side) in sides {
            let side = said_of(&text, &format!("face {side}"));
            if let (true, [at, normal]) = (side.starts_with("flat"), &places_in(side)[..]) {
                let off = [from, to].map(|end| (end - *at).dot(*normal).abs());
                assert!(
                    off.iter().all(|off| *off < 2.0 * HAIR),
                    "{name} {said:?} does not lie on the face it names, {side:?}"
                );
            }
        }
        let mut copy = model.copy();
        assert!(
            runs_between(&body(&mut copy), from, to, length),
            "{name} {said:?} is no edge of the part"
        );
        let asked = json!({"edges": [name], "shape": "chamfer", "size": 1.0});
        match copy.ask("blend_edges", asked) {
            Ok(_) => {
                chamfered += 1;
                assert!(
                    !runs_between(&body(&mut copy), from, to, length),
                    "{name} was chamfered, and an edge still runs as {said:?}"
                );
            }
            Err(refusal) => assert!(
                !refusal.to_string().contains(name),
                "{name} is not taken: {refusal}"
            ),
        }
    }
    assert!(
        chamfered >= 8,
        "only {chamfered} edges took a chamfer:\n{text}"
    );
}

/// What stands before the `=` of a dimension's line, the names it is of, and
/// its value.
fn measured_by(said: &str) -> (Vec<String>, f64) {
    let (of, value) = said
        .split_once('=')
        .unwrap_or_else(|| panic!("a dimension has no value: {said:?}"));
    let of = names_in(of)
        .into_iter()
        .map(|(kind, number)| format!("{kind} {number}"))
        .collect();
    let value = value.split_whitespace().next().expect("a value");
    (of, value.parse().expect("a number"))
}

#[test]
fn a_dimension_read_is_the_one_a_command_takes() {
    let mut model = a_rich_part();
    let text = read(&mut model);
    let lines = lines_of(&text, "dimension");
    assert_eq!(lines.len(), 3, "{text}");

    for (name, said) in lines {
        let (short, sketch) = name.split_once(" of sketch ").expect("the sketch is named");
        let sketch: u32 = sketch.parse().expect("a number");
        let (of, value) = measured_by(said);
        let read_by = |model: &mut Model| {
            let read = model
                .done("measure", json!({"sketch": sketch, "of": of}))
                .answer
                .expect("measure answers");
            let kind = said.split(' ').next().expect("a kind");
            number(&read[kind])
        };
        assert!(
            is_read(value, read_by(&mut model)),
            "{name} is said to be {said:?}, and {of:?} measures {}",
            read_by(&mut model)
        );
        let mut resized = model.copy();
        resized.done(
            "set_dimension",
            json!({"sketch": sketch, "of": of, "value": value + 2.0}),
        );
        assert!(is_read(value + 2.0, read_by(&mut resized)), "{name}");
        let again = read(&mut resized);
        assert!(
            is_read(measured_by(said_of(&again, name)).1, value + 2.0),
            "{name}, set to {}, reads otherwise:\n{again}",
            value + 2.0
        );
        let mut erased = model.copy();
        erased.done("erase", json!({"sketch": sketch, "of": [short]}));
        let left = erased.describe(sketch);
        let of_the_same = |dimension: &Value| {
            texts(&dimension["of"]) == of.iter().map(String::as_str).collect::<Vec<_>>()
        };
        let left = left["dimensions"].as_array().expect("dimensions");
        assert!(
            !left.iter().any(of_the_same),
            "{name}, erased, was not that of {of:?}: {left:?}"
        );
    }
    let formulas = [
        ("dimension 1 of sketch 1", "width"),
        ("dimension 1 of sketch 2", "half / 2"),
    ];
    for (name, formula) in formulas {
        let said = said_of(&text, name);
        assert!(said.contains(formula), "{formula} is not said: {said}");
    }
}

#[test]
fn a_step_read_is_the_one_a_command_takes() {
    let mut model = a_rich_part();
    let text = read(&mut model);

    for (name, said) in lines_of(&text, "step") {
        let step: usize = name["step ".len()..].parse().expect("a number");
        let mut copy = model.copy();
        // The step the part stands at already is gone back to by no one.
        if step != 16 {
            copy.done("go_back_to_step", json!({"step": step}));
        }
        let stood = part(&mut copy);
        let last = stood["steps"]
            .as_array()
            .expect("steps")
            .iter()
            .rfind(|step| step["undone"] == false)
            .expect("a step in effect")
            .clone();
        assert_eq!(last["step"], step, "{name} {said:?}");
        let kind = last["kind"].as_str().expect("a kind");
        assert!(said.starts_with(kind), "{name} is a {kind}, not {said:?}");
        let named = names_in(said);
        assert!(
            !named
                .iter()
                .any(|(kind, _)| kind == "face" || kind == "edge"),
            "{name} names what the part has no more: {said:?}"
        );
    }
    for (step, distance) in [(7, 20.0), (11, -8.0)] {
        let name = format!("step {step}");
        let said = said_of(&text, &name);
        assert!(is_read(after(said, "distance"), distance), "{said}");
        let mut copy = model.copy();
        copy.done(
            "change_extrusion",
            json!({"step": step, "distance": distance / 2.0}),
        );
        let again = read(&mut copy);
        let said = said_of(&again, &name);
        assert!(is_read(after(said, "distance"), distance / 2.0), "{said}");
    }
}

#[test]
fn a_variable_read_is_the_one_a_command_takes() {
    let mut model = a_rich_part();
    let text = read(&mut model);
    let first_number = |said: &str| -> f64 {
        let word = said.split([' ', ',']).next().expect("a value");
        word.parse()
            .unwrap_or_else(|_| panic!("a variable opens with its value: {said:?}"))
    };
    let mut values = BTreeMap::new();

    for (name, said) in lines_of(&text, "variable") {
        let variable = &name["variable ".len()..];
        let described = entry_of(&mut model, variable);
        assert!(is_read(first_number(said), number(&described["value"])));
        for user in texts(&described["used_by"]) {
            assert!(said.contains(user), "{user} is not said: {name} {said:?}");
        }
        values.insert(variable.to_string(), first_number(said));
        let mut copy = model.copy();
        copy.done("set_variable", json!({"name": variable, "value": 44.0}));
        assert_eq!(described_names(&mut copy), ["width", "half"], "{variable}");
        assert!(is_read(first_number(said_of(&read(&mut copy), name)), 44.0));
    }
    assert_eq!(
        values,
        BTreeMap::from([("half".to_string(), 40.0), ("width".to_string(), 80.0)])
    );
    assert!(said_of(&text, "variable half").contains("width / 2"));
}

fn described_names(model: &mut Model) -> Vec<String> {
    described(model).iter().map(name_of).collect()
}

#[test]
fn every_name_in_the_text_is_one_a_command_takes() {
    let mut model = a_rich_part();
    let text = read(&mut model);
    let has_its_line = |name: &str| text.lines().any(|line| line.trim().starts_with(name));
    let mut tried = BTreeSet::new();

    for line in text.lines() {
        let names = names_in(line);
        let sketch = names.iter().find(|(kind, _)| kind == "sketch");
        for (kind, number) in &names {
            let name = format!("{kind} {number}");
            if !tried.insert((name.clone(), sketch.cloned())) {
                continue;
            }
            match kind.as_str() {
                "face" | "edge" | "step" | "section" => assert!(
                    has_its_line(&format!("{name}:")),
                    "{name} is named and has no line of its own: {line:?}"
                ),
                "sketch" => drop(model.describe(*number as u32)),
                "corner" => {
                    let other = format!("corner {}", if *number == 1 { 2 } else { 1 });
                    model.done("measure", json!({"of": [name, other]}));
                }
                _ => {
                    let (_, sketch) = sketch
                        .unwrap_or_else(|| panic!("{name} is named without its sketch: {line:?}"));
                    model
                        .copy()
                        .done("erase", json!({"sketch": sketch, "of": [name]}));
                }
            }
        }
    }
    assert!(tried.len() > 30, "hardly a name was found:\n{text}");
}

#[test]
fn what_is_undone_and_what_is_broken_is_said() {
    let mut model = a_rich_part();
    let text = read(&mut model);
    let part = part(&mut model);

    for step in part["steps"].as_array().expect("steps") {
        let name = format!("step {}", step["step"]);
        let said = said_of(&text, &name);
        assert_eq!(said.contains("undone"), step["undone"] == true, "{said}");
        let is_broken = step["broken"] == true || step["built"] == false;
        let is_said = said.contains("broken") || said.contains("not built");
        assert_eq!(is_said, is_broken, "{name}: {said}, and it is {step}");
    }
    let count = |word: &str| {
        let lines = lines_of(&text, "step");
        lines.iter().filter(|(_, said)| said.contains(word)).count()
    };
    assert_eq!((count("undone"), count("broken")), (1, 1), "{text}");
}

/// A prism of that many sides, as another program's STEP file: two faces more
/// than it has sides, and three edges a side.
fn a_prism_in_step(sides: usize) -> String {
    let corners: Vec<DVec2> = (0..sides)
        .map(|side| {
            let round = side as f64 / sides as f64 * std::f64::consts::TAU;
            DVec2::from_angle(round) * 100.0
        })
        .collect();
    let profile = Profile {
        exact: Some((Contour::straight(corners.clone()), Vec::new())),
        sampled: Loop::straight(&corners),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let frame = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Y,
    };
    let prism = Body::default()
        .tool_raised(&profile, frame, DVec3::Z * 30.0)
        .expect("the prism is raised");
    larissa_solid::step::of(&prism, 1.0).expect("the prism is written")
}

const THE_PRISM: &str = "/imports/prism.step";

#[test]
fn what_a_big_part_leaves_out_is_said() {
    const SIDES: usize = 700;
    let mut model = beside_a_file(THE_PRISM, a_prism_in_step(SIDES).as_bytes());
    model.done("open_part", json!({"path": THE_PRISM}));

    let text = read(&mut model);

    for (kind, there_are) in [("face", SIDES + 2), ("edge", 3 * SIDES)] {
        let written = lines_of(&text, kind).len();
        assert!(
            (100..=500).contains(&written),
            "{written} {kind}s of {there_are} are written: a few hundred are"
        );
        let left_out = (there_are - written).to_string();
        let said = text.lines().any(|line| {
            let mut words = line.split(|character: char| !character.is_alphanumeric());
            words.any(|word| word == left_out)
                && line.contains(kind)
                && line.contains("describe_body")
        });
        assert!(
            said,
            "{left_out} {kind}s are left out, and no line says so with describe_body:\n{}",
            text.lines()
                .filter(|line| line.contains("describe_body"))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
    let rich = read(&mut a_rich_part());
    assert!(
        !rich.contains("describe_body"),
        "nothing is left out of a small part:\n{rich}"
    );
}

#[test]
fn reading_changes_nothing() {
    let mut model = a_rich_part();
    let before = model.standing();

    let text = read(&mut model);

    assert!(!text.is_empty());
    assert_eq!(before, model.standing(), "reading wrote something");
}

#[test]
fn an_empty_part_and_an_import_are_read_too() {
    let empty = read(&mut Model::with_a_part());
    assert!(empty.contains("Bracket"), "{empty}");
    assert!(lines_of(&empty, "face").is_empty(), "{empty}");

    let import = read(&mut a_step_file_open());
    assert_eq!(lines_of(&import, "face").len(), 6, "{import}");
    assert!(
        import.contains("reference"),
        "nothing says that an import takes no change: {import}"
    );

    let said = Model::new()
        .ask("read_part", json!({}))
        .expect_err("a part was read with none open")
        .to_string();
    assert!(said.contains("no part is open"), "{said}");
}
