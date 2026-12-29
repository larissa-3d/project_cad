//! What a model is told of the matter when it changes the drawing or the
//! variable the matter stands on. Issue #1367, found by a trial: a cut took
//! the six circles of a pattern, the pattern went to eight, and nothing said
//! that two holes were missing.
//!
//! A step holds its areas by the curves around them, not by the places given:
//! the six stay six holes wherever their circles go, and a circle that is new
//! is in no step.
//!
//! `answer.volume` is the matter of the whole part once changed, in mm3, as
//! the steps of matter answer it; a sketch no step of matter stands on answers
//! none. The notes, one per step concerned, told by the command that did it:
//!
//! - `areas_left_out {step, areas}`: that step took every closed area of its
//!   sketch, and does not take that many there are now —
//!   `circles_added_under_a_cut_are_said_left_out`,
//!   `a_shape_drawn_in_a_raised_sketch_is_said_left_out`,
//!   `a_step_that_left_areas_out_on_purpose_is_not_named`
//! - `areas_lost {step, areas}`: that many of its areas are no longer enclosed,
//!   and it goes on with the others; `step_broken` is for one that has none
//!   left — `circles_taken_from_a_cut_are_said_lost`,
//!   `a_step_that_loses_its_last_area_is_said_broken`
//! - `areas_swapped {step, areas}`: that many of its areas are now others,
//!   which the same curves bound —
//!   `an_area_taken_for_the_one_across_a_chord_is_said`
//! - the volume —
//!   `every_change_of_a_raised_sketch_answers_the_volume`,
//!   `a_variable_under_matter_answers_the_volume`,
//!   `a_sketch_nothing_is_raised_from_answers_no_volume`

mod a_model_at_work;

use std::f64::consts::PI;

use a_model_at_work::matter::{a_block, circle, rectangle, step_answered};
use a_model_at_work::{Model, at, line, notes_of};
use larissa_mcp::Report;
use serde_json::{Value, json};

const PLATE: f64 = 100_000.0;
const HOLE: f64 = PI * 90.0;

/// The volume a command answers, checked against the file.
fn volume_answered(model: &Model, report: &Report) -> f64 {
    let answer = report.answer.as_ref().unwrap_or(&Value::Null);
    let told = answer["volume"]
        .as_f64()
        .unwrap_or_else(|| panic!("no volume is answered: {report:?}"));
    let file = model.in_the_file();
    let held = file.body().volume() * file.scale().powi(3);
    assert!(
        (told - held).abs() < 1e-6 * held.max(1.0),
        "{told} mm3 is answered, and the file holds {held}"
    );
    told
}

fn has_holes(model: &Model, report: &Report, holes: f64) {
    let volume = volume_answered(model, report);
    assert!(
        (volume - (PLATE - holes * HOLE)).abs() < 1e-3,
        "{} holes are cut, not {holes}",
        (PLATE - volume) / HOLE
    );
}

fn insides(model: &mut Model, sketch: u32) -> Vec<Value> {
    model.describe(sketch)["areas"]
        .as_array()
        .expect("a list of areas")
        .iter()
        .map(|area| area["inside"].clone())
        .collect()
}

/// A plate of 100 by 100 by 10, and in sketch 2 that many circles of radius 3
/// shared round the origin, of which the cut takes `taken`. The steps of the
/// pattern and of the cut.
fn a_drilled_plate(circles: usize, taken: usize) -> (Model, usize, usize) {
    let mut model = Model::with_a_sketch();
    rectangle(&mut model, 1, (-50.0, -50.0), (50.0, 50.0));
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
    );
    model.done("start_sketch", json!({"plane": "xy"}));
    circle(&mut model, 2, (30.0, 0.0), 3.0);
    let pattern = model.done(
        "circular_pattern",
        json!({
            "sketch": 2, "elements": ["circle 1"], "centre": "origin",
            "count": circles, "total_angle": 360.0,
        }),
    );
    let mut areas = insides(&mut model, 2);
    areas.truncate(taken);
    let cut = model.done(
        "extrude",
        json!({"sketch": 2, "distance": 10.0, "mode": "cut", "areas": areas}),
    );
    (model, step_answered(&pattern), step_answered(&cut))
}

