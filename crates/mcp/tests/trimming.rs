//! A model trims what a click of the application's Ajuster takes out: the
//! stretch of a line, an arc, a circle or an ellipse that the place falls in,
//! between the points sitting on either side of it.
//!
//! Arguments of `trim`: `sketch`; `of`, one name (`"line 1"`, `"arc 1"`,
//! `"circle 1"`, `"ellipse 1"`); `at`, `{"x":..,"y":..}` in millimetres, a
//! place on that curve, as a click would be: the stretch it falls in goes. A
//! curve with no point on it goes whole. The report makes nothing and answers
//! `{trimmed: "line 1"}`.
//!
//! Refused, by name and leaving everything alone: a name that is not a
//! trimmable curve (a point, a dimension, a name that is not there), a place
//! that is not within reach of the curve named, and a trim that would take
//! nothing, such as the same place again once the stretch is gone.
//!
//! - a stretch goes, the rest stays, the file after reload —
//!   `a_stretch_between_points_goes_and_the_rest_stays`
//! - a whole round goes —
//!   `a_circle_with_nothing_on_it_goes_whole`
//! - one command is one step and one undo —
//!   `a_trim_is_one_step_and_one_undo`
//! - refusals —
//!   `what_cannot_be_trimmed_is_refused_by_name`,
//!   `a_place_out_of_reach_of_the_curve_is_refused`,
//!   `trimming_the_same_place_again_is_refused`

mod a_model_at_work;

use a_model_at_work::corners::steps_in_effect;
use a_model_at_work::{Model, at, line};
use larissa_part::Operation;
use serde_json::{Value, json};

/// A line from (0, 0) to (90, 0) with a point on it at 30: two stretches.
fn a_line_with_a_point_on_it() -> Model {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 0.0), (90.0, 0.0)));
    model.done("draw_point", json!({"sketch": 1, "at": at(30.0, 0.0)}));
    model
}

/// Whether some line of the description covers that place of the x axis.
fn a_line_covers(sketch: &Value, x: f64) -> bool {
    sketch["lines"]
        .as_array()
        .expect("a list of lines")
        .iter()
        .any(|entry| {
            let name = entry["name"].as_str().expect("a name");
            let [from, to] = a_model_at_work::ends_of(sketch, name);
            from.y.abs() < 1e-6
                && to.y.abs() < 1e-6
                && from.x.min(to.x) <= x
                && x <= from.x.max(to.x)
        })
}

#[test]
fn a_stretch_between_points_goes_and_the_rest_stays() {
    let mut model = a_line_with_a_point_on_it();

    let report = model.done(
        "trim",
        json!({"sketch": 1, "of": "line 1", "at": at(60.0, 0.0)}),
    );

    assert!(report.made.is_empty());
    assert_eq!(report.answer, Some(json!({"trimmed": "line 1"})));
    let sketch = model.describe(1);
    assert!(
        !a_line_covers(&sketch, 60.0),
        "the stretch is still drawn: {sketch}"
    );
    assert!(a_line_covers(&sketch, 15.0), "the rest went too: {sketch}");
    assert!(matches!(
        model.last_step(),
        Operation::Trim { sketch: 0, .. }
    ));
}

#[test]
fn a_circle_with_nothing_on_it_goes_whole() {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(40.0, 0.0), "radius": 10.0}),
    );

    model.done(
        "trim",
        json!({"sketch": 1, "of": "circle 1", "at": at(50.0, 0.0)}),
    );

    assert!(
        model.describe(1)["circles"]
            .as_array()
            .expect("a list")
            .is_empty()
    );
    assert!(matches!(
        model.last_step(),
        Operation::TrimCircle { between: None, .. }
    ));
}

#[test]
fn a_trim_is_one_step_and_one_undo() {
    let mut model = a_line_with_a_point_on_it();
    let before = steps_in_effect(&model);
    let drawn = model.describe(1);

    model.done(
        "trim",
        json!({"sketch": 1, "of": "line 1", "at": at(60.0, 0.0)}),
    );
    assert_eq!(steps_in_effect(&model), before + 1);
    assert_eq!(model.steps_in_the_file().len(), before + 1);

    model.done("undo", json!({}));

    assert_eq!(steps_in_effect(&model), before);
    assert_eq!(model.describe(1), drawn);
}

#[test]
fn what_cannot_be_trimmed_is_refused_by_name() {
    let mut model = a_line_with_a_point_on_it();

    for named in ["point 1", "dimension 1", "line 4", "x axis"] {
        let said = model.refused(
            "trim",
            json!({"sketch": 1, "of": named, "at": at(60.0, 0.0)}),
        );
        assert!(
            said.contains(named),
            "the sentence does not name {named}: {said}"
        );
    }
}

#[test]
fn a_place_out_of_reach_of_the_curve_is_refused() {
    let mut model = a_line_with_a_point_on_it();

    let said = model.refused(
        "trim",
        json!({"sketch": 1, "of": "line 1", "at": at(60.0, 40.0)}),
    );

    assert!(said.contains("line 1"), "{said}");
}

#[test]
fn trimming_the_same_place_again_is_refused() {
    let mut model = a_line_with_a_point_on_it();
    model.done(
        "trim",
        json!({"sketch": 1, "of": "line 1", "at": at(60.0, 0.0)}),
    );

    model.refused(
        "trim",
        json!({"sketch": 1, "of": "line 1", "at": at(60.0, 0.0)}),
    );
}
