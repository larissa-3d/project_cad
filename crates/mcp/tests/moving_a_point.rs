//! A model moves a point with `move_point`, as the application's drag of a
//! point does: the drawing settles around it, and where it lands says what it
//! joins or is held by.
//!
//! Arguments of `move_point`: `sketch`; `point`, a name (`"point 4"`); `to`, a
//! place as every command takes one: `{x, y}` in millimetres, or `{point}`;
//! `let_go`, optional, false when left out: the point is pulled off what holds
//! it, as the key that lets go does by hand. Without it a point held on a curve
//! slides along the curve towards `to`, and lands where the drawing takes it.
//! A place that falls on a live point joins it, and on a curve is held by it,
//! as a click does. The report makes nothing and answers `{moved}`, the point
//! named; when it joined another, `{moved, joined}` names the point that
//! stays, the one moved being gone.
//!
//! By hand a drop that changes nothing is never written, nor one the drawing
//! cannot take. The command refuses the same, leaving everything alone: a point
//! that lands where it stood or slides back to where it stood (the sentence
//! says `nothing`), the origin (it says `origin`), a point that is settled or is
//! held where two things cross unless `let_go` pulls it off (it names the point
//! and says `cannot`, and `let_go` where that would help), a name that is no
//! point (it names it).
//!
//! - where it lands, in the file after reload —
//!   `a_free_point_lands_where_it_is_taken`,
//!   `a_point_slides_along_what_holds_it`,
//!   `letting_go_pulls_a_point_off_what_holds_it`
//! - what it joins or is held by —
//!   `a_point_that_lands_on_another_joins_it`,
//!   `a_point_that_lands_on_a_line_is_held_by_it`,
//!   `the_middle_of_a_line_holds_a_point_as_a_midpoint`
//! - one command is one step and one undo —
//!   `a_move_is_one_step_and_one_undo`
//! - refusals —
//!   `a_move_that_changes_nothing_is_refused`,
//!   `a_point_that_cannot_move_is_refused` (the origin, a point of a line from
//!   the origin with its length set; a fixed point moved follows and is fixed
//!   there: `a_fixed_point_moved_follows_and_is_fixed_there`),
//!   `a_point_held_at_a_crossing_moves_only_by_letting_go`,
//!   `what_is_not_a_point_is_refused_by_name`

mod a_model_at_work;

use a_model_at_work::a_drawing::rules_of;
use a_model_at_work::corners::steps_in_effect;
use a_model_at_work::{Model, at, line, place_of, same_place};
use glam::DVec2;
use larissa_part::Operation;
use larissa_sketch::{PointId, SegmentId, Support};
use serde_json::json;

/// "line 1" from (10, 10) to (50, 10), "line 2" from (10, 30) to (50, 50);
/// "point 1" to "point 4".
fn two_lines() -> Model {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done("draw_line", line((10.0, 30.0), (50.0, 50.0)));
    model
}

/// "line 1" from (10, 10) to (50, 10), and "point 3" at (25, 10) held on it,
/// off the middle of the line, which holds a point differently.
fn a_point_on_a_line() -> Model {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done(
        "draw_point",
        json!({"sketch": 1, "at": {"x": 25.0, "y": 10.0, "on": ["line 1"]}}),
    );
    model
}

struct Moved {
    point: PointId,
    position: DVec2,
    merged_into: Option<PointId>,
    on: Vec<Support>,
    let_go: bool,
}

fn the_move(model: &Model) -> Moved {
    match model.last_step_parts().as_slice() {
        [
            Operation::MovePoint {
                sketch: 0,
                point,
                position,
                merged_into,
                on,
                let_go,
            },
        ] => Moved {
            point: *point,
            position: *position,
            merged_into: *merged_into,
            on: on.clone(),
            let_go: *let_go,
        },
        other => panic!("the last step is not one move of a point: {other:?}"),
    }
}

