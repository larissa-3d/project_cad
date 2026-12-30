//! What a model does from `hold` to `release` is one task of the part, one block
//! in the history of the user, whom it belongs to take it back.
//!
//! #1436, slice 2; its Done when is transcribed in
//! `crates/part/tests/each_undoes_their_own.rs`, what a task is in
//! `crates/part/tests/a_model_s_task_is_one_block.rs`. On the screen and in the
//! file alike:
//!
//! - `what_is_done_under_a_hold_is_one_task`: the user working in between, what a
//!   command puts in after the step held, and an undo and what comes in its place
//!   included; `release` ends it, and so the next `hold`, of the same step too,
//!   begins another
//! - `with_no_hold_a_task_ends_with_what_the_user_does`
//! - its `undo` and `redo` go through the task of the hold alone, what it did
//!   before staying: `an_undo_stays_in_the_task_of_the_hold`
//! - the user takes a task back: told once as undone, whichever command comes
//!   first, and its `redo` does not bring it back, saying whose it is; put back,
//!   it is told as done —
//!   `a_task_the_user_took_back_is_told_and_stays_out`
//! - what the model had undone of it before is not told, being no news, and stays
//!   out with it: neither `redo` nor `go_back_to_step` brings it back, each saying
//!   whose it is; put back, the model may redo it —
//!   `a_step_the_model_had_undone_stays_out_with_the_task_taken_back`
//!
//! A model counts the steps as they were made, wherever the list shows them: no
//! number of `describe_part` moves. What it is told is what it was in slice 1,
//! and `Held` has the two cases it had: the task goes beside it. On the screen,
//! the hold of a command that lands is laid again over the one there, and not
//! after it was let go of, which would end the task. A hold taken in the file and
//! then laid on a screen begins a task there.

mod a_model_at_work;
mod an_application_running;

use std::collections::BTreeSet;

use a_model_at_work::steps::by_the_user;
use a_model_at_work::{Model, at};
use an_application_running::by_hand::a_circle_at;
use an_application_running::either_place::{
    Placed, a_plate_a_square_and_a_slab, answer_of, everywhere,
};
use an_application_running::says;
use serde_json::json;

/// The eight steps, all by hand: sketch 2, by step 4, is what is held.
fn the_user_s_part() -> Model {
    by_the_user(a_plate_a_square_and_a_slab())
}

const THE_STEP: usize = 4;

fn draws(placed: &mut Placed, along: f64) {
    placed.done(
        "draw_circle",
        json!({"sketch": 2, "center": at(along, 100.0), "radius": 5.0}),
    );
}

/// The user draws in sketch 3, and the model is told.
fn the_user_draws(placed: &mut Placed, along: f64) {
    placed.by_hand(a_circle_at(2, along));
    placed.done("describe_part", json!({}));
}

/// The tasks, each by the step it held and its own steps, as they are counted.
fn tasks(placed: &Placed) -> Vec<(Option<usize>, Vec<usize>)> {
    let part = placed.part();
    let history = &part.history;
    let step = |number: u32| history.position_of(number).expect("in the list") + 1;
    let tasks = history.tasks().iter();
    tasks
        .map(|task| {
            let steps = task.operations.iter().map(|one| step(*one));
            (task.after.map(step), steps.collect())
        })
        .collect()
}

#[test]
fn what_is_done_under_a_hold_is_one_task() {
    for mut placed in everywhere(the_user_s_part) {
        let place = placed.place();
        placed.holds("sketch 2");
        draws(&mut placed, 100.0);
        the_user_draws(&mut placed, 100.0);
        draws(&mut placed, 200.0);
        placed.done("start_sketch", json!({"plane": "xz"}));
        draws(&mut placed, 300.0);
        placed.done("undo", json!({}));
        draws(&mut placed, 400.0);
        let first = (Some(THE_STEP), vec![9, 11, 12, 13]);
        assert_eq!(tasks(&placed), std::slice::from_ref(&first), "{place}");

        the_user_draws(&mut placed, 200.0);
        placed.done("release", json!({}));
        placed.holds("sketch 2");
        assert_eq!(
            tasks(&placed),
            std::slice::from_ref(&first),
            "{place}: nothing done yet"
        );
        draws(&mut placed, 500.0);

        let second = (Some(THE_STEP), vec![15]);
        assert_eq!(tasks(&placed), [first, second], "{place}, held again");
    }
}

#[test]
fn with_no_hold_a_task_ends_with_what_the_user_does() {
    for mut placed in everywhere(the_user_s_part) {
        draws(&mut placed, 100.0);
        draws(&mut placed, 200.0);
        the_user_draws(&mut placed, 100.0);
        draws(&mut placed, 300.0);
        let expected = [(None, vec![9, 10]), (None, vec![12])];
        assert_eq!(tasks(&placed), expected, "{}", placed.place());
    }

    for mut placed in everywhere(the_user_s_part) {
        placed.done("hold", json!({"whole_part": true}));
        draws(&mut placed, 100.0);
        draws(&mut placed, 200.0);
        let expected = [(None, vec![9, 10])];
        assert_eq!(tasks(&placed), expected, "{}, held whole", placed.place());
    }
}

