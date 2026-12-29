//! A model raises matter from the areas of a sketch, or takes it away, as the
//! Extrusion panel does.
//!
//! Arguments of `extrude`: `sketch`, its number; `areas`, a list of places
//! `{x, y}` in millimetres in the sketch's axes, one inside each area meant, as
//! `describe_sketch` gives them in `areas[].inside`, left out when the sketch
//! has exactly one; `distance`, millimetres or a formula text, along the
//! sketch's normal, negative the other way; `mode`, `add` or `cut`. It is one
//! step, answers `{step, volume}` (the step, and the volume of the whole part
//! in mm3) and notes `scale_defined` when the part had no scale.
//!
//! What is refused is in `extruding_refused.rs`.
//!
//! - an area raised, either way along the normal; the file after reload —
//!   `an_area_is_raised_by_its_distance`,
//!   `a_negative_distance_raises_the_other_way`
//! - areas named by a place inside, one or several, or left out —
//!   `an_area_is_named_by_the_place_describe_sketch_gives`,
//!   `several_areas_are_raised_in_one_step`
//! - matter taken away —
//!   `a_cut_takes_matter_out_of_the_part`
//! - sizes: the scale it fixes, millimetres in a part drawn to a scale, a
//!   formula followed —
//!   `raising_first_fixes_the_scale_and_says_so`,
//!   `a_distance_is_in_millimetres_in_a_part_drawn_to_another_scale`,
//!   `a_distance_written_from_a_variable_follows_it`
//! - one command is one step and one undo —
//!   `an_extrusion_is_one_step_and_one_undo`

mod a_model_at_work;

use std::f64::consts::PI;

use a_model_at_work::corners::steps_in_effect;
use a_model_at_work::matter::{
    a_block, a_block_with_a_pocket, a_rectangle, body, circle, holds_a_volume_of, number,
    step_answered, vector,
};
use a_model_at_work::{Model, at, is_near, notes_of};
use glam::DVec3;
use larissa_part::{ExtrusionMode, Operation};
use serde_json::{Value, json};

/// The rectangle with a circle of radius 5 in its middle: two areas, one round
/// the other.
fn a_rectangle_round_a_circle() -> Model {
    let mut model = a_rectangle();
    circle(&mut model, 1, (20.0, 15.0), 5.0);
    model
}

/// The place describe_sketch gives inside the area of that size.
fn inside_the_area_of(model: &mut Model, size: f64) -> Value {
    let sketch = model.describe(1);
    sketch["areas"]
        .as_array()
        .expect("a list of areas")
        .iter()
        .find(|area| (number(&area["area"]) - size).abs() < 1e-3)
        .unwrap_or_else(|| panic!("no area of {size} in {sketch}"))["inside"]
        .clone()
}

#[test]
fn an_area_is_raised_by_its_distance() {
    let mut model = a_rectangle();

    let report = model.done(
        "extrude",
        json!({"sketch": 1, "areas": [at(20.0, 15.0)], "distance": 10.0, "mode": "add"}),
    );

    assert_eq!(step_answered(&report), 3, "{report:?}");
    let answer = report.answer.expect("it answers");
    assert!(is_near(number(&answer["volume"]), 12000.0), "{answer}");
    holds_a_volume_of(&mut model, 40.0 * 30.0 * 10.0);
    assert!(
        matches!(
            model.last_step(),
            Operation::Extrude { sketch: 0, areas, mode: ExtrusionMode::Add, .. } if areas.len() == 1
        ),
        "{:?}",
        model.last_step()
    );
    let body = body(&mut model);
    assert!(vector(&body["from"]).distance(DVec3::ZERO) < 1e-6, "{body}");
    let far = DVec3::new(40.0, 30.0, 10.0);
    assert!(vector(&body["to"]).distance(far) < 1e-6, "{body}");
}

