//! What a model gives past any part's size is refused, rather than saved as an
//! infinity the file cannot be read back with.
//!
//! The ceiling is 1 000 000 mm, a kilometre, either way: of a coordinate, a
//! radius, a dimension, a distance raised, a step between copies, a move, the
//! place of a section, and the value of a variable a length is written from.
//! At the ceiling it is taken. The sentence says `1000000` and `millimetres`. A
//! count is not a length: see `a_pattern_that_lays_too_much.rs`.
//!
//! - as found in review — `a_radius_that_overflows_is_refused`,
//!   `a_circle_through_places_that_overflow_is_refused`,
//!   `a_place_that_overflows_once_scaled_is_refused`
//! - whatever takes a length — `every_length_past_the_ceiling_is_refused`,
//!   `a_variable_a_length_is_written_from_stays_under_the_ceiling`
//! - at the ceiling — `a_length_at_the_ceiling_is_taken`
//!
//! What gets through all the same is stopped where the part is saved, held by
//! `crates/mcp/src/on_disk/tests.rs`.

mod a_model_at_work;

use a_model_at_work::matter::a_rectangle;
use a_model_at_work::{Model, at, line};
use serde_json::{Value, json};

const CEILING: f64 = 1_000_000.0;
const JUST_PAST: f64 = 1_000_001.0;

fn refused_as_too_far(model: &mut Model, tool: &str, arguments: Value) {
    let said = model.refused(tool, arguments.clone());
    assert!(
        said.contains("1000000") && said.contains("millimetres"),
        "{tool} {arguments} is not refused for its size: {said}"
    );
}

#[test]
fn a_radius_that_overflows_is_refused() {
    let mut model = Model::with_a_sketch();
    refused_as_too_far(
        &mut model,
        "draw_circle",
        json!({"sketch": 1, "center": at(5.0, 5.0), "radius": 1e308}),
    );
}

#[test]
fn a_circle_through_places_that_overflow_is_refused() {
    let mut model = Model::with_a_sketch();
    refused_as_too_far(
        &mut model,
        "draw_circle_through",
        json!({"sketch": 1, "points": [at(0.0, 0.0), at(1e200, 0.0)]}),
    );
}

#[test]
fn a_place_that_overflows_once_scaled_is_refused() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 5.0), (100.0, 5.0)));
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 10}),
    );
    assert!(model.in_the_file().scale() < 1.0);

    refused_as_too_far(
        &mut model,
        "draw_point",
        json!({"sketch": 1, "at": at(1.7e308, 3.0)}),
    );
}

#[test]
fn every_length_past_the_ceiling_is_refused() {
    for (tool, arguments) in [
        ("draw_point", json!({"sketch": 1, "at": at(JUST_PAST, 3.0)})),
        (
            "draw_point",
            json!({"sketch": 1, "at": at(3.0, -JUST_PAST)}),
        ),
        ("draw_line", line((3.0, 3.0), (3.0, JUST_PAST))),
        (
            "draw_circle",
            json!({"sketch": 1, "center": at(5.0, 5.0), "radius": JUST_PAST}),
        ),
        (
            "set_dimension",
            json!({"sketch": 1, "of": ["line 1"], "value": JUST_PAST}),
        ),
        (
            "set_dimension",
            json!({"sketch": 1, "of": ["line 1"], "value": "2000000 + 2"}),
        ),
        (
            "move_elements",
            json!({"sketch": 1, "elements": ["line 1"], "by": at(0.0, JUST_PAST)}),
        ),
        (
            "rectangular_pattern",
            json!({
                "sketch": 1, "elements": ["line 1"], "direction": "x axis",
                "along": {"count": 2, "step": JUST_PAST},
            }),
        ),
        (
            "extrude",
            json!({"sketch": 1, "distance": -JUST_PAST, "mode": "add"}),
        ),
        (
            "save_section",
            json!({"plane": "xy", "distance": JUST_PAST}),
        ),
    ] {
        refused_as_too_far(&mut a_rectangle(), tool, arguments);
    }
}

#[test]
fn a_variable_a_length_is_written_from_stays_under_the_ceiling() {
    let mut model = a_rectangle();
    model.done("set_variable", json!({"name": "depth", "value": 10}));
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": "depth", "mode": "add"}),
    );
    refused_as_too_far(
        &mut model,
        "set_variable",
        json!({"name": "depth", "value": JUST_PAST}),
    );
}

#[test]
fn a_length_at_the_ceiling_is_taken() {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_point",
        json!({"sketch": 1, "at": at(CEILING, -CEILING)}),
    );
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(5.0, 5.0), "radius": CEILING}),
    );

    let circles = model.describe(1)["circles"].clone();
    assert_eq!(circles[0]["radius"], CEILING, "{circles}");
}
