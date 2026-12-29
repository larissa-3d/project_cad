//! A model rounds corners with `fillet_corners`, as the application's Congé
//! does on the corners clicked.
//!
//! Arguments of `fillet_corners`: `sketch`; `corners`, a list, each one named
//! by its point (`"point 2"`, where two sides meet) or by its two sides
//! (`{"between": ["line 1", "line 2"]}`, with `"at": "point 2"` added when the
//! two sides meet at both their ends); `radius`, in millimetres, a number or a
//! formula text; `construction`, optional, false when left out. The report
//! says `made`: one name per corner, `"cut 1"`, `"cut 2"`, in the order the
//! corners were given, as `erase` and the commands that change a cut take
//! them.
//!
//! A value that does not fit is refused whole, as the application holds it
//! back: the sentence says `too big` and gives the largest radius that fits
//! (`largest`). A corner that is not one (an end, a name that is no point, a
//! point where more than two sides end), a radius of nothing or less, and
//! several corners where one cannot be rounded are refused by name, and
//! nothing is laid for the others.
//!
//! The rule that a value is too big lives today only in the application, in
//! `Sketch::fitting_share_at`, called from `corner/laying.rs::held_back`; it
//! is pinned by the by-hand tests
//! `a_value_too_big_is_held_back_and_the_field_offers_the_largest` and
//! `a_fillet_too_big_beside_an_arc_is_held_back_and_the_field_offers_the_largest`
//! in `crates/app/src/screens/viewport/input/corner/tests.rs`, and by the
//! `fitting_share_at` tests of `larissa_sketch`.
//!
//! - what is made, and the file after reload —
//!   `a_corner_is_rounded_and_named_in_the_report`,
//!   `a_corner_named_by_its_two_sides_is_rounded`,
//!   `a_fillet_beside_an_arc_is_laid`, `a_fillet_can_be_construction`
//! - one command is one step and one undo —
//!   `several_corners_are_rounded_in_one_step_and_undone_whole`
//! - what is refused leaves everything alone —
//!   `a_corner_that_does_not_exist_is_refused_by_name`,
//!   `a_value_too_big_for_the_corner_is_refused_with_the_largest`,
//!   `a_radius_of_nothing_is_refused`,
//!   `one_bad_corner_among_several_refuses_the_whole`,
//!   `one_corner_too_tight_among_several_refuses_the_whole`

mod a_model_at_work;

use a_model_at_work::corners::{
    a_line_and_an_arc, a_path_with_a_short_end, cuts_in_the_file, last_operations, steps_in_effect,
    two_lines_at_a_corner,
};
use larissa_part::Operation;
use larissa_sketch::{CutShape, PointId};
use serde_json::json;

fn is_a_fillet_of(radius: f64, shape: CutShape) -> bool {
    matches!(shape, CutShape::Fillet { radius: laid } if (laid - radius).abs() < 1e-6)
}

#[test]
fn a_corner_is_rounded_and_named_in_the_report() {
    let mut model = two_lines_at_a_corner();

    let report = model.done(
        "fillet_corners",
        json!({"sketch": 1, "corners": ["point 2"], "radius": 5.0}),
    );

    assert_eq!(report.made, ["cut 1"]);
    let cuts = cuts_in_the_file(&model);
    assert_eq!(cuts.len(), 1, "the file holds {cuts:?}");
    assert_eq!(cuts[0].corner, PointId(2));
    assert!(is_a_fillet_of(5.0, cuts[0].shape), "{:?}", cuts[0].shape);
    assert!(!cuts[0].construction);
    assert!(matches!(
        last_operations(&model)[..],
        [Operation::Fillet { sketch: 0, .. }]
    ));
}

#[test]
fn a_corner_named_by_its_two_sides_is_rounded() {
    let mut model = two_lines_at_a_corner();

    let report = model.done(
        "fillet_corners",
        json!({"sketch": 1, "corners": [{"between": ["line 1", "line 2"]}], "radius": 5.0}),
    );

    assert_eq!(report.made, ["cut 1"]);
    assert_eq!(cuts_in_the_file(&model)[0].corner, PointId(2));
}

