//! A model moves a shape with `move_elements`, a side with `move_line` and
//! turns a shape with `turn_elements`, as the application's drags do: the
//! drawing settles around what moved, and what it cannot take is never written.
//!
//! Arguments of `move_elements`: `sketch`; `elements`, a list of names; `by`,
//! `{x, y}` in millimetres: every point of those elements travels by it. Of
//! `move_line`: `sketch`; `line`, a name; `by`, `{x, y}`, which must be square to
//! the line, since a side is pulled across: the line travels and the shape
//! stretches to follow. Of `turn_elements`: `sketch`; `elements`; `about`, a place
//! (`{x, y}` or `{point}`); `angle`, in degrees, counter-clockwise when
//! positive, a number or a formula text. Each answers `{moved}` or `{turned}`
//! with the names given, and makes nothing.
//!
//! Refused, leaving everything alone: a move or a turn of nothing (the sentence
//! says `nothing`), what the drawing cannot take, as a line from the origin
//! with its length set cannot be moved (it names it and says `cannot`); a fixed
//! thing moved follows and is fixed there, as by hand, a `by` that is not square to the line
//! (it says `square`), a name that is not drawn (it names it), nothing named
//! (it says `nothing`).
//!
//! - what moves, in the file after reload —
//!   `a_line_moves_by_what_is_given`,
//!   `a_circle_moves_with_its_centre`,
//!   `a_side_is_pulled_across_and_the_shape_stretches`,
//!   `a_line_turns_about_a_place_and_about_a_point`
//! - one command is one step and one undo —
//!   `a_move_is_one_step_and_one_undo`
//! - refusals —
//!   `a_move_or_a_turn_of_nothing_is_refused`,
//!   `what_the_drawing_cannot_take_is_refused`,
//!   `a_fixed_line_moved_follows_and_is_fixed_there`,
//!   `a_side_is_only_pulled_across`,
//!   `what_is_not_drawn_is_refused_by_name`

mod a_model_at_work;

use a_model_at_work::copies::a_short_line;
use a_model_at_work::corners::steps_in_effect;
use a_model_at_work::{Model, at, ends_of, entry, is_near, line, place_of, same_place};
use glam::DVec2;
use larissa_part::Operation;
use serde_json::json;

fn a_rectangle() -> Model {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_rectangle",
        json!({"sketch": 1, "corner": at(10.0, 10.0), "opposite": at(60.0, 40.0)}),
    );
    model
}

fn points_of(points: &[larissa_sketch::PointId]) -> Vec<usize> {
    let mut ranks: Vec<usize> = points.iter().map(|point| point.0).collect();
    ranks.sort_unstable();
    ranks
}

#[test]
fn a_line_moves_by_what_is_given() {
    let mut model = a_short_line();

    let report = model.done(
        "move_elements",
        json!({"sketch": 1, "elements": ["line 1"], "by": at(5.0, -3.0)}),
    );

    assert!(report.made.is_empty(), "{report:?}");
    assert_eq!(report.answer, Some(json!({"moved": ["line 1"]})));
    let ends = ends_of(&model.describe(1), "line 1");
    assert!(same_place(ends[0], DVec2::new(15.0, 2.0)), "{ends:?}");
    assert!(same_place(ends[1], DVec2::new(25.0, 2.0)), "{ends:?}");
    match model.last_step_parts().as_slice() {
        [
            Operation::MoveMany {
                sketch: 0,
                points,
                by,
            },
        ] => {
            assert_eq!(points_of(points), [1, 2]);
            assert!(same_place(*by, DVec2::new(5.0, -3.0)), "{by}");
        }
        other => panic!("the last step is not one move of a selection: {other:?}"),
    }
}

