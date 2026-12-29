//! A model starts a sketch on a flat face of the part, as a click on it does.
//!
//! `start_sketch` takes either `plane` or `face`, a name `describe_body` gives.
//! On a face it makes the sketch and answers `{origin, x_axis, y_axis,
//! normal}`, each `{x, y, z}` in the part's axes, the origin in millimetres.
//! `describe_sketch` gives the same under `plane`, for any sketch.
//!
//! How the sketch lies does not hang on a view: it is what the hand gets once
//! the view has swung round to the face. `normal` is out of the matter. On a
//! face standing or leaning, y goes up it (along the part's z, laid on the
//! face) and x to the right as one looks at it; on the top x is the part's x
//! and y the part's y; underneath x is the part's x and y is minus the part's
//! y. The origin is the corner of the face nearest its lower left.
//!
//! The words asserted of a refusal: a curved face says `curved` and `flat`; a
//! face the part has not, its name and `describe_body`; both or neither of
//! `plane` and `face`, `either`.
//!
//! - the rule of the axes, face by face —
//!   `the_axes_of_a_sketch_on_a_face_are_told_and_follow_one_rule`
//! - the sketch read back, and what is drawn in it stands on the face —
//!   `the_sketch_says_where_it_lies`,
//!   `what_is_raised_from_a_face_stands_on_it`
//! - in millimetres whatever the scale —
//!   `the_origin_is_in_millimetres`
//! - it goes with its face, the file after reload —
//!   `the_sketch_goes_with_its_face`
//! - refusals —
//!   `a_curved_face_is_refused`,
//!   `a_face_the_part_has_not_is_refused_by_name`,
//!   `a_sketch_lies_on_either_a_plane_or_a_face`

mod a_model_at_work;

use a_model_at_work::matter::{
    a_block, a_block_with_a_pocket, a_block_with_a_sketch_on_top, a_rectangle, body, face_looking,
    faces, holds_a_volume_of, name_of, rectangle, vector,
};
use glam::DVec3;
use larissa_part::Operation;
use serde_json::{Value, json};

/// Holds a described plane to its origin, x axis and y axis.
fn lies(plane: &Value, origin: DVec3, x_axis: DVec3, y_axis: DVec3) {
    for (what, wanted) in [
        ("origin", origin),
        ("x_axis", x_axis),
        ("y_axis", y_axis),
        ("normal", x_axis.cross(y_axis)),
    ] {
        assert!(
            vector(&plane[what]).distance(wanted) < 1e-6,
            "{what} is not {wanted}: {plane}"
        );
    }
}

#[test]
fn the_axes_of_a_sketch_on_a_face_are_told_and_follow_one_rule() {
    let up = DVec3::Z;
    for (way, origin, x_axis, y_axis) in [
        (DVec3::Z, DVec3::new(0.0, 0.0, 10.0), DVec3::X, DVec3::Y),
        (
            DVec3::NEG_Z,
            DVec3::new(0.0, 30.0, 0.0),
            DVec3::X,
            DVec3::NEG_Y,
        ),
        (DVec3::NEG_Y, DVec3::ZERO, DVec3::X, up),
        (DVec3::X, DVec3::new(40.0, 0.0, 0.0), DVec3::Y, up),
        (DVec3::Y, DVec3::new(40.0, 30.0, 0.0), DVec3::NEG_X, up),
        (DVec3::NEG_X, DVec3::new(0.0, 30.0, 0.0), DVec3::NEG_Y, up),
    ] {
        let mut model = a_block();
        let face = name_of(&face_looking(&body(&mut model), way));

        let report = model.done("start_sketch", json!({"face": face}));

        assert_eq!(report.made, ["sketch 2"], "{report:?}");
        assert!(report.notes.is_empty(), "{:?}", report.notes);
        lies(
            &report.answer.expect("it says how the sketch lies"),
            origin,
            x_axis,
            y_axis,
        );
        assert!(
            matches!(
                model.last_step(),
                Operation::CreateSketch { on: Some(_), .. }
            ),
            "the sketch does not hang on the face: {:?}",
            model.last_step()
        );
    }
}

