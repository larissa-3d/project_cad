//! A model's `undo`, `redo` and `go_back_to_step` go through its own work,
//! wherever it stands, with a step held and without, on the screen and in the
//! file.
//!
//! #1436, slice 1; its Done when is transcribed in
//! `crates/part/tests/each_undoes_their_own.rs`. With a hold alone, and how it
//! was before, in `undoing_where_a_step_is_held.rs`.
//!
//! - `its_undo_and_redo_go_over_its_own_work_and_leave_the_user_s`: `undone` and
//!   `redone` name what went and came back, one of the middle by its own number;
//!   `steps_in_effect` is still the last step left, the user's here, and
//!   `steps_to_redo` how many times its own `redo` can go
//! - more than it did: refused, saying how many of its own can —
//!   `more_than_it_did_is_not_undone`
//! - `going_back_to_a_step_never_crosses_the_user_s_work`: refused, naming the
//!   user's line, one in effect gone back over or one the user undid gone forward
//!   over; over its own alone it goes both ways
//! - `what_the_user_undid_of_it_is_told_once_and_not_redone`: nor counted in
//!   `steps_to_redo`
//! - `what_it_undid_out_of_the_middle_reads_undone_there`: in `describe_part`,
//!   and in what it is told later of the user's work, which is that work alone

mod a_model_at_work;
mod an_application_running;

use a_model_at_work::steps::by_the_user;
use a_model_at_work::{Model, at, notes_of};
use an_application_running::by_hand::{a_circle_at, an_undo};
use an_application_running::either_place::{
    Placed, a_plate_a_square_and_a_slab, answer_of, everywhere,
};
use an_application_running::says;
use serde_json::{Value, json};

