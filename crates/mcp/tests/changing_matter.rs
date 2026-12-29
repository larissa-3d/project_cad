//! A model changes an extrusion or a revolution already made, as the panel
//! reopened on it does: the step keeps its place, what is left out stays as the
//! step stands now, and the change is one more step that one undo takes back.
//!
//! `change_extrusion {step, distance?, areas?, mode?}` and
//! `change_revolution {step, angle?, axis?, areas?, mode?}`, each value as
//! `extrude` and `revolve` take it, the areas and the axis being of the sketch
//! the step was raised from. Answers `{step, volume}`, the step changed and the
//! volume of the whole part.
//!
//! The words asserted of a refusal: a step that is not there, `no step 9`; one
//! of another kind or undone, its number, the kind wanted (`extrusion`,
//! `revolution`) and `in effect`; no value at all, `distance` or `angle`;
//! values the step already has, `already`; a size of nothing, `other than 0`; a
//! change that adds or removes nothing, judged against the part without the
//! step, `adds nothing`, `removes nothing`; one the kernel declines, `cannot be
//! built`, where the panel records it.
//!
//! - what is given changes, the rest stays —
//!   `a_distance_changes_and_the_rest_stays`,
//!   `areas_change_and_a_later_change_starts_from_there`,
//!   `a_pocket_becomes_a_boss`,
//!   `an_angle_and_an_axis_change_and_the_rest_stays`
//! - a formula stays one — `a_formula_left_alone_goes_on_following_its_variable`
//! - one change, one step, one undo —
//!   `a_change_is_one_step_that_one_undo_takes_back`
//! - what a change breaks further on is noted —
//!   `a_change_that_breaks_a_later_step_goes_through_and_says_so`
//! - refusals —
//!   `a_step_that_is_not_the_one_wanted_is_refused`,
//!   `a_change_that_changes_nothing_is_refused`,
//!   `a_change_that_does_nothing_to_the_part_is_refused`,
//!   `a_change_the_kernel_declines_leaves_the_part_alone`

mod a_model_at_work;

use std::f64::consts::PI;

use a_model_at_work::corners::steps_in_effect;
use a_model_at_work::matter::{
    a_block, a_block_with_a_pocket, a_rectangle, body, edges, holds_a_volume_of, is_in_plain_words,
    name_of, number, rectangle, step_answered, the_long_top_edges, vector,
};
use a_model_at_work::steps::step_of;
use a_model_at_work::{Model, at, is_near, notes_of};
use larissa_part::Operation;
use serde_json::{Value, json};

/// The rectangle of 40 by 30 raised by 10 by step 4, and beside it, in the same
/// sketch, one of 10 by 10 left flat.
fn one_raised_of_two() -> Model {
    let mut model = a_rectangle();
    rectangle(&mut model, 1, (60.0, 0.0), (70.0, 10.0));
    model.done(
        "extrude",
        json!({
            "sketch": 1, "areas": [at(20.0, 15.0)], "distance": 10.0, "mode": "add",
        }),
    );
    model
}

/// A rectangle from 10 to 20 along x and 0 to 10 along y turned a quarter turn
/// about the y axis by step 3.
fn a_quarter_ring() -> Model {
    let mut model = Model::with_a_sketch();
    rectangle(&mut model, 1, (10.0, 0.0), (20.0, 10.0));
    model.done(
        "revolve",
        json!({"sketch": 1, "axis": "y axis", "angle": 90.0, "mode": "add"}),
    );
    model
}

#[test]
fn a_distance_changes_and_the_rest_stays() {
    let mut model = a_block();

    let report = model.done("change_extrusion", json!({"step": 3, "distance": 25.0}));

    assert_eq!(step_answered(&report), 3, "{report:?}");
    let volume = number(&report.answer.as_ref().expect("an answer")["volume"]);
    assert!((volume - 30000.0).abs() < 1e-3, "{report:?}");
    assert!(
        report.made.is_empty() && report.notes.is_empty(),
        "{report:?}"
    );
    holds_a_volume_of(&mut model, 30000.0);
    let step = step_of(&mut model, 3);
    assert_eq!(step["distance"], 25.0, "{step}");
    assert_eq!(step["mode"], "add", "{step}");

    model.done("change_extrusion", json!({"step": 3, "distance": -5.0}));
    holds_a_volume_of(&mut model, 6000.0);
}

