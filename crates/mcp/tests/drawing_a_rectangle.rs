//! A model draws a rectangle as the application's tool does: four corners,
//! four sides, and the three right angles that make it one, in one step.
//!
//! Arguments of `draw_rectangle`: `sketch`, `corner` and `opposite` (places),
//! `construction` (optional).
//!
//! - the four sides and three right angles, one step undone whole —
//!   `a_rectangle_is_four_sides_and_three_right_angles_in_one_step`
//! - a corner named by a live point joins it —
//!   `a_corner_named_by_a_point_joins_it`
//! - the description reads the corners, the rules and the area back —
//!   `the_description_reads_a_rectangle_back`
//! - a construction rectangle bounds no area —
//!   `a_construction_rectangle_bounds_no_area`
//! - a flat rectangle is refused —
//!   `a_rectangle_with_no_width_or_no_height_is_refused`

mod a_model_at_work;

use a_model_at_work::{Model, at, ends_of, entry, is_near, line, place_of, same_place};
use glam::DVec2;
use larissa_part::{Operation, PointRef};
use larissa_sketch::{Constraint, PointId, SegmentId};
use serde_json::json;

fn rectangle(corner: (f64, f64), opposite: (f64, f64)) -> serde_json::Value {
    json!({"sketch": 1, "corner": at(corner.0, corner.1), "opposite": at(opposite.0, opposite.1)})
}

#[test]
fn a_rectangle_is_four_sides_and_three_right_angles_in_one_step() {
    let mut model = Model::with_a_sketch();

    let report = model.done("draw_rectangle", rectangle((10.0, 5.0), (50.0, 35.0)));

    assert_eq!(
        report.made,
        [
            "point 1", "point 2", "point 3", "point 4", "line 1", "line 2", "line 3", "line 4"
        ],
        "the rectangle does not name its corners and sides"
    );
    let perpendicular = |first, second| Operation::Constrain {
        sketch: 0,
        constraint: Constraint::Perpendicular {
            first: SegmentId(first),
            second: SegmentId(second),
        },
    };
    assert_eq!(
        model.last_step(),
        Operation::Gesture(vec![
            Operation::AddRectangle {
                sketch: 0,
                corner: PointRef::New(DVec2::new(10.0, 5.0)),
                opposite: PointRef::New(DVec2::new(50.0, 35.0)),
                construction: false,
            },
            perpendicular(0, 1),
            perpendicular(1, 2),
            perpendicular(2, 3),
        ]),
        "the file does not hold what the rectangle tool leaves"
    );

    let undone = model.done("undo", json!({}));
    assert_eq!(
        undone.answer,
        Some(json!({
            "undone": [{"kind": "rectangle", "step": 2}],
            "steps_in_effect": 1,
            "steps_to_redo": 1,
        })),
        "the rectangle is not one step, undone whole"
    );
}

#[test]
fn a_corner_named_by_a_point_joins_it() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 5.0), (10.0, 35.0)));

    model.done(
        "draw_rectangle",
        json!({"sketch": 1, "corner": {"point": "point 1"}, "opposite": at(50.0, 35.0)}),
    );

    match model.last_step_parts().first() {
        Some(Operation::AddRectangle { corner, .. }) => assert_eq!(
            corner,
            &PointRef::Existing(PointId(1)),
            "the corner was laid on again instead of joined"
        ),
        other => panic!("the step does not begin with a rectangle: {other:?}"),
    }
}

#[test]
fn the_description_reads_a_rectangle_back() {
    let mut model = Model::with_a_sketch();
    model.done("draw_rectangle", rectangle((10.0, 5.0), (50.0, 35.0)));

    let sketch = model.describe(1);

    assert!(
        same_place(place_of(&sketch, "point 1"), DVec2::new(10.0, 5.0)),
        "the first corner is not where it was drawn: {sketch}"
    );
    let mut lengths: Vec<f64> = (1..=4)
        .map(|rank| {
            let [from, to] = ends_of(&sketch, &format!("line {rank}"));
            from.distance(to)
        })
        .collect();
    lengths.sort_by(f64::total_cmp);
    assert!(
        is_near(lengths[0], 30.0) && is_near(lengths[3], 40.0),
        "the sides are not 40 by 30 mm: {lengths:?}"
    );
    assert_eq!(entry(&sketch, "lines", "line 1")["construction"], false);
    let rules = sketch["rules"].as_array().expect("a list of rules");
    assert_eq!(rules.len(), 3, "three right angles, not {rules:?}");
    assert!(
        rules.iter().all(|rule| rule["rule"] == "perpendicular"),
        "the rules are not right angles: {rules:?}"
    );
    assert_eq!(
        sketch["dimensions"],
        json!([]),
        "a drawn rectangle carries no dimension"
    );
    let areas = sketch["areas"].as_array().expect("a list of areas");
    assert_eq!(areas.len(), 1, "one area inside: {areas:?}");
    assert!(
        is_near(areas[0]["area"].as_f64().expect("an area"), 1200.0),
        "the area is not 1200 mm2: {areas:?}"
    );
    let inside = &areas[0]["inside"];
    let (x, y) = (inside["x"].as_f64().unwrap(), inside["y"].as_f64().unwrap());
    assert!(
        (10.0..50.0).contains(&x) && (5.0..35.0).contains(&y),
        "the place given for the area is not inside it: {inside}"
    );
}

#[test]
fn a_construction_rectangle_bounds_no_area() {
    let mut model = Model::with_a_sketch();
    let mut asked = rectangle((10.0, 5.0), (50.0, 35.0));
    asked["construction"] = json!(true);

    model.done("draw_rectangle", asked);

    match model.last_step_parts().first() {
        Some(Operation::AddRectangle { construction, .. }) => {
            assert!(construction, "the rectangle was drawn as a real one")
        }
        other => panic!("the step does not begin with a rectangle: {other:?}"),
    }
    let sketch = model.describe(1);
    assert_eq!(sketch["areas"], json!([]), "a construction bounds an area");
    assert_eq!(entry(&sketch, "lines", "line 1")["construction"], true);
}

#[test]
fn a_rectangle_with_no_width_or_no_height_is_refused() {
    let mut model = Model::with_a_sketch();

    for flat in [
        rectangle((10.0, 5.0), (10.0, 35.0)),
        rectangle((10.0, 5.0), (50.0, 5.0)),
        rectangle((10.0, 5.0), (10.0, 5.0)),
    ] {
        let said = model.refused("draw_rectangle", flat.clone());
        assert!(
            said.contains("flat"),
            "the refusal of {flat} does not say the rectangle is flat: {said}"
        );
    }
}
