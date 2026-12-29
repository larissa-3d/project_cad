//! A model changes a circular pattern it laid, as the application does by
//! reopening the pattern from the part tree: new values, in place of the ones
//! it stands with, as one more step that one undo takes back.
//!
//! Arguments of `change_circular_pattern`: `step`, the number the history shows
//! the pattern under, as `circular_pattern` answered it (`{step}`); then any of
//! `count`, `angle_between` or `total_angle` (the two angles as
//! `circular_pattern` takes them, never both), `centre` and `elements`. What is
//! not given stays as the pattern stands now, after the changes before it. The
//! report makes nothing and answers `{step}`; a count above a full turn is laid
//! as the full turn and a note `capped {step, asked, laid, degrees}` says so.
//!
//! Refused, by name, leaving everything alone: a step that is not there (the
//! sentence names it), a step that is not a circular pattern or whose pattern
//! is undone (it says `circular pattern`), no value at all (it says `count`), the
//! two angles together (it names both), a count that is not whole or under 2
//! (it says `count`), values the pattern already stands with (it says
//! `already`), a centre that is not a point.
//!
//! - values change in place, from the pattern as it stands —
//!   `a_count_changes_and_the_angle_stays`,
//!   `an_angle_changes_and_the_count_stays`,
//!   `a_total_angle_changes_the_step_between_copies`,
//!   `the_centre_changes`
//! - a count above a full turn —
//!   `a_count_above_a_full_turn_is_capped_and_says_so`,
//!   `a_count_capped_to_what_already_stands_is_refused`
//! - one command is one step and one undo —
//!   `a_change_is_one_step_and_one_undo`
//! - refusals —
//!   `a_step_that_is_no_pattern_is_refused`,
//!   `a_change_with_no_value_or_a_bad_one_is_refused`,
//!   `values_the_pattern_stands_with_are_refused`,
//!   `a_pattern_that_is_undone_is_refused`

mod a_model_at_work;

use a_model_at_work::copies::{a_short_line, has_a_line, how_many_lines};
use a_model_at_work::corners::steps_in_effect;
use a_model_at_work::{Model, at, notes_of};
use larissa_part::Operation;
use larissa_part::history::PatternChange;
use larissa_sketch::PointId;
use serde_json::{Value, json};

/// A line from (10, 5) to (20, 5) turned about the origin: `count` of them,
/// `degrees` apart. The step of the pattern is answered back.
fn a_pattern(count: u32, degrees: f64) -> (Model, u32) {
    let mut model = a_short_line();
    let report = model.done(
        "circular_pattern",
        json!({
            "sketch": 1, "elements": ["line 1"], "centre": "origin",
            "count": count, "angle_between": degrees,
        }),
    );
    let step = report.answer.expect("the step")["step"]
        .as_u64()
        .expect("a step number") as u32;
    (model, step)
}

fn change(step: u32, values: Value) -> Value {
    let mut asked = json!({"step": step});
    asked
        .as_object_mut()
        .expect("an object")
        .extend(values.as_object().expect("an object").clone());
    asked
}

fn last_change(model: &Model) -> PatternChange {
    match model.last_step_parts().as_slice() {
        [Operation::PatternChange(change)] => change.clone(),
        other => panic!("the last step is not one change of a pattern: {other:?}"),
    }
}

#[test]
fn a_count_changes_and_the_angle_stays() {
    let (mut model, step) = a_pattern(4, 60.0);

    let report = model.done("change_circular_pattern", change(step, json!({"count": 6})));

    assert!(report.made.is_empty(), "{report:?}");
    assert_eq!(report.answer, Some(json!({"step": step})));
    let sketch = model.describe(1);
    assert_eq!(how_many_lines(&sketch), 6, "{sketch}");
    let laid = last_change(&model);
    assert_eq!(laid.sketch, 0);
    assert_eq!(laid.count.as_number(), Some(6.0));
    assert_eq!(laid.degrees.as_number(), Some(60.0));
    assert_eq!(laid.centre, PointId(0));
}

#[test]
fn an_angle_changes_and_the_count_stays() {
    let (mut model, step) = a_pattern(3, 90.0);

    model.done(
        "change_circular_pattern",
        change(step, json!({"angle_between": 45.0})),
    );

    let sketch = model.describe(1);
    assert_eq!(how_many_lines(&sketch), 3, "{sketch}");
    assert!(has_a_line(&sketch, (-5.0, 10.0), (-5.0, 20.0)), "{sketch}");
    assert!(
        !has_a_line(&sketch, (-10.0, -5.0), (-20.0, -5.0)),
        "the old copy at a half turn is still there: {sketch}"
    );
    let half = 0.5_f64.sqrt();
    assert!(
        has_a_line(
            &sketch,
            (10.0 * half - 5.0 * half, 10.0 * half + 5.0 * half),
            (20.0 * half - 5.0 * half, 20.0 * half + 5.0 * half)
        ),
        "no copy at 45 degrees: {sketch}"
    );

    model.done("change_circular_pattern", change(step, json!({"count": 4})));

    let laid = last_change(&model);
    assert_eq!(
        laid.degrees.as_number(),
        Some(45.0),
        "a second change starts from the first"
    );
    assert_eq!(how_many_lines(&model.describe(1)), 4);
}

