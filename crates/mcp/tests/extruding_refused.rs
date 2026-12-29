//! What a model is refused when it raises or cuts matter. A refusal leaves the
//! history, what can be redone and the file as they were, where a hand's leaves
//! the step in the history.
//!
//! The words asserted, for `extrude`, and for `revolve` where it takes the same:
//! - no area at the place given, or none in the sketch: `no closed area`, and
//!   `describe_sketch`, which gives a place inside each;
//! - `areas` left out where the sketch has several: how many, as
//!   `2 closed areas`, and `describe_sketch`;
//! - two places in one area: `same area`;
//! - a distance of nothing: `distance` and `other than 0`;
//! - a cut that takes nothing: `removes nothing`, and that a `negative`
//!   distance goes the other way; an addition that adds nothing: `adds nothing`;
//! - a variable the part lacks: `set_variable`.
//!
//! - the areas —
//!   `a_place_in_no_area_is_refused`,
//!   `leaving_the_areas_out_needs_exactly_one`,
//!   `an_area_named_twice_is_refused`
//! - the distance —
//!   `a_distance_of_nothing_is_refused`,
//!   `a_distance_that_does_not_read_is_refused`
//! - a step that would change nothing —
//!   `a_cut_that_removes_nothing_is_refused`,
//!   `an_addition_that_adds_nothing_is_refused`

mod a_model_at_work;

use a_model_at_work::matter::{
    a_block, a_block_with_a_sketch_on_top, a_rectangle, circle, holds_a_volume_of,
};
use a_model_at_work::{Model, at};
use serde_json::json;

#[test]
fn a_place_in_no_area_is_refused() {
    let mut model = a_rectangle();

    let said = model.refused(
        "extrude",
        json!({
            "sketch": 1,
            "areas": [at(20.0, 15.0), at(90.0, 15.0)],
            "distance": 10.0,
            "mode": "add",
        }),
    );

    assert!(
        said.contains("no closed area") && said.contains("90") && said.contains("describe_sketch"),
        "{said}"
    );
}

#[test]
fn leaving_the_areas_out_needs_exactly_one() {
    let mut several = a_rectangle();
    circle(&mut several, 1, (20.0, 15.0), 5.0);
    let asked = json!({"sketch": 1, "distance": 10.0, "mode": "add"});

    let said = several.refused("extrude", asked.clone());
    assert!(
        said.contains("2 closed areas") && said.contains("describe_sketch"),
        "{said}"
    );

    let said = Model::with_a_sketch().refused("extrude", asked);
    assert!(said.contains("no closed area"), "{said}");
}

#[test]
fn an_area_named_twice_is_refused() {
    let mut model = a_rectangle();

    let said = model.refused(
        "extrude",
        json!({
            "sketch": 1,
            "areas": [at(20.0, 15.0), at(25.0, 15.0)],
            "distance": 10.0,
            "mode": "add",
        }),
    );

    assert!(said.contains("same area"), "{said}");
}

#[test]
fn a_distance_of_nothing_is_refused() {
    let mut model = a_rectangle();
    model.done("set_variable", json!({"name": "depth", "value": 0.0}));

    for distance in [json!(0.0), json!(1e-7), json!("depth")] {
        let said = model.refused(
            "extrude",
            json!({"sketch": 1, "distance": distance, "mode": "add"}),
        );
        assert!(
            said.contains("distance") && said.contains("other than 0"),
            "{distance}: {said}"
        );
    }
}

#[test]
fn a_distance_that_does_not_read_is_refused() {
    let mut model = a_rectangle();

    let said = model.refused(
        "extrude",
        json!({"sketch": 1, "distance": "depth", "mode": "add"}),
    );

    assert!(
        said.contains("depth") && said.contains("set_variable"),
        "{said}"
    );
}

#[test]
fn a_cut_that_removes_nothing_is_refused() {
    let mut above = a_block_with_a_sketch_on_top();
    circle(&mut above, 2, (20.0, 15.0), 5.0);
    let said = above.refused(
        "extrude",
        json!({"sketch": 2, "distance": 4.0, "mode": "cut"}),
    );
    assert!(
        said.contains("removes nothing") && said.contains("negative"),
        "{said}"
    );
    holds_a_volume_of(&mut above, 12000.0);

    let said = a_rectangle().refused(
        "extrude",
        json!({"sketch": 1, "distance": 4.0, "mode": "cut"}),
    );
    assert!(said.contains("removes nothing"), "{said}");
}

#[test]
fn an_addition_that_adds_nothing_is_refused() {
    let mut model = a_block();

    let said = model.refused(
        "extrude",
        json!({"sketch": 1, "distance": 5.0, "mode": "add"}),
    );

    assert!(said.contains("adds nothing"), "{said}");
    holds_a_volume_of(&mut model, 12000.0);
}
