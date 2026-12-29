//! A model turns the areas of a sketch about an axis, into matter or out of
//! it, as the Extrusion panel does « around an axis ».
//!
//! Arguments of `revolve`: `sketch`, `areas` and `mode` as `extrude` takes
//! them; `axis`, a line of the sketch (`line 5`, construction or not), `x axis`
//! or `y axis`; `angle`, degrees or a formula text, up to 360 either way,
//! turning as a right hand does about the axis, from a line's start to its
//! end. It is one step and answers `{step, volume}`.
//!
//! An area the axis crosses is turned, as by hand: each side of the axis is
//! turned on its own (`larissa_part`, `revolution.rs`).
//!
//! The words asserted of a refusal: an angle that is none says `angle` and
//! `other than 0` or `360`; an axis that is a point or a curve says `not a
//! line`, one not drawn is named; a turn that changes nothing `adds nothing` or
//! `removes nothing`; one the kernel declines, as it does any area bounded by
//! an ellipse, says `cannot be built`, in no word of the code.
//!
//! - turned about an axis of the sketch or a line, whole or in part; the file
//!   after reload —
//!   `an_area_is_turned_about_an_axis_of_the_sketch`,
//!   `an_area_is_turned_about_a_line`,
//!   `a_part_of_a_turn_goes_the_way_its_sign_says`,
//!   `a_turn_takes_matter_away`
//! - an area across its axis is turned as by hand —
//!   `an_area_the_axis_crosses_is_turned_as_by_hand`
//! - refusals —
//!   `an_angle_that_turns_nothing_or_too_far_is_refused`,
//!   `an_axis_that_is_not_a_line_is_refused`,
//!   `a_turn_that_changes_nothing_is_refused`,
//!   `a_turn_the_kernel_declines_is_refused_and_leaves_no_step`

mod a_model_at_work;

use std::f64::consts::PI;

use a_model_at_work::matter::{
    a_block, body, circle, holds_a_volume_of, is_in_plain_words, rectangle, step_answered, vector,
};
use a_model_at_work::{Model, at, is_near};
use larissa_part::{ExtrusionMode, Operation, RevolutionAxis};
use larissa_sketch::{SegmentId, SketchAxis};
use serde_json::json;

/// A rectangle from (10, 0) to (20, 10), beside the y axis: a whole turn makes
/// a ring of 3000 pi mm3.
fn beside_the_axis() -> Model {
    let mut model = Model::with_a_sketch();
    rectangle(&mut model, 1, (10.0, 0.0), (20.0, 10.0));
    model
}

const THE_RING: f64 = PI * (400.0 - 100.0) * 10.0;

#[test]
fn an_area_is_turned_about_an_axis_of_the_sketch() {
    let mut model = beside_the_axis();

    let report = model.done(
        "revolve",
        json!({"sketch": 1, "axis": "y axis", "angle": 360.0, "mode": "add"}),
    );

    assert_eq!(step_answered(&report), 3, "{report:?}");
    holds_a_volume_of(&mut model, THE_RING);
    assert!(
        matches!(
            model.last_step(),
            Operation::Revolve {
                axis: RevolutionAxis::Sketch(SketchAxis::V),
                mode: ExtrusionMode::Add,
                ..
            }
        ),
        "{:?}",
        model.last_step()
    );
}

#[test]
fn an_area_is_turned_about_a_line() {
    let mut model = beside_the_axis();
    model.done(
        "draw_line",
        json!({
            "sketch": 1,
            "from": at(5.0, -5.0),
            "to": at(5.0, 20.0),
            "construction": true,
        }),
    );

    model.done(
        "revolve",
        json!({
            "sketch": 1,
            "areas": [at(15.0, 5.0)],
            "axis": "line 5",
            "angle": 360.0,
            "mode": "add",
        }),
    );

    holds_a_volume_of(&mut model, PI * (225.0 - 25.0) * 10.0);
    assert!(
        matches!(
            model.last_step(),
            Operation::Revolve {
                axis: RevolutionAxis::Segment(SegmentId(4)),
                ..
            }
        ),
        "{:?}",
        model.last_step()
    );
}

