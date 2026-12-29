//! A shape drawn says what it laid by itself, besides what it made: `held`, the
//! rules it is held by from the start, each with its `name`, `rule` and `of` as
//! `describe_sketch` gives them; and `joined`, the names of the points already
//! there its places fell on, which it stands on from now on. Either is left out
//! when there is nothing to say.
//!
//! - `a_line_from_the_origin_along_an_axis_says_it_is_joined_and_held`
//! - `a_rectangle_says_its_right_angles_and_a_circle_what_holds_its_rim`
//! - `only_what_that_shape_laid_is_said`
//! - `a_line_in_the_open_says_neither`

mod a_model_at_work;

use a_model_at_work::{Model, at, line};
use larissa_mcp::Report;
use serde_json::{Value, json};

fn told(report: &Report) -> Value {
    serde_json::to_value(report).expect("a report is written")
}

#[test]
fn a_line_from_the_origin_along_an_axis_says_it_is_joined_and_held() {
    let mut model = Model::with_a_sketch();

    let report = told(&model.done("draw_line", line((0.0, 0.0), (30.0, 0.0))));

    assert_eq!(
        report["held"],
        json!([{"name": "rule 1", "rule": "on_axis", "of": ["point 1", "x axis"]}]),
        "{report}"
    );
    assert_eq!(report["joined"], json!(["origin"]), "{report}");
}

#[test]
fn a_rectangle_says_its_right_angles_and_a_circle_what_holds_its_rim() {
    for (tool, arguments, rules) in [
        (
            "draw_rectangle",
            json!({"sketch": 1, "corner": at(5.0, 5.0), "opposite": at(30.0, 20.0)}),
            3,
        ),
        (
            "draw_circle",
            json!({"sketch": 1, "center": at(0.0, 0.0), "radius": 10}),
            2,
        ),
    ] {
        let mut model = Model::with_a_sketch();

        let report = told(&model.done(tool, arguments));

        let described = model.describe(1)["rules"].clone();
        assert_eq!(described.as_array().map(Vec::len), Some(rules));
        assert_eq!(report["held"], described, "{tool}: {report}");
    }
}

#[test]
fn only_what_that_shape_laid_is_said() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 0.0), (30.0, 0.0)));

    let report = told(&model.done("draw_line", line((30.0, 0.0), (0.0, 20.0))));

    assert_eq!(
        report["held"],
        json!([{"name": "rule 2", "rule": "on_axis", "of": ["point 2", "y axis"]}]),
        "{report}"
    );
    assert_eq!(report["joined"], json!(["point 1"]), "{report}");
}

#[test]
fn a_line_in_the_open_says_neither() {
    let mut model = Model::with_a_sketch();

    let mut report = told(&model.done("draw_line", line((3.0, 4.0), (30.0, 9.0))));

    let fields = report.as_object_mut().expect("an object");
    assert!(fields.remove("version").is_some(), "{fields:?}");
    assert_eq!(
        report,
        json!({"done": "in the file", "made": ["point 1", "point 2", "line 1"]}),
        "{report}"
    );
}
