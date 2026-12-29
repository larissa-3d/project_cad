//! A size written as a formula over a variable follows the variable: a
//! dimension, a fillet radius and a pattern count are written as `"width / 2"`
//! or `"r"`, and when `set_variable` changes the variable the part is rebuilt
//! and the file holds the new geometry.
//!
//! The arguments are those of `set_dimension` (`value`), `fillet_corners`
//! (`radius`) and `circular_pattern` (`count`), each a number or a formula text
//! over the variables the part has, as `variables.rs` says. A size that was
//! written as a formula is read back as typed (`formula` of a dimension of
//! `describe_sketch`), and what uses the variable is read in `used_by` of
//! `describe_variables`. The geometry is checked in the file as another
//! session reads it again, never in the answer of the command that changed the
//! variable.
//!
//! - a dimension —
//!   `a_dimension_follows_its_variable`
//! - a fillet radius —
//!   `a_fillet_radius_follows_its_variable`
//! - the count of a pattern —
//!   `a_pattern_count_follows_its_variable`
//! - every use is read in `describe_variables` —
//!   `what_is_written_from_a_variable_is_read_in_its_uses`

mod a_model_at_work;

use a_model_at_work::copies::{a_short_line, how_many_lines};
use a_model_at_work::corners::{cuts_in_the_file, two_lines_at_a_corner};
use a_model_at_work::variables::{a_line_as_long_as_half_a_width, entry_of, reloaded};
use a_model_at_work::{Model, ends_of, is_near};
use larissa_sketch::CutShape;
use serde_json::json;

fn the_radius_of_the_only_cut(model: &Model) -> f64 {
    match cuts_in_the_file(model).as_slice() {
        [cut] => match cut.shape {
            CutShape::Fillet { radius } => radius,
            ref other => panic!("not a fillet: {other:?}"),
        },
        other => panic!("not one cut: {other:?}"),
    }
}

#[test]
fn a_dimension_follows_its_variable() {
    let mut model = a_line_as_long_as_half_a_width();

    model.done("set_variable", json!({"name": "width", "value": 80.0}));

    let mut later = reloaded(&model);
    let sketch = later.describe(1);
    let ends = ends_of(&sketch, "line 1");
    assert!(is_near(ends[0].distance(ends[1]), 40.0), "{ends:?}");
    let laid = a_model_at_work::entry(&sketch, "dimensions", "dimension 1");
    assert_eq!(laid["formula"], "width / 2", "{sketch}");
    assert!(is_near(laid["value"].as_f64().unwrap_or(0.0), 40.0));
}

#[test]
fn a_fillet_radius_follows_its_variable() {
    let mut model = two_lines_at_a_corner();
    model.done("set_variable", json!({"name": "r", "value": 5.0}));
    model.done(
        "fillet_corners",
        json!({"sketch": 1, "corners": ["point 2"], "radius": "r"}),
    );
    assert!(is_near(the_radius_of_the_only_cut(&model), 5.0));

    model.done("set_variable", json!({"name": "r", "value": 8.0}));

    let later = reloaded(&model);
    assert!(
        is_near(the_radius_of_the_only_cut(&later), 8.0),
        "{:?}",
        cuts_in_the_file(&later)
    );
}

#[test]
fn a_pattern_count_follows_its_variable() {
    let mut model = a_short_line();
    model.done("set_variable", json!({"name": "n", "value": 3.0}));
    model.done(
        "circular_pattern",
        json!({
            "sketch": 1,
            "elements": ["line 1"],
            "centre": "origin",
            "angle_between": 60.0,
            "count": "n",
        }),
    );
    assert_eq!(how_many_lines(&model.describe(1)), 3);

    model.done("set_variable", json!({"name": "n", "value": 5.0}));

    let mut later = reloaded(&model);
    let sketch = later.describe(1);
    assert_eq!(how_many_lines(&sketch), 5, "{sketch}");
}

#[test]
fn what_is_written_from_a_variable_is_read_in_its_uses() {
    let mut model = a_short_line();
    model.done("set_variable", json!({"name": "n", "value": 3.0}));
    let report = model.done(
        "circular_pattern",
        json!({
            "sketch": 1,
            "elements": ["line 1"],
            "centre": "origin",
            "angle_between": 60.0,
            "count": "n",
        }),
    );
    let step = report.answer.expect("the step is answered")["step"].clone();

    let uses = entry_of(&mut model, "n")["used_by"].clone();

    assert_eq!(uses, json!([format!("step {step}")]));
}
