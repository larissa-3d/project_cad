//! A model changes a sketch or a variable that matter stands on: the matter is
//! made again, and what it breaks further on is told.
//!
//! A change of a drawing goes through even when it breaks a later step, as by
//! hand, and a note names each: `step_broken` for one that lost its area,
//! `step_not_built` for one whose matter can no longer be computed,
//! `face_lost` for a sketch whose face is gone, `blend_reduced` for a blend now
//! laid smaller than asked. A variable is held as the panel holds it: a value
//! that would break or decline a later step is refused and names the step, one
//! that only makes a blend smaller goes through and notes it.
//!
//! - matter follows its sketch —
//!   `matter_follows_the_sketch_it_was_raised_from`
//! - what a change of a sketch breaks is noted by step, the file after reload —
//!   `a_step_that_loses_its_area_is_noted`,
//!   `a_blend_that_loses_its_edges_is_noted`,
//!   `a_sketch_that_loses_its_face_is_noted`
//! - what a variable changes further on —
//!   `a_variable_that_leaves_a_blend_smaller_is_noted`,
//!   `a_variable_that_would_break_a_step_is_refused_and_names_it`

mod a_model_at_work;

use std::f64::consts::PI;

use a_model_at_work::Model;
use a_model_at_work::matter::{
    a_block, a_block_with_a_sketch_on_top, a_rectangle, body, holds_a_volume_of, number,
    step_answered, the_long_top_edges, vector,
};
use a_model_at_work::notes_of;
use serde_json::{Value, json};

/// Takes a side of the rectangle everything was raised from.
fn erase_a_side(model: &mut Model) -> Vec<Value> {
    notes_of(&model.done("erase", json!({"sketch": 1, "of": ["line 1"]})))
}

fn is_noted(notes: &[Value], wanted: Value) {
    assert!(notes.contains(&wanted), "{wanted} is not in {notes:?}");
}

#[test]
fn matter_follows_the_sketch_it_was_raised_from() {
    let mut model = a_block();

    let report = model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 60.0}),
    );

    assert!(report.notes.is_empty(), "{:?}", report.notes);
    let sketch = model.describe(1);
    let area = number(&sketch["areas"][0]["area"]);
    assert!((area - 1200.0).abs() > 1.0, "the drawing stayed: {sketch}");
    holds_a_volume_of(&mut model, area * 10.0);
    let size = vector(&body(&mut model)["size"]);
    assert!((size.x - 60.0).abs() < 1e-6, "it is {} long", size.x);
}

#[test]
fn a_step_that_loses_its_area_is_noted() {
    let mut model = a_block();

    let notes = erase_a_side(&mut model);

    is_noted(&notes, json!({"note": "step_broken", "step": 3}));
    holds_a_volume_of(&mut model, 0.0);
}

#[test]
fn a_blend_that_loses_its_edges_is_noted() {
    let mut model = a_block();
    let edges = the_long_top_edges(&mut model);
    model.done(
        "blend_edges",
        json!({"edges": edges, "shape": "fillet", "size": 2.0}),
    );

    let notes = erase_a_side(&mut model);

    is_noted(&notes, json!({"note": "step_broken", "step": 3}));
    is_noted(&notes, json!({"note": "step_not_built", "step": 4}));
}

#[test]
fn a_sketch_that_loses_its_face_is_noted() {
    let mut model = a_block_with_a_sketch_on_top();

    let notes = erase_a_side(&mut model);

    is_noted(&notes, json!({"note": "face_lost", "sketch": 2}));
}

/// The rectangle raised by the variable `depth`, at 10, and a long top edge
/// rounded by 4; the number of each of the two steps.
fn a_block_as_deep_as_a_variable() -> (Model, usize, usize) {
    let mut model = a_rectangle();
    model.done("set_variable", json!({"name": "depth", "value": 10.0}));
    let raised = model.done(
        "extrude",
        json!({"sketch": 1, "distance": "depth", "mode": "add"}),
    );
    let [edge, _] = the_long_top_edges(&mut model);
    let rounded = model.done(
        "blend_edges",
        json!({"edges": [edge], "shape": "fillet", "size": 4.0}),
    );
    let steps = (step_answered(&raised), step_answered(&rounded));
    (model, steps.0, steps.1)
}

#[test]
fn a_variable_that_leaves_a_blend_smaller_is_noted() {
    let (mut model, _, rounded) = a_block_as_deep_as_a_variable();

    let report = model.done("set_variable", json!({"name": "depth", "value": 3.0}));

    let notes = notes_of(&report);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert_eq!(notes[0]["note"], "blend_reduced", "{notes:?}");
    assert_eq!(notes[0]["step"], rounded, "{notes:?}");
    assert_eq!(notes[0]["asked"], 4.0, "{notes:?}");
    let taken = notes[0]["taken"].as_f64().expect("the size taken");
    assert!((taken - 3.0).abs() < 1e-6, "{notes:?}");
    holds_a_volume_of(&mut model, 3600.0 - 40.0 * 9.0 * (1.0 - PI / 4.0));
}

#[test]
fn a_variable_that_would_break_a_step_is_refused_and_names_it() {
    let (mut model, raised, _) = a_block_as_deep_as_a_variable();

    let said = model.refused("set_variable", json!({"name": "depth", "value": 0.0}));

    assert!(
        said.contains("would break") && said.contains(&format!("step {raised}")),
        "{said}"
    );
}
