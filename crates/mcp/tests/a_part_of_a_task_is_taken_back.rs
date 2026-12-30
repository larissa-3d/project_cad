//! The user keeps some of what a model did in a task and takes the rest back:
//! the model is told both, and does not bring it back.
//!
//! #1436, slice 3; its Done when is transcribed in
//! `crates/part/tests/each_undoes_their_own.rs`, what is kept with what in
//! `crates/part/tests/a_part_of_a_model_s_task_is_kept.rs`, and a task taken back
//! whole in `a_task_follows_its_hold.rs`. On the screen and in the file alike:
//!
//! - `the_model_is_told_what_was_taken_back_and_what_was_kept`: once, with the
//!   rest of what the user did; what it did in another task is not said kept, nor
//!   is anything when all of the task is gone, or once it is put back
//! - `its_undo_and_redo_go_through_what_was_kept_alone`
//!
//! Each line is said as the others of what changed, `undone: step 10: …` as
//! before, and beside it, for each step left of a task the user took some of:
//! ```text
//! kept: step 9: circle, sketch 2
//! ```
//! Nothing new goes on the wire: the part says its tasks.

mod a_model_at_work;
mod an_application_running;

use std::collections::BTreeSet;

use a_model_at_work::at;
use a_model_at_work::steps::by_the_user;
use an_application_running::by_hand::a_circle_at;
use an_application_running::either_place::{
    Placed, a_plate_a_square_and_a_slab, answer_of, everywhere,
};
use an_application_running::says;
use larissa_part::PartDocument;
use serde_json::{Value, json};

fn a_circle(along: f64) -> Value {
    json!({"sketch": 2, "center": at(along, 100.0), "radius": 5.0})
}

/// The eight steps of the user's, a circle of the model's in sketch 2, 9, then a
/// task of three more under a hold, 10 to 12.
fn three_circles_under_a_hold() -> [Placed; 2] {
    let mut everywhere = everywhere(|| by_the_user(a_plate_a_square_and_a_slab()));
    for placed in &mut everywhere {
        placed.done("draw_circle", a_circle(100.0));
        placed.holds("sketch 2");
        for along in [200.0, 300.0, 400.0] {
            placed.done("draw_circle", a_circle(along));
        }
        placed.done("release", json!({}));
        assert_eq!(placed.part().history.tasks().len(), 2, "the fixture");
    }
    everywhere
}

fn numbers(part: &PartDocument, steps: &[usize]) -> BTreeSet<u32> {
    let number = |step: &usize| part.history.number_at(step - 1).expect("in the list");
    steps.iter().map(number).collect()
}

fn the_user_takes_back(placed: &Placed, steps: &[usize]) {
    placed.by_hand(|part| {
        let going = numbers(part, steps);
        assert_eq!(part.take_back(&going), Ok(()));
    });
}

fn circles(placed: &Placed) -> usize {
    placed.part().sketches()[1].live_circles().count()
}

#[test]
fn the_model_is_told_what_was_taken_back_and_what_was_kept() {
    for mut placed in three_circles_under_a_hold() {
        let place = placed.place();
        the_user_takes_back(&placed, &[11]);
        placed.by_hand(a_circle_at(2, 100.0));

        let said = placed.refused("draw_circle", a_circle(500.0));

        let told = [
            "undone: step 11: circle, sketch 2",
            "kept: step 10: circle, sketch 2",
            "kept: step 12: circle, sketch 2",
            "step 13: circle, sketch 3",
        ];
        says(&said, &told);
        assert_eq!(said.matches("step ").count(), 4, "{place}: {said}");

        the_user_takes_back(&placed, &[12]);
        let said = placed.refused("draw_circle", a_circle(500.0));
        let told = [
            "undone: step 12: circle, sketch 2",
            "kept: step 10: circle, sketch 2",
        ];
        says(&said, &told);
        assert_eq!(said.matches("step ").count(), 2, "{place}: {said}");

        the_user_takes_back(&placed, &[10]);
        let said = placed.refused("draw_circle", a_circle(500.0));
        says(&said, &["undone: step 10: circle, sketch 2"]);
        assert!(!said.contains("kept"), "{place}, all gone: {said}");

        placed.by_hand(|part| {
            let whole = numbers(part, &[10, 11, 12]);
            assert_eq!(part.put_back(&whole), Ok(()));
        });
        let said = placed.refused("draw_circle", a_circle(500.0));
        says(
            &said,
            &["step 10: circle", "step 11: circle", "step 12: circle"],
        );
        assert!(!said.contains("kept"), "{place}, put back: {said}");
        placed.done("draw_circle", a_circle(500.0));
        assert_eq!(circles(&placed), 5, "{place}");
    }
}

#[test]
fn its_undo_and_redo_go_through_what_was_kept_alone() {
    for mut placed in three_circles_under_a_hold() {
        let place = placed.place();
        the_user_takes_back(&placed, &[11]);
        let said = placed.refused("redo", json!({}));
        says(
            &said,
            &["undone: step 11: circle, sketch 2", "kept: step 10"],
        );

        let said = placed.refused("redo", json!({}));

        says(&said, &["the user", "circle, sketch 2"]);
        let undone = placed.done("undo", json!({"times": 2}));
        let expected = json!([{"kind": "circle", "step": 12}, {"kind": "circle", "step": 10}]);
        assert_eq!(answer_of(&undone)["undone"], expected, "{place}");
        assert_eq!(answer_of(&undone)["steps_to_redo"], 2, "{place}");
        placed.done("redo", json!({}));
        placed.done("redo", json!({}));
        let said = placed.refused("redo", json!({}));
        says(&said, &["the user", "circle, sketch 2"]);
        assert_eq!(circles(&placed), 3, "{place}");
    }
}
