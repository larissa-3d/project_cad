//! A model splits where curves cross, as a click of the application's Diviser
//! does: a point is dropped at the crossing and each curve that goes through it
//! is cut in two there.
//!
//! Arguments of `split`: `sketch`; `at`, `{"x":..,"y":..}` in millimetres, a
//! place within a hundredth of a millimetre of a crossing of two or more
//! curves of the sketch. The report makes the point laid, `made: ["point 5"]`,
//! the name it has afterwards in the sketch.
//!
//! Refused, by what is wrong and leaving everything alone: a place where
//! nothing crosses, curves that only look alike (parallel lines), a crossing
//! at a point the curves already end on.
//!
//! - a crossing splits both lines, the point is named, the file after reload —
//!   `two_lines_that_cross_are_split_at_the_crossing`
//! - one command is one step and one undo —
//!   `a_split_is_one_step_and_one_undo`
//! - refusals —
//!   `a_place_where_nothing_crosses_is_refused`,
//!   `lines_that_do_not_cross_are_not_split`

mod a_model_at_work;

use a_model_at_work::corners::steps_in_effect;
use a_model_at_work::{Model, at, line, place_of};
use larissa_part::Operation;
use serde_json::json;

fn two_lines_across_each_other() -> Model {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 0.0), (60.0, 0.0)));
    model.done("draw_line", line((30.0, -20.0), (30.0, 20.0)));
    model
}

#[test]
fn two_lines_that_cross_are_split_at_the_crossing() {
    let mut model = two_lines_across_each_other();

    let report = model.done("split", json!({"sketch": 1, "at": at(30.0, 0.0)}));

    assert_eq!(report.made.len(), 1, "{report:?}");
    let sketch = model.describe(1);
    let point = &report.made[0];
    assert!(point.starts_with("point "), "{point}");
    let place = place_of(&sketch, point);
    assert!(
        (place.x - 30.0).abs() < 1e-6 && place.y.abs() < 1e-6,
        "{place}"
    );
    assert_eq!(
        sketch["lines"].as_array().expect("a list").len(),
        4,
        "each line is cut in two: {sketch}"
    );
    assert!(matches!(
        model.last_step(),
        Operation::Split { sketch: 0, .. }
    ));
}

#[test]
fn a_split_is_one_step_and_one_undo() {
    let mut model = two_lines_across_each_other();
    let before = steps_in_effect(&model);
    let drawn = model.describe(1);

    model.done("split", json!({"sketch": 1, "at": at(30.0, 0.0)}));
    assert_eq!(steps_in_effect(&model), before + 1);

    model.done("undo", json!({}));

    assert_eq!(steps_in_effect(&model), before);
    assert_eq!(model.describe(1), drawn);
}

#[test]
fn a_place_where_nothing_crosses_is_refused() {
    let mut model = two_lines_across_each_other();

    model.refused("split", json!({"sketch": 1, "at": at(10.0, 0.0)}));
    model.refused("split", json!({"sketch": 1, "at": at(30.0, 90.0)}));
}

#[test]
fn lines_that_do_not_cross_are_not_split() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 0.0), (60.0, 0.0)));
    model.done("draw_line", line((0.0, 20.0), (60.0, 20.0)));

    model.refused("split", json!({"sketch": 1, "at": at(30.0, 10.0)}));
}