#[test]
fn areas_change_and_a_later_change_starts_from_there() {
    let mut model = one_raised_of_two();

    model.done(
        "change_extrusion",
        json!({"step": 4, "areas": [at(20.0, 15.0), at(65.0, 5.0)]}),
    );
    holds_a_volume_of(&mut model, 13000.0);

    model.done("change_extrusion", json!({"step": 4, "distance": 20.0}));
    holds_a_volume_of(&mut model, 26000.0);
}

#[test]
fn a_pocket_becomes_a_boss() {
    let mut model = a_block_with_a_pocket();

    model.done(
        "change_extrusion",
        json!({"step": 6, "distance": 4.0, "mode": "add"}),
    );

    holds_a_volume_of(&mut model, 12000.0 + PI * 25.0 * 4.0);
}

#[test]
fn an_angle_and_an_axis_change_and_the_rest_stays() {
    let mut model = a_quarter_ring();
    holds_a_volume_of(&mut model, PI * 300.0 * 10.0 / 4.0);

    let report = model.done("change_revolution", json!({"step": 3, "angle": 180.0}));
    assert_eq!(step_answered(&report), 3, "{report:?}");
    holds_a_volume_of(&mut model, PI * 300.0 * 10.0 / 2.0);

    model.done("change_revolution", json!({"step": 3, "axis": "x axis"}));
    holds_a_volume_of(&mut model, PI * 100.0 * 10.0 / 2.0);
    let step = step_of(&mut model, 3);
    assert_eq!(
        (&step["angle"], &step["axis"]),
        (&json!(180.0), &json!("x axis"))
    );
}

#[test]
fn a_formula_left_alone_goes_on_following_its_variable() {
    let mut model = a_rectangle();
    rectangle(&mut model, 1, (60.0, 0.0), (70.0, 10.0));
    model.done("set_variable", json!({"name": "depth", "value": 5.0}));
    model.done(
        "extrude",
        json!({
            "sketch": 1, "areas": [at(20.0, 15.0)], "distance": "depth * 2", "mode": "add",
        }),
    );

    model.done(
        "change_extrusion",
        json!({"step": 5, "areas": [at(65.0, 5.0)]}),
    );
    holds_a_volume_of(&mut model, 1000.0);
    model.done("set_variable", json!({"name": "depth", "value": 10.0}));
    holds_a_volume_of(&mut model, 2000.0);

    model.done("change_extrusion", json!({"step": 5, "distance": "depth"}));
    holds_a_volume_of(&mut model, 1000.0);
    assert_eq!(step_of(&mut model, 5)["formula"], "depth");
}

#[test]
fn a_change_is_one_step_that_one_undo_takes_back() {
    let mut model = a_block();

    model.done("change_extrusion", json!({"step": 3, "distance": 25.0}));

    assert_eq!(steps_in_effect(&model), 4);
    assert!(
        matches!(model.last_step(), Operation::EditMatter { .. }),
        "{:?}",
        model.last_step()
    );
    let change = step_of(&mut model, 4);
    assert_eq!(
        (&change["kind"], &change["changes_step"]),
        (&json!("matter_change"), &json!(3))
    );
    model.done("undo", json!({}));
    holds_a_volume_of(&mut model, 12000.0);
}

#[test]
fn a_change_that_breaks_a_later_step_goes_through_and_says_so() {
    let mut model = one_raised_of_two();
    let [edge, _] = the_long_top_edges(&mut model);
    model.done(
        "blend_edges",
        json!({"edges": [edge], "shape": "fillet", "size": 4.0}),
    );

    let thinner = model.done("change_extrusion", json!({"step": 4, "distance": 3.0}));
    let notes = notes_of(&thinner);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert_eq!(
        (&notes[0]["note"], &notes[0]["step"]),
        (&json!("blend_reduced"), &json!(5)),
        "{notes:?}"
    );

    let mut model = a_block_with_a_pocket();
    let read = body(&mut model);
    let round_the_floor = edges(&read)
        .iter()
        .find(|edge| edge["from"] == edge["to"] && is_near(vector(&edge["from"]).z, 6.0))
        .map(name_of)
        .expect("the pocket has a floor");
    model.done(
        "blend_edges",
        json!({"edges": [round_the_floor], "shape": "fillet", "size": 1.0}),
    );

    let through = model.done("change_extrusion", json!({"step": 6, "distance": -15.0}));
    let notes = notes_of(&through);
    assert!(
        notes.contains(&json!({"note": "step_not_built", "step": 7})),
        "{notes:?}"
    );
    holds_a_volume_of(&mut model, 12000.0 - PI * 25.0 * 10.0);
}

