//! Slice 3 of #1369: the application shows that a model works on the part, and
//! the user stops it. The whole transcription is in
//! `a_model_works_in_the_open_application.rs`, and what the tests ask of the
//! application in `a_model_beside/mod.rs`.
//!
//! The pill floats over the view and reads « Un modèle travaille sur cette
//! pièce », with « Arrêter », from the first command given to the application
//! (`Question::Do`; being asked what is open is not one) until that server's
//! process goes. Stopped, it reads « Modèle arrêté », with « Laisser continuer ».
//!
//! - `the_pill_is_there_from_the_first_command_until_the_server_goes`: absent
//!   before, a model connected or not; inside the view, beside the pill of a
//!   sketch and not over it
//! - `stopped_a_model_changes_nothing_more_until_it_is_let_go_on`: what it made
//!   stays, what only looks is answered, « Laisser continuer » lifts it
//! - `a_command_stopped_while_it_computes_is_called_off_whole`
//! - `a_command_stopped_while_it_waits_for_the_hand_is_called_off`
//! - `stopping_one_server_does_not_stop_the_next_one`
//! - `a_stop_outlives_the_application_until_the_user_lets_the_model_go_on`: the
//!   session says in its questions that it was stopped, and an application started
//!   since shows it at once, no command being given to it
//! - `with_no_model_the_application_is_what_it_was`: listened for, no frame is
//!   asked for, the screen and the file are the same as without; that no thread
//!   runs but the one that listens is not counted, the tests of one process
//!   running side by side

mod a_model_beside;
mod driver;
mod meeting;

use std::time::Duration;

use a_model_beside::{
    AModel, Gate, a_block_open, a_sketch_of_the_model_s, answered, frames_until, reached,
    still_waits, the_block_then, what_stands,
};
use driver::App;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use larissa_mcp::Refusal;
use meeting::Meeting;
use serde_json::json;

const AT_WORK: &str = "Un modèle travaille sur cette pièce";
const STOP: &str = "Arrêter";
const STOPPED: &str = "Modèle arrêté";
const LET_IT_GO_ON: &str = "Laisser continuer";

const THE_PILL_S_WORDS: [&str; 4] = [AT_WORK, STOP, STOPPED, LET_IT_GO_ON];

/// Which of its words the pill reads.
fn the_pill(app: &App) -> Vec<&'static str> {
    let read = |word: &&str| driver::reads(app, word);
    THE_PILL_S_WORDS.into_iter().filter(read).collect()
}

fn click_the_pill(app: &mut App, button: &str) {
    let at = app
        .query_all_by_role(egui::accesskit::Role::Button)
        .find(|node| node.accesskit_node().label().as_deref() == Some(button))
        .unwrap_or_else(|| panic!("no « {button} »: {:?}", driver::on_screen(app)))
        .rect()
        .center();
    driver::click_at(app, at);
}

fn open(test: &str, at: &Meeting) -> (App, AModel) {
    let mut app = reached(a_block_open(test), at);
    let model = AModel::at_work_on_the_screen(&mut app, at);
    (app, model)
}

#[test]
fn the_pill_is_there_from_the_first_command_until_the_server_goes() {
    let at = Meeting::new();
    let (mut app, model) = open("the_pill_from_the_first_command", &at);
    assert!(the_pill(&app).is_empty(), "nothing was given to it yet");

    model.done(&mut app, "describe_part", json!({}));

    assert_eq!(the_pill(&app), [AT_WORK, STOP]);
    let pill = [AT_WORK, STOP].map(|word| driver::where_it_reads(&app, word).expect("it reads"));
    for word in pill {
        assert!(driver::stands_inside_the_view(&app, word), "{word:?}");
    }
    a_model_beside::open_a_sketch_on_the_top(&mut app);
    let finish = driver::the_pill_s_finish(&app)
        .expect("the sketch's pill")
        .rect();
    for word in [AT_WORK, STOP] {
        let word = driver::where_it_reads(&app, word).expect("still there");
        assert!(!word.intersects(finish), "one pill is over the other");
    }

    drop(model);
    frames_until(&mut app, "the pill to go away by itself", |app| {
        the_pill(app).is_empty().then_some(())
    });
}

#[test]
fn stopped_a_model_changes_nothing_more_until_it_is_let_go_on() {
    let (test, at) = ("stopped_a_model_changes_nothing", Meeting::new());
    let (mut app, model) = open(test, &at);
    model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());

    click_the_pill(&mut app, STOP);
    assert_eq!(the_pill(&app), [STOPPED, LET_IT_GO_ON]);
    let said = model.refused(&mut app, "start_sketch", a_sketch_of_the_model_s());
    assert_eq!(said, Refusal::Stopped.to_string());
    let told = model.done(&mut app, "read_part", json!({}));
    assert_eq!(told["done"], "on the screen");
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", true)])
    );
    assert!(
        driver::in_the_tree(&app, "Esquisse 2"),
        "what it made is gone"
    );
    assert_eq!(the_pill(&app), [STOPPED, LET_IT_GO_ON]);

    click_the_pill(&mut app, LET_IT_GO_ON);
    assert_eq!(the_pill(&app), [AT_WORK, STOP]);
    model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", true); 2])
    );
}

