//! A model repeats what is drawn in rows with `rectangular_pattern`, as the
//! application's Réseau rectangulaire does.
//!
//! A name given to `elements` stands for what clicking it holds in the
//! application: a line with its two ends, as `mirror` has it.
//!
//! Arguments of `rectangular_pattern`: `sketch`; `elements`, a list of names;
//! `direction`, one name: a line of the sketch (`"line 2"`, run from its start
//! to its end) or one of the sketch's axes (`"x axis"`, `"y axis"`); `along`,
//! `{count, step}`: how many stand along the direction in the end, the original
//! among them, and the millimetres from one to the next; `across`, the same,
//! optional, for the rows square to the direction, to its left (a quarter turn
//! counter-clockwise from it). Both `count` and `step` are a number or a formula
//! text, and a formula is kept as typed. `across` left out is a single row.
//!
//! The report makes the copies, by the names they have afterwards, and answers
//! `{step}`, the number the history shows the pattern under.
//!
//! Refused, by name, leaving everything alone: a count that is not whole or
//! under 1 (the sentence says `count`), two counts of 1 (nothing would be laid:
//! it says `count`), a step of nothing where the count is more than 1 (the
//! copies would pile up: it says `step`), a direction that is not a line (it
//! says `line` and names it), nothing named to copy, a name not drawn, `along`
//! left out.
//!
//! - what is laid, in the file after reload —
//!   `a_line_is_repeated_along_an_axis_and_across_it`,
//!   `a_line_is_repeated_along_a_line_of_the_sketch`,
//!   `a_formula_is_kept_as_typed`
//! - one command is one step and one undo —
//!   `a_pattern_is_one_step_and_one_undo`
//! - refusals —
//!   `a_count_that_is_not_whole_or_nothing_to_lay_is_refused`,
//!   `copies_that_would_pile_up_are_refused`,
//!   `a_direction_that_is_not_a_line_is_refused`,
//!   `nothing_to_copy_or_not_drawn_is_refused`

mod a_model_at_work;

use a_model_at_work::Model;
use a_model_at_work::copies::{
    a_line_and_a_wall, a_line_with_its_ends, a_short_line, has_a_line, how_many_lines,
};
use a_model_at_work::corners::steps_in_effect;
use larissa_part::Operation;
use larissa_part::history::RepeatsAsked;
use larissa_sketch::{ChosenAxis, Element, SegmentId, SketchAxis};
use serde_json::{Value, json};

fn pattern_of(model: &Model) -> (Vec<Element>, ChosenAxis, RepeatsAsked, RepeatsAsked) {
    match model.last_step_parts().as_slice() {
        [
            Operation::RectangularPattern {
                sketch: 0,
                elements,
                direction,
                along,
                across,
            },
        ] => (elements.clone(), *direction, along.clone(), across.clone()),
        other => panic!("the last step is not one rectangular pattern: {other:?}"),
    }
}

fn asked(direction: &str, along: Value, across: Option<Value>) -> Value {
    let mut asked = json!({
        "sketch": 1, "elements": ["line 1"], "direction": direction, "along": along,
    });
    if let Some(across) = across {
        asked["across"] = across;
    }
    asked
}

#[test]
fn a_line_is_repeated_along_an_axis_and_across_it() {
    let mut model = a_short_line();
    let before = steps_in_effect(&model);

    let report = model.done(
        "rectangular_pattern",
        asked(
            "x axis",
            json!({"count": 3, "step": 30.0}),
            Some(json!({"count": 2, "step": 15.0})),
        ),
    );

    for copy in ["line 2", "line 3", "line 4", "line 5", "line 6"] {
        assert!(report.made.contains(&copy.to_string()), "{report:?}");
    }
    assert_eq!(report.answer, Some(json!({"step": before + 1})));
    let sketch = model.describe(1);
    assert_eq!(how_many_lines(&sketch), 6, "{sketch}");
    for (from, to) in [
        ((40.0, 5.0), (50.0, 5.0)),
        ((70.0, 5.0), (80.0, 5.0)),
        ((10.0, 20.0), (20.0, 20.0)),
        ((40.0, 20.0), (50.0, 20.0)),
        ((70.0, 20.0), (80.0, 20.0)),
    ] {
        assert!(has_a_line(&sketch, from, to), "{from:?}: {sketch}");
    }
    let (elements, direction, along, across) = pattern_of(&model);
    assert_eq!(elements, a_line_with_its_ends());
    assert_eq!(direction, ChosenAxis::Sketch(SketchAxis::U));
    assert_eq!(along.count.as_number(), Some(3.0));
    assert_eq!(along.step.as_number(), Some(30.0));
    assert_eq!(across.count.as_number(), Some(2.0));
    assert_eq!(across.step.as_number(), Some(15.0));
}

