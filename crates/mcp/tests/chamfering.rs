//! A model cuts corners with `chamfer_corners`, as the application's Chanfrein
//! does on the corners clicked, in each of its three modes.
//!
//! Arguments of `chamfer_corners`: `sketch`; `corners`, as for
//! `fillet_corners` (`"point 2"` or `{"between": [..]}`); then the mode by the
//! values given, numbers in millimetres or formula texts, degrees for the
//! angle:
//! - equal: `distance`;
//! - two sides: `first_distance` and `second_distance`, the first measured
//!   along the side named first (for `"point 2"`, the side the drawing holds
//!   first; for `between`, the first of the two);
//! - angled: `along` and `angle`.
//!
//! Values of two modes at once, or one value of a mode without the other, are
//! refused by what is missing. `construction`, optional. The report says
//! `made`: one name per corner, `"cut 1"`, ... in the order given.
//!
//! A chamfer on a corner that has a curve for a side is refused, saying that
//! the side is a curve; a value too big for a corner is refused as for a
//! fillet (`too big`, the `largest` that fits); a corner that does not exist
//! is refused by name; several corners with one bad one are refused whole.
//! The too-big rule is the one `filleting.rs` names, pinned by
//! `a_value_too_big_is_held_back_and_the_field_offers_the_largest`, and the
//! refusal on a curve by `a_chamfer_on_a_corner_with_a_curve_says_why_it_is_refused`
//! (both in `crates/app/src/screens/viewport/input/corner/tests.rs`).
//!
//! - the three modes, and the file after reload —
//!   `an_equal_chamfer_is_laid_and_named`,
//!   `a_chamfer_in_two_distances_is_laid`, `an_angled_chamfer_is_laid`
//! - one command is one step and one undo —
//!   `several_corners_are_cut_in_one_step_and_undone_whole`
//! - refusals leave everything alone —
//!   `a_chamfer_on_a_curve_is_refused_and_says_why`,
//!   `values_that_make_no_mode_are_refused_by_what_is_wrong`,
//!   `a_chamfer_too_big_for_the_corner_is_refused_with_the_largest`,
//!   `a_corner_that_does_not_exist_is_refused_by_name`,
//!   `one_bad_corner_among_several_refuses_the_whole`

mod a_model_at_work;

use a_model_at_work::corners::{
    a_line_and_an_arc, a_path_with_a_short_end, cuts_in_the_file, last_operations, steps_in_effect,
    two_lines_at_a_corner,
};
use larissa_part::Operation;
use larissa_sketch::{Chamfer, CutShape, PointId};
use serde_json::json;

fn is_near(one: f64, other: f64) -> bool {
    (one - other).abs() < 1e-6
}

#[test]
fn an_equal_chamfer_is_laid_and_named() {
    let mut model = two_lines_at_a_corner();

    let report = model.done(
        "chamfer_corners",
        json!({"sketch": 1, "corners": ["point 2"], "distance": 5.0}),
    );

    assert_eq!(report.made, ["cut 1"]);
    let cuts = cuts_in_the_file(&model);
    assert_eq!(cuts.len(), 1);
    assert_eq!(cuts[0].corner, PointId(2));
    assert!(
        matches!(cuts[0].shape, CutShape::Chamfer(Chamfer::Equal(reach)) if is_near(reach, 5.0)),
        "{:?}",
        cuts[0].shape
    );
    assert!(matches!(
        last_operations(&model)[..],
        [Operation::Chamfer { sketch: 0, .. }]
    ));
}

#[test]
fn a_chamfer_in_two_distances_is_laid() {
    let mut model = two_lines_at_a_corner();

    let report = model.done(
        "chamfer_corners",
        json!({
            "sketch": 1,
            "corners": [{"between": ["line 1", "line 2"]}],
            "first_distance": 5.0,
            "second_distance": 10.0,
        }),
    );

    assert_eq!(report.made, ["cut 1"]);
    let laid = cuts_in_the_file(&model)[0];
    assert!(
        matches!(
            laid.shape,
            CutShape::Chamfer(Chamfer::Sided { first, second })
                if is_near(first, 5.0) && is_near(second, 10.0)
        ),
        "{:?}",
        laid.shape
    );
}