const THE_USER_S: [usize; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

/// The eight steps, all by hand.
fn the_user_s_part() -> Model {
    by_the_user(a_plate_a_square_and_a_slab())
}

/// A circle of the model's in sketch 2, which nothing is raised from.
fn draws(placed: &mut Placed, along: f64) {
    placed.done(
        "draw_circle",
        json!({"sketch": 2, "center": at(along, 100.0), "radius": 5.0}),
    );
}

/// That part, then a circle each in turn: the model's in sketch 2 by steps 9 and
/// 11, the user's in sketch 3 by steps 10 and 12. The model was told of all.
fn both_at_work(is_held: bool) -> [Placed; 2] {
    everywhere(the_user_s_part).map(|mut placed| {
        if is_held {
            placed.holds("sketch 2");
        }
        for along in [100.0, 200.0] {
            draws(&mut placed, along);
            placed.by_hand(a_circle_at(2, along));
            placed.done("describe_part", json!({}));
        }
        assert_eq!(left(&placed), with(&[9, 10, 11, 12]), "the fixture");
        placed
    })
}

/// The steps in effect, by the numbers of their lines.
fn left(placed: &Placed) -> Vec<usize> {
    let part = placed.part();
    let lines = part.history.lines().filter(|line| !line.undone);
    lines.map(|line| line.number).collect()
}

fn with(since: &[usize]) -> Vec<usize> {
    THE_USER_S.iter().chain(since).copied().collect()
}

fn circles(steps: &[usize]) -> Value {
    let each = steps
        .iter()
        .map(|step| json!({"kind": "circle", "step": step}));
    each.collect()
}

fn what_is(placed: &Placed, is_held: bool) -> String {
    format!("{}, held: {is_held}", placed.place())
}

#[test]
fn its_undo_and_redo_go_over_its_own_work_and_leave_the_user_s() {
    for is_held in [false, true] {
        for mut placed in both_at_work(is_held) {
            let what = what_is(&placed, is_held);
            for (name, asked, went, since, to_redo) in [
                ("undo", json!({}), &[11][..], &[9, 10, 12][..], 1),
                ("undo", json!({}), &[9], &[10, 12], 2),
                ("redo", json!({}), &[9], &[9, 10, 12], 1),
                ("redo", json!({}), &[11], &[9, 10, 11, 12], 0),
                ("undo", json!({"times": 2}), &[11, 9], &[10, 12], 2),
            ] {
                let report = placed.done(name, asked);

                let word = if name == "undo" { "undone" } else { "redone" };
                let expected = json!({
                    word: circles(went), "steps_in_effect": 12, "steps_to_redo": to_redo,
                });
                assert_eq!(*answer_of(&report), expected, "{what}, {name}");
                assert_eq!(left(&placed), with(since), "{what}, {name}");
                assert!(report.notes.is_empty(), "{what}, {name}: {report:?}");
            }
            let part = placed.part();
            let drawn = |sketch: usize| part.sketches()[sketch].live_circles().count();
            assert_eq!([drawn(1), drawn(2)], [0, 2], "{what}");
        }
    }
}

#[test]
fn more_than_it_did_is_not_undone() {
    for is_held in [false, true] {
        for mut placed in both_at_work(is_held) {
            let said = placed.refused("undo", json!({"times": 3}));
            says(&said, &["2 can"]);
            placed.done("undo", json!({"times": 2}));
            let said = placed.refused("undo", json!({}));
            says(&said, &["0 can"]);
        }
    }
}

/// Something done in between: a model refused three times in a row is blocked.
fn goes_both_ways(placed: &mut Placed) {
    placed.done("undo", json!({}));
    placed.done("redo", json!({}));
}

#[test]
fn going_back_to_a_step_never_crosses_the_user_s_work() {
    for is_held in [false, true] {
        for mut placed in both_at_work(is_held) {
            let what = what_is(&placed, is_held);
            for step in [4, 9] {
                let said = placed.refused("go_back_to_step", json!({ "step": step }));
                says(&said, &["the user", "step 12: circle, sketch 3"]);
            }
            goes_both_ways(&mut placed);
            let said = placed.refused("go_back_to_step", json!({"step": 11}));
            says(&said, &["the user", "step 12: circle, sketch 3"]);
            goes_both_ways(&mut placed);

            placed.by_hand(an_undo);
            placed.done("describe_part", json!({}));
            let said = placed.refused("go_back_to_step", json!({"step": 9}));
            says(&said, &["the user", "step 10: circle, sketch 3"]);
            let said = placed.refused("go_back_to_step", json!({"step": 12}));
            says(&said, &["the user", "step 12: circle, sketch 3"]);
            for (step, since) in [(10, &[9, 10][..]), (11, &[9, 10, 11])] {
                placed.done("go_back_to_step", json!({ "step": step }));
                assert_eq!(left(&placed), with(since), "{what}, to step {step}");
            }
        }
    }
}

#[test]
fn what_the_user_undid_of_it_is_told_once_and_not_redone() {
    for mut placed in both_at_work(false) {
        let place = placed.place();
        // A click on line 8: Ctrl+Z goes over nothing of the model's.
        placed.by_hand(|part| part.rewind_to(8));

        let said = placed.refused("undo", json!({}));

        let told = [
            "undone: step 9: circle, sketch 2",
            "undone: step 11: circle, sketch 2",
        ];
        says(&said, &told);
        let said = placed.refused("redo", json!({}));
        assert!(
            !said.contains("undone: step"),
            "{place}, told twice: {said}"
        );
        assert_eq!(left(&placed), THE_USER_S, "{place}");

        draws(&mut placed, 300.0);
        let undone = placed.done("undo", json!({}));
        assert_eq!(answer_of(&undone)["steps_to_redo"], 1, "{place}");
        placed.done("redo", json!({}));
        let said = placed.refused("redo", json!({}));
        says(&said, &["redo"]);
        let circles = placed.part().sketches()[1].live_circles().count();
        assert_eq!(circles, 1, "{place}: the last one alone");
    }
}

#[test]
fn what_it_undid_out_of_the_middle_reads_undone_there() {
    for mut placed in both_at_work(false) {
        let place = placed.place();
        placed.done("undo", json!({"times": 2}));

        let described = placed.done("describe_part", json!({}));

        assert!(notes_of(&described).is_empty(), "{place}: {described:?}");
        let steps = answer_of(&described)["steps"].as_array().expect("steps");
        let undone = steps.iter().filter(|step| step["undone"] == true);
        let undone: Vec<&Value> = undone.map(|step| &step["step"]).collect();
        assert_eq!(undone, [9, 11], "{place}");

        placed.by_hand(an_undo);
        let circle = json!({"sketch": 2, "center": at(300.0, 100.0), "radius": 5.0});
        let said = placed.refused("draw_circle", circle);
        says(&said, &["undone: step 12: circle, sketch 3"]);
        for step in ["step 9:", "step 10:", "step 11:"] {
            assert!(!said.contains(step), "{place}, {step} is told: {said}");
        }
    }
}