#[test]
fn a_total_angle_changes_the_step_between_copies() {
    let (mut model, step) = a_pattern(3, 30.0);

    model.done(
        "change_circular_pattern",
        change(step, json!({"total_angle": 180.0})),
    );

    assert_eq!(last_change(&model).degrees.as_number(), Some(90.0));
    let sketch = model.describe(1);
    assert!(has_a_line(&sketch, (-5.0, 10.0), (-5.0, 20.0)), "{sketch}");
    assert!(
        has_a_line(&sketch, (-10.0, -5.0), (-20.0, -5.0)),
        "{sketch}"
    );
}

#[test]
fn the_centre_changes() {
    let mut model = a_short_line();
    model.done("draw_point", json!({"sketch": 1, "at": at(50.0, 50.0)}));
    let report = model.done(
        "circular_pattern",
        json!({
            "sketch": 1, "elements": ["line 1"], "centre": "origin",
            "count": 2, "angle_between": 180.0,
        }),
    );
    let step = report.answer.expect("the step")["step"].clone();

    model.done(
        "change_circular_pattern",
        change(
            step.as_u64().expect("a number") as u32,
            json!({"centre": "point 3"}),
        ),
    );

    let sketch = model.describe(1);
    assert!(has_a_line(&sketch, (90.0, 95.0), (80.0, 95.0)), "{sketch}");
    assert!(
        !has_a_line(&sketch, (-10.0, -5.0), (-20.0, -5.0)),
        "{sketch}"
    );
    assert_eq!(last_change(&model).centre, PointId(3));
}

#[test]
fn a_count_above_a_full_turn_is_capped_and_says_so() {
    let (mut model, step) = a_pattern(3, 90.0);

    let report = model.done("change_circular_pattern", change(step, json!({"count": 6})));

    assert_eq!(
        notes_of(&report),
        [json!({"note": "capped", "step": step, "asked": 6, "laid": 4, "degrees": 90.0})]
    );
    assert_eq!(how_many_lines(&model.describe(1)), 4);
}

#[test]
fn a_count_capped_to_what_already_stands_is_refused() {
    let (mut model, step) = a_pattern(4, 90.0);

    let said = model.refused("change_circular_pattern", change(step, json!({"count": 6})));

    assert!(said.contains("turn") && said.contains('4'), "{said}");
}

#[test]
fn a_change_is_one_step_and_one_undo() {
    let (mut model, step) = a_pattern(4, 60.0);
    let before = steps_in_effect(&model);
    let drawn = model.describe(1);

    model.done("change_circular_pattern", change(step, json!({"count": 6})));
    assert_eq!(steps_in_effect(&model), before + 1);
    assert_eq!(model.steps_in_the_file().len(), before + 1);

    model.done("undo", json!({}));

    assert_eq!(steps_in_effect(&model), before);
    assert_eq!(model.describe(1), drawn);
}

#[test]
fn a_step_that_is_no_pattern_is_refused() {
    let (mut model, step) = a_pattern(4, 60.0);

    let said = model.refused(
        "change_circular_pattern",
        change(step - 1, json!({"count": 6})),
    );
    assert!(said.contains("circular pattern"), "{said}");
    let said = model.refused("change_circular_pattern", change(1, json!({"count": 6})));
    assert!(said.contains("circular pattern"), "{said}");
    let said = model.refused("change_circular_pattern", change(99, json!({"count": 6})));
    assert!(said.contains("99"), "{said}");
}

#[test]
fn a_change_with_no_value_or_a_bad_one_is_refused() {
    let (mut model, step) = a_pattern(4, 60.0);

    let said = model.refused("change_circular_pattern", change(step, json!({})));
    assert!(said.contains("count"), "{said}");
    let said = model.refused(
        "change_circular_pattern",
        change(step, json!({"angle_between": 30.0, "total_angle": 120.0})),
    );
    assert!(
        said.contains("angle_between") && said.contains("total_angle"),
        "{said}"
    );
    for count in [json!(2.5), json!(1), json!(0)] {
        let said = model.refused(
            "change_circular_pattern",
            change(step, json!({"count": count})),
        );
        assert!(said.contains("count"), "{count}: {said}");
    }
    for centre in ["line 1", "point 9"] {
        let said = model.refused(
            "change_circular_pattern",
            change(step, json!({"centre": centre})),
        );
        assert!(said.contains(centre), "{said}");
    }
}

#[test]
fn values_the_pattern_stands_with_are_refused() {
    let (mut model, step) = a_pattern(4, 60.0);

    for same in [
        json!({"count": 4}),
        json!({"angle_between": 60.0}),
        json!({"count": 4, "angle_between": 60.0, "centre": "origin"}),
    ] {
        let said = model.refused("change_circular_pattern", change(step, same.clone()));
        assert!(said.contains("already"), "{same}: {said}");
    }
}

#[test]
fn a_pattern_that_is_undone_is_refused() {
    let (mut model, step) = a_pattern(4, 60.0);
    model.done("undo", json!({}));

    let said = model.refused("change_circular_pattern", change(step, json!({"count": 6})));

    assert!(said.contains("circular pattern"), "{said}");
}
