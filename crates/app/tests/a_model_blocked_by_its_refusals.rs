//! A model refused three times in a row on the part shown is blocked, as
//! « Arrêter » does it, and the window says why; the user lets it go on.
//!
//! The Done when of #1371 is transcribed in
//! `crates/mcp/tests/what_the_user_undid_is_not_done_again.rs`; the same in the
//! file, with what counts and what does not, in
//! `crates/mcp/tests/a_model_refused_three_times.rs`.
//!
//! - `three_refusals_in_a_row_block_the_model_and_the_window_says_why`: what it did
//!   stays, what it held is the user's again, « Laisser continuer » starts the
//!   count again; the third refusal tells the model at once, with its reason, that
//!   it is blocked and who lets it go on
//! - `the_reason_of_the_last_is_said_in_french`
//! - `what_is_not_a_refusal_in_a_row_blocks_nothing`: a success in between, a
//!   change of the user's told, a command called off
//! - `two_models_are_counted_apart`
//! - `two_models_blocked_at_once_are_let_go_on_one_by_one`, each with its reason
//! - `what_does_not_count_does_not_clear_the_count`: a hold taken, taken back by
//!   the user or given back, a change of theirs, a command called off, or one that
//!   waited for their hand in vain
//! - `the_command_of_another_waits_on_as_one_is_blocked`; what the one blocked had
//!   given besides is refused with it, held in `callers/refused.rs`
//! - `allowing_what_blocked_it_lets_it_go_on`, and does not undo a stop of the
//!   user's — `allowing_lifts_no_stop_of_the_user_s`
//!
//! That it is read whole, and the sentence proposed, are in
//! `a_blocked_model_on_the_screen.rs`.

mod a_model_beside;
mod driver;
mod meeting;

use std::time::Duration;

use a_model_beside::blocks::{TAKE_BACK, stands};
use a_model_beside::held::{AT_WORK, STOP, a_model_on, click_near, held, take_back};
use a_model_beside::{AModel, Gate, a_sketch_by_hand, answered, still_waits, the_block};
use driver::App;
use meeting::Meeting;
use serde_json::{Value, json};

const LET_IT_GO_ON: &str = "Laisser continuer";
const ALLOW: &str = "Autoriser";

fn a_circle(sketch: u32, along: f64) -> Value {
    json!({"sketch": sketch, "center": {"x": along, "y": 200.0}, "radius": 5.0})
}

/// Each pill that says a model is blocked.
fn pills_of_the_blocked(app: &App) -> Vec<String> {
    let is_one = |text: &String| text.starts_with("Modèle") && text.contains("3 refus");
    driver::said(app).into_iter().filter(is_one).collect()
}

/// Why the window says that a model is blocked.
fn blocked(app: &App) -> Option<String> {
    let pill = pills_of_the_blocked(app).into_iter().next()?;
    let (_, why) = pill.split_once(" : ").expect("a reason after what it is");
    Some(why.to_string())
}

/// A circle in a sketch the part has not.
fn is_refused(app: &mut App, model: &AModel, times: usize) -> Vec<String> {
    let refused = |_| {
        let said = model.refused(app, "draw_circle", a_circle(99, 0.0));
        assert!(said.contains("sketch 99"), "for another reason: {said}");
        said
    };
    (0..times).map(refused).collect()
}

