//! A model repeats what is drawn round a point with `circular_pattern`, as the
//! application's Réseau circulaire does.
//!
//! A name given to `elements` stands for what clicking it holds in the
//! application: a line with its two ends, as `mirror` has it.
//!
//! Arguments of `circular_pattern`: `sketch`; `elements`, a list of names;
//! `centre`, the name of a point of the sketch (`"origin"`, `"point 3"`);
//! `count`, how many stand there in the end, the original among them, a number
//! or a formula text such as `"2 + 2"`; and either `angle_between`, in degrees
//! from one copy to the next (negative turns clockwise), a number or a formula
//! text, or `total_angle`, the angle the pattern is spread over: from the
//! original to the last copy, so `angle_between` is `total_angle / (count - 1)`,
//! except for a full turn, 360, which is shared among the copies as it is
//! (`angle_between` is `360 / count`). Exactly one of the two angles is given.
//!
//! The report makes the copies, by the names they have afterwards, and answers
//! `{step}`, the number the history shows the pattern under, which
//! `change_circular_pattern` takes. A formula is kept as typed in the step, as
//! the application keeps what is typed in its fields.
//!
//! More copies than a full turn holds are not refused, as the application's
//! field brings them down: the step lays the full turn, and a note `capped
//! {step, asked, laid, degrees}` says so. A step that never comes back round in a turn
//! of copies is not capped.
//!
//! Refused, by name, leaving everything alone: a count that is not whole (the
//! sentence says `whole`) or under 2 (it says `2`), no angle or both (it names
//! `angle_between` and `total_angle`), an angle of nothing (it says `angle`), a
//! centre that is not a point or is not there, nothing named to copy.
//!
//! - what is laid, in the file after reload —
//!   `a_line_is_repeated_round_the_origin`,
//!   `a_negative_angle_turns_clockwise`,
//!   `a_total_angle_is_shared_among_the_copies`,
//!   `a_formula_is_kept_as_typed`
//! - one command is one step and one undo —
//!   `a_pattern_is_one_step_and_one_undo`
//! - more copies than a full turn holds —
//!   `a_count_above_a_full_turn_is_laid_as_the_full_turn_and_says_so`
//! - refusals —
//!   `a_count_that_is_not_whole_or_under_two_is_refused`,
//!   `an_angle_is_given_once_and_is_not_nothing`,
//!   `a_centre_that_is_not_a_point_is_refused`,
//!   `nothing_to_copy_is_refused`

mod a_model_at_work;

use a_model_at_work::copies::{a_line_with_its_ends, a_short_line, has_a_line, how_many_lines};
use a_model_at_work::corners::steps_in_effect;
use a_model_at_work::{Model, notes_of};
use larissa_part::Operation;
use larissa_sketch::{Element, PointId};
use serde_json::{Value, json};

fn pattern_of(
    model: &Model,
) -> (
    Vec<Element>,
    PointId,
    larissa_part::Formula,
    larissa_part::Formula,
) {
    match model.last_step_parts().as_slice() {
        [
            Operation::CircularPattern {
                sketch: 0,
                elements,
                centre,
                degrees,
                count,
            },
        ] => (elements.clone(), *centre, degrees.clone(), count.clone()),
        other => panic!("the last step is not one circular pattern: {other:?}"),
    }
}

fn asked(count: Value, angle: (&str, Value)) -> Value {
    json!({
        "sketch": 1,
        "elements": ["line 1"],
        "centre": "origin",
        angle.0: angle.1,
        "count": count,
    })
}

#[test]
fn a_line_is_repeated_round_the_origin() {
    let mut model = a_short_line();
    let before = steps_in_effect(&model);

    let report = model.done(
        "circular_pattern",
        asked(json!(4), ("angle_between", json!(90.0))),
    );

    for copy in ["line 2", "line 3", "line 4"] {
        assert!(report.made.contains(&copy.to_string()), "{report:?}");
    }
    assert_eq!(report.answer, Some(json!({"step": before + 1})));
    let sketch = model.describe(1);
    assert_eq!(how_many_lines(&sketch), 4, "{sketch}");
    for wanted in [
        ((-5.0, 10.0), (-5.0, 20.0)),
        ((-10.0, -5.0), (-20.0, -5.0)),
        ((5.0, -10.0), (5.0, -20.0)),
    ] {
        assert!(
            has_a_line(&sketch, wanted.0, wanted.1),
            "{wanted:?}: {sketch}"
        );
    }
    let (elements, centre, degrees, count) = pattern_of(&model);
    assert_eq!(elements, a_line_with_its_ends());
    assert_eq!(centre, PointId(0));
    assert_eq!(degrees.as_number(), Some(90.0));
    assert_eq!(count.as_number(), Some(4.0));
    assert!(notes_of(&report).is_empty(), "{:?}", report.notes);
}

#[test]
fn a_negative_angle_turns_clockwise() {
    let mut model = a_short_line();

    model.done(
        "circular_pattern",
        asked(json!(2), ("angle_between", json!(-90.0))),
    );

    let sketch = model.describe(1);
    assert!(has_a_line(&sketch, (5.0, -10.0), (5.0, -20.0)), "{sketch}");
    assert!(!has_a_line(&sketch, (-5.0, 10.0), (-5.0, 20.0)), "{sketch}");
}