#[test]
fn a_line_is_repeated_along_a_line_of_the_sketch() {
    let mut model = a_line_and_a_wall();

    model.done(
        "rectangular_pattern",
        asked("line 2", json!({"count": 3, "step": 10.0}), None),
    );

    let sketch = model.describe(1);
    assert!(has_a_line(&sketch, (10.0, 15.0), (20.0, 15.0)), "{sketch}");
    assert!(has_a_line(&sketch, (10.0, 25.0), (20.0, 25.0)), "{sketch}");
    assert_eq!(how_many_lines(&sketch), 4, "{sketch}");
    let (_, direction, _, across) = pattern_of(&model);
    assert_eq!(direction, ChosenAxis::Trait(SegmentId(1)));
    assert_eq!(across.count.as_number(), Some(1.0), "a single row");
}

#[test]
fn a_formula_is_kept_as_typed() {
    let mut model = a_short_line();

    model.done(
        "rectangular_pattern",
        asked("y axis", json!({"count": "1 + 2", "step": "60 / 2"}), None),
    );

    let (_, _, along, _) = pattern_of(&model);
    assert!(along.count.as_number().is_none(), "{along:?}");
    assert!(along.step.as_number().is_none(), "{along:?}");
    let sketch = model.describe(1);
    assert!(has_a_line(&sketch, (10.0, 35.0), (20.0, 35.0)), "{sketch}");
    assert!(has_a_line(&sketch, (10.0, 65.0), (20.0, 65.0)), "{sketch}");
}

#[test]
fn a_pattern_is_one_step_and_one_undo() {
    let mut model = a_short_line();
    let before = steps_in_effect(&model);
    let drawn = model.describe(1);

    model.done(
        "rectangular_pattern",
        asked("x axis", json!({"count": 3, "step": 30.0}), None),
    );
    assert_eq!(steps_in_effect(&model), before + 1);
    assert_eq!(model.steps_in_the_file().len(), before + 1);

    model.done("undo", json!({}));

    assert_eq!(steps_in_effect(&model), before);
    assert_eq!(model.describe(1), drawn);
}

#[test]
fn a_count_that_is_not_whole_or_nothing_to_lay_is_refused() {
    let mut model = a_short_line();

    for (along, across) in [
        (json!({"count": 2.5, "step": 10.0}), None),
        (json!({"count": 0, "step": 10.0}), None),
        (json!({"count": -2, "step": 10.0}), None),
        (json!({"count": 1, "step": 10.0}), None),
        (
            json!({"count": 1, "step": 10.0}),
            Some(json!({"count": 1, "step": 10.0})),
        ),
        (
            json!({"count": 3, "step": 10.0}),
            Some(json!({"count": 1.5, "step": 10.0})),
        ),
    ] {
        let said = model.refused(
            "rectangular_pattern",
            asked("x axis", along.clone(), across),
        );
        assert!(said.contains("count"), "{along}: {said}");
    }
}

#[test]
fn copies_that_would_pile_up_are_refused() {
    let mut model = a_short_line();

    for (along, across) in [
        (json!({"count": 3, "step": 0.0}), None),
        (
            json!({"count": 1, "step": 10.0}),
            Some(json!({"count": 2, "step": 0.0})),
        ),
    ] {
        let said = model.refused("rectangular_pattern", asked("x axis", along, across));
        assert!(said.contains("step"), "{said}");
    }
}

#[test]
fn a_direction_that_is_not_a_line_is_refused() {
    let mut model = a_line_and_a_wall();

    for named in ["point 1", "origin"] {
        let said = model.refused(
            "rectangular_pattern",
            asked(named, json!({"count": 2, "step": 10.0}), None),
        );
        assert!(said.contains(named) && said.contains("line"), "{said}");
    }
    let said = model.refused(
        "rectangular_pattern",
        asked("line 9", json!({"count": 2, "step": 10.0}), None),
    );
    assert!(said.contains("line 9"), "{said}");
}

#[test]
fn nothing_to_copy_or_not_drawn_is_refused() {
    let mut model = a_short_line();

    let said = model.refused(
        "rectangular_pattern",
        json!({
            "sketch": 1, "elements": [], "direction": "x axis",
            "along": {"count": 2, "step": 10.0},
        }),
    );
    assert!(said.contains("nothing"), "{said}");
    let said = model.refused(
        "rectangular_pattern",
        json!({
            "sketch": 1, "elements": ["circle 1"], "direction": "x axis",
            "along": {"count": 2, "step": 10.0},
        }),
    );
    assert!(said.contains("circle 1"), "{said}");
    let said = model.refused(
        "rectangular_pattern",
        json!({"sketch": 1, "elements": ["line 1"], "direction": "x axis"}),
    );
    assert!(said.contains("along"), "{said}");
}
