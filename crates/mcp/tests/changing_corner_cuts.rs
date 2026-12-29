//! A model changes the fillets and chamfers it laid: new values, construction
//! or outline, the other side of a chamfer, or the cut taken off, as the
//! application does from the selection of a cut.
//!
//! Arguments: `change_corner_cut`: `sketch`; `cut`, `"cut 1"` as `fillet_corners`
//! and `chamfer_corners` reported it; then either the values of the cut's own
//! kind, named as the command that laid it names them (`radius` for a fillet;
//! `distance`, or `first_distance` and `second_distance`, or `along` and `angle`
//! for a chamfer in the mode it was laid in), or `construction`, a boolean.
//! The values change every cut laid by the same command, as they do by hand;
//! the report says `{changed: [..]}`, the names of the cuts that took them
//! (`answer`). Values of another kind than the cut's (a `radius` for a
//! chamfer), neither values nor `construction`, a `construction` the cut
//! already has, and a value too big (`too big`, `largest`) are refused.
//! `remove_corner_cuts`: `sketch`, `cuts`, a list of names: the corners are
//! sharp again. `swap_chamfer_sides`: `sketch`, `cut`: the chamfer measures
//! from its other side; an equal chamfer and a fillet have none to swap and
//! are refused, saying so. A cut that is gone (taken off, or erased) is refused
//! by name by all three.
//!
//! - new values, in place, for the whole group —
//!   `a_fillet_takes_a_new_radius_in_one_step`,
//!   `the_cuts_laid_together_change_together`,
//!   `a_chamfer_takes_new_values_in_its_own_mode`
//! - construction —
//!   `a_cut_is_switched_to_construction_and_back`
//! - taking off —
//!   `cuts_are_taken_off_in_one_step_and_the_corner_is_sharp_again`
//! - swapping —
//!   `a_chamfer_swaps_its_sides`
//! - refusals leave everything alone —
//!   `values_that_do_not_fit_the_cut_are_refused`,
//!   `a_cut_that_is_gone_is_refused_by_name`,
//!   `a_swap_that_changes_nothing_is_refused`,
//!   `taking_off_with_one_bad_name_refuses_the_whole`

mod a_model_at_work;

use a_model_at_work::Model;
use a_model_at_work::corners::{
    a_path_with_a_short_end, cuts_in_the_file, last_operations, steps_in_effect,
    two_lines_at_a_corner,
};
use larissa_part::Operation;
use larissa_part::history::CutChange;
use larissa_sketch::{Chamfer, CutShape};
use serde_json::json;

fn is_near(one: f64, other: f64) -> bool {
    (one - other).abs() < 1e-6
}

fn a_fillet() -> Model {
    let mut model = two_lines_at_a_corner();
    model.done(
        "fillet_corners",
        json!({"sketch": 1, "corners": ["point 2"], "radius": 5.0}),
    );
    model
}

fn a_sided_chamfer() -> Model {
    let mut model = two_lines_at_a_corner();
    model.done(
        "chamfer_corners",
        json!({
            "sketch": 1,
            "corners": [{"between": ["line 1", "line 2"]}],
            "first_distance": 5.0,
            "second_distance": 10.0,
        }),
    );
    model
}

fn an_equal_chamfer() -> Model {
    let mut model = two_lines_at_a_corner();
    model.done(
        "chamfer_corners",
        json!({"sketch": 1, "corners": ["point 2"], "distance": 5.0}),
    );
    model
}

#[test]
fn a_fillet_takes_a_new_radius_in_one_step() {
    let mut model = a_fillet();
    let before = steps_in_effect(&model);

    let report = model.done(
        "change_corner_cut",
        json!({"sketch": 1, "cut": "cut 1", "radius": 8.0}),
    );

    assert_eq!(report.answer, Some(json!({"changed": ["cut 1"]})));
    assert!(report.made.is_empty());
    assert_eq!(steps_in_effect(&model), before + 1);
    let cuts = cuts_in_the_file(&model);
    assert_eq!(cuts.len(), 1, "a change makes no new cut");
    assert!(matches!(cuts[0].shape, CutShape::Fillet { radius } if is_near(radius, 8.0)));
    assert!(matches!(
        last_operations(&model)[..],
        [Operation::CutChange(CutChange::Reshape { sketch: 0, .. })]
    ));

    model.done("undo", json!({}));

    assert_eq!(steps_in_effect(&model), before);
    assert!(
        matches!(cuts_in_the_file(&model)[0].shape, CutShape::Fillet { radius } if is_near(radius, 5.0))
    );
}