#[test]
fn three_refusals_in_a_row_block_the_model_and_the_window_says_why() {
    let (test, at) = ("three_refusals_in_a_row", Meeting::new());
    let (mut app, model) = a_model_on(test, &at, the_block());
    model.done(&mut app, "hold", json!({"step": "sketch 1"}));
    model.done(&mut app, "draw_circle", a_circle(1, 100.0));

    let first = is_refused(&mut app, &model, 1);
    model.done(&mut app, "describe_part", json!({}));
    let second = is_refused(&mut app, &model, 1);
    assert!(!first[0].contains("one more"), "at the first: {first:?}");
    assert!(second[0].contains("one more"), "at the second: {second:?}");
    assert_eq!(blocked(&app), None);
    assert_eq!(held(&app), ["l'esquisse 1"]);
    let third = is_refused(&mut app, &model, 1);
    for word in ["you are blocked", "ask the user", "application"] {
        assert!(
            third[0].contains(word),
            "« {word} » at the third: {third:?}"
        );
    }

    let why = blocked(&app).unwrap_or_else(|| panic!("not said: {:?}", driver::said(&app)));
    assert!(!why.trim().is_empty(), "no reason is said");
    assert!(driver::reads(&app, LET_IT_GO_ON) && !driver::reads(&app, STOP));
    assert!(held(&app).is_empty(), "it holds something still");
    assert_eq!(stands(test), [1, 2, 3, 4], "what it did stays");
    let said = model.refused(&mut app, "draw_circle", a_circle(1, 200.0));
    for word in ["three", "ask the user"] {
        assert!(said.contains(word), "« {word} » is not said: {said}");
    }
    // That the hold is over may be told once, whatever comes first.
    if model.asks(&mut app, "describe_part", json!({})).is_err() {
        model.done(&mut app, "describe_part", json!({}));
    }
    assert!(blocked(&app).is_some(), "looking lets nothing go on");

    driver::click_the_button(&mut app, LET_IT_GO_ON);

    assert_eq!(blocked(&app), None);
    assert!(driver::reads(&app, AT_WORK) && driver::reads(&app, STOP));
    is_refused(&mut app, &model, 2);
    model.done(&mut app, "draw_circle", a_circle(1, 200.0));
    assert_eq!(stands(test), [1, 2, 3, 4, 5]);
}

/// The block, and a circle of the model's taken back by the user.
fn a_circle_taken_back(test: &str, at: &Meeting) -> (App, AModel) {
    let (mut app, model) = a_model_on(test, at, the_block());
    model.done(&mut app, "draw_circle", a_circle(1, 100.0));
    driver::click_the_block(&mut app, 0);
    driver::click_in_the_history(&mut app, TAKE_BACK);
    assert_eq!(stands(test), [1, 2, 3], "the fixture");
    model.done(&mut app, "describe_part", json!({}));
    (app, model)
}

fn sends_it_again(app: &mut App, model: &AModel, times: usize) {
    for _ in 0..times {
        let said = model.refused(app, "draw_circle", a_circle(1, 100.0));
        assert!(said.contains("the user undid your"), "{said}");
    }
}

#[test]
fn the_reason_of_the_last_is_said_in_french() {
    let (test, at) = ("the_reason_undone", Meeting::new());
    let (mut app, model) = a_circle_taken_back(test, &at);
    is_refused(&mut app, &model, 2);
    sends_it_again(&mut app, &model, 1);
    let why = blocked(&app).expect("it is blocked");
    assert!(why.contains("4. Cercle"), "what was undone: {why}");

    let (test, at) = ("the_reason_held", Meeting::new());
    let (mut app, one) = a_model_on(test, &at, the_block());
    one.done(&mut app, "hold", json!({"step": "sketch 1"}));
    let another = AModel::at_work_on_the_screen(&mut app, &at);
    for _ in 0..3 {
        let said = another.refused(&mut app, "draw_circle", a_circle(1, 100.0));
        assert!(said.contains("another model holds sketch 1"), "{said}");
    }
    let why = blocked(&app).expect("it is blocked");
    assert!(why.contains("esquisse 1"), "what is held: {why}");

    let (test, at) = ("the_reason_of_any_other", Meeting::new());
    let (mut app, model) = a_model_on(test, &at, the_block());
    let said = is_refused(&mut app, &model, 3);
    let why = blocked(&app).expect("it is blocked");
    for told in said {
        assert!(!told.contains(&why), "said as the model reads it: {why}");
    }
}

