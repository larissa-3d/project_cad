//! A model draws a circle, an arc or an ellipse to another size with
//! `resize_curve`, as dragging the curve itself does by hand: about the centre
//! it stands on, the drawing settling around it.
//!
//! Arguments of `resize_curve`: `sketch`; `curve`, one name (`"circle 1"`,
//! `"arc 1"`, `"ellipse 1"`); `reach`, in millimetres, how far the curve then
//! stands from its centre: the radius of a circle or an arc, and the half
//! length of the first axis of an ellipse, which is scaled whole. A number or a
//! formula text. The report makes nothing and answers `{resized}`, the name
//! given.
//!
//! Refused, leaving everything alone: a reach of nothing or less (the sentence
//! says `more than zero`), the size the curve has already (it says `nothing`),
//! what the drawing cannot take, as a circle whose radius is a dimension (it
//! names the curve and says `cannot`), a name that is not a curve of that kind
//! (it names it and says `curve`).
//!
//! - each curve is drawn to its new size, in the file after reload —
//!   `a_circle_is_drawn_to_a_new_radius`,
//!   `an_arc_walks_its_ends_out_to_the_new_reach`,
//!   `an_ellipse_is_scaled_whole_about_its_centre`
//! - one command is one step and one undo —
//!   `a_resize_is_one_step_and_one_undo`
//! - refusals —
//!   `a_reach_of_nothing_or_the_same_reach_is_refused`,
//!   `what_the_drawing_cannot_take_is_refused`,
//!   `what_is_not_a_curve_is_refused_by_name`

mod a_model_at_work;

use a_model_at_work::corners::steps_in_effect;
use a_model_at_work::{Model, at, entry, is_near, line, place_of, same_place};
use glam::DVec2;
use larissa_part::Operation;
use larissa_sketch::{ArcId, CircleId, EllipseId};
use serde_json::json;

fn a_circle() -> Model {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(100.0, 50.0), "radius": 8.0}),
    );
    model
}

fn an_arc() -> Model {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_arc",
        json!({
            "sketch": 1, "center": at(100.0, 100.0),
            "start": at(110.0, 100.0), "end": at(100.0, 110.0),
        }),
    );
    model
}

fn an_ellipse() -> Model {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_ellipse",
        json!({
            "sketch": 1, "center": at(60.0, 100.0),
            "first_end": at(80.0, 100.0), "reach": at(60.0, 110.0),
        }),
    );
    model
}

#[test]
fn a_circle_is_drawn_to_a_new_radius() {
    let mut model = a_circle();

    let report = model.done(
        "resize_curve",
        json!({"sketch": 1, "curve": "circle 1", "reach": 12.0}),
    );

    assert!(report.made.is_empty(), "{report:?}");
    assert_eq!(report.answer, Some(json!({"resized": "circle 1"})));
    let sketch = model.describe(1);
    let circle = entry(&sketch, "circles", "circle 1");
    assert!(is_near(circle["radius"].as_f64().expect("a radius"), 12.0));
    let centre = place_of(&sketch, circle["center"].as_str().expect("a centre"));
    assert!(same_place(centre, DVec2::new(100.0, 50.0)), "{centre}");
    match model.last_step_parts().as_slice() {
        [
            Operation::ResizeCircle {
                sketch: 0,
                circle,
                reach,
            },
        ] => {
            assert_eq!(*circle, CircleId(0));
            assert!(is_near(*reach, 12.0), "{reach}");
        }
        other => panic!("the last step is not one resize of a circle: {other:?}"),
    }
}

#[test]
fn an_arc_walks_its_ends_out_to_the_new_reach() {
    let mut model = an_arc();

    model.done(
        "resize_curve",
        json!({"sketch": 1, "curve": "arc 1", "reach": "10 * 2"}),
    );

    let sketch = model.describe(1);
    let arc = entry(&sketch, "arcs", "arc 1");
    assert!(
        is_near(arc["radius"].as_f64().expect("a radius"), 20.0),
        "{arc}"
    );
    let start = place_of(&sketch, arc["start"].as_str().expect("a start"));
    let end = place_of(&sketch, arc["end"].as_str().expect("an end"));
    assert!(same_place(start, DVec2::new(120.0, 100.0)), "{start}");
    assert!(same_place(end, DVec2::new(100.0, 120.0)), "{end}");
    assert!(matches!(
        model.last_step_parts()[..],
        [Operation::ResizeArc {
            sketch: 0,
            arc: ArcId(0),
            ..
        }]
    ));
}

#[test]
fn an_ellipse_is_scaled_whole_about_its_centre() {
    let mut model = an_ellipse();

    model.done(
        "resize_curve",
        json!({"sketch": 1, "curve": "ellipse 1", "reach": 30.0}),
    );

    let sketch = model.describe(1);
    let ellipse = entry(&sketch, "ellipses", "ellipse 1");
    let [from, to] =
        a_model_at_work::ends_of(&sketch, ellipse["first_axis"].as_str().expect("an axis"));
    assert!(
        is_near(from.distance(to), 60.0),
        "the first axis is {from} to {to}"
    );
    let [from, to] =
        a_model_at_work::ends_of(&sketch, ellipse["second_axis"].as_str().expect("an axis"));
    assert!(
        is_near(from.distance(to), 30.0),
        "the second axis kept its proportion: {from} to {to}"
    );
    match model.last_step_parts().as_slice() {
        [Operation::ResizeEllipse(resize)] => {
            assert_eq!(resize.ellipse, EllipseId(0));
            assert!(is_near(resize.reach, 30.0), "{}", resize.reach);
        }
        other => panic!("the last step is not one resize of an ellipse: {other:?}"),
    }
}

#[test]
fn a_resize_is_one_step_and_one_undo() {
    let mut model = a_circle();
    let before = steps_in_effect(&model);
    let drawn = model.describe(1);

    model.done(
        "resize_curve",
        json!({"sketch": 1, "curve": "circle 1", "reach": 12.0}),
    );
    assert_eq!(steps_in_effect(&model), before + 1);
    assert_eq!(model.steps_in_the_file().len(), before + 1);

    model.done("undo", json!({}));

    assert_eq!(steps_in_effect(&model), before);
    assert_eq!(model.describe(1), drawn);
}

#[test]
fn a_reach_of_nothing_or_the_same_reach_is_refused() {
    let mut model = a_circle();

    for reach in [0.0, -4.0] {
        let said = model.refused(
            "resize_curve",
            json!({"sketch": 1, "curve": "circle 1", "reach": reach}),
        );
        assert!(said.contains("more than zero"), "{reach}: {said}");
    }
    let said = model.refused(
        "resize_curve",
        json!({"sketch": 1, "curve": "circle 1", "reach": 8.0}),
    );
    assert!(said.contains("nothing"), "{said}");
}

#[test]
fn what_the_drawing_cannot_take_is_refused() {
    let mut model = a_circle();
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["circle 1"], "kind": "radius", "value": 8.0}),
    );

    let said = model.refused(
        "resize_curve",
        json!({"sketch": 1, "curve": "circle 1", "reach": 12.0}),
    );

    assert!(
        said.contains("circle 1") && said.contains("cannot"),
        "{said}"
    );
}

#[test]
fn what_is_not_a_curve_is_refused_by_name() {
    let mut model = a_circle();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));

    for named in ["line 1", "point 1", "arc 1", "ellipse 1", "circle 5"] {
        let said = model.refused(
            "resize_curve",
            json!({"sketch": 1, "curve": named, "reach": 5.0}),
        );
        assert!(said.contains(named), "{said}");
    }
}