#[test]
fn the_cuts_laid_together_change_together() {
    let mut model = a_path_with_a_short_end();
    model.done(
        "fillet_corners",
        json!({"sketch": 1, "corners": ["point 2", "point 3"], "radius": 2.0}),
    );

    let report = model.done(
        "change_corner_cut",
        json!({"sketch": 1, "cut": "cut 1", "radius": 3.0}),
    );

    assert_eq!(report.answer, Some(json!({"changed": ["cut 1", "cut 2"]})));
    assert!(
        cuts_in_the_file(&model)
            .iter()
            .all(|cut| matches!(cut.shape, CutShape::Fillet { radius } if is_near(radius, 3.0)))
    );
}

#[test]
fn a_chamfer_takes_new_values_in_its_own_mode() {
    let mut model = a_sided_chamfer();

    model.done(
        "change_corner_cut",
        json!({
            "sketch": 1,
            "cut": "cut 1",
            "first_distance": 7.0,
            "second_distance": 3.0,
        }),
    );

    assert!(matches!(
        cuts_in_the_file(&model)[0].shape,
        CutShape::Chamfer(Chamfer::Sided { first, second })
            if is_near(first, 7.0) && is_near(second, 3.0)
    ));
    let mut equal = an_equal_chamfer();
    equal.done(
        "change_corner_cut",
        json!({"sketch": 1, "cut": "cut 1", "distance": 9.0}),
    );
    assert!(matches!(
        cuts_in_the_file(&equal)[0].shape,
        CutShape::Chamfer(Chamfer::Equal(reach)) if is_near(reach, 9.0)
    ));
}

#[test]
fn a_cut_is_switched_to_construction_and_back() {
    let mut model = a_fillet();
    let before = steps_in_effect(&model);

    model.done(
        "change_corner_cut",
        json!({"sketch": 1, "cut": "cut 1", "construction": true}),
    );

    assert!(cuts_in_the_file(&model)[0].construction);
    assert_eq!(steps_in_effect(&model), before + 1);
    assert!(matches!(
        last_operations(&model)[..],
        [Operation::CutChange(CutChange::Construction {
            sketch: 0,
            construction: true,
            ..
        })]
    ));

    model.done(
        "change_corner_cut",
        json!({"sketch": 1, "cut": "cut 1", "construction": false}),
    );
    assert!(!cuts_in_the_file(&model)[0].construction);
}

#[test]
fn values_that_do_not_fit_the_cut_are_refused() {
    let mut model = a_fillet();
    let mut chamfered = an_equal_chamfer();

    for (arguments, said_of) in [
        (json!({"cut": "cut 1"}), "construction"),
        (json!({"cut": "cut 1", "distance": 5.0}), "radius"),
        (json!({"cut": "cut 1", "radius": 200.0}), "too big"),
        (json!({"cut": "cut 1", "radius": 0.0}), "radius"),
        (
            json!({"cut": "cut 1", "construction": false}),
            "construction",
        ),
    ] {
        let mut asked = json!({"sketch": 1});
        asked
            .as_object_mut()
            .expect("an object")
            .extend(arguments.as_object().expect("an object").clone());
        let said = model.refused("change_corner_cut", asked.clone());
        assert!(said.contains(said_of), "{asked}: {said}");
    }
    let said = chamfered.refused(
        "change_corner_cut",
        json!({"sketch": 1, "cut": "cut 1", "radius": 5.0}),
    );
    assert!(said.contains("chamfer"), "{said}");
    let said = chamfered.refused(
        "change_corner_cut",
        json!({"sketch": 1, "cut": "cut 1", "first_distance": 3.0, "second_distance": 4.0}),
    );
    assert!(
        said.contains("equal"),
        "the cut is equal, not in two sides: {said}"
    );
}