#[test]
fn a_negative_distance_raises_the_other_way() {
    let mut model = a_rectangle();

    model.done(
        "extrude",
        json!({"sketch": 1, "distance": -10.0, "mode": "add"}),
    );

    holds_a_volume_of(&mut model, 12000.0);
    let body = body(&mut model);
    assert!(is_near(vector(&body["from"]).z, -10.0), "{body}");
    assert!(is_near(vector(&body["to"]).z, 0.0), "{body}");
}

#[test]
fn an_area_is_named_by_the_place_describe_sketch_gives() {
    let round = PI * 25.0;
    for (size, volume) in [
        (1200.0 - round, (1200.0 - round) * 10.0),
        (round, round * 10.0),
    ] {
        let mut model = a_rectangle_round_a_circle();
        let inside = inside_the_area_of(&mut model, size);

        model.done(
            "extrude",
            json!({"sketch": 1, "areas": [inside], "distance": 10.0, "mode": "add"}),
        );

        holds_a_volume_of(&mut model, volume);
    }
}

#[test]
fn several_areas_are_raised_in_one_step() {
    let mut model = Model::with_a_sketch();
    circle(&mut model, 1, (10.0, 10.0), 5.0);
    circle(&mut model, 1, (40.0, 10.0), 3.0);

    let report = model.done(
        "extrude",
        json!({
            "sketch": 1,
            "areas": [at(10.0, 10.0), at(40.0, 10.0)],
            "distance": 2.0,
            "mode": "add",
        }),
    );

    assert_eq!(step_answered(&report), 4, "{report:?}");
    holds_a_volume_of(&mut model, PI * (25.0 + 9.0) * 2.0);
}

#[test]
fn a_cut_takes_matter_out_of_the_part() {
    let mut model = a_block_with_a_pocket();

    holds_a_volume_of(&mut model, 12000.0 - PI * 25.0 * 4.0);
    assert!(
        matches!(
            model.last_step(),
            Operation::Extrude {
                sketch: 1,
                mode: ExtrusionMode::Cut,
                ..
            }
        ),
        "{:?}",
        model.last_step()
    );
}

#[test]
fn raising_first_fixes_the_scale_and_says_so() {
    let mut model = a_rectangle();
    assert!(!model.in_the_file().has_scale(), "the drawing has a scale");

    let first = model.done(
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
    );
    let second = model.done(
        "extrude",
        json!({"sketch": 1, "distance": 12.0, "mode": "add"}),
    );

    assert_eq!(
        notes_of(&first),
        [json!({"note": "scale_defined", "millimeters_per_unit": 1.0})]
    );
    assert!(second.notes.is_empty(), "{:?}", second.notes);
    assert!(model.in_the_file().has_scale());
}

#[test]
fn a_distance_is_in_millimetres_in_a_part_drawn_to_another_scale() {
    let mut model = a_rectangle();
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 80.0}),
    );

    model.done(
        "extrude",
        json!({"sketch": 1, "areas": [at(70.0, 50.0)], "distance": 10.0, "mode": "add"}),
    );

    holds_a_volume_of(&mut model, 80.0 * 60.0 * 10.0);
    let body = body(&mut model);
    let far = DVec3::new(80.0, 60.0, 10.0);
    assert!(vector(&body["to"]).distance(far) < 1e-6, "{body}");
}

#[test]
fn a_distance_written_from_a_variable_follows_it() {
    let mut model = a_rectangle();
    model.done("set_variable", json!({"name": "depth", "value": 5.0}));
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": "depth * 2", "mode": "add"}),
    );
    holds_a_volume_of(&mut model, 12000.0);

    model.done("set_variable", json!({"name": "depth", "value": 8.0}));

    holds_a_volume_of(&mut model, 40.0 * 30.0 * 16.0);
}

#[test]
fn an_extrusion_is_one_step_and_one_undo() {
    let mut model = a_block();
    assert_eq!(steps_in_effect(&model), 3);

    model.done("undo", json!({}));
    holds_a_volume_of(&mut model, 0.0);
    model.done("redo", json!({}));

    holds_a_volume_of(&mut model, 12000.0);
}
