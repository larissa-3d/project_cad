//! What the user undid is compared with what a model sends as each was written,
//! and a variable deleted is said to be. The Done when of #1371 is transcribed in
//! `what_the_user_undid_is_not_done_again.rs`.
//!
//! - `a_formula_is_the_same_whatever_its_variable_is_worth_since`, a known limit:
//!   an extrusion by `h` undone, then `h` changed, is refused still, and one by
//!   what `h` was worth is let through
//! - `the_deletion_of_a_variable_is_said_to_be_one`

mod a_model_at_work;
mod an_application_running;

use std::collections::BTreeSet;

use a_model_at_work::steps::by_the_user;
use an_application_running::either_place::{Placed, a_plate_a_square_and_a_slab, everywhere};
use an_application_running::says;
use larissa_part::VariableChange;
use serde_json::{Value, json};

/// The eight steps by hand, then the variable `h`, 10, as the model reads it.
fn with_a_variable() -> [Placed; 2] {
    everywhere(|| by_the_user(a_plate_a_square_and_a_slab())).map(|mut placed| {
        placed.by_hand(|part| {
            let added = VariableChange::Added {
                name: "h".to_string(),
                formula: 10.0.into(),
            };
            part.change_variable(added).expect("nothing to refuse");
        });
        placed.done("describe_part", json!({}));
        placed
    })
}

/// The last thing done is the user's to take out, and the model is told of it.
fn the_user_takes_it_out(placed: &mut Placed) {
    placed.by_hand(|part| {
        let last = part.history.operations().len() - 1;
        let last = part.history.number_at(last).expect("in the list");
        assert_eq!(part.take_back(&BTreeSet::from([last])), Ok(()));
    });
    placed.done("describe_part", json!({}));
}

fn raised_by(distance: Value) -> Value {
    json!({"sketch": 2, "distance": distance, "mode": "cut"})
}

#[test]
fn a_formula_is_the_same_whatever_its_variable_is_worth_since() {
    for mut placed in with_a_variable() {
        placed.done("extrude", raised_by(json!("h")));
        the_user_takes_it_out(&mut placed);
        placed.by_hand(|part| {
            let (variable, _) = part.variables().live().next().expect("the variable");
            let changed = VariableChange::Edited {
                variable,
                name: "h".to_string(),
                formula: 7.0.into(),
            };
            part.change_variable(changed).expect("nothing to refuse");
        });
        placed.done("describe_part", json!({}));

        let said = placed.refused("extrude", raised_by(json!("h")));

        says(&said, &["the user undid your extrusion of sketch 2"]);
        placed.done("extrude", raised_by(json!(10.0)));
    }
}

#[test]
fn the_deletion_of_a_variable_is_said_to_be_one() {
    for mut placed in with_a_variable() {
        placed.done("delete_variable", json!({"name": "h"}));
        the_user_takes_it_out(&mut placed);

        let said = placed.refused("delete_variable", json!({"name": "h"}));

        says(&said, &["the user undid your deletion of variable h"]);
    }
}
