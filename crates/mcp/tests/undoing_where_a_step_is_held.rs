//! Slice 2 of #1370: what `undo`, `redo` and `go_back_to_step`
//! do while a step is held. `hold` is in `a_step_is_held.rs`.
//!
//! A model takes back its own work, wherever it stands (#1436; without a hold
//! too, and the whole of it, in `a_model_undoes_its_own.rs`). Before, the history
//! was taken back from its end, whoever did what was there, and what the user did
//! elsewhere had the undo refused. Going back to a step still crosses all that
//! comes after it: refused, naming the user's as `read_part` does.
//!
//! - its own work is undone and redone, and the hold stays —
//!   `the_model_undoes_and_redoes_what_it_did_there`
//! - `what_the_user_did_further_down_is_left_and_not_gone_back_past`, which was
//!   `the_last_thing_the_user_did_further_down_is_not_undone`
//! - what it did before it held the step is of another task, and stays (#1436,
//!   slice 2; whole in `a_task_follows_its_hold.rs`) —
//!   `an_undo_goes_no_further_than_the_hold`, which was
//!   `an_undo_of_several_leaves_what_the_user_did_between`
//! - `what_the_user_undid_further_down_is_not_redone`

mod a_model_at_work;
mod an_application_running;

use a_model_at_work::at;
use an_application_running::by_hand::{a_circle_in, an_undo};
use an_application_running::either_place::{
    PLATE, Placed, SLAB, a_plate_a_square_and_a_slab, answer_of, everywhere, working_at,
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
    placed.part().history.in_effect().count()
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
fn what_the_user_did_further_down_is_left_and_not_gone_back_past() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        let place = placed.place();
        placed.holds("sketch 2");
        draws_a_circle(&mut placed);
        placed.by_hand(a_circle_in(2));
        placed.done("describe_part", json!({}));

        for step in [5, 9] {
            let said = placed.refused("go_back_to_step", json!({ "step": step }));
            says(&said, &["the user", "step 10: circle, sketch 3"]);
        }
        let undone = placed.done("undo", json!({}));

        let expected = json!([{"kind": "circle", "step": 9}]);
        assert_eq!(answer_of(&undone)["undone"], expected, "{place}");
        assert_eq!(working_at(&undone), "sketch 2", "{place}");
        let circles = |sketch: usize| placed.part().sketches()[sketch].live_circles().count();
        assert_eq!([circles(1), circles(2)], [0, 1], "{place}");
    }
}

#[test]
fn an_undo_goes_no_further_than_the_hold() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        let place = placed.place();
        placed.holds("sketch 2");
        placed.by_hand(a_circle_in(2));
        placed.done("describe_part", json!({}));
        draws_a_circle(&mut placed);

        let said = placed.refused("undo", json!({"times": 2}));
        says(&said, &["1 can"]);
        let undone = placed.done("undo", json!({}));

        let expected = json!([{"kind": "circle", "step": 10}]);
        assert_eq!(answer_of(&undone)["undone"], expected, "{place}");
        assert_eq!(in_effect(&placed), 9, "{place}: the rectangle stays");
        assert!((placed.volume() - PLATE - SLAB).abs() < 1e-6, "{place}");
        let circles = placed.part().sketches()[2].live_circles().count();
        assert_eq!(circles, 1, "{place}: the user's");
        let said = placed.refused("undo", json!({}));
        says(&said, &["0 can"]);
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
