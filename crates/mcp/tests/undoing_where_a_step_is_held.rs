//! Slice 2 of #1370: what `undo`, `redo`, `go_back_to_step` and
//! `compact_history` do while a step is held. `hold` is in `a_step_is_held.rs`.
//!
//! The history is taken back from its end, whoever did what is there. Under a
//! hold a model goes over what was done in what it holds and what a model did,
//! and never over something the user did elsewhere: refused, naming it as
//! `read_part` does, and saying how many can be taken back before it.
//!
//! - its own work is undone and redone, and the hold stays —
//!   `the_model_undoes_and_redoes_what_it_did_there`
//! - `the_last_thing_the_user_did_further_down_is_not_undone`, nor gone back past
//! - `what_the_model_did_since_is_undone_and_no_further`
//! - `what_the_user_undid_further_down_is_not_redone`
//! - compacting writes every step again: `release` it first —
//!   `the_history_is_not_compacted_under_a_hold`

mod a_model_at_work;
mod an_application_running;

use a_model_at_work::at;
use an_application_running::by_hand::{a_circle_in, an_undo};
use an_application_running::either_place::{
    Placed, a_plate_a_square_and_a_slab, answer_of, everywhere, working_at,
};
use an_application_running::says;
use serde_json::json;

/// "circle 1" of sketch 2, which the model holds.
fn draws_a_circle(placed: &mut Placed) {
    placed.done(
        "draw_circle",
        json!({"sketch": 2, "center": at(100.0, 100.0), "radius": 5.0}),
    );
}

fn in_effect(placed: &Placed) -> usize {
    placed.part().history.applied()
}

#[test]
fn the_model_undoes_and_redoes_what_it_did_there() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.holds("sketch 2");
        draws_a_circle(&mut placed);
        placed.done("start_sketch", json!({"plane": "xz"}));

        let undone = placed.done("undo", json!({"times": 2}));

        let place = placed.place();
        let expected = json!([{"kind": "sketch", "step": 10}, {"kind": "circle", "step": 9}]);
        assert_eq!(answer_of(&undone)["undone"], expected, "{place}");
        assert_eq!(working_at(&undone), "sketch 2", "{place}");
        placed.done("redo", json!({}));
        placed.done("redo", json!({}));
        assert_eq!(in_effect(&placed), 10, "{place}");
        assert_eq!(placed.order(), [0, 2, 3, 9, 5, 7], "{place}");
    }
}

#[test]
fn the_last_thing_the_user_did_further_down_is_not_undone() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.holds("sketch 2");
        draws_a_circle(&mut placed);
        placed.by_hand(a_circle_in(2));
        placed.done("describe_part", json!({}));

        for (name, arguments) in [
            ("undo", json!({})),
            ("undo", json!({"times": 2})),
            ("go_back_to_step", json!({"step": 5})),
        ] {
            let said = placed.refused(name, arguments);
            says(&said, &["the user", "step 10: circle, sketch 3"]);
        }
        assert_eq!(in_effect(&placed), 10, "{}", placed.place());
    }
}

#[test]
fn what_the_model_did_since_is_undone_and_no_further() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.holds("sketch 2");
        placed.by_hand(a_circle_in(2));
        placed.done("describe_part", json!({}));
        draws_a_circle(&mut placed);

        let said = placed.refused("undo", json!({"times": 2}));
        says(&said, &["the user", "step 9: circle, sketch 3", "1 can"]);
        placed.done("undo", json!({}));

        assert_eq!(in_effect(&placed), 9, "{}", placed.place());
        let said = placed.refused("undo", json!({}));
        says(&said, &["the user", "step 9: circle, sketch 3"]);
    }
}

#[test]
fn what_the_user_undid_further_down_is_not_redone() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.holds("sketch 2");
        placed.by_hand(a_circle_in(2));
        placed.by_hand(an_undo);
        placed.done("describe_part", json!({}));

        let said = placed.refused("redo", json!({}));

        says(&said, &["the user", "circle, sketch 3"]);
    }
}

#[test]
fn the_history_is_not_compacted_under_a_hold() {
    let [_, mut in_the_file] = everywhere(a_plate_a_square_and_a_slab);
    in_the_file.holds("sketch 2");
    let said = in_the_file.refused("compact_history", json!({}));
    says(&said, &["release", "first"]);
    in_the_file.done("release", json!({}));
    in_the_file.done("compact_history", json!({}));
}
