//! A model changes a rounding or a chamfer already made, as the edge panel
//! reopened on it does: `change_edge_blend {step, edges?, shape?, size?}`, what
//! is left out staying as the step stands now, one more step that one undo
//! takes back. Answers `{step, volume}`.
//!
//! An edge that step rounded is on the part no more: by hand the panel shows
//! the part as it stood before the step, and the edges are clicked there. A
//! model reads the same part with `describe_body {before_step}`, whose edges
//! are those `edges` names.
//!
//! The words asserted of a refusal: a step that is not there, `no step 9`; one
//! of another kind or undone, its number, `fillet`, `chamfer` and `in effect`;
//! no value at all, `size`; the values it already has, whatever the order of
//! the edges, `already`; an edge the part had not then, its name and
//! `before_step`; none, `at least one`; a size of nothing, `more than zero`;
//! edges the kernel declines, `cannot be built`.
//!
//! - what is given changes, the rest stays —
//!   `a_size_and_a_shape_change_and_the_edges_stay`,
//!   `edges_are_named_on_the_part_before_the_step`
//! - a size the faces cannot give — `a_size_with_no_room_is_laid_smaller_and_says_so`
//! - refusals —
//!   `a_step_that_is_no_blend_is_refused`,
//!   `a_change_with_no_value_or_a_bad_one_is_refused`,
//!   `edges_the_kernel_declines_leave_the_part_alone`

mod a_model_at_work;

use std::f64::consts::PI;

use a_model_at_work::corners::steps_in_effect;
use a_model_at_work::matter::{
    a_block, a_rectangle, edge_between, edges, holds_a_volume_of, is_in_plain_words, name_of,
    number, step_answered, the_long_top_edges, vector,
};
use a_model_at_work::steps::step_of;
use a_model_at_work::{Model, at, notes_of};
use serde_json::{Value, json};

/// What a round of that radius takes off each millimetre of a square edge.
fn rounded(radius: f64) -> f64 {
    radius * radius * (1.0 - PI / 4.0)
}

/// The block 40 by 30 by 10 with the top edge along y = 0 rounded by 2, by step
/// 4.
fn a_rounded_block() -> Model {
    let mut model = a_block();
    let [edge, _] = the_long_top_edges(&mut model);
    model.done(
        "blend_edges",
        json!({"edges": [edge], "shape": "fillet", "size": 2.0}),
    );
    model
}

fn before(model: &mut Model, step: u32) -> Value {
    model
        .done("describe_body", json!({"before_step": step}))
        .answer
        .expect("the body before the step")
}

/// The long top edge of that body at that y.
fn long_top_edge(body: &Value, y: f64) -> String {
    name_of(&edge_between(body, [0.0, y, 10.0], [40.0, y, 10.0]))
}

#[test]
fn a_size_and_a_shape_change_and_the_edges_stay() {
    let mut model = a_rounded_block();

    let report = model.done("change_edge_blend", json!({"step": 4, "size": 3.0}));

    assert_eq!(step_answered(&report), 4, "{report:?}");
    assert!(report.notes.is_empty(), "{report:?}");
    let volume = number(&report.answer.as_ref().expect("an answer")["volume"]);
    assert!((volume - (12000.0 - 40.0 * rounded(3.0))).abs() < 1e-3);
    holds_a_volume_of(&mut model, 12000.0 - 40.0 * rounded(3.0));

    model.done("change_edge_blend", json!({"step": 4, "shape": "chamfer"}));
    holds_a_volume_of(&mut model, 12000.0 - 40.0 * 4.5);
    let step = step_of(&mut model, 4);
    assert_eq!(
        (&step["kind"], &step["size"], &step["edges"]),
        (&json!("chamfer"), &json!(3.0), &json!(1))
    );

    assert_eq!(steps_in_effect(&model), 6);
    model.done("undo", json!({"times": 2}));
    holds_a_volume_of(&mut model, 12000.0 - 40.0 * rounded(2.0));
}

#[test]
fn edges_are_named_on_the_part_before_the_step() {
    let mut model = a_rounded_block();
    let standing = model.standing();

    let body = before(&mut model, 4);

    assert_eq!(standing, model.standing(), "reading changed something");
    assert!(
        (number(&body["volume"]) - 12000.0).abs() < 1e-3,
        "that is not the block before it was rounded: {}",
        body["volume"]
    );
    assert_eq!(vector(&body["size"]).z, 10.0);
    let [near, far] = [0.0, 30.0].map(|y| long_top_edge(&body, y));

    model.done(
        "change_edge_blend",
        json!({"step": 4, "edges": [near, far]}),
    );
    holds_a_volume_of(&mut model, 12000.0 - 80.0 * rounded(2.0));

    let far = long_top_edge(&before(&mut model, 4), 30.0);
    model.done(
        "change_edge_blend",
        json!({"step": 4, "edges": [far], "size": 1.0}),
    );
    holds_a_volume_of(&mut model, 12000.0 - 40.0 * rounded(1.0));
    let read = model
        .done("describe_body", json!({}))
        .answer
        .expect("the body");
    edge_between(&read, [0.0, 0.0, 10.0], [40.0, 0.0, 10.0]);
}