#[test]
fn a_free_point_lands_where_it_is_taken() {
    let mut model = two_lines();

    let report = model.done(
        "move_point",
        json!({"sketch": 1, "point": "point 4", "to": at(60.0, 70.0)}),
    );

    assert!(report.made.is_empty(), "{report:?}");
    assert_eq!(report.answer, Some(json!({"moved": "point 4"})));
    let sketch = model.describe(1);
    assert!(same_place(
        place_of(&sketch, "point 4"),
        DVec2::new(60.0, 70.0)
    ));
    assert!(same_place(
        place_of(&sketch, "point 3"),
        DVec2::new(10.0, 30.0)
    ));
    let laid = the_move(&model);
    assert_eq!(laid.point, PointId(4));
    assert!(
        same_place(laid.position, DVec2::new(60.0, 70.0)),
        "{}",
        laid.position
    );
    assert!(laid.merged_into.is_none() && laid.on.is_empty() && !laid.let_go);
}

#[test]
fn a_point_slides_along_what_holds_it() {
    let mut model = a_point_on_a_line();

    model.done(
        "move_point",
        json!({"sketch": 1, "point": "point 3", "to": at(35.0, 40.0)}),
    );

    let sketch = model.describe(1);
    assert!(
        same_place(place_of(&sketch, "point 3"), DVec2::new(35.0, 10.0)),
        "the point left its line: {sketch}"
    );
    assert!(
        rules_of(&sketch)
            .iter()
            .any(|rule| rule["rule"] == "on_line"),
        "it is no longer held: {sketch}"
    );
    assert!(!the_move(&model).let_go);
}

#[test]
fn letting_go_pulls_a_point_off_what_holds_it() {
    let mut model = a_point_on_a_line();

    model.done(
        "move_point",
        json!({"sketch": 1, "point": "point 3", "to": at(35.0, 40.0), "let_go": true}),
    );

    let sketch = model.describe(1);
    assert!(
        same_place(place_of(&sketch, "point 3"), DVec2::new(35.0, 40.0)),
        "{sketch}"
    );
    assert!(
        rules_of(&sketch)
            .iter()
            .all(|rule| rule["rule"] != "on_line"),
        "it is held still: {sketch}"
    );
    let laid = the_move(&model);
    assert!(laid.let_go);
    assert!(
        same_place(laid.position, DVec2::new(35.0, 40.0)),
        "{}",
        laid.position
    );
}

#[test]
fn a_point_that_lands_on_another_joins_it() {
    for to in [json!({"point": "point 2"}), at(50.0, 10.0)] {
        let mut model = two_lines();

        let report = model.done(
            "move_point",
            json!({"sketch": 1, "point": "point 4", "to": to}),
        );

        assert_eq!(
            report.answer,
            Some(json!({"moved": "point 4", "joined": "point 2"})),
            "{to}"
        );
        let sketch = model.describe(1);
        let names: Vec<&str> = sketch["points"]
            .as_array()
            .expect("a list of points")
            .iter()
            .map(|point| point["name"].as_str().expect("a name"))
            .collect();
        assert!(!names.contains(&"point 4"), "{to}: still there: {names:?}");
        assert!(names.contains(&"point 2"), "{to}: {names:?}");
        let laid = the_move(&model);
        assert_eq!(laid.point, PointId(4));
        assert_eq!(laid.merged_into, Some(PointId(2)), "{to}");
    }
}

#[test]
fn a_point_that_lands_on_a_line_is_held_by_it() {
    let mut model = two_lines();

    model.done(
        "move_point",
        json!({"sketch": 1, "point": "point 4", "to": at(25.0, 10.0)}),
    );

    let sketch = model.describe(1);
    assert!(
        rules_of(&sketch)
            .iter()
            .any(|rule| rule["rule"] == "on_line" && rule["of"] == json!(["point 4", "line 1"])),
        "{sketch}"
    );
    let laid = the_move(&model);
    assert!(laid.merged_into.is_none());
    assert_eq!(laid.on, [Support::Segment(SegmentId(0))]);
}

