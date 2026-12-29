//! A model mirrors what is drawn with `mirror`, as the application's Symétrie
//! does: the copy lies across an axis and is held to its original.
//!
//! Arguments of `mirror`: `sketch`; `elements`, a list of names (`"line 1"`,
//! `"circle 1"`, `"arc 1"`, `"ellipse 1"`, `"point 3"`), what is copied; `axis`,
//! one name: a line of the sketch (`"line 2"`) or one of the sketch's own axes
//! (`"x axis"`, `"y axis"`). The report makes the copies, by the names they
//! have afterwards: `made` holds each element laid (the lines, circles, arcs
//! and ellipses, and the points they stand on). A line named is copied with its
//! two ends, as clicking it holds them in the application (`elements` of the
//! step: the line, then its two ends); a circle, arc or ellipse named brings no
//! points, as clicking it holds none. The
//! step is the application's
//! held mirror (`Operation::HeldMirror`), laid whole as one step, undone by one
//! undo. Each point copied is held symmetric to its original, so the
//! description lists rules of the kind `symmetric`.
//!
//! Refused, by name, leaving everything alone: nothing named to copy, a name
//! that is not drawn, an axis that is not a line (a point, a circle, a name
//! that is nothing) — the sentence says `line` and names it.
//!
//! - lines and circles copied across a line and across each axis; the file
//!   after reload —
//!   `a_line_is_mirrored_across_another_line`,
//!   `a_line_is_mirrored_across_each_axis_of_the_sketch`,
//!   `a_circle_is_mirrored_and_held_equal`
//! - the copy is held to the original —
//!   `the_copy_is_held_symmetric_to_the_original`
//! - one command is one step and one undo —
//!   `a_mirror_is_one_step_and_one_undo`
//! - refusals —
//!   `nothing_to_copy_is_refused`,
//!   `an_axis_that_is_not_a_line_is_refused`,
//!   `what_is_not_drawn_is_refused_by_name`

mod a_model_at_work;

use a_model_at_work::a_drawing::rules_of;
use a_model_at_work::copies::{
    a_circle_and_a_wall, a_line_and_a_wall, a_line_with_its_ends, has_a_line, named_line,
};
use a_model_at_work::corners::steps_in_effect;
use a_model_at_work::{entry, is_near};
use larissa_part::Operation;
use larissa_part::history::MirrorAsked;
use larissa_sketch::{ChosenAxis, SegmentId, SketchAxis};
use serde_json::json;

fn held_mirror(model: &a_model_at_work::Model) -> MirrorAsked {
    match model.last_step_parts().as_slice() {
        [Operation::HeldMirror(asked)] => asked.clone(),
        other => panic!("the last step is not one held mirror: {other:?}"),
    }
}

#[test]
fn a_line_is_mirrored_across_another_line() {
    let mut model = a_line_and_a_wall();

    let report = model.done(
        "mirror",
        json!({"sketch": 1, "elements": ["line 1"], "axis": "line 2"}),
    );

    assert!(
        report.made.contains(&"line 3".to_string()),
        "the copy is not named: {:?}",
        report.made
    );
    let sketch = model.describe(1);
    assert!(
        has_a_line(&sketch, (190.0, 5.0), (180.0, 5.0)),
        "the copy does not lie across the wall: {sketch}"
    );
    for name in &report.made {
        assert!(
            sketch.to_string().contains(&format!("\"{name}\"")),
            "{name} is made and not in the description: {sketch}"
        );
    }
    let laid = held_mirror(&model);
    assert_eq!(laid.sketch, 0);
    assert_eq!(laid.elements, a_line_with_its_ends());
    assert_eq!(laid.axis, ChosenAxis::Trait(SegmentId(1)));
    assert!(
        model
            .steps_in_the_file()
            .iter()
            .any(|step| matches!(step, Operation::HeldMirror(_))),
        "the file does not hold the mirror"
    );
}