#[test]
fn an_undo_stays_in_the_task_of_the_hold() {
    for mut placed in everywhere(the_user_s_part) {
        let place = placed.place();
        draws(&mut placed, 100.0);
        placed.holds("sketch 2");
        let said = placed.refused("undo", json!({}));
        says(&said, &["0 can"]);
        draws(&mut placed, 200.0);
        draws(&mut placed, 300.0);

        let said = placed.refused("undo", json!({"times": 3}));

        says(&said, &["2 can"]);
        let undone = placed.done("undo", json!({"times": 2}));
        assert_eq!(answer_of(&undone)["steps_to_redo"], 2, "{place}");
        placed.done("redo", json!({}));
        placed.done("release", json!({}));
        placed.done("undo", json!({"times": 2}));
        let circles = placed.part().sketches()[1].live_circles().count();
        assert_eq!(circles, 0, "{place}: with no hold, all it did");
    }
}

#[test]
fn a_task_the_user_took_back_is_told_and_stays_out() {
    for first in ["undo", "redo", "draw_circle"] {
        for mut placed in everywhere(the_user_s_part) {
            let place = placed.place();
            placed.holds("sketch 2");
            draws(&mut placed, 100.0);
            draws(&mut placed, 200.0);
            placed.done("release", json!({}));
            let task: BTreeSet<u32> = {
                let part = placed.part();
                let [task] = part.history.tasks() else {
                    panic!("{place}: one task: {:?}", part.history.tasks());
                };
                task.operations.iter().copied().collect()
            };
            placed.by_hand(|part| assert_eq!(part.take_back(&task), Ok(())));

            let arguments = match first {
                "draw_circle" => {
                    json!({"sketch": 2, "center": at(300.0, 100.0), "radius": 5.0})
                }
                _ => json!({}),
            };
            let said = placed.refused(first, arguments);

            let told = [
                "undone: step 9: circle, sketch 2",
                "undone: step 10: circle, sketch 2",
            ];
            says(&said, &told);
            let said = placed.refused("redo", json!({}));
            says(&said, &["the user", "circle, sketch 2"]);
            assert!(!said.contains("undone: step"), "{place}, twice: {said}");
            let circles = |placed: &Placed| {
                let part = placed.part();
                part.sketches()[1].live_circles().count()
            };
            assert_eq!(circles(&placed), 0, "{place}");

            placed.by_hand(|part| assert_eq!(part.put_back(&task), Ok(())));
            let circle = json!({"sketch": 2, "center": at(400.0, 100.0), "radius": 5.0});
            let said = placed.refused("draw_circle", circle);
            says(&said, &["step 9: circle", "step 10: circle"]);
            assert!(!said.contains("undone"), "{place}, put back: {said}");
            assert_eq!(circles(&placed), 2, "{place}, put back");
        }
    }
}

#[test]
fn a_step_the_model_had_undone_stays_out_with_the_task_taken_back() {
    let asks = [
        ("redo", json!({})),
        ("go_back_to_step", json!({"step": 10})),
    ];
    let mut wrong = Vec::new();
    for (name, arguments) in asks {
        for mut placed in everywhere(the_user_s_part) {
            let place = placed.place();
            placed.holds("sketch 2");
            draws(&mut placed, 100.0);
            draws(&mut placed, 200.0);
            placed.done("undo", json!({}));
            placed.done("release", json!({}));
            assert_eq!(tasks(&placed), [(Some(THE_STEP), vec![9, 10])], "{place}");
            // In effect alone: what the application takes back.
            placed.by_hand(|part| {
                let task = part.history.tasks()[0].number;
                let rest = part.rest_of(task, &BTreeSet::new());
                assert_eq!(part.take_back(&rest), Ok(()));
            });
            let circles = |placed: &Placed| {
                let part = placed.part();
                part.sketches()[1].live_circles().count()
            };

            let said = placed.refused(name, arguments.clone());
            says(&said, &["undone: step 9: circle, sketch 2"]);
            assert!(!said.contains("step 10"), "{place}, no news: {said}");
            let answered = placed.model.ask(name, arguments.clone());
            match answered.map_err(|refusal| refusal.to_string()) {
                Ok(report) => wrong.push(format!("{place}, {name}: done, {report:?}")),
                Err(said) if said.contains("the user") && said.contains("circle, sketch 2") => {}
                Err(said) => wrong.push(format!("{place}, {name}: {said}")),
            }
            if circles(&placed) != 0 {
                wrong.push(format!("{place}, {name}: it came back"));
                continue;
            }

            placed.by_hand(|part| {
                let task = part.history.tasks()[0].operations.iter().copied().collect();
                assert_eq!(part.put_back(&task), Ok(()));
            });
            let said = placed.refused("redo", json!({}));
            says(&said, &["step 9: circle, sketch 2"]);
            assert_eq!(circles(&placed), 1, "{place}, put back");
            let redone = placed.done("redo", json!({}));
            let expected = json!([{"kind": "circle", "step": 10}]);
            assert_eq!(answer_of(&redone)["redone"], expected, "{place}");
            assert_eq!(circles(&placed), 2, "{place}, put back");
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