#[test]
fn cuts_are_taken_off_in_one_step_and_the_corner_is_sharp_again() {
    let mut model = a_path_with_a_short_end();
    model.done(
        "chamfer_corners",
        json!({"sketch": 1, "corners": ["point 2", "point 3"], "distance": 2.0}),
    );
    let before = steps_in_effect(&model);

    let report = model.done(
        "remove_corner_cuts",
        json!({"sketch": 1, "cuts": ["cut 1", "cut 2"]}),
    );

    assert_eq!(report.answer, Some(json!({"removed": ["cut 1", "cut 2"]})));
    assert_eq!(steps_in_effect(&model), before + 1);
    assert!(cuts_in_the_file(&model).is_empty());
    assert!(matches!(
        last_operations(&model)[..],
        [Operation::CutChange(CutChange::TakeOff { sketch: 0, .. })]
    ));

    model.done("undo", json!({}));

    assert_eq!(cuts_in_the_file(&model).len(), 2, "one undo puts both back");
}

#[test]
fn a_chamfer_swaps_its_sides() {
    let mut model = a_sided_chamfer();
    let before = steps_in_effect(&model);
    let [first, second] = cuts_in_the_file(&model)[0].sides;

    let report = model.done("swap_chamfer_sides", json!({"sketch": 1, "cut": "cut 1"}));

    assert!(report.made.is_empty());
    assert_eq!(steps_in_effect(&model), before + 1);
    assert_eq!(cuts_in_the_file(&model)[0].sides, [second, first]);
    assert!(matches!(
        last_operations(&model)[..],
        [Operation::CutChange(CutChange::SwapSides { sketch: 0, .. })]
    ));

    model.done("undo", json!({}));
    assert_eq!(cuts_in_the_file(&model)[0].sides, [first, second]);
}

#[test]
fn a_swap_that_changes_nothing_is_refused() {
    let mut equal = an_equal_chamfer();
    let said = equal.refused("swap_chamfer_sides", json!({"sketch": 1, "cut": "cut 1"}));
    assert!(said.contains("equal"), "{said}");

    let mut round = a_fillet();
    let said = round.refused("swap_chamfer_sides", json!({"sketch": 1, "cut": "cut 1"}));
    assert!(said.contains("fillet"), "{said}");
}

#[test]
fn a_cut_that_is_gone_is_refused_by_name() {
    let mut model = a_sided_chamfer();
    model.done(
        "remove_corner_cuts",
        json!({"sketch": 1, "cuts": ["cut 1"]}),
    );

    for (name, arguments) in [
        (
            "change_corner_cut",
            json!({"cut": "cut 1", "first_distance": 2.0, "second_distance": 2.0}),
        ),
        (
            "change_corner_cut",
            json!({"cut": "cut 1", "construction": true}),
        ),
        ("swap_chamfer_sides", json!({"cut": "cut 1"})),
        ("remove_corner_cuts", json!({"cuts": ["cut 1"]})),
        ("swap_chamfer_sides", json!({"cut": "cut 7"})),
    ] {
        let mut asked = json!({"sketch": 1});
        asked
            .as_object_mut()
            .expect("an object")
            .extend(arguments.as_object().expect("an object").clone());
        let said = model.refused(name, asked);
        assert!(
            said.contains("cut 1") || said.contains("cut 7"),
            "{name}: the sentence does not name the cut: {said}"
        );
    }
}

#[test]
fn taking_off_with_one_bad_name_refuses_the_whole() {
    let mut model = a_fillet();

    let said = model.refused(
        "remove_corner_cuts",
        json!({"sketch": 1, "cuts": ["cut 1", "cut 2"]}),
    );
    assert!(said.contains("cut 2"), "{said}");
    model.refused("remove_corner_cuts", json!({"sketch": 1, "cuts": []}));
    assert_eq!(cuts_in_the_file(&model).len(), 1);
}
