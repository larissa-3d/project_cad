//! A model measures a drawing as « Mesurer » does in a sketch, and changes
//! nothing: `measure {sketch, of}`, `of` the names of what is clicked, or
//! `measure {sketch, inside}`, a place in a closed area, as `describe_sketch`
//! gives them in `areas`.
//!
//! Answers, in millimetres and degrees: a line, or a corner chamfer, `length`;
//! two points, a point and a line, or two lines running the same way,
//! `distance`, square to the line; each of those with `along`, how far it
//! reaches along the sketch's `x` and `y`; a circle, an arc or a corner fillet,
//! `radius` and `diameter`; two lines that do not run the same way, a line and
//! an axis, or an arc and one of its ends for its sweep, `angle`; a closed area,
//! `area` and `perimeter`, the way round its outside, holes left out as by hand.
//!
//! What the hand reads nothing of is refused: a point on the line it is given
//! with (`on the line`), an ellipse or an axis alone (its name), a point alone
//! (`two`); names of a sketch with no `sketch` given (`sketch`); no closed area
//! there (`no closed area`); both or neither of `of` and `inside` (the two
//! words).
//!
//! - lengths and distances — `lines_and_points_have_lengths_and_distances`
//! - circles, arcs, corner cuts — `round_things_have_a_radius_and_a_diameter`
//! - angles — `lines_axes_and_arcs_have_angles`
//! - areas — `a_closed_area_has_its_area_and_its_perimeter`
//! - millimetres whatever the scale — `a_measure_of_a_drawing_is_in_millimetres`
//! - refusals — `what_reads_nothing_is_refused`

mod a_model_at_work;

use std::f64::consts::PI;

use a_model_at_work::a_drawing::point_at;
use a_model_at_work::matter::{a_rectangle, circle};
use a_model_at_work::{Model, at, is_near, line};
use serde_json::{Value, json};

fn measured(model: &mut Model, asked: Value) -> Value {
    let before = model.standing();
    let report = model.done("measure", asked);
    assert_eq!(before, model.standing(), "measuring changed something");
    assert!(report.made.is_empty() && report.notes.is_empty());
    report.answer.expect("a measure")
}

fn of(model: &mut Model, names: Value) -> Value {
    measured(model, json!({"sketch": 1, "of": names}))
}

fn reads(answer: &Value, field: &str, wanted: f64) {
    assert!(
        answer[field]
            .as_f64()
            .is_some_and(|read| is_near(read, wanted)),
        "{field} is not {wanted} in {answer}"
    );
}

/// "line 1" level from (0, 100), 30 long, and "line 2" from the same corner to
/// (30, 140), 50 long; "line 3" level under them, from (0, 80), 60 long.
fn three_lines() -> Model {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 100.0), (30.0, 100.0)));
    model.done("draw_line", line((0.0, 100.0), (30.0, 140.0)));
    model.done("draw_line", line((0.0, 80.0), (60.0, 80.0)));
    model
}

#[test]
fn lines_and_points_have_lengths_and_distances() {
    let mut model = three_lines();
    let sketch = model.describe(1);
    let top = point_at(&sketch, 30.0, 140.0);

    let slanted = of(&mut model, json!(["line 2"]));
    reads(&slanted, "length", 50.0);
    reads(&slanted["along"], "x", 30.0);
    reads(&slanted["along"], "y", 40.0);

    let points = of(&mut model, json!([top, "origin"]));
    reads(&points, "distance", (900.0_f64 + 19600.0).sqrt());
    reads(&points["along"], "x", 30.0);
    reads(&points["along"], "y", 140.0);

    for names in [json!([top, "line 3"]), json!(["line 3", top])] {
        reads(&of(&mut model, names), "distance", 60.0);
    }
    for names in [json!(["line 1", "line 3"]), json!(["line 3", "line 1"])] {
        reads(&of(&mut model, names), "distance", 20.0);
    }
}