#[test]
fn the_sketch_says_where_it_lies() {
    let mut model = a_block_with_a_sketch_on_top();

    lies(
        &model.describe(2)["plane"],
        DVec3::new(0.0, 0.0, 10.0),
        DVec3::X,
        DVec3::Y,
    );
    lies(&model.describe(1)["plane"], DVec3::ZERO, DVec3::X, DVec3::Y);
}

#[test]
fn what_is_raised_from_a_face_stands_on_it() {
    let mut model = a_block_with_a_sketch_on_top();
    rectangle(&mut model, 2, (10.0, 10.0), (20.0, 20.0));

    model.done(
        "extrude",
        json!({"sketch": 2, "distance": 5.0, "mode": "add"}),
    );

    holds_a_volume_of(&mut model, 12000.0 + 500.0);
    let top = face_looking(&body(&mut model), DVec3::Z);
    let point = vector(&top["point"]);
    assert!((point.z - 15.0).abs() < 1e-6, "{top}");
    assert!(
        (10.0..=20.0).contains(&point.x) && (10.0..=20.0).contains(&point.y),
        "{top}"
    );
}

#[test]
fn the_origin_is_in_millimetres() {
    let mut model = a_rectangle();
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 80.0}),
    );
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
    );
    let side = name_of(&face_looking(&body(&mut model), DVec3::X));

    let report = model.done("start_sketch", json!({"face": side}));

    lies(
        &report.answer.expect("it says how the sketch lies"),
        DVec3::new(80.0, 0.0, 0.0),
        DVec3::Y,
        DVec3::Z,
    );
}

#[test]
fn the_sketch_goes_with_its_face() {
    let mut model = a_rectangle();
    model.done("set_variable", json!({"name": "depth", "value": 10.0}));
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": "depth", "mode": "add"}),
    );
    let top = name_of(&face_looking(&body(&mut model), DVec3::Z));
    model.done("start_sketch", json!({"face": top}));

    model.done("set_variable", json!({"name": "depth", "value": 25.0}));

    let in_the_file = model.in_the_file().sketches()[1].plane.origin;
    assert!(
        in_the_file.distance(DVec3::new(0.0, 0.0, 25.0)) < 1e-6,
        "the sketch stayed at {in_the_file}"
    );
}

#[test]
fn a_curved_face_is_refused() {
    let mut model = a_block_with_a_pocket();
    let wall = faces(&body(&mut model))
        .into_iter()
        .find(|face| face["kind"] == "cylinder")
        .expect("the wall of the pocket");

    let said = model.refused("start_sketch", json!({"face": name_of(&wall)}));

    assert!(said.contains("curved") && said.contains("flat"), "{said}");
    assert!(said.contains(&name_of(&wall)), "{said}");
}

#[test]
fn a_face_the_part_has_not_is_refused_by_name() {
    let mut model = a_block();
    let top = name_of(&face_looking(&body(&mut model), DVec3::Z));
    for name in ["face 99", "face 0", "edge 1", "top"] {
        let said = model.refused("start_sketch", json!({"face": name}));
        assert!(
            said.contains(name) && said.contains("describe_body"),
            "{name}: {said}"
        );
    }

    model.done("undo", json!({}));
    let said = model.refused("start_sketch", json!({"face": top}));
    assert!(
        said.contains(&top) && said.contains("describe_body"),
        "gone with the step undone: {said}"
    );
}

#[test]
fn a_sketch_lies_on_either_a_plane_or_a_face() {
    let mut model = a_block();

    for asked in [json!({}), json!({"plane": "xy", "face": "face 1"})] {
        let said = model.refused("start_sketch", asked);
        assert!(
            said.contains("either") && said.contains("plane") && said.contains("face"),
            "{said}"
        );
    }
}