#[test]
fn a_command_stopped_while_it_computes_is_called_off_whole() {
    let (test, at) = ("a_command_stopped_while_it_computes", Meeting::new());
    let (mut app, model) = open(test, &at);
    model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
    let gate = Gate::on(&mut app);
    let given = model.gives("start_sketch", a_sketch_of_the_model_s());
    gate.wait_for_try(&mut app, 1);

    click_the_pill(&mut app, STOP);
    gate.let_go_of_all();

    let read = answered(&mut app, given);
    assert_eq!(read, Err(Refusal::Stopped.to_string()));
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", true)])
    );
    assert!(
        !driver::in_the_tree(&app, "Esquisse 3"),
        "it landed all the same"
    );
    assert_eq!(the_pill(&app), [STOPPED, LET_IT_GO_ON]);
}

#[test]
fn a_command_stopped_while_it_waits_for_the_hand_is_called_off() {
    let (test, at) = ("a_command_stopped_while_it_waits", Meeting::new());
    let (mut app, model) = open(test, &at);
    app.state_mut()
        .wait_for_the_hand_at_most(Duration::from_secs(600));
    driver::click_the_button(&mut app, "Étape 1");
    let given = model.gives("start_sketch", a_sketch_of_the_model_s());
    still_waits(&mut app, &given);

    click_the_pill(&mut app, STOP);

    let read = answered(&mut app, given);
    assert_eq!(read, Err(Refusal::Stopped.to_string()));
    assert_eq!(what_stands(test, "Bloc"), the_block_then(&[]));
}

#[test]
fn stopping_one_server_does_not_stop_the_next_one() {
    let (test, at) = ("stopping_one_server", Meeting::new());
    let (mut app, model) = open(test, &at);
    model.done(&mut app, "describe_part", json!({}));
    click_the_pill(&mut app, STOP);
    drop(model);
    frames_until(&mut app, "the pill to go away by itself", |app| {
        the_pill(app).is_empty().then_some(())
    });

    let next = AModel::at_work_on_the_screen(&mut app, &at);
    next.done(&mut app, "start_sketch", a_sketch_of_the_model_s());

    assert_eq!(the_pill(&app), [AT_WORK, STOP]);
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", true)])
    );
}

#[test]
fn with_no_model_the_application_is_what_it_was() {
    let at = Meeting::new();
    let (alone, listened) = ("with_no_model_alone", "with_no_model_listened_for");
    let mut apart = a_block_open(alone);
    let mut app = reached(a_block_open(listened), &at);
    let file = driver::the_part_s_file(listened, "Bloc");
    let before = std::fs::read(&file).expect("its file");
    app.run();
    apart.run();

    std::thread::sleep(Duration::from_millis(500));

    assert!(!app.ctx.has_requested_repaint(), "a frame is asked for");
    app.run();
    assert_eq!(driver::on_screen(&app), driver::on_screen(&apart));
    assert_eq!(driver::said(&app), driver::said(&apart));
    assert!(std::fs::read(&file).expect("its file") == before);

    // Between two commands of a model that is there, nothing moves either.
    let model = AModel::at_work_on_the_screen(&mut app, &at);
    model.done(&mut app, "describe_part", json!({}));
    app.run();
    std::thread::sleep(Duration::from_millis(500));
    assert!(!app.ctx.has_requested_repaint(), "a model at rest wakes it");
}

#[test]
fn a_stop_outlives_the_application_until_the_user_lets_the_model_go_on() {
    let (test, at) = ("a_stop_outlives_the_application", Meeting::new());
    let (mut app, model) = open(test, &at);
    model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
    click_the_pill(&mut app, STOP);
    model.refused(&mut app, "start_sketch", a_sketch_of_the_model_s());
    drop(app);

    let mut app = reached(driver::open_again(test), &at);
    driver::open_the_recent_part(&mut app, "Bloc");
    assert!(the_pill(&app).is_empty(), "no model spoke to it yet");
    let said = model.refused(&mut app, "start_sketch", a_sketch_of_the_model_s());

    assert_eq!(said, Refusal::Stopped.to_string());
    assert_eq!(the_pill(&app), [STOPPED, LET_IT_GO_ON]);
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", true)])
    );
    let told = model.done(&mut app, "describe_part", json!({}));
    assert_eq!(told["done"], "on the screen");
    assert_eq!(the_pill(&app), [STOPPED, LET_IT_GO_ON]);

    click_the_pill(&mut app, LET_IT_GO_ON);
    for _ in 0..2 {
        model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
        assert_eq!(the_pill(&app), [AT_WORK, STOP], "it is stopped again");
    }
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", true); 3])
    );
}
