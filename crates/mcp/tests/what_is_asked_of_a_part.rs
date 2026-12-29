//! What a model asks of a part, and what it reads back.
//!
//! - undo, then redo —
//!   `undo_takes_a_line_back_and_redo_brings_it_again`
//! - undo with nothing to undo is refused —
//!   `undo_with_nothing_to_undo_is_refused_and_so_is_redo`
//! - an end laid on a live point joins it —
//!   `a_line_ending_on_a_live_point_joins_it`
//! - an end laid on a line is held on it —
//!   `a_line_ending_on_a_line_is_held_on_it`
//! - an unknown argument, an unknown command, an unknown sketch, no part open:
//!   each a refusal whose sentence names what was wrong —
//!   `an_argument_nobody_knows_is_refused_by_name`,
//!   `a_command_nobody_knows_is_refused_by_name`,
//!   `a_sketch_nobody_started_is_refused_by_number`,
//!   `with_no_part_open_a_command_says_to_open_one`
//! - every command is told to the model with a description —
//!   `every_command_is_described_to_the_model`

mod a_model_at_work;

use std::collections::HashSet;

use a_model_at_work::{Model, line};
use larissa_mcp::Command;
use larissa_part::{Operation, PointRef};
use larissa_sketch::{PointId, SegmentId, Support};
use serde_json::json;

fn last_line(model: &Model) -> (PointRef, PointRef) {
    match model.steps_in_the_file().last() {
        Some(Operation::AddSegment { start, end, .. }) => (start.clone(), end.clone()),
        other => panic!("the last step is not a line: {other:?}"),
    }
}

#[test]
fn undo_takes_a_line_back_and_redo_brings_it_again() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 0.0), (30.0, 0.0)));

    let undone = model.done("undo", json!({}));

    assert_eq!(
        undone.answer,
        Some(json!({
            "undone": [{"kind": "line", "step": 2}],
            "steps_in_effect": 1,
            "steps_to_redo": 1,
        })),
        "undo does not say where the part stands"
    );
    assert_eq!(
        model.steps_in_the_file().len(),
        1,
        "the line is still in effect in the file"
    );
    let redone = model.done("redo", json!({}));
    assert_eq!(
        redone.answer,
        Some(json!({
            "redone": [{"kind": "line", "step": 2}],
            "steps_in_effect": 2,
            "steps_to_redo": 0,
        })),
        "redo does not say where the part stands"
    );
    assert!(
        matches!(
            model.steps_in_the_file().last(),
            Some(Operation::AddSegment { .. })
        ),
        "the line did not come back in the file"
    );
}

#[test]
fn undo_with_nothing_to_undo_is_refused_and_so_is_redo() {
    let mut model = Model::with_a_part();

    let said = model.refused("undo", json!({}));
    let nothing_to_redo = model.refused("redo", json!({}));

    assert!(
        said.contains("1 steps cannot be undone: 0 can"),
        "the refusal does not say how far back the part can go: {said}"
    );
    assert!(
        nothing_to_redo.contains("nothing to redo"),
        "the refusal does not say there is nothing to redo: {nothing_to_redo}"
    );
}

#[test]
fn a_line_ending_on_a_live_point_joins_it() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 0.0), (30.0, 0.0)));

    model.done("draw_line", line((30.0, 0.0), (30.0, 20.0)));

    let (start, end) = last_line(&model);
    assert_eq!(
        start,
        PointRef::Existing(PointId(1)),
        "the end of the first line was laid on again instead of joined"
    );
    assert!(
        matches!(end, PointRef::New(_)),
        "an end in the open is a point of its own: {end:?}"
    );
}

#[test]
fn a_line_ending_on_a_line_is_held_on_it() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 20.0)));

    model.done("draw_line", line((20.0, 30.0), (20.0, 12.5)));
    let (_, end) = last_line(&model);
    assert!(
        matches!(&end, PointRef::Held { on, .. } if on == &[Support::Segment(SegmentId(0))]),
        "the end laid on the first line is not held on it alone: {end:?}"
    );

    model.done(
        "draw_line",
        json!({
            "sketch": 1,
            "from": {"x": 40, "y": 30},
            "to": {"x": 40, "y": 17.5, "on": ["line 1"]},
        }),
    );
    let (_, named) = last_line(&model);
    assert!(
        matches!(&named, PointRef::Held { on, .. } if on == &[Support::Segment(SegmentId(0))]),
        "an end said to be on line 1 is not held on it alone: {named:?}"
    );
}

#[test]
fn an_argument_nobody_knows_is_refused_by_name() {
    let mut model = Model::with_a_sketch();
    let mut asked = line((0.0, 0.0), (30.0, 0.0));
    asked["colour"] = json!("red");

    let said = model.refused("draw_line", asked);

    assert!(
        said.contains("draw_line") && said.contains("colour"),
        "the refusal names neither the command nor the argument: {said}"
    );
}

#[test]
fn a_command_nobody_knows_is_refused_by_name() {
    let mut model = Model::with_a_part();

    let said = model.refused("fly_to_the_moon", json!({}));

    assert!(
        said.contains("fly_to_the_moon"),
        "the refusal does not name the command: {said}"
    );
}

#[test]
fn a_sketch_nobody_started_is_refused_by_number() {
    let mut model = Model::with_a_sketch();
    let mut asked = line((0.0, 0.0), (30.0, 0.0));
    asked["sketch"] = json!(7);

    let said = model.refused("draw_line", asked);

    assert!(
        said.contains("no sketch 7") && said.contains("its sketches: 1"),
        "the refusal names neither the sketch asked nor the ones there are: {said}"
    );
}

#[test]
fn with_no_part_open_a_command_says_to_open_one() {
    let mut model = Model::new();

    let said = model
        .ask("start_sketch", json!({"plane": "xy"}))
        .expect_err("a sketch was started on no part")
        .to_string();

    assert!(
        said.contains("no part is open") && said.contains("create_part"),
        "the refusal does not say what to do: {said}"
    );
}

#[test]
fn every_command_is_described_to_the_model() {
    let tools = Command::tools();

    assert!(tools.len() >= 6, "the commands are missing: {tools:?}");
    let mut seen = HashSet::new();
    for tool in &tools {
        assert!(
            seen.insert(tool.name),
            "{} is told to the model twice",
            tool.name
        );
        assert!(
            !tool.description.trim().is_empty(),
            "{} has no description",
            tool.name
        );
        assert_eq!(
            tool.input_schema["type"], "object",
            "{} does not take an object",
            tool.name
        );
    }
}