#[test]
fn a_line_is_mirrored_across_each_axis_of_the_sketch() {
    for (axis, wanted, sketch_axis) in [
        ("x axis", ((10.0, -5.0), (20.0, -5.0)), SketchAxis::U),
        ("y axis", ((-10.0, 5.0), (-20.0, 5.0)), SketchAxis::V),
    ] {
        let mut model = a_line_and_a_wall();

        model.done(
            "mirror",
            json!({"sketch": 1, "elements": ["line 1"], "axis": axis}),
        );

        let sketch = model.describe(1);
        assert!(
            has_a_line(&sketch, wanted.0, wanted.1),
            "{axis}: the copy is not where the reflection puts it: {sketch}"
        );
        assert_eq!(
            held_mirror(&model).axis,
            ChosenAxis::Sketch(sketch_axis),
            "{axis}"
        );
    }
}

#[test]
fn a_circle_is_mirrored_and_held_equal() {
    let mut model = a_circle_and_a_wall();

    let report = model.done(
        "mirror",
        json!({"sketch": 1, "elements": ["circle 1"], "axis": "line 1"}),
    );

    assert!(report.made.contains(&"circle 2".to_string()), "{report:?}");
    let sketch = model.describe(1);
    let copy = entry(&sketch, "circles", "circle 2");
    assert!(is_near(copy["radius"].as_f64().expect("a radius"), 8.0));
    let centre = copy["center"].as_str().expect("a centre");
    let place = a_model_at_work::place_of(&sketch, centre);
    assert!(
        is_near(place.x, 170.0) && is_near(place.y, 20.0),
        "the centre is at {place}"
    );
    assert!(
        rules_of(&sketch)
            .iter()
            .any(|rule| rule["rule"] == "symmetric"
                && rule["of"] == json!(["circle 1", "circle 2", "line 1"])),
        "the two circles are not held symmetric: {sketch}"
    );
}

#[test]
fn the_copy_is_held_symmetric_to_the_original() {
    let mut model = a_line_and_a_wall();
    model.done(
        "mirror",
        json!({"sketch": 1, "elements": ["line 1"], "axis": "line 2"}),
    );

    let sketch = model.describe(1);
    let symmetric: Vec<_> = rules_of(&sketch)
        .into_iter()
        .filter(|rule| rule["rule"] == "symmetric")
        .collect();

    assert_eq!(
        symmetric.len(),
        2,
        "one rule for each end of the line: {sketch}"
    );
    assert!(
        symmetric.iter().all(|rule| rule["of"]
            .as_array()
            .is_some_and(|of| of.contains(&json!("line 2")))),
        "a symmetry names its axis: {symmetric:?}"
    );
    assert!(named_line(&sketch, (10.0, 5.0), (20.0, 5.0)).is_some());
}

#[test]
fn a_mirror_is_one_step_and_one_undo() {
    let mut model = a_line_and_a_wall();
    let before = steps_in_effect(&model);
    let drawn = model.describe(1);

    model.done(
        "mirror",
        json!({"sketch": 1, "elements": ["line 1"], "axis": "line 2"}),
    );
    assert_eq!(steps_in_effect(&model), before + 1);
    assert_eq!(model.steps_in_the_file().len(), before + 1);

    model.done("undo", json!({}));

    assert_eq!(steps_in_effect(&model), before);
    assert_eq!(model.describe(1), drawn);
}

#[test]
fn nothing_to_copy_is_refused() {
    let mut model = a_line_and_a_wall();

    let said = model.refused(
        "mirror",
        json!({"sketch": 1, "elements": [], "axis": "line 2"}),
    );

    assert!(said.contains("nothing"), "{said}");
}

#[test]
fn an_axis_that_is_not_a_line_is_refused() {
    let mut model = a_circle_and_a_wall();

    for named in ["circle 1", "point 1", "origin"] {
        let said = model.refused(
            "mirror",
            json!({"sketch": 1, "elements": ["line 1"], "axis": named}),
        );
        assert!(said.contains(named), "{said}");
        assert!(said.contains("line"), "{said}");
    }
}

#[test]
fn what_is_not_drawn_is_refused_by_name() {
    let mut model = a_line_and_a_wall();

    for (elements, axis, named) in [
        (json!(["line 7"]), "line 2", "line 7"),
        (json!(["line 1"]), "line 9", "line 9"),
        (json!(["circle 1"]), "line 2", "circle 1"),
        (json!(["a thing"]), "line 2", "a thing"),
    ] {
        let said = model.refused(
            "mirror",
            json!({"sketch": 1, "elements": elements, "axis": axis}),
        );
        assert!(said.contains(named), "{said}");
    }
}