#[test]
fn round_things_have_a_radius_and_a_diameter() {
    let mut model = three_lines();
    circle(&mut model, 1, (200.0, 0.0), 12.0);
    model.done(
        "draw_arc",
        json!({
            "sketch": 1, "center": at(300.0, 0.0), "start": at(308.0, 0.0),
            "end": at(300.0, 8.0),
        }),
    );
    for (name, radius) in [("circle 1", 12.0), ("arc 1", 8.0)] {
        let round = of(&mut model, json!([name]));
        reads(&round, "radius", radius);
        reads(&round, "diameter", 2.0 * radius);
    }

    let corner = |model: &mut Model| point_at(&model.describe(1), 0.0, 100.0);
    let at_it = corner(&mut model);
    model.done(
        "fillet_corners",
        json!({"sketch": 1, "corners": [at_it], "radius": 3.0}),
    );
    reads(&of(&mut model, json!(["cut 1"])), "radius", 3.0);
    model.done("undo", json!({}));
    model.done(
        "chamfer_corners",
        json!({"sketch": 1, "corners": [at_it], "distance": 5.0}),
    );
    // Five back along two sides 53.13 degrees apart: 10 sin(26.565).
    reads(
        &of(&mut model, json!(["cut 1"])),
        "length",
        10.0 * ((4.0_f64 / 3.0).atan() / 2.0).sin(),
    );
}

#[test]
fn lines_axes_and_arcs_have_angles() {
    let mut model = three_lines();
    let opening = (4.0_f64 / 3.0).atan().to_degrees();
    for names in [
        json!(["line 1", "line 2"]),
        json!(["line 2", "x axis"]),
        json!(["x axis", "line 2"]),
    ] {
        reads(&of(&mut model, names), "angle", opening);
    }

    model.done(
        "draw_arc",
        json!({
            "sketch": 1, "center": at(300.0, 0.0), "start": at(308.0, 0.0),
            "end": at(300.0, 8.0),
        }),
    );
    let end = point_at(&model.describe(1), 300.0, 8.0);
    reads(&of(&mut model, json!(["arc 1", end])), "angle", 90.0);
}

#[test]
fn a_closed_area_has_its_area_and_its_perimeter() {
    let mut model = a_rectangle();
    circle(&mut model, 1, (20.0, 15.0), 5.0);

    let round = measured(&mut model, json!({"sketch": 1, "inside": at(20.0, 15.0)}));
    reads(&round, "area", 25.0 * PI);
    reads(&round, "perimeter", 10.0 * PI);
    let left = measured(&mut model, json!({"sketch": 1, "inside": at(2.0, 2.0)}));
    reads(&left, "area", 1200.0 - 25.0 * PI);
    reads(&left, "perimeter", 140.0);
}

#[test]
fn a_measure_of_a_drawing_is_in_millimetres() {
    let mut model = a_rectangle();
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 80.0}),
    );

    reads(&of(&mut model, json!(["line 1"])), "length", 80.0);
    reads(
        &of(&mut model, json!(["line 1", "line 3"])),
        "distance",
        60.0,
    );
    let area = measured(&mut model, json!({"sketch": 1, "inside": at(10.0, 10.0)}));
    reads(&area, "area", 4800.0);
    reads(&area, "perimeter", 280.0);
    reads(&of(&mut model, json!(["line 1", "line 2"])), "angle", 90.0);
}

#[test]
fn what_reads_nothing_is_refused() {
    let mut model = three_lines();
    model.done(
        "draw_ellipse",
        json!({
            "sketch": 1, "center": at(60.0, 0.0), "first_end": at(80.0, 0.0),
            "reach": at(60.0, 10.0),
        }),
    );
    let sketch = model.describe(1);
    let shared = point_at(&sketch, 0.0, 100.0);

    for (asked, words) in [
        (
            json!({"sketch": 1, "of": [shared, "line 1"]}),
            "on the line",
        ),
        (json!({"sketch": 1, "of": ["ellipse 1"]}), "ellipse 1"),
        (json!({"sketch": 1, "of": ["x axis"]}), "x axis"),
        (json!({"sketch": 1, "of": ["point 1"]}), "two"),
        (json!({"sketch": 1, "of": ["line 9"]}), "line 9"),
        (json!({"sketch": 9, "of": ["line 1"]}), "no sketch 9"),
        (json!({"of": ["line 1"]}), "sketch"),
        (
            json!({"sketch": 1, "inside": at(500.0, 500.0)}),
            "no closed area",
        ),
        (json!({"sketch": 1}), "inside"),
        (
            json!({"sketch": 1, "of": ["line 1"], "inside": at(60.0, 1.0)}),
            "inside",
        ),
    ] {
        let said = model.refused("measure", asked.clone());
        assert!(said.contains(words), "{asked}: {said}");
    }
}