#[test]
fn a_fillet_beside_an_arc_is_laid() {
    let mut model = a_line_and_an_arc();

    let report = model.done(
        "fillet_corners",
        json!({"sketch": 1, "corners": ["point 2"], "radius": 3.0}),
    );

    assert_eq!(report.made, ["cut 1"]);
    assert!(is_a_fillet_of(3.0, cuts_in_the_file(&model)[0].shape));
}

#[test]
fn a_fillet_can_be_construction() {
    let mut model = two_lines_at_a_corner();

    model.done(
        "fillet_corners",
        json!({"sketch": 1, "corners": ["point 2"], "radius": 5.0, "construction": true}),
    );

    assert!(cuts_in_the_file(&model)[0].construction);
}

#[test]
fn several_corners_are_rounded_in_one_step_and_undone_whole() {
    let mut model = a_path_with_a_short_end();
    let before = steps_in_effect(&model);

    let report = model.done(
        "fillet_corners",
        json!({"sketch": 1, "corners": ["point 2", "point 3"], "radius": 2.0}),
    );

    assert_eq!(report.made, ["cut 1", "cut 2"]);
    assert_eq!(steps_in_effect(&model), before + 1, "one command, one step");
    let cuts = cuts_in_the_file(&model);
    assert_eq!(cuts.len(), 2);
    assert!(
        cuts.iter().all(|cut| is_a_fillet_of(2.0, cut.shape)),
        "{cuts:?}"
    );

    model.done("undo", json!({}));

    assert_eq!(steps_in_effect(&model), before);
    assert!(cuts_in_the_file(&model).is_empty(), "one undo takes both");
}

#[test]
fn a_corner_that_does_not_exist_is_refused_by_name() {
    let mut model = two_lines_at_a_corner();

    for (corner, named) in [
        (json!("point 9"), "point 9"),
        (json!("point 1"), "point 1"),
        (json!("line 1"), "line 1"),
    ] {
        let said = model.refused(
            "fillet_corners",
            json!({"sketch": 1, "corners": [corner], "radius": 5.0}),
        );
        assert!(
            said.contains(named),
            "the sentence does not name {named}: {said}"
        );
    }
    let said = model.refused(
        "fillet_corners",
        json!({"sketch": 1, "corners": [{"between": ["line 1", "line 7"]}], "radius": 5.0}),
    );
    assert!(said.contains("line 7"), "{said}");
}

#[test]
fn a_value_too_big_for_the_corner_is_refused_with_the_largest() {
    let mut model = two_lines_at_a_corner();

    let said = model.refused(
        "fillet_corners",
        json!({"sketch": 1, "corners": ["point 2"], "radius": 200.0}),
    );

    assert!(said.contains("too big"), "{said}");
    assert!(
        said.contains("largest"),
        "the sentence offers no radius that fits: {said}"
    );
}

#[test]
fn a_radius_of_nothing_is_refused() {
    let mut model = two_lines_at_a_corner();

    for radius in [0.0, -3.0] {
        model.refused(
            "fillet_corners",
            json!({"sketch": 1, "corners": ["point 2"], "radius": radius}),
        );
    }
}

#[test]
fn one_bad_corner_among_several_refuses_the_whole() {
    let mut model = two_lines_at_a_corner();

    let said = model.refused(
        "fillet_corners",
        json!({"sketch": 1, "corners": ["point 2", "point 3"], "radius": 5.0}),
    );

    assert!(said.contains("point 3"), "{said}");
    assert!(cuts_in_the_file(&model).is_empty());
}

#[test]
fn one_corner_too_tight_among_several_refuses_the_whole() {
    let mut model = a_path_with_a_short_end();

    let said = model.refused(
        "fillet_corners",
        json!({"sketch": 1, "corners": ["point 2", "point 3"], "radius": 10.0}),
    );

    assert!(said.contains("too big"), "{said}");
    assert!(cuts_in_the_file(&model).is_empty());
}