fn share_round(model: &mut Model, pattern: usize, count: usize) -> Report {
    model.done(
        "change_circular_pattern",
        json!({"step": pattern, "count": count, "total_angle": 360.0}),
    )
}

#[test]
fn circles_added_under_a_cut_are_said_left_out() {
    let (mut model, pattern, cut) = a_drilled_plate(6, 6);

    let report = share_round(&mut model, pattern, 8);

    assert_eq!(
        notes_of(&report),
        [json!({"note": "areas_left_out", "step": cut, "areas": 2})]
    );
    has_holes(&model, &report, 6.0);

    let areas = insides(&mut model, 2);
    let report = model.done("change_extrusion", json!({"step": cut, "areas": areas}));
    has_holes(&model, &report, 8.0);
}

#[test]
fn circles_taken_from_a_cut_are_said_lost() {
    let (mut model, pattern, cut) = a_drilled_plate(6, 6);

    let report = share_round(&mut model, pattern, 4);

    assert_eq!(
        notes_of(&report),
        [json!({"note": "areas_lost", "step": cut, "areas": 2})]
    );
    has_holes(&model, &report, 4.0);

    // The two that come back are new circles, which the cut never held.
    let report = share_round(&mut model, pattern, 6);

    assert_eq!(
        notes_of(&report),
        [json!({"note": "areas_left_out", "step": cut, "areas": 2})]
    );
    has_holes(&model, &report, 4.0);
}

#[test]
fn a_step_that_loses_its_last_area_is_said_broken() {
    let mut model = Model::with_a_sketch();
    circle(&mut model, 1, (0.0, 0.0), 5.0);
    circle(&mut model, 1, (20.0, 0.0), 5.0);
    let areas = insides(&mut model, 1);
    let raised = model.done(
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add", "areas": areas}),
    );
    let step = step_answered(&raised);
    let lost = json!({"note": "areas_lost", "step": step, "areas": 1});
    let broken = json!({"note": "step_broken", "step": step});

    let first = model.done("erase", json!({"sketch": 1, "of": ["circle 2"]}));
    let notes = notes_of(&first);
    assert!(
        notes.contains(&lost) && !notes.contains(&broken),
        "one of two areas gone: {notes:?}"
    );
    assert!((volume_answered(&model, &first) - 250.0 * PI).abs() < 1e-3);

    let last = model.done("erase", json!({"sketch": 1, "of": ["circle 1"]}));
    let notes = notes_of(&last);
    assert!(
        notes.contains(&broken) && notes.iter().all(|note| note["note"] != "areas_lost"),
        "the last area gone: {notes:?}"
    );
    assert_eq!(volume_answered(&model, &last), 0.0);
}

#[test]
fn a_shape_drawn_in_a_raised_sketch_is_said_left_out() {
    let mut raised = a_block();
    let mut turned = Model::with_a_sketch();
    rectangle(&mut turned, 1, (10.0, 0.0), (40.0, 30.0));
    turned.done(
        "revolve",
        json!({"sketch": 1, "axis": "y axis", "angle": 360.0, "mode": "add"}),
    );

    for model in [&mut raised, &mut turned] {
        let report = model.done(
            "draw_circle",
            json!({"sketch": 1, "center": at(25.0, 15.0), "radius": 5.0}),
        );

        assert_eq!(
            notes_of(&report),
            [json!({"note": "areas_left_out", "step": 3, "areas": 1})]
        );
        assert!(report.made.contains(&"circle 1".to_string()), "{report:?}");
        volume_answered(model, &report);
    }
    let left = raised.in_the_file().body().volume();
    assert!((left - (12_000.0 - 250.0 * PI)).abs() < 1e-3, "{left}");
}

#[test]
fn a_step_that_left_areas_out_on_purpose_is_not_named() {
    let (mut model, pattern, _) = a_drilled_plate(4, 3);

    let report = share_round(&mut model, pattern, 5);

    assert!(report.notes.is_empty(), "{:?}", report.notes);
    has_holes(&model, &report, 3.0);
}