#[test]
fn a_part_of_a_turn_goes_the_way_its_sign_says() {
    for (angle, low, high) in [(90.0, -20.0, 0.0), (-90.0, 0.0, 20.0)] {
        let mut model = beside_the_axis();

        model.done(
            "revolve",
            json!({"sketch": 1, "axis": "y axis", "angle": angle, "mode": "add"}),
        );

        holds_a_volume_of(&mut model, THE_RING / 4.0);
        let body = body(&mut model);
        assert!(is_near(vector(&body["from"]).z, low), "{angle}: {body}");
        assert!(is_near(vector(&body["to"]).z, high), "{angle}: {body}");
    }
}

#[test]
fn a_turn_takes_matter_away() {
    let mut model = a_block();
    model.done("start_sketch", json!({"plane": "xy"}));
    rectangle(&mut model, 2, (0.0, 0.0), (5.0, 30.0));

    model.done(
        "revolve",
        json!({"sketch": 2, "axis": "y axis", "angle": 360.0, "mode": "cut"}),
    );

    holds_a_volume_of(&mut model, 12000.0 - PI * 25.0 / 4.0 * 30.0);
}

#[test]
fn an_area_the_axis_crosses_is_turned_as_by_hand() {
    let mut model = Model::with_a_sketch();
    rectangle(&mut model, 1, (-10.0, 0.0), (20.0, 10.0));

    model.done(
        "revolve",
        json!({"sketch": 1, "axis": "y axis", "angle": 360.0, "mode": "add"}),
    );

    holds_a_volume_of(&mut model, PI * 400.0 * 10.0);
}

#[test]
fn an_angle_that_turns_nothing_or_too_far_is_refused() {
    let mut model = beside_the_axis();

    for (angle, words) in [(0.0, "other than 0"), (400.0, "360"), (-361.0, "360")] {
        let said = model.refused(
            "revolve",
            json!({"sketch": 1, "axis": "y axis", "angle": angle, "mode": "add"}),
        );
        assert!(
            said.contains("angle") && said.contains(words),
            "{angle}: {said}"
        );
    }
}

#[test]
fn an_axis_that_is_not_a_line_is_refused() {
    let mut model = beside_the_axis();
    circle(&mut model, 1, (50.0, 5.0), 3.0);

    for (axis, words) in [
        ("circle 1", "not a line"),
        ("point 1", "not a line"),
        ("line 9", "no line 9"),
    ] {
        let said = model.refused(
            "revolve",
            json!({
                "sketch": 1,
                "areas": [at(15.0, 5.0)],
                "axis": axis,
                "angle": 360.0,
                "mode": "add",
            }),
        );
        assert!(said.contains(words), "{axis}: {said}");
    }
}

#[test]
fn a_turn_that_changes_nothing_is_refused() {
    let mut model = beside_the_axis();
    let mut asked = json!({"sketch": 1, "axis": "y axis", "angle": 360.0, "mode": "cut"});

    let said = model.refused("revolve", asked.clone());
    assert!(said.contains("removes nothing"), "{said}");

    asked["mode"] = json!("add");
    model.done("revolve", asked.clone());
    asked["angle"] = json!(90.0);
    let said = model.refused("revolve", asked);
    assert!(said.contains("adds nothing"), "{said}");
}

#[test]
fn a_turn_the_kernel_declines_is_refused_and_leaves_no_step() {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_ellipse",
        json!({
            "sketch": 1,
            "center": at(60.0, 10.0),
            "first_end": at(80.0, 10.0),
            "reach": at(60.0, 20.0),
        }),
    );

    let said = model.refused(
        "revolve",
        json!({"sketch": 1, "axis": "y axis", "angle": 360.0, "mode": "add"}),
    );

    assert!(said.contains("cannot be built"), "{said}");
    is_in_plain_words(&said);
}