#[test]
fn a_step_that_is_not_the_one_wanted_is_refused() {
    let mut block = a_block();
    let mut ring = a_quarter_ring();
    let distance = |step: u32| json!({"step": step, "distance": 5.0});
    let angle = |step: u32| json!({"step": step, "angle": 45.0});
    let said = |model: &mut Model, name: &str, asked: Value, words: &[&str]| {
        let said = model.refused(name, asked);
        for word in words {
            assert!(said.contains(word), "{name}, {word}: {said}");
        }
    };

    said(&mut block, "change_extrusion", distance(9), &["no step 9"]);
    said(&mut block, "change_extrusion", distance(0), &["no step 0"]);
    said(
        &mut block,
        "change_extrusion",
        distance(2),
        &["step 2", "extrusion", "in effect"],
    );
    said(
        &mut block,
        "change_revolution",
        angle(3),
        &["step 3", "revolution", "in effect"],
    );
    said(
        &mut ring,
        "change_extrusion",
        distance(3),
        &["step 3", "extrusion", "in effect"],
    );
    block.done("undo", json!({}));
    said(
        &mut block,
        "change_extrusion",
        distance(3),
        &["step 3", "extrusion", "in effect"],
    );
}

#[test]
fn a_change_that_changes_nothing_is_refused() {
    let mut block = a_block();
    for (asked, words) in [
        (json!({"step": 3}), "distance"),
        (json!({"step": 3, "distance": 10.0}), "already"),
        (json!({"step": 3, "areas": [at(5.0, 5.0)]}), "already"),
        (json!({"step": 3, "mode": "add"}), "already"),
        (json!({"step": 3, "distance": 0.0}), "other than 0"),
    ] {
        let said = block.refused("change_extrusion", asked.clone());
        assert!(said.contains(words), "{asked}: {said}");
    }

    let mut ring = a_quarter_ring();
    for (asked, words) in [
        (json!({"step": 3}), "angle"),
        (json!({"step": 3, "axis": "y axis"}), "already"),
        (json!({"step": 3, "angle": 0.0}), "other than 0"),
        (json!({"step": 3, "angle": 400.0}), "360"),
    ] {
        let said = ring.refused("change_revolution", asked.clone());
        assert!(said.contains(words), "{asked}: {said}");
    }
}

#[test]
fn a_change_that_does_nothing_to_the_part_is_refused() {
    let mut pocket = a_block_with_a_pocket();

    let said = pocket.refused("change_extrusion", json!({"step": 6, "mode": "add"}));
    assert!(said.contains("adds nothing"), "{said}");
    let said = pocket.refused("change_extrusion", json!({"step": 6, "distance": 4.0}));
    assert!(said.contains("removes nothing"), "{said}");
}

#[test]
fn a_change_the_kernel_declines_leaves_the_part_alone() {
    let mut model = Model::with_a_sketch();
    rectangle(&mut model, 1, (10.0, 0.0), (20.0, 10.0));
    model.done(
        "draw_ellipse",
        json!({
            "sketch": 1,
            "center": at(60.0, 10.0),
            "first_end": at(80.0, 10.0),
            "reach": at(60.0, 20.0),
        }),
    );
    model.done(
        "revolve",
        json!({
            "sketch": 1, "areas": [at(15.0, 5.0)], "axis": "y axis",
            "angle": 90.0, "mode": "add",
        }),
    );

    let said = model.refused(
        "change_revolution",
        json!({"step": 4, "areas": [at(60.0, 11.0)]}),
    );

    assert!(said.contains("cannot be built"), "{said}");
    is_in_plain_words(&said);
    holds_a_volume_of(&mut model, PI * 300.0 * 10.0 / 4.0);
}