#[test]
fn an_area_taken_for_the_one_across_a_chord_is_said() {
    let mut model = Model::with_a_sketch();
    circle(&mut model, 1, (0.0, 0.0), 10.0);
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["circle 1"], "value": 20.0}),
    );
    let up = 75.0_f64.sqrt();
    model.done("draw_line", line((-5.0, -up), (-5.0, up)));
    let raised = model.done(
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add", "areas": [at(-7.0, 0.0)]}),
    );
    let chord_at = |model: &mut Model, distance: f64| {
        model.done(
            "set_dimension",
            json!({"sketch": 1, "of": ["origin", "line 1"], "value": distance}),
        )
    };

    let report = chord_at(&mut model, 6.0);
    assert!(
        report.notes.is_empty(),
        "the same area, smaller, is no other: {:?}",
        report.notes
    );
    assert!(volume_answered(&model, &report) < 614.0);

    // Past the place given: the step takes the large side of the chord.
    let report = chord_at(&mut model, 8.0);

    assert!(volume_answered(&model, &report) > 2_900.0);
    let step = step_answered(&raised);
    assert_eq!(
        notes_of(&report),
        [json!({"note": "areas_swapped", "step": step, "areas": 1})]
    );
}

#[test]
fn every_change_of_a_raised_sketch_answers_the_volume() {
    for (tool, asked) in [
        ("set_dimension", json!({"of": ["line 1"], "value": 60.0})),
        ("resize_curve", json!({"curve": "circle 1", "reach": 7.0})),
        (
            "move_elements",
            json!({"elements": ["circle 1"], "by": at(4.0, 2.0)}),
        ),
        (
            "move_point",
            json!({"point": "point 3", "to": at(90.0, 70.0)}),
        ),
        (
            "fillet_corners",
            json!({"corners": ["point 3"], "radius": 3.0}),
        ),
        ("erase", json!({"of": ["circle 1"]})),
        (
            "draw_circle",
            json!({"center": at(65.0, 45.0), "radius": 2.0}),
        ),
        (
            "add_rule",
            json!({"rule": "parallel", "of": ["line 1", "x axis"]}),
        ),
    ] {
        // Drawn 40 by 30 round a circle, then said to be twice that: a unit of
        // the drawing is worth 2 mm.
        let mut model = Model::with_a_sketch();
        rectangle(&mut model, 1, (0.0, 0.0), (40.0, 30.0));
        circle(&mut model, 1, (20.0, 15.0), 5.0);
        model.done(
            "set_dimension",
            json!({"sketch": 1, "of": ["line 1"], "value": 80.0}),
        );
        model.done(
            "extrude",
            json!({"sketch": 1, "distance": 10.0, "mode": "add", "areas": [at(5.0, 5.0)]}),
        );
        let mut asked = asked;
        asked["sketch"] = json!(1);

        let report = model.done(tool, asked);

        let volume = volume_answered(&model, &report);
        assert!(volume > 10_000.0, "{tool} answers {volume}");
    }
}

#[test]
fn a_variable_under_matter_answers_the_volume() {
    let mut model = Model::with_a_sketch();
    rectangle(&mut model, 1, (0.0, 0.0), (40.0, 30.0));
    model.done("set_variable", json!({"name": "width", "value": 40.0}));
    model.done("set_variable", json!({"name": "depth", "value": 10.0}));
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": "width"}),
    );
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": "depth", "mode": "add"}),
    );

    for (name, value) in [("depth", 20.0), ("width", 50.0)] {
        let before = model.in_the_file().body().volume();
        let report = model.done("set_variable", json!({"name": name, "value": value}));
        let after = volume_answered(&model, &report);
        assert!(after > before + 1.0, "{name} did not change the matter");
    }
}

#[test]
fn a_sketch_nothing_is_raised_from_answers_no_volume() {
    let mut model = a_block();
    model.done("start_sketch", json!({"plane": "xy"}));
    circle(&mut model, 2, (20.0, 15.0), 5.0);

    let report = model.done(
        "resize_curve",
        json!({"sketch": 2, "curve": "circle 1", "reach": 7.0}),
    );

    assert_eq!(report.answer, Some(json!({"resized": "circle 1"})));
}