#[test]
fn a_total_angle_is_shared_among_the_copies() {
    let mut round = a_short_line();
    round.done(
        "circular_pattern",
        asked(json!(4), ("total_angle", json!(360.0))),
    );
    assert_eq!(pattern_of(&round).2.as_number(), Some(90.0));
    assert_eq!(how_many_lines(&round.describe(1)), 4);

    let mut part = a_short_line();
    part.done(
        "circular_pattern",
        asked(json!(3), ("total_angle", json!(90.0))),
    );

    assert_eq!(pattern_of(&part).2.as_number(), Some(45.0));
    let sketch = part.describe(1);
    assert!(has_a_line(&sketch, (-5.0, 10.0), (-5.0, 20.0)), "{sketch}");
}

#[test]
fn a_formula_is_kept_as_typed() {
    let mut model = a_short_line();

    model.done(
        "circular_pattern",
        asked(json!("2 + 2"), ("angle_between", json!("180 / 2"))),
    );

    let (_, _, degrees, count) = pattern_of(&model);
    assert!(degrees.as_number().is_none(), "{degrees:?}");
    assert!(count.as_number().is_none(), "{count:?}");
    let sketch = model.describe(1);
    assert_eq!(how_many_lines(&sketch), 4, "{sketch}");
    assert!(
        has_a_line(&sketch, (-10.0, -5.0), (-20.0, -5.0)),
        "{sketch}"
    );
    let in_the_file = model.last_step();
    assert!(matches!(in_the_file, Operation::CircularPattern { .. }));
}

#[test]
fn a_pattern_is_one_step_and_one_undo() {
    let mut model = a_short_line();
    let before = steps_in_effect(&model);
    let drawn = model.describe(1);

    model.done(
        "circular_pattern",
        asked(json!(4), ("angle_between", json!(90.0))),
    );
    assert_eq!(steps_in_effect(&model), before + 1);
    assert_eq!(model.steps_in_the_file().len(), before + 1);

    model.done("undo", json!({}));

    assert_eq!(steps_in_effect(&model), before);
    assert_eq!(model.describe(1), drawn);
}

#[test]
fn a_count_above_a_full_turn_is_laid_as_the_full_turn_and_says_so() {
    let mut model = a_short_line();

    let report = model.done(
        "circular_pattern",
        asked(json!(5), ("angle_between", json!(90.0))),
    );

    let notes = notes_of(&report);
    assert_eq!(
        notes,
        [json!({"note": "capped", "step": 3, "asked": 5, "laid": 4, "degrees": 90.0})]
    );
    assert_eq!(how_many_lines(&model.describe(1)), 4);
    assert_eq!(pattern_of(&model).3.as_number(), Some(4.0));

    let mut open = a_short_line();
    let report = open.done(
        "circular_pattern",
        asked(json!(10), ("angle_between", json!(7.3))),
    );
    assert!(notes_of(&report).is_empty(), "{:?}", report.notes);
    assert_eq!(how_many_lines(&open.describe(1)), 10);
}

#[test]
fn a_count_that_is_not_whole_or_under_two_is_refused() {
    let mut model = a_short_line();

    for (count, word) in [
        (json!(2.5), "whole"),
        (json!("5 / 2"), "whole"),
        (json!(1), "2"),
        (json!(0), "2"),
        (json!(-3), "2"),
    ] {
        let said = model.refused(
            "circular_pattern",
            asked(count.clone(), ("angle_between", json!(90.0))),
        );
        assert!(said.contains(word), "{count}: {said}");
        assert!(said.contains("count"), "{count}: {said}");
    }
}

#[test]
fn an_angle_is_given_once_and_is_not_nothing() {
    let mut model = a_short_line();

    let said = model.refused(
        "circular_pattern",
        json!({"sketch": 1, "elements": ["line 1"], "centre": "origin", "count": 3}),
    );
    assert!(
        said.contains("angle_between") && said.contains("total_angle"),
        "{said}"
    );
    let said = model.refused(
        "circular_pattern",
        json!({
            "sketch": 1, "elements": ["line 1"], "centre": "origin", "count": 3,
            "angle_between": 30.0, "total_angle": 60.0,
        }),
    );
    assert!(
        said.contains("angle_between") && said.contains("total_angle"),
        "{said}"
    );
    for angle in [("angle_between", 0.0), ("total_angle", 0.0)] {
        let said = model.refused(
            "circular_pattern",
            asked(json!(3), (angle.0, json!(angle.1))),
        );
        assert!(said.contains("angle"), "{angle:?}: {said}");
    }
}

#[test]
fn a_centre_that_is_not_a_point_is_refused() {
    let mut model = a_short_line();

    for named in ["line 1", "circle 1", "point 9"] {
        let said = model.refused(
            "circular_pattern",
            json!({
                "sketch": 1, "elements": ["line 1"], "centre": named,
                "count": 3, "angle_between": 30.0,
            }),
        );
        assert!(said.contains(named), "{said}");
    }
}

#[test]
fn nothing_to_copy_is_refused() {
    let mut model = a_short_line();

    let said = model.refused(
        "circular_pattern",
        json!({
            "sketch": 1, "elements": [], "centre": "origin",
            "count": 3, "angle_between": 30.0,
        }),
    );
    assert!(said.contains("nothing"), "{said}");
    let said = model.refused(
        "circular_pattern",
        json!({
            "sketch": 1, "elements": ["line 4"], "centre": "origin",
            "count": 3, "angle_between": 30.0,
        }),
    );
    assert!(said.contains("line 4"), "{said}");
}