#[test]
fn a_move_is_one_step_and_one_undo() {
    let mut model = two_lines();
    let before = steps_in_effect(&model);
    let drawn = model.describe(1);

    model.done(
        "move_point",
        json!({"sketch": 1, "point": "point 4", "to": at(60.0, 70.0)}),
    );
    assert_eq!(steps_in_effect(&model), before + 1);
    assert_eq!(model.steps_in_the_file().len(), before + 1);

    model.done("undo", json!({}));

    assert_eq!(steps_in_effect(&model), before);
    assert_eq!(model.describe(1), drawn);
}

#[test]
fn a_move_that_changes_nothing_is_refused() {
    let mut model = a_point_on_a_line();

    let said = model.refused(
        "move_point",
        json!({"sketch": 1, "point": "point 3", "to": at(25.0, 10.0)}),
    );
    assert!(said.contains("nothing"), "{said}");
    let said = model.refused(
        "move_point",
        json!({"sketch": 1, "point": "point 3", "to": at(25.0, 40.0)}),
    );
    assert!(
        said.contains("nothing"),
        "it slides back where it stood: {said}"
    );
    let said = model.refused(
        "move_point",
        json!({"sketch": 1, "point": "point 1", "to": {"point": "point 1"}}),
    );
    assert!(said.contains("nothing"), "{said}");
}

#[test]
fn a_point_that_cannot_move_is_refused() {
    let mut model = two_lines();
    let said = model.refused(
        "move_point",
        json!({"sketch": 1, "point": "origin", "to": at(5.0, 5.0)}),
    );
    assert!(said.contains("origin"), "{said}");

    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 0.0), (40.0, 0.0)));
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40.0}),
    );
    let said = model.refused(
        "move_point",
        json!({"sketch": 1, "point": "point 1", "to": at(60.0, 20.0)}),
    );
    assert!(
        said.contains("point 1") && said.contains("cannot"),
        "{said}"
    );
}

#[test]
fn a_fixed_point_moved_follows_and_is_fixed_there() {
    let mut model = two_lines();
    model.done(
        "add_rule",
        json!({"sketch": 1, "rule": "fixed", "of": ["point 2"]}),
    );

    model.done(
        "move_point",
        json!({"sketch": 1, "point": "point 2", "to": at(60.0, 20.0)}),
    );

    let sketch = model.describe(1);
    assert!(
        same_place(place_of(&sketch, "point 2"), DVec2::new(60.0, 20.0)),
        "{sketch}"
    );
}

#[test]
fn the_middle_of_a_line_holds_a_point_as_a_midpoint() {
    let mut model = two_lines();

    model.done(
        "move_point",
        json!({"sketch": 1, "point": "point 4", "to": at(30.0, 10.0)}),
    );

    let sketch = model.describe(1);
    assert!(
        same_place(place_of(&sketch, "point 4"), DVec2::new(30.0, 10.0)),
        "{sketch}"
    );
}

#[test]
fn a_point_held_at_a_crossing_moves_only_by_letting_go() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done("draw_line", line((25.0, 0.0), (25.0, 40.0)));
    model.done(
        "draw_point",
        json!({"sketch": 1, "at": {"x": 25.0, "y": 10.0, "on": ["line 1", "line 2"]}}),
    );

    let said = model.refused(
        "move_point",
        json!({"sketch": 1, "point": "point 5", "to": at(60.0, 60.0)}),
    );
    assert!(
        said.contains("point 5") && said.contains("let_go"),
        "{said}"
    );

    model.done(
        "move_point",
        json!({"sketch": 1, "point": "point 5", "to": at(60.0, 60.0), "let_go": true}),
    );

    let sketch = model.describe(1);
    assert!(
        same_place(place_of(&sketch, "point 5"), DVec2::new(60.0, 60.0)),
        "{sketch}"
    );
}

#[test]
fn what_is_not_a_point_is_refused_by_name() {
    let mut model = two_lines();

    for (point, to) in [
        ("line 1", at(5.0, 5.0)),
        ("point 9", at(5.0, 5.0)),
        ("point 4", json!({"point": "point 9"})),
        ("point 4", json!({"point": "line 1"})),
    ] {
        let said = model.refused("move_point", json!({"sketch": 1, "point": point, "to": to}));
        assert!(
            said.contains("line 1") || said.contains("point 9"),
            "{point} {to}: {said}"
        );
    }
}
