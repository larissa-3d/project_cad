//! A model reads the part and its history: `describe_part {}` changes nothing
//! and answers
//!
//! - `name`, and `millimeters_per_unit`, null until the part has a scale;
//! - `steps`, the history in the order it reads: each has `step`, the number
//!   the other commands answer and note it by, `kind`, and `undone`, true for
//!   one taken back that `redo` would do again;
//! - of a sketch (`kind` `sketch`), `sketch`, its number, and `on`: `xy`, `xz`,
//!   `yz` or `face`; of a step drawn in one (`line`, `rectangle`, `circle`…),
//!   `sketch`;
//! - of a step of matter, `sketch` and `mode` with `distance` (`extrude`) or
//!   `angle` and `axis` (`revolve`), or `edges`, how many, and `size`
//!   (`fillet`, `chamfer`), sizes as numbers, with `formula` when written as
//!   one; `built`, false when its matter cannot be computed, and `broken`, true
//!   when a size or an area of it no longer holds. A blend laid smaller than
//!   asked has the size it got as `taken`.
//!
//! - a part, its scale and its steps —
//!   `a_part_is_told_with_its_scale_and_its_steps`,
//!   `a_turn_and_a_blend_are_told_with_their_sizes`
//! - every step has its number and its kind —
//!   `every_step_has_its_number_and_its_kind`
//! - what is undone, what is broken, what is not built —
//!   `what_was_undone_is_told_as_undone`,
//!   `a_step_that_lost_what_it_stood_on_is_told_as_broken`
//! - reading changes nothing —
//!   `reading_the_part_changes_nothing`

mod a_model_at_work;

use a_model_at_work::a_drawing::a_rich_sketch;
use a_model_at_work::matter::{
    a_block, a_block_with_a_sketch_on_top, a_rectangle, number, part, rectangle, the_long_top_edges,
};
use a_model_at_work::{Model, is_near};
use serde_json::{Value, json};

fn step(part: &Value, number: usize) -> Value {
    part["steps"]
        .as_array()
        .expect("a list of steps")
        .iter()
        .find(|step| step["step"] == number)
        .unwrap_or_else(|| panic!("no step {number} in {part}"))
        .clone()
}

/// Holds a step to these fields, whatever else it has.
fn reads(step: &Value, wanted: Value) {
    for (field, value) in wanted.as_object().expect("fields") {
        assert_eq!(&step[field], value, "{field} of {step}");
    }
}

#[test]
fn a_part_is_told_with_its_scale_and_its_steps() {
    let mut model = a_rectangle();
    let before = part(&mut model);
    assert_eq!(before["name"], "Bracket");
    assert_eq!(before.get("millimeters_per_unit"), Some(&Value::Null));
    model.done("set_variable", json!({"name": "depth", "value": 5.0}));
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": "depth * 2", "mode": "add"}),
    );

    let after = part(&mut model);

    assert!(is_near(number(&after["millimeters_per_unit"]), 1.0));
    assert_eq!(after["steps"].as_array().map(Vec::len), Some(4), "{after}");
    reads(
        &step(&after, 1),
        json!({"kind": "sketch", "sketch": 1, "on": "xy", "undone": false}),
    );
    reads(
        &step(&after, 2),
        json!({"kind": "rectangle", "sketch": 1, "undone": false}),
    );
    reads(
        &step(&after, 4),
        json!({
            "kind": "extrude",
            "sketch": 1,
            "distance": 10.0,
            "formula": "depth * 2",
            "mode": "add",
            "built": true,
            "broken": false,
            "undone": false,
        }),
    );
}

#[test]
fn a_turn_and_a_blend_are_told_with_their_sizes() {
    let mut turned = Model::with_a_sketch();
    rectangle(&mut turned, 1, (10.0, 0.0), (20.0, 10.0));
    turned.done(
        "revolve",
        json!({"sketch": 1, "axis": "y axis", "angle": 90.0, "mode": "add"}),
    );
    reads(
        &step(&part(&mut turned), 3),
        json!({
            "kind": "revolve", "sketch": 1, "angle": 90.0,
            "axis": "y axis", "mode": "add", "built": true,
        }),
    );

    for shape in ["fillet", "chamfer"] {
        let mut model = a_block();
        let edges = the_long_top_edges(&mut model);
        model.done(
            "blend_edges",
            json!({"edges": edges, "shape": shape, "size": 50.0}),
        );
        let laid = step(&part(&mut model), 4);
        reads(
            &laid,
            json!({"kind": shape, "edges": 2, "size": 50.0, "built": true}),
        );
        assert!(is_near(number(&laid["taken"]), 10.0), "{laid}");
    }

    let mut model = a_block_with_a_sketch_on_top();
    reads(
        &step(&part(&mut model), 4),
        json!({"kind": "sketch", "sketch": 2, "on": "face"}),
    );
}

#[test]
fn every_step_has_its_number_and_its_kind() {
    let mut model = a_rich_sketch().model;

    let part = part(&mut model);

    let steps = part["steps"].as_array().expect("a list of steps");
    let in_effect = model.standing().expect("a part").in_effect;
    let numbers: Vec<usize> = steps
        .iter()
        .map(|step| step["step"].as_u64().expect("a number") as usize)
        .collect();
    assert_eq!(numbers, (1..=in_effect).collect::<Vec<_>>());
    let kinds: Vec<&str> = steps
        .iter()
        .map(|step| step["kind"].as_str().expect("a kind"))
        .collect();
    assert_eq!(
        kinds,
        [
            "sketch", "line", "line", "line", "circle", "circle", "arc", "arc", "ellipse", "point"
        ]
    );
}

#[test]
fn what_was_undone_is_told_as_undone() {
    let mut model = a_block();
    model.done("undo", json!({}));

    let part = part(&mut model);

    reads(&step(&part, 2), json!({"undone": false}));
    reads(&step(&part, 3), json!({"kind": "extrude", "undone": true}));
}

#[test]
fn a_step_that_lost_what_it_stood_on_is_told_as_broken() {
    let mut model = a_block();
    let edges = the_long_top_edges(&mut model);
    model.done(
        "blend_edges",
        json!({"edges": edges, "shape": "fillet", "size": 2.0}),
    );
    model.done("erase", json!({"sketch": 1, "of": ["line 1"]}));

    let part = part(&mut model);

    reads(
        &step(&part, 3),
        json!({"kind": "extrude", "broken": true, "undone": false}),
    );
    reads(
        &step(&part, 4),
        json!({"kind": "fillet", "built": false, "undone": false}),
    );
}

#[test]
fn reading_the_part_changes_nothing() {
    let mut model = a_block();
    model.done("undo", json!({}));
    let before = model.standing();

    let read = part(&mut model);

    assert_eq!(read["steps"].as_array().map(Vec::len), Some(3), "{read}");
    assert_eq!(before, model.standing(), "describing wrote something");
}