#[test]
fn a_circle_moves_with_its_centre() {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(30.0, 20.0), "radius": 8.0}),
    );

    model.done(
        "move_elements",
        json!({"sketch": 1, "elements": ["circle 1"], "by": at(10.0, 0.0)}),
    );

    let sketch = model.describe(1);
    let circle = entry(&sketch, "circles", "circle 1");
    assert!(is_near(circle["radius"].as_f64().expect("a radius"), 8.0));
    let centre = place_of(&sketch, circle["center"].as_str().expect("a centre"));
    assert!(same_place(centre, DVec2::new(40.0, 20.0)), "{centre}");
}

#[test]
fn a_side_is_pulled_across_and_the_shape_stretches() {
    let mut model = a_rectangle();
    let before = model.describe(1);
    let top = a_model_at_work::copies::named_line(&before, (10.0, 40.0), (60.0, 40.0))
        .expect("a top side");

    let report = model.done(
        "move_line",
        json!({"sketch": 1, "line": top, "by": at(0.0, 5.0)}),
    );

    assert_eq!(report.answer, Some(json!({"moved": top})));
    let sketch = model.describe(1);
    for (from, to) in [
        ((10.0, 45.0), (60.0, 45.0)),
        ((10.0, 10.0), (60.0, 10.0)),
        ((10.0, 10.0), (10.0, 45.0)),
        ((60.0, 10.0), (60.0, 45.0)),
    ] {
        assert!(
            a_model_at_work::copies::has_a_line(&sketch, from, to),
            "{from:?} to {to:?}: {sketch}"
        );
    }
    match model.last_step_parts().as_slice() {
        [
            Operation::MoveSegment {
                sketch: 0,
                segment,
                by,
            },
        ] => {
            assert_eq!(format!("line {}", segment.0 + 1), top);
            assert!(same_place(*by, DVec2::new(0.0, 5.0)), "{by}");
        }
        other => panic!("the last step is not one move of a side: {other:?}"),
    }
}

#[test]
fn a_line_turns_about_a_place_and_about_a_point() {
    let mut model = a_short_line();

    let report = model.done(
        "turn_elements",
        json!({"sketch": 1, "elements": ["line 1"], "about": at(0.0, 0.0), "angle": 90.0}),
    );

    assert_eq!(report.answer, Some(json!({"turned": ["line 1"]})));
    let ends = ends_of(&model.describe(1), "line 1");
    assert!(same_place(ends[0], DVec2::new(-5.0, 10.0)), "{ends:?}");
    assert!(same_place(ends[1], DVec2::new(-5.0, 20.0)), "{ends:?}");
    match model.last_step_parts().as_slice() {
        [
            Operation::TurnShape {
                sketch: 0,
                points,
                about,
                angle,
            },
        ] => {
            assert_eq!(points_of(points), [1, 2]);
            assert!(same_place(*about, DVec2::ZERO), "{about}");
            assert!(is_near(*angle, std::f64::consts::FRAC_PI_2), "{angle}");
        }
        other => panic!("the last step is not one turn: {other:?}"),
    }

    let mut model = a_short_line();
    model.done(
        "turn_elements",
        json!({
            "sketch": 1, "elements": ["line 1"],
            "about": {"point": "point 1"}, "angle": "-180 / 2",
        }),
    );
    let ends = ends_of(&model.describe(1), "line 1");
    assert!(same_place(ends[0], DVec2::new(10.0, 5.0)), "{ends:?}");
    assert!(
        same_place(ends[1], DVec2::new(10.0, -5.0)),
        "clockwise: {ends:?}"
    );
}

#[test]
fn a_move_is_one_step_and_one_undo() {
    let mut model = a_short_line();
    let before = steps_in_effect(&model);
    let drawn = model.describe(1);

    model.done(
        "move_elements",
        json!({"sketch": 1, "elements": ["line 1"], "by": at(5.0, -3.0)}),
    );
    assert_eq!(steps_in_effect(&model), before + 1);
    assert_eq!(model.steps_in_the_file().len(), before + 1);

    model.done("undo", json!({}));

    assert_eq!(steps_in_effect(&model), before);
    assert_eq!(model.describe(1), drawn);
}