#[test]
fn an_angled_chamfer_is_laid() {
    let mut model = two_lines_at_a_corner();

    model.done(
        "chamfer_corners",
        json!({
            "sketch": 1,
            "corners": [{"between": ["line 1", "line 2"]}],
            "along": 6.0,
            "angle": 30.0,
        }),
    );

    let laid = cuts_in_the_file(&model)[0];
    assert!(
        matches!(
            laid.shape,
            CutShape::Chamfer(Chamfer::Angled { along, degrees })
                if is_near(along, 6.0) && is_near(degrees, 30.0)
        ),
        "{:?}",
        laid.shape
    );
}

#[test]
fn several_corners_are_cut_in_one_step_and_undone_whole() {
    let mut model = a_path_with_a_short_end();
    let before = steps_in_effect(&model);

    let report = model.done(
        "chamfer_corners",
        json!({"sketch": 1, "corners": ["point 2", "point 3"], "distance": 2.0}),
    );

    assert_eq!(report.made, ["cut 1", "cut 2"]);
    assert_eq!(steps_in_effect(&model), before + 1);
    assert_eq!(cuts_in_the_file(&model).len(), 2);

    model.done("undo", json!({}));

    assert_eq!(steps_in_effect(&model), before);
    assert!(cuts_in_the_file(&model).is_empty());
}

#[test]
fn a_chamfer_on_a_curve_is_refused_and_says_why() {
    let mut model = a_line_and_an_arc();

    let said = model.refused(
        "chamfer_corners",
        json!({"sketch": 1, "corners": ["point 2"], "distance": 3.0}),
    );

    assert!(said.contains("curve"), "{said}");
    assert!(
        said.contains("fillet_corners"),
        "it offers no way out: {said}"
    );
}

#[test]
fn values_that_make_no_mode_are_refused_by_what_is_wrong() {
    let mut model = two_lines_at_a_corner();
    let corner = json!(["point 2"]);

    for (extra, said_of) in [
        (json!({}), "distance"),
        (json!({"first_distance": 5.0}), "second_distance"),
        (json!({"along": 5.0}), "angle"),
        (json!({"distance": 5.0, "along": 5.0, "angle": 30.0}), "one"),
        (json!({"distance": -5.0}), "distance"),
        (json!({"along": 5.0, "angle": 0.0}), "angle"),
    ] {
        let mut arguments = json!({"sketch": 1, "corners": corner});
        arguments
            .as_object_mut()
            .expect("an object")
            .extend(extra.as_object().expect("an object").clone());
        let said = model.refused("chamfer_corners", arguments.clone());
        assert!(
            said.contains(said_of),
            "{arguments} was not refused for {said_of}: {said}"
        );
    }
}

#[test]
fn a_chamfer_too_big_for_the_corner_is_refused_with_the_largest() {
    let mut model = two_lines_at_a_corner();

    let said = model.refused(
        "chamfer_corners",
        json!({"sketch": 1, "corners": ["point 2"], "distance": 200.0}),
    );

    assert!(said.contains("too big"), "{said}");
    assert!(said.contains("largest"), "{said}");
}

#[test]
fn a_corner_that_does_not_exist_is_refused_by_name() {
    let mut model = two_lines_at_a_corner();

    for named in ["point 9", "point 1"] {
        let said = model.refused(
            "chamfer_corners",
            json!({"sketch": 1, "corners": [named], "distance": 5.0}),
        );
        assert!(said.contains(named), "{said}");
    }
}

#[test]
fn one_bad_corner_among_several_refuses_the_whole() {
    let mut model = a_path_with_a_short_end();

    let said = model.refused(
        "chamfer_corners",
        json!({"sketch": 1, "corners": ["point 2", "point 3"], "distance": 10.0}),
    );

    assert!(said.contains("too big"), "{said}");
    assert!(cuts_in_the_file(&model).is_empty());
    let said = model.refused(
        "chamfer_corners",
        json!({"sketch": 1, "corners": ["point 2", "point 4"], "distance": 2.0}),
    );
    assert!(said.contains("point 4"), "{said}");
}