#[test]
fn what_is_not_a_refusal_in_a_row_blocks_nothing() {
    let (test, at) = ("not_in_a_row", Meeting::new());
    let (mut app, model) = a_model_on(test, &at, the_block());
    is_refused(&mut app, &model, 2);
    model.done(&mut app, "draw_circle", a_circle(1, 100.0));
    is_refused(&mut app, &model, 2);

    a_sketch_by_hand(&mut app);
    let told = model.refused(&mut app, "draw_circle", a_circle(1, 200.0));
    assert!(told.contains("the part changed outside"), "{told}");
    let gate = Gate::on(&mut app);
    let given = model.gives("draw_circle", a_circle(1, 200.0));
    gate.wait_for_try(&mut app, 1);
    given.call_off();
    let read = answered(&mut app, given).expect_err("it is called off");
    assert!(read.contains("cancelled"), "{read}");
    gate.let_go_of_all();

    assert_eq!(blocked(&app), None);
    model.done(&mut app, "draw_circle", a_circle(1, 200.0));
    is_refused(&mut app, &model, 3);
    assert!(blocked(&app).is_some(), "three are in a row now");
}

#[test]
fn two_models_are_counted_apart() {
    let (test, at) = ("two_models_counted_apart", Meeting::new());
    let (mut app, one) = a_model_on(test, &at, the_block());
    let another = AModel::at_work_on_the_screen(&mut app, &at);
    another.done(&mut app, "hold", json!({"step": "sketch 1"}));
    is_refused(&mut app, &one, 2);
    is_refused(&mut app, &another, 2);
    assert_eq!(blocked(&app), None, "two each are not three");

    is_refused(&mut app, &one, 1);

    assert!(blocked(&app).is_some());
    assert_eq!(held(&app), ["l'esquisse 1"], "of the one not blocked");
    another.done(&mut app, "draw_circle", a_circle(1, 100.0));
    another.done(&mut app, "release", json!({}));
    let said = one.refused(&mut app, "draw_circle", a_circle(1, 200.0));
    assert!(said.contains("ask the user"), "{said}");
    assert!(blocked(&app).is_some(), "the other lets nothing go on");

    driver::click_the_button(&mut app, LET_IT_GO_ON);
    one.done(&mut app, "describe_part", json!({}));
    one.done(&mut app, "draw_circle", a_circle(1, 200.0));
    assert_eq!(stands(test), [1, 2, 3, 4, 5]);
}

#[test]
fn two_models_blocked_at_once_are_let_go_on_one_by_one() {
    let (test, at) = ("two_blocked_at_once", Meeting::new());
    let (mut app, one) = a_circle_taken_back(test, &at);
    let another = AModel::at_work_on_the_screen(&mut app, &at);
    is_refused(&mut app, &one, 3);
    sends_it_again(&mut app, &another, 3);
    let all = pills_of_the_blocked(&app);
    let said = |why: &str| {
        let found = all.iter().find(|text| text.contains(why)).cloned();
        found.unwrap_or_else(|| panic!("« {why} » is not said: {all:?}"))
    };
    let of_another = said("4. Cercle");
    let of_one = said("la pièce");

    let near = driver::where_it_reads(&app, &of_another).expect("it reads");
    click_near(&mut app, near, LET_IT_GO_ON);

    assert!(!driver::reads(&app, &of_another) && driver::reads(&app, &of_one));
    another.done(&mut app, "draw_circle", a_circle(1, 200.0));
    one.done(&mut app, "describe_part", json!({}));
    let refused = one.refused(&mut app, "draw_circle", a_circle(1, 300.0));
    assert!(refused.contains("ask the user"), "{refused}");

    driver::click_the_button(&mut app, LET_IT_GO_ON);
    assert_eq!(blocked(&app), None);
    one.done(&mut app, "draw_circle", a_circle(1, 300.0));
    assert_eq!(stands(test), [1, 2, 3, 5, 6]);
}

type CountsForNothing = fn(&mut App, &AModel);