#[test]
fn a_move_or_a_turn_of_nothing_is_refused() {
    let mut model = a_short_line();

    let said = model.refused(
        "move_elements",
        json!({"sketch": 1, "elements": ["line 1"], "by": at(0.0, 0.0)}),
    );
    assert!(said.contains("nothing"), "{said}");
    let said = model.refused(
        "move_line",
        json!({"sketch": 1, "line": "line 1", "by": at(0.0, 0.0)}),
    );
    assert!(said.contains("nothing"), "{said}");
    let said = model.refused(
        "turn_elements",
        json!({"sketch": 1, "elements": ["line 1"], "about": at(0.0, 0.0), "angle": 0.0}),
    );
    assert!(said.contains("nothing"), "{said}");
    let said = model.refused(
        "move_elements",
        json!({"sketch": 1, "elements": [], "by": at(1.0, 0.0)}),
    );
    assert!(said.contains("nothing"), "{said}");
}

#[test]
fn what_the_drawing_cannot_take_is_refused() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 0.0), (40.0, 0.0)));
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40.0}),
    );

    for (name, arguments) in [
        (
            "move_elements",
            json!({"elements": ["line 1"], "by": at(5.0, 5.0)}),
        ),
        ("move_line", json!({"line": "line 1", "by": at(0.0, 5.0)})),
        (
            "turn_elements",
            json!({"elements": ["line 1"], "about": at(100.0, 0.0), "angle": 30.0}),
        ),
    ] {
        let mut asked = json!({"sketch": 1});
        asked
            .as_object_mut()
            .expect("an object")
            .extend(arguments.as_object().expect("an object").clone());
        let said = model.refused(name, asked);
        assert!(
            said.contains("line 1") && said.contains("cannot"),
            "{name}: {said}"
        );
    }
}

#[test]
fn a_fixed_line_moved_follows_and_is_fixed_there() {
    let mut model = a_short_line();
    model.done(
        "add_rule",
        json!({"sketch": 1, "rule": "fixed", "of": ["line 1"]}),
    );

    model.done(
        "move_elements",
        json!({"sketch": 1, "elements": ["line 1"], "by": at(5.0, 5.0)}),
    );

    let ends = ends_of(&model.describe(1), "line 1");
    assert!(same_place(ends[0], DVec2::new(15.0, 10.0)), "{ends:?}");
    assert!(same_place(ends[1], DVec2::new(25.0, 10.0)), "{ends:?}");
}

#[test]
fn a_side_is_only_pulled_across() {
    let mut model = a_short_line();

    let said = model.refused(
        "move_line",
        json!({"sketch": 1, "line": "line 1", "by": at(3.0, 5.0)}),
    );

    assert!(said.contains("square"), "{said}");
}

#[test]
fn what_is_not_drawn_is_refused_by_name() {
    let mut model = a_short_line();
    model.done("draw_line", line((30.0, 5.0), (40.0, 5.0)));

    for (name, arguments, named) in [
        (
            "move_elements",
            json!({"elements": ["line 7"], "by": at(1.0, 0.0)}),
            "line 7",
        ),
        (
            "move_line",
            json!({"line": "circle 1", "by": at(0.0, 1.0)}),
            "circle 1",
        ),
        (
            "move_line",
            json!({"line": "point 1", "by": at(0.0, 1.0)}),
            "point 1",
        ),
        (
            "turn_elements",
            json!({"elements": ["line 1"], "about": {"point": "point 9"}, "angle": 10.0}),
            "point 9",
        ),
        (
            "turn_elements",
            json!({"elements": ["arc 1"], "about": at(0.0, 0.0), "angle": 10.0}),
            "arc 1",
        ),
    ] {
        let mut asked = json!({"sketch": 1});
        asked
            .as_object_mut()
            .expect("an object")
            .extend(arguments.as_object().expect("an object").clone());
        let said = model.refused(name, asked);
        assert!(said.contains(named), "{name}: {said}");
    }
}
