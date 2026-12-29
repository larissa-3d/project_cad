//! A step number is the number of its line in the history of the application:
//! one line per action, a section and a change of a circular pattern taking no
//! line and shifting nothing.
//!
//! The same number everywhere: what a command answers and notes, what
//! `describe_part`, `describe_sketch`, `describe_body` and
//! `describe_variables` say, and what a `step` argument names. That it is the
//! panel's own is held by `crates/app/tests/a_model_counts_steps_as_the_panel_does.rs`.
//!
//! - after a change of a pattern —
//!   `a_change_of_a_pattern_shifts_no_step`
//! - after a section —
//!   `a_section_shifts_no_step`,
//!   `what_is_said_of_a_step_after_a_section_gives_its_number`
//! - `undo` and `redo` go one action at a time, as Ctrl+Z does, a section and a
//!   change of a pattern included. `undone`, or `redone`, lists what went or
//!   came back, in that order: its `kind`, and its `step` when it has one;
//!   `steps_in_effect` is the number of the last step in effect and
//!   `steps_to_redo` how many times `redo` can go —
//!   `undo_says_what_it_took_back_when_that_has_no_number`

mod a_model_at_work;

use a_model_at_work::Model;
use a_model_at_work::matter::{a_block, body, circle, faces, step_answered, the_top};
use a_model_at_work::notes_of;
use a_model_at_work::sections::a_block_with_a_section;
use a_model_at_work::steps::{a_pattern_changed, step_of, steps_told};
use a_model_at_work::variables::entry_of;
use serde_json::{Value, json};

fn told(steps: &[(u64, &str)]) -> Vec<(u64, String)> {
    steps
        .iter()
        .map(|(number, kind)| (*number, kind.to_string()))
        .collect()
}

#[test]
fn a_change_of_a_pattern_shifts_no_step() {
    let mut model = a_pattern_changed();

    let report = model.done(
        "circular_pattern",
        json!({
            "sketch": 1, "elements": ["point 1"], "centre": "origin",
            "count": 2, "angle_between": 20.0,
        }),
    );

    assert_eq!(step_answered(&report), 4, "{report:?}");
    assert_eq!(
        steps_told(&mut model),
        told(&[
            (1, "sketch"),
            (2, "line"),
            (3, "circular_pattern"),
            (4, "circular_pattern"),
        ])
    );
    let sketch = model.describe(1);
    let laid_in: Vec<&Value> = sketch["patterns"]
        .as_array()
        .expect("a list of patterns")
        .iter()
        .map(|pattern| &pattern["step"])
        .collect();
    assert_eq!(laid_in, [3, 4], "{sketch}");
    let changed = model.done("change_circular_pattern", json!({"step": 4, "count": 3}));
    assert_eq!(step_answered(&changed), 4, "{changed:?}");
}

/// The block and its section, then a round pocket in its top, `deep` deep, a
/// variable: sketch 2 is step 5, its circle step 6, and the pocket the step
/// answered.
fn a_pocket_after_a_section() -> (Model, usize) {
    let mut model = a_block_with_a_section();
    model.done("set_variable", json!({"name": "deep", "value": -4.0}));
    let top = the_top(&mut model);
    model.done("start_sketch", json!({"face": top}));
    circle(&mut model, 2, (20.0, 15.0), 5.0);
    let report = model.done(
        "extrude",
        json!({"sketch": 2, "distance": "deep", "mode": "cut"}),
    );
    let step = step_answered(&report);
    (model, step)
}

#[test]
fn a_section_shifts_no_step() {
    let (mut model, step) = a_pocket_after_a_section();

    assert_eq!(step, 7);
    assert_eq!(
        steps_told(&mut model),
        told(&[
            (1, "sketch"),
            (2, "rectangle"),
            (3, "extrude"),
            (4, "variable"),
            (5, "sketch"),
            (6, "circle"),
            (7, "extrude"),
        ])
    );
}

#[test]
fn what_is_said_of_a_step_after_a_section_gives_its_number() {
    let (mut model, _) = a_pocket_after_a_section();

    let read = body(&mut model);
    let wall = faces(&read)
        .into_iter()
        .find(|face| face["kind"] == "cylinder")
        .expect("the pocket has a round wall");
    assert_eq!(wall["step"], 7, "{wall}");
    assert_eq!(entry_of(&mut model, "deep")["used_by"], json!(["step 7"]));

    let report = model.done("erase", json!({"sketch": 2, "of": ["circle 1"]}));
    let notes = notes_of(&report);
    assert!(
        notes.contains(&json!({"note": "step_broken", "step": 7})),
        "{notes:?}"
    );
    assert_eq!(step_of(&mut model, 7)["broken"], true);
}

#[test]
fn undo_says_what_it_took_back_when_that_has_no_number() {
    let mut model = a_block_with_a_section();

    let undone = model.done("undo", json!({"times": 2}));
    assert_eq!(
        undone.answer,
        Some(json!({
            "undone": [{"kind": "section"}, {"kind": "extrude", "step": 3}],
            "steps_in_effect": 2,
            "steps_to_redo": 2,
        }))
    );
    let redone = model.done("redo", json!({}));
    assert_eq!(
        redone.answer,
        Some(json!({
            "redone": [{"kind": "extrude", "step": 3}],
            "steps_in_effect": 3,
            "steps_to_redo": 1,
        }))
    );
    let redone = model.done("redo", json!({}));
    assert_eq!(
        redone.answer,
        Some(json!({
            "redone": [{"kind": "section"}],
            "steps_in_effect": 3,
            "steps_to_redo": 0,
        }))
    );
    assert_eq!(model.in_the_file().sections().len(), 1);

    let mut model = a_pattern_changed();
    let undone = model.done("undo", json!({}));
    assert_eq!(
        undone.answer,
        Some(json!({
            "undone": [{"kind": "pattern_change"}],
            "steps_in_effect": 3,
            "steps_to_redo": 1,
        }))
    );
    let mut model = a_block();
    assert_eq!(
        model.done("undo", json!({})).answer.expect("an answer")["steps_in_effect"],
        2
    );
}