const COUNT_FOR_NOTHING: [(&str, CountsForNothing); 5] = [
    ("a_hold_given_back", |app, model| {
        model.done(app, "hold", json!({"step": "sketch 1"}));
        model.done(app, "release", json!({}));
    }),
    ("a_hold_taken_back", |app, model| {
        model.done(app, "hold", json!({"step": "sketch 1"}));
        take_back(app, "l'esquisse 1");
        let told = model.refused(app, "draw_circle", a_circle(1, 100.0));
        assert!(told.contains("you hold nothing any more"), "{told}");
    }),
    ("a_change_of_the_user_s", |app, model| {
        a_sketch_by_hand(app);
        let told = model.refused(app, "draw_circle", a_circle(1, 100.0));
        assert!(told.contains("the part changed outside"), "{told}");
    }),
    ("a_command_called_off", |app, model| {
        let gate = Gate::on(app);
        let given = model.gives("draw_circle", a_circle(1, 100.0));
        gate.wait_for_try(app, 1);
        given.call_off();
        let read = answered(app, given).expect_err("it is called off");
        assert!(read.contains("cancelled"), "{read}");
        gate.let_go_of_all();
    }),
    ("a_wait_in_vain", |app, model| {
        app.state_mut()
            .wait_for_the_hand_at_most(Duration::from_millis(100));
        driver::click_exactly(app, "Extrusion");
        driver::click_exactly(app, "Congé");
        let told = model.refused(app, "draw_circle", a_circle(1, 100.0));
        assert!(told.contains("try again"), "{told}");
        driver::click_the_button(app, "Annuler");
    }),
];

#[test]
fn what_does_not_count_does_not_clear_the_count() {
    for (what, happens) in COUNT_FOR_NOTHING {
        let (test, at) = (format!("no_count_after_{what}"), Meeting::new());
        let (mut app, model) = a_model_on(&test, &at, the_block());
        model.done(&mut app, "describe_part", json!({}));
        is_refused(&mut app, &model, 2);

        happens(&mut app, &model);

        assert_eq!(blocked(&app), None, "{what}: it is counted");
        is_refused(&mut app, &model, 1);
        assert!(blocked(&app).is_some(), "{what}: the count is cleared");
    }
}

#[test]
fn the_command_of_another_waits_on_as_one_is_blocked() {
    let (test, at) = ("another_waits_on", Meeting::new());
    let (mut app, one) = a_model_on(test, &at, the_block());
    let another = AModel::at_work_on_the_screen(&mut app, &at);
    is_refused(&mut app, &one, 2);
    let gate = Gate::on(&mut app);
    let last = one.gives("draw_circle", a_circle(99, 0.0));
    gate.wait_for_try(&mut app, 1);
    let of_another = another.gives("draw_circle", a_circle(1, 100.0));
    still_waits(&mut app, &of_another);

    gate.let_go_of_all();

    answered(&mut app, last).expect_err("there is no such sketch");
    answered(&mut app, of_another).expect("it was refused nothing");
    assert!(blocked(&app).is_some());
    assert_eq!(stands(test), [1, 2, 3, 4]);
}

#[test]
fn allowing_what_blocked_it_lets_it_go_on() {
    let (test, at) = ("allowing_lets_it_go_on", Meeting::new());
    let (mut app, model) = a_circle_taken_back(test, &at);
    sends_it_again(&mut app, &model, 3);
    assert!(blocked(&app).is_some());

    driver::click_the_button(&mut app, ALLOW);

    assert_eq!(blocked(&app), None);
    model.done(&mut app, "draw_circle", a_circle(1, 100.0));
    assert_eq!(stands(test), [1, 2, 3, 5]);
}

#[test]
fn allowing_lifts_no_stop_of_the_user_s() {
    let (test, at) = ("allowing_lifts_no_stop", Meeting::new());
    let (mut app, model) = a_circle_taken_back(test, &at);
    sends_it_again(&mut app, &model, 1);
    driver::click_the_button(&mut app, STOP);

    driver::click_the_button(&mut app, ALLOW);

    let said = model.refused(&mut app, "draw_circle", a_circle(1, 100.0));
    assert!(said.contains("the user stopped you"), "{said}");
    driver::click_the_button(&mut app, LET_IT_GO_ON);
    model.done(&mut app, "draw_circle", a_circle(1, 100.0));
    assert_eq!(stands(test), [1, 2, 3, 5]);
}
