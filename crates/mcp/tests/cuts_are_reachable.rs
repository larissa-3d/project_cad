//! What a model can do with a corner cut once it is there, as it can by hand:
//! measure from its points, hold a point to them, make a line tangent to a
//! fillet, and erase it.
//!
//! The points a cut offers are named `"cut 1 centre"` (a fillet's centre, a
//! chamfer has none), `"cut 1 first"` (where it meets the side named first)
//! and `"cut 1 second"`. They are accepted wherever a point is, in `of` of
//! `set_dimension` and of `add_rule coincident`: as by hand, a point is laid
//! on the cut's point and held there, in the same step as the dimension or the
//! rule. `"cut 1"` is accepted in `of` of `add_rule tangent` (a fillet only)
//! and in `of` of `erase`.
//!
//! - a dimension measured from a cut's point, in one step with the point it
//!   lays —
//!   `a_dimension_is_measured_from_the_centre_of_a_fillet_in_one_step`
//! - a point made one with a cut's point —
//!   `a_point_is_held_to_the_centre_of_a_fillet`
//! - a line tangent to a fillet —
//!   `a_line_is_made_tangent_to_a_fillet`
//! - a cut erased —
//!   `a_cut_is_erased_and_the_lines_stay`
//! - a point a cut does not offer is refused by name —
//!   `a_chamfer_has_no_centre`, `a_cut_that_is_not_there_has_no_points`

mod a_model_at_work;

use a_model_at_work::a_drawing::rules_of;
use a_model_at_work::corners::{
    cuts_in_the_file, last_operations, steps_in_effect, two_lines_at_a_corner,
};
use a_model_at_work::{Model, at, line};
use larissa_part::Operation;
use larissa_sketch::{CornerCutId, CutPoint, Support};
use serde_json::json;

fn a_rounded_corner() -> Model {
    let mut model = two_lines_at_a_corner();
    model.done(
        "fillet_corners",
        json!({"sketch": 1, "corners": ["point 2"], "radius": 5.0}),
    );
    model
}

#[test]
fn a_dimension_is_measured_from_the_centre_of_a_fillet_in_one_step() {
    let mut model = a_rounded_corner();
    let before = steps_in_effect(&model);

    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["cut 1 centre", "point 1"], "value": 38.0}),
    );

    assert_eq!(steps_in_effect(&model), before + 1);
    let parts = last_operations(&model);
    assert!(
        matches!(
            &parts[..],
            [Operation::AddPoint { on, .. }, Operation::SetDimension { .. }]
                if on[..] == [Support::CutPoint(CornerCutId(0), CutPoint::Centre)]
        ),
        "the step is {parts:?}"
    );
    let sketch = model.describe(1);
    assert_eq!(sketch["dimensions"].as_array().expect("a list").len(), 1);

    model.done("undo", json!({}));

    assert_eq!(
        steps_in_effect(&model),
        before,
        "one undo takes the point too"
    );
    assert_eq!(
        model.describe(1)["points"],
        a_rounded_corner().describe(1)["points"]
    );
}

#[test]
fn a_point_is_held_to_the_centre_of_a_fillet() {
    let mut model = a_rounded_corner();
    let free = model
        .done("draw_point", json!({"sketch": 1, "at": at(80.0, 80.0)}))
        .made
        .remove(0);
    let before = steps_in_effect(&model);

    model.done(
        "add_rule",
        json!({"sketch": 1, "rule": "coincident", "of": [free, "cut 1 centre"]}),
    );

    assert_eq!(steps_in_effect(&model), before + 1);
    let rules = rules_of(&model.describe(1));
    assert_eq!(rules.len(), 1, "{rules:?}");
    assert_eq!(rules[0]["rule"], "at_cut");
    assert!(
        rules[0]["of"].to_string().contains("cut 1"),
        "the rule does not name the cut: {rules:?}"
    );
}

#[test]
fn a_line_is_made_tangent_to_a_fillet() {
    let mut model = a_rounded_corner();
    model.done("draw_line", line((60.0, 50.0), (90.0, 50.0)));
    let before = steps_in_effect(&model);

    model.done(
        "add_rule",
        json!({"sketch": 1, "rule": "tangent", "of": ["cut 1", "line 3"]}),
    );

    assert_eq!(steps_in_effect(&model), before + 1);
    let rules = rules_of(&model.describe(1));
    assert_eq!(rules.len(), 1, "{rules:?}");
    assert_eq!(rules[0]["rule"], "tangent");
    assert!(matches!(
        last_operations(&model)[..],
        [Operation::Constrain { .. }]
    ));
}

#[test]
fn a_cut_is_erased_and_the_lines_stay() {
    let mut model = a_rounded_corner();
    let before = steps_in_effect(&model);

    let report = model.done("erase", json!({"sketch": 1, "of": ["cut 1"]}));

    assert_eq!(report.answer, Some(json!({"erased": ["cut 1"]})));
    assert_eq!(steps_in_effect(&model), before + 1);
    assert!(cuts_in_the_file(&model).is_empty());
    assert_eq!(
        model.describe(1)["lines"].as_array().expect("a list").len(),
        2
    );

    model.done("undo", json!({}));

    assert_eq!(cuts_in_the_file(&model).len(), 1);
}

#[test]
fn a_chamfer_has_no_centre() {
    let mut model = two_lines_at_a_corner();
    model.done(
        "chamfer_corners",
        json!({"sketch": 1, "corners": ["point 2"], "distance": 5.0}),
    );

    let said = model.refused(
        "set_dimension",
        json!({"sketch": 1, "of": ["cut 1 centre", "point 1"], "value": 38.0}),
    );
    assert!(said.contains("cut 1 centre"), "{said}");

    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["cut 1 first", "point 1"], "value": 38.0}),
    );
}

#[test]
fn a_cut_that_is_not_there_has_no_points() {
    let mut model = a_rounded_corner();

    let said = model.refused(
        "set_dimension",
        json!({"sketch": 1, "of": ["cut 4 centre", "point 1"], "value": 38.0}),
    );
    assert!(said.contains("cut 4"), "{said}");
    let said = model.refused(
        "add_rule",
        json!({"sketch": 1, "rule": "tangent", "of": ["cut 4", "line 1"]}),
    );
    assert!(said.contains("cut 4"), "{said}");
}