#[test]
fn a_size_with_no_room_is_laid_smaller_and_says_so() {
    let mut model = a_rounded_block();

    let report = model.done(
        "change_edge_blend",
        json!({"step": 4, "shape": "chamfer", "size": 50.0}),
    );

    let notes = notes_of(&report);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert_eq!(notes[0]["note"], "blend_reduced", "{notes:?}");
    assert_eq!(notes[0]["step"], 4, "{notes:?}");
    assert_eq!(notes[0]["asked"], 50.0, "{notes:?}");
    assert!(
        (number(&notes[0]["taken"]) - 10.0).abs() < 1e-6,
        "{notes:?}"
    );
}

#[test]
fn a_step_that_is_no_blend_is_refused() {
    let mut model = a_rounded_block();

    let said = model.refused("change_edge_blend", json!({"step": 9, "size": 1.0}));
    assert!(said.contains("no step 9"), "{said}");
    let said = model.refused("describe_body", json!({"before_step": 9}));
    assert!(said.contains("no step 9"), "{said}");
    let of_another_kind = model.refused("change_edge_blend", json!({"step": 3, "size": 1.0}));
    model.done("undo", json!({}));
    let undone = model.refused("change_edge_blend", json!({"step": 4, "size": 1.0}));
    for (said, step) in [(of_another_kind, "step 3"), (undone, "step 4")] {
        for word in [step, "fillet", "chamfer", "in effect"] {
            assert!(said.contains(word), "{word}: {said}");
        }
    }
}

#[test]
fn a_change_with_no_value_or_a_bad_one_is_refused() {
    let mut model = a_rounded_block();
    let body = before(&mut model, 4);
    let [near, far] = [0.0, 30.0].map(|y| long_top_edge(&body, y));

    for (asked, words) in [
        (json!({"step": 4}), "size"),
        (json!({"step": 4, "size": 2.0}), "already"),
        (json!({"step": 4, "edges": [near]}), "already"),
        (json!({"step": 4, "edges": [near, near]}), "twice"),
        (json!({"step": 4, "edges": []}), "at least one"),
        (json!({"step": 4, "edges": ["edge 99"]}), "before_step"),
        (json!({"step": 4, "edges": ["edge 99"]}), "edge 99"),
        (json!({"step": 4, "size": 0.0}), "more than zero"),
    ] {
        let said = model.refused("change_edge_blend", asked.clone());
        assert!(said.contains(words), "{asked}: {said}");
    }

    model.done(
        "change_edge_blend",
        json!({"step": 4, "edges": [near, far]}),
    );
    let body = before(&mut model, 4);
    let [near, far] = [0.0, 30.0].map(|y| long_top_edge(&body, y));
    let said = model.refused(
        "change_edge_blend",
        json!({"step": 4, "edges": [far, near]}),
    );
    assert!(said.contains("already"), "in another order: {said}");
}

#[test]
fn edges_the_kernel_declines_leave_the_part_alone() {
    let mut model = a_rectangle();
    model.done(
        "draw_ellipse",
        json!({
            "sketch": 1,
            "center": at(100.0, 10.0),
            "first_end": at(120.0, 10.0),
            "reach": at(100.0, 20.0),
        }),
    );
    model.done(
        "extrude",
        json!({
            "sketch": 1, "areas": [at(20.0, 15.0), at(101.0, 11.0)],
            "distance": 10.0, "mode": "add",
        }),
    );
    let [edge, _] = the_long_top_edges(&mut model);
    model.done(
        "blend_edges",
        json!({"edges": [edge], "shape": "chamfer", "size": 1.0}),
    );
    let whole = 12000.0 + PI * 20.0 * 10.0 * 10.0 - 40.0 * 0.5;
    holds_a_volume_of(&mut model, whole);
    let body = before(&mut model, 5);
    let rim = edges(&body)
        .iter()
        .find(|edge| vector(&edge["from"]).x > 60.0)
        .map(name_of)
        .expect("the elliptic post has a rim");

    let said = model.refused("change_edge_blend", json!({"step": 5, "edges": [rim]}));

    assert!(said.contains("cannot be built"), "{said}");
    is_in_plain_words(&said);
    holds_a_volume_of(&mut model, whole);
}
