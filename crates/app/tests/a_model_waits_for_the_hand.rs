//! Slice 3 of #1369: a command of a model and the hand of the user on one part.
//! A command does not cut a gesture short, the user's work is never lost to one
//! that computes meanwhile, and nothing lands on a part it was not given for.
//! No command holds up another, and a window held by a dialog holds up none.
//! The whole transcription is in `a_model_works_in_the_open_application.rs`,
//! and what the tests ask of the application in `a_model_beside/mod.rs`.
//!
//! The words are `larissa_mcp::Busy`'s. When two of them would do, the wider one
//! is said: a value typed in a panel is « in a panel », one typed at the end of a
//! line being drawn is « a shape half drawn », a step reopened in its panel is
//! « a step already made ».
//!
//! - each gesture makes a command wait, then land once it ends, and past the wait
//!   refuses it with what the user is doing, the gesture untouched and reads
//!   answered — `a_command_waits_for_a_point_being_dragged`,
//!   `…_for_a_line_half_drawn`, `…_for_a_dimension_being_typed`,
//!   `…_for_the_panel_of_the_edges`, `…_for_the_panel_of_the_extrusion`,
//!   `…_for_a_step_reopened`, `…_for_the_reading_of_an_earlier_step`
//! - and since slice 3 of #1370, a gesture that changed the part has the command
//!   refused once, with what changed, and done when it is given again; one that
//!   changed nothing has it done at once — the same tests, each saying which
//! - `a_change_of_the_user_s_is_told_once_to_a_model_that_holds_nothing`: the same
//!   of what was done between two commands, going back over the model's own work
//!   included, told together. That is a click on a line since #1436, Ctrl+Z
//!   going over the user's alone, and what it took back keeps its line
//! - `what_the_user_changed_in_a_part_opened_again_is_told_once`: the same of what
//!   was done since the part went from its file to the screen, was closed and
//!   opened again, or opened on an application started since;
//!   `a_part_opened_again_as_the_model_knows_it_refuses_nothing`, the model's own
//!   work in the file meanwhile being no news to it
//! - `what_the_user_changed_is_told_in_the_file_once_the_part_is_closed`
//! - what the model knows is what its session says, whichever way it comes, and
//!   an answer lost told nothing: `what_a_session_knows_is_what_it_says`
//! - `what_is_not_a_gesture_holds_no_command`: measuring, a lit row, a sketch
//!   open with a tool in hand and nothing begun; the sketch laid is told once,
//!   which is no wait
//! - `a_change_of_the_user_s_while_a_command_computes_is_kept_with_it`: the
//!   command is done again on the part as it became, off the thread of the window
//! - a task taken back meanwhile stays out: the command is refused, saying what was
//!   undone, and given again it does not bring it back (#1436) — `a_task_taken_back_while_a_command_computes_stays_out`
//! - `a_user_who_keeps_changing_the_part_is_never_overwritten`: tried three times,
//!   then refused
//! - `a_gesture_begun_while_a_command_computes_goes_to_its_end`
//! - `a_part_left_for_another_while_a_command_computes_is_the_only_one_changed`:
//!   the application answers `NotOpen`, and the server does it in the file, which
//!   the report says
//! - a dialog of the system's holds the window, which draws no frame: what is
//!   open is told as it was last known, and another file worked on —
//!   `a_dialog_holds_up_no_work_on_another_file`; a command on the part shown,
//!   reads included, is refused past its wait and does not land once the dialog
//!   is closed — `a_command_given_while_a_dialog_is_open_is_refused_and_never_lands`,
//!   `a_command_that_computed_while_a_dialog_opened_is_refused_and_never_lands`;
//!   it can be called off meanwhile —
//!   `a_command_is_called_off_while_a_dialog_is_open`; and none that computes for
//!   long is taken for one — `a_command_that_computes_for_long_is_no_dialog`
//! - what only looks has a thread of its own —
//!   `what_looks_is_answered_while_a_change_computes`
//! - a command called off computes to its end, its result thrown away, and a new
//!   thread takes over — `a_command_called_off_delays_none_of_those_after_it`.
//!   Eight at most are at work at once, those left behind included; what comes
//!   past them is still answered when it is called off, and is done once one of
//!   them ends — `no_more_than_eight_commands_compute_at_once`

mod a_model_beside;
mod driver;
mod meeting;

use std::time::Duration;

use a_model_beside::blocks::{PUT_BACK, TAKE_BACK, stands};
use a_model_beside::held::{AServer, started_again_on_the_part};
use a_model_beside::{
    AModel, Gate, ON_THE_TOP, a_block_open, a_sketch_by_hand, a_sketch_of_the_model_s, answered,
    frames_for, frames_until, in_the_file, open_a_sketch_on_the_top, reached, still_waits,
    the_block_then, what_stands,
};
use driver::App;
use glam::DVec3;
use larissa_mcp::{Busy, Refusal};
use larissa_part::Operation;
use meeting::Meeting;
use serde_json::{Value, json};

const LONG: Duration = Duration::from_secs(600);

fn sketches_of_the_model_s(test: &str) -> usize {
    let stands = what_stands(test, "Bloc");
    stands
        .iter()
        .filter(|step| **step == ("sketch", true))
        .count()
}

/// The block of the driver, whose canvas is held, reached by a model.
fn a_block_and_a_model(test: &str, at: &Meeting) -> (App, AModel) {
    let mut app = reached(driver::a_block(test), at);
    let model = AModel::at_work_on_the_screen(&mut app, at);
    (app, model)
}

/// What a gesture left of the part, for a model that was told of it before.
#[derive(PartialEq)]
enum Once {
    AsItWas,
    Changed,
}

/// Refused for what the user did, which `lines` tell.
fn is_told(said: &str, lines: &[&str]) {
    let told = said.strip_prefix("nothing done, the part changed outside, now at version ");
    let told = told.unwrap_or_else(|| panic!("refused for something else: {said}"));
    for line in lines {
        assert!(told.contains(line), "« {line} » is not told: {said}");
    }
}

/// The user is in the middle of something, which `end` ends.
fn waits_for(
    test: &str,
    app: &mut App,
    model: &AModel,
    (busy, once): (Busy, Once),
    end: impl FnOnce(&mut App),
) {
    let before = what_stands(test, "Bloc");
    app.state_mut().wait_for_the_hand_at_most(Duration::ZERO);
    let said = model.refused(app, "start_sketch", a_sketch_of_the_model_s());
    assert_eq!(said, Refusal::UserBusy(busy).to_string());
    model.done(app, "describe_part", json!({}));
    assert_eq!(what_stands(test, "Bloc"), before, "refused, and done");

    app.state_mut().wait_for_the_hand_at_most(LONG);
    let given = model.gives("start_sketch", a_sketch_of_the_model_s());
    still_waits(app, &given);
    assert_eq!(
        what_stands(test, "Bloc"),
        before,
        "it landed in the gesture"
    );
    end(app);

    let mut read = answered(app, given);
    if once == Once::Changed {
        is_told(&read.expect_err("the user changed the part"), &["step"]);
        app.run();
        assert_eq!(sketches_of_the_model_s(test), 0, "refused, and done");
        read = model.asks(app, "start_sketch", a_sketch_of_the_model_s());
    }
    let report = read.expect("the gesture is over");
    assert_eq!(report["done"], "on the screen");
    app.run();
    assert_eq!(
        sketches_of_the_model_s(test),
        1,
        "{:?}",
        what_stands(test, "Bloc")
    );
}

fn open_a_sketch(app: &mut App) {
    driver::bring_into_the_ribbon(app, "Nouvelle esquisse");
    driver::start_a_sketch(app);
}

#[test]
fn a_command_waits_for_a_point_being_dragged() {
    let (test, at) = ("waits_for_a_point_dragged", Meeting::new());
    let (mut app, model) = a_block_and_a_model(test, &at);
    open_a_sketch(&mut app);
    driver::draw_a_segment(&mut app);
    driver::click(&mut app, "Sélection (S)");
    let end = driver::sketch_point_on_screen(&app, driver::A_POINT_BELOW_AND_RIGHT);
    let there = driver::sketch_point_on_screen(&app, driver::A_POINT_FURTHER_ALONG);
    app.hover_at(end);
    app.run();
    app.drag_at(end);
    app.run();
    app.hover_at(end + (there - end) * 0.5);
    app.run();
    app.hover_at(there);
    app.run();

    waits_for(
        test,
        &mut app,
        &model,
        (Busy::Dragging, Once::Changed),
        |app| {
            app.event(egui::Event::PointerButton {
                pos: there,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            });
            app.run();
        },
    );

    let part = in_the_file(test, "Bloc");
    let points = part.sketches()[1].points();
    let moved = (points.iter()).any(|at| at.distance(driver::A_POINT_FURTHER_ALONG) < 1.0);
    assert!(moved, "the point was not left where it was let go");
}

#[test]
fn a_command_waits_for_a_line_half_drawn() {
    let (test, at) = ("waits_for_a_line_half_drawn", Meeting::new());
    let (mut app, model) = a_block_and_a_model(test, &at);
    open_a_sketch(&mut app);
    driver::start_a_line(&mut app);

    waits_for(
        test,
        &mut app,
        &model,
        (Busy::Drawing, Once::Changed),
        |app| {
            driver::click_at_sketch_point(app, driver::A_POINT_BELOW_AND_RIGHT);
            driver::press(app, egui::Key::Escape);
        },
    );

    let stands = what_stands(test, "Bloc");
    assert!(
        stands.contains(&("line", false)),
        "the line is lost: {stands:?}"
    );
}

#[test]
fn a_command_waits_for_a_dimension_being_typed() {
    let (test, at) = ("waits_for_a_dimension_typed", Meeting::new());
    let (mut app, model) = a_block_and_a_model(test, &at);
    open_a_sketch(&mut app);
    driver::draw_a_segment(&mut app);
    driver::pick_the_dimension_tool(&mut app);
    driver::click_at_sketch_point(&mut app, driver::ON_THE_SEGMENT);
    driver::click_at_sketch_point(&mut app, driver::WHERE_ITS_DIMENSION_GOES);
    assert_eq!(
        driver::fields_at_the_cursor(&app),
        1,
        "a value is asked for"
    );

    waits_for(
        test,
        &mut app,
        &model,
        (Busy::TypingAValue, Once::AsItWas),
        |app| {
            driver::press(app, egui::Key::Enter);
            driver::press(app, egui::Key::Escape);
        },
    );

    let part = in_the_file(test, "Bloc");
    assert_eq!(
        part.sketches()[1].dimensions().len(),
        1,
        "the dimension is lost"
    );
}

/// A point of the edge of the driver's block between its top, which looks
/// towards +X, and the side towards +Z.
fn on_an_edge_of(test: &str) -> DVec3 {
    let part = in_the_file(test, "Bloc");
    let (low, high) = part.body().bounds().expect("the block holds matter");
    DVec3::new(high.x, (low.y + high.y) / 2.0, high.z)
}

fn choose_an_edge_for(app: &mut App, test: &str, tool: &str) {
    let edge = on_an_edge_of(test);
    driver::click_exactly(app, "Extrusion");
    driver::click_exactly(app, tool);
    driver::click_at_world_point(app, edge);
    assert_eq!(app.state().the_edges_chosen().len(), 1, "an edge is chosen");
}

#[test]
fn a_command_waits_for_the_panel_of_the_edges() {
    let (test, at) = ("waits_for_the_panel_of_the_edges", Meeting::new());
    let (mut app, model) = a_block_and_a_model(test, &at);
    choose_an_edge_for(&mut app, test, "Chanfrein");
    driver::type_beside(&mut app, "Distance :", "2");

    waits_for(
        test,
        &mut app,
        &model,
        (Busy::InAPanel, Once::Changed),
        |app| {
            driver::click(app, "Appliquer");
        },
    );

    let stands = what_stands(test, "Bloc");
    assert!(
        stands.contains(&("blend", false)),
        "the chamfer is lost: {stands:?}"
    );
}

#[test]
fn a_command_waits_for_the_panel_of_the_extrusion() {
    let (test, at) = ("waits_for_the_panel_of_the_extrusion", Meeting::new());
    let (mut app, model) = a_block_and_a_model(test, &at);
    driver::click_exactly(&mut app, "Extrusion");
    driver::click(&mut app, "Ajout de matière");
    assert!(driver::the_extrusion_panel_is_open(&app));

    waits_for(
        test,
        &mut app,
        &model,
        (Busy::InAPanel, Once::AsItWas),
        |app| {
            driver::click_the_button(app, "Annuler");
            assert!(!driver::the_extrusion_panel_is_open(app), "it is closed");
        },
    );
}

#[test]
fn a_command_waits_for_a_step_reopened() {
    let (test, at) = ("waits_for_a_step_reopened", Meeting::new());
    let (mut app, model) = a_block_and_a_model(test, &at);
    choose_an_edge_for(&mut app, test, "Congé");
    driver::type_beside(&mut app, "Rayon :", "2");
    driver::click(&mut app, "Appliquer");
    driver::open_the_history(&mut app);
    let line = driver::steps(&app).pop().expect("the line of the fillet");
    driver::right_click(&mut app, &line);
    driver::click_the_button(&mut app, "Modifier le congé");
    assert!(driver::reads(&app, "Rayon :"), "the step is reopened");

    waits_for(
        test,
        &mut app,
        &model,
        (Busy::ReopeningAStep, Once::AsItWas),
        |app| {
            driver::click_the_button(app, "Annuler");
        },
    );
}

#[test]
fn a_command_waits_for_the_reading_of_an_earlier_step() {
    let (test, at) = ("waits_for_the_reading_of_an_earlier_step", Meeting::new());
    let (mut app, model) = a_block_and_a_model(test, &at);
    driver::click_the_button(&mut app, "Étape 1");
    assert!(
        driver::reads(&app, "1 / 2"),
        "the part is read to its first step"
    );

    waits_for(
        test,
        &mut app,
        &model,
        (Busy::AtAnEarlierStep, Once::AsItWas),
        |app| {
            driver::click_the_button(app, "Étape 2");
        },
    );
}

#[test]
fn what_is_not_a_gesture_holds_no_command() {
    let (test, at) = ("what_is_not_a_gesture", Meeting::new());
    let mut app = reached(a_block_open(test), &at);
    let model = AModel::at_work_on_the_screen(&mut app, &at);
    app.state_mut().wait_for_the_hand_at_most(Duration::ZERO);

    driver::click_in_the_ribbon(&mut app, "Mesurer");
    driver::click_at_world_point(&mut app, ON_THE_TOP);
    assert!(!app.state().what_the_measure_writes().is_empty());
    model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
    driver::press(&mut app, egui::Key::Escape);
    driver::press(&mut app, egui::Key::Escape);

    driver::click_exactly(&mut app, "Esquisse 1");
    driver::click_the_button(&mut app, "Trait 2");
    assert!(app.state().the_row_lit_by_a_click().is_some());
    model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());

    open_a_sketch_on_the_top(&mut app);
    let said = model.refused(&mut app, "start_sketch", a_sketch_of_the_model_s());
    is_told(&said, &["step 6: sketch 4"]);
    model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
    driver::click(&mut app, "Ligne (L)");
    model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());

    assert_eq!(sketches_of_the_model_s(test), 4);
    assert!(
        driver::a_sketch_is_open(&app),
        "the user's sketch was closed"
    );
}

#[test]
fn a_change_of_the_user_s_is_told_once_to_a_model_that_holds_nothing() {
    let (test, at) = ("a_change_is_told_once", Meeting::new());
    let mut app = reached(a_block_open(test), &at);
    let model = AModel::at_work_on_the_screen(&mut app, &at);
    model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());

    a_sketch_in_place_of_the_model_s(&mut app);
    let said = model.refused(&mut app, "start_sketch", a_sketch_of_the_model_s());

    is_told(&said, &["undone: step 4: sketch 2", "; step 5: sketch 3"]);
    let by_hand = the_block_then(&[("sketch", false)]);
    assert_eq!(what_stands(test, "Bloc"), by_hand);
    for _ in 0..2 {
        model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
    }
    assert_eq!(sketches_of_the_model_s(test), 2);

    a_sketch_by_hand(&mut app);
    model.done(&mut app, "describe_part", json!({}));
    model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
}

fn close_the_part(app: &mut App) {
    driver::click(app, "Accueil");
}

fn open_the_part(app: &mut App) {
    driver::open_the_recent_part(app, "Bloc");
}

/// The user goes back over the model's sketch, by a click on the last line of
/// the block, and lays one in its place.
fn a_sketch_in_place_of_the_model_s(app: &mut App) {
    driver::open_the_history(app);
    driver::click_the_button(app, "3. Extrusion 1");
    a_sketch_by_hand(app);
}

#[test]
fn what_the_user_changed_in_a_part_opened_again_is_told_once() {
    type Goes = fn(App, &AModel, (&str, &Meeting)) -> App;
    let ways: [(&str, Goes); 4] = [
        ("from_its_file", |mut app, model, _| {
            close_the_part(&mut app);
            let made = model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
            assert_eq!(made["done"], "in the file");
            open_the_part(&mut app);
            a_sketch_in_place_of_the_model_s(&mut app);
            app
        }),
        ("closed_then_changed", |mut app, model, _| {
            model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
            close_the_part(&mut app);
            open_the_part(&mut app);
            a_sketch_in_place_of_the_model_s(&mut app);
            app
        }),
        ("changed_then_closed", |mut app, model, _| {
            model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
            a_sketch_in_place_of_the_model_s(&mut app);
            close_the_part(&mut app);
            open_the_part(&mut app);
            app
        }),
        (
            "started_again_then_changed",
            |mut app, model, (test, at)| {
                model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
                let mut app = started_again_on_the_part(app, test, at);
                a_sketch_in_place_of_the_model_s(&mut app);
                app
            },
        ),
    ];
    for (way, goes) in ways {
        let (test, at) = (format!("opened_again_{way}"), Meeting::new());
        let mut app = reached(a_block_open(&test), &at);
        let model = AModel::at_work_on_the_screen(&mut app, &at);
        model.done(&mut app, "describe_part", json!({}));
        let mut app = goes(app, &model, (&test, &at));

        let read = model.asks(&mut app, "start_sketch", a_sketch_of_the_model_s());

        let said = read.expect_err(way);
        is_told(&said, &["undone: step 4: sketch 2", "; step 5: sketch"]);
        let by_hand = the_block_then(&[("sketch", false)]);
        assert_eq!(what_stands(&test, "Bloc"), by_hand, "{way}");
        for _ in 0..2 {
            let report = model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
            assert!(report["notes"].is_null(), "{way}: {report}");
        }
    }
}

#[test]
fn what_the_user_changed_is_told_in_the_file_once_the_part_is_closed() {
    let (test, at) = ("told_in_the_file", Meeting::new());
    let mut app = reached(a_block_open(test), &at);
    let model = AModel::at_work_on_the_screen(&mut app, &at);
    model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
    a_sketch_in_place_of_the_model_s(&mut app);
    close_the_part(&mut app);

    let said = model.refused(&mut app, "start_sketch", a_sketch_of_the_model_s());

    is_told(&said, &["undone: step 4: sketch 2", "; step 5: sketch"]);
    let by_hand = the_block_then(&[("sketch", false)]);
    assert_eq!(what_stands(test, "Bloc"), by_hand, "refused, and done");
    for _ in 0..2 {
        let report = model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
        assert_eq!(report["done"], "in the file");
        assert!(report["notes"].is_null(), "{report}");
    }
}

#[test]
fn what_a_session_knows_is_what_it_says() {
    let (test, at) = ("known_by_its_session", Meeting::new());
    let mut app = reached(a_block_open(test), &at);
    let mut before = AServer::beside(&at);
    let looks = || ("describe_part", json!({}));
    let draws = || ("start_sketch", a_sketch_of_the_model_s());
    let looked = before.gives(&mut app, looks(), json!({}));
    let known = looked["done"]["told"].clone();
    assert_ne!(known, Value::Null, "nothing says what was told: {looked}");
    drop(before);
    a_sketch_by_hand(&mut app);

    let mut since = AServer::beside(&at);
    let mut told = Value::Null;
    for time in ["on another way", "its answer lost", "lost again"] {
        let answer = since.gives(&mut app, draws(), json!({"told": known}));
        let said = answer["refused_once"]["said"].as_str();
        is_told(
            said.unwrap_or_else(|| panic!("{time}: {answer}")),
            &["step 4: sketch 2"],
        );
        told = answer["refused_once"]["told"].clone();
        let looked = since.gives(&mut app, looks(), json!({"told": known}));
        let noted = looked["done"]["report"]["told"]["notes"].to_string();
        assert!(noted.contains("step 4: sketch 2"), "{time}: {looked}");
        assert_eq!(looked["done"]["told"], told, "{time}");
    }
    assert_eq!(sketches_of_the_model_s(test), 0, "refused, and done");

    let drawn = since.gives(&mut app, draws(), json!({ "told": told }));
    assert!(drawn["done"].is_object(), "refused twice: {drawn}");
    assert_eq!(sketches_of_the_model_s(test), 1);
}

#[test]
fn a_part_opened_again_as_the_model_knows_it_refuses_nothing() {
    let (test, at) = ("opened_again_as_it_is", Meeting::new());
    let mut app = reached(a_block_open(test), &at);
    let model = AModel::at_work_on_the_screen(&mut app, &at);
    let mut made = 0;
    let mut a_sketch = |app: &mut App, place: &str| {
        let report = model.done(app, "start_sketch", a_sketch_of_the_model_s());
        assert_eq!(report["done"], place);
        assert!(report["notes"].is_null(), "{report}");
        made += 1;
        assert_eq!(sketches_of_the_model_s(test), made);
    };
    a_sketch(&mut app, "on the screen");

    close_the_part(&mut app);
    open_the_part(&mut app);
    a_sketch(&mut app, "on the screen");

    close_the_part(&mut app);
    a_sketch(&mut app, "in the file");
    a_sketch(&mut app, "in the file");
    open_the_part(&mut app);
    a_sketch(&mut app, "on the screen");
    a_sketch(&mut app, "on the screen");

    let mut app = started_again_on_the_part(app, test, &at);
    a_sketch(&mut app, "on the screen");
}

#[test]
fn a_change_of_the_user_s_while_a_command_computes_is_kept_with_it() {
    let (test, at) = ("a_change_while_a_command_computes", Meeting::new());
    let mut app = reached(a_block_open(test), &at);
    let model = AModel::at_work_on_the_screen(&mut app, &at);
    let gate = Gate::on(&mut app);
    let given = model.gives("start_sketch", a_sketch_of_the_model_s());
    gate.wait_for_try(&mut app, 1);

    a_sketch_by_hand(&mut app);
    gate.let_go_of_all();
    let report = answered(&mut app, given).expect("it is done again");

    assert_eq!(report["done"], "on the screen");
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", false), ("sketch", true)])
    );
    for name in ["Esquisse 2", "Esquisse 3"] {
        assert!(
            driver::in_the_tree(&app, name),
            "no « {name} » on the screen"
        );
    }
    let threads = gate.begun_on();
    assert_eq!(threads.len(), 2, "tried once on each of the two parts");
    let window = std::thread::current().id();
    assert!(
        !threads.contains(&window),
        "the window computed the command"
    );
}

#[test]
fn a_task_taken_back_while_a_command_computes_stays_out() {
    let line = json!({"sketch": 2, "from": {"x": 0, "y": 0}, "to": {"x": 30, "y": 0}});
    for (command, arguments, lands) in [
        ("start_sketch", a_sketch_of_the_model_s(), true),
        ("draw_line", line, false),
    ] {
        let (test, at) = (format!("taken_back_as_{command}_computes"), Meeting::new());
        let mut app = reached(a_block_open(&test), &at);
        let model = AModel::at_work_on_the_screen(&mut app, &at);
        model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
        assert_eq!(stands(&test), [1, 2, 3, 4], "the fixture");
        let gate = Gate::on(&mut app);
        let given = model.gives(command, arguments.clone());
        gate.wait_for_try(&mut app, 1);

        driver::click_the_block(&mut app, 0);
        driver::click_in_the_history(&mut app, TAKE_BACK);
        assert_eq!(stands(&test), [1, 2, 3], "{command}: taken back at once");
        gate.let_go_of_all();
        let read = answered(&mut app, given);

        let said = read.expect_err("it is told what was undone");
        assert!(said.contains("undone: step 4"), "{command}: {said}");
        assert_eq!(stands(&test), [1, 2, 3], "{command}: nothing lands");
        let again = model.asks(&mut app, command, arguments);
        assert_eq!(again.is_ok(), lands, "{command}, given again: {again:?}");
        let left = stands(&test);
        assert_eq!(left.len(), 3 + usize::from(lands), "{command}: {left:?}");
        assert!(!left.contains(&4), "{command}: it came back: {left:?}");
        driver::click_in_the_history(&mut app, PUT_BACK);
        assert_eq!(stands(&test)[..4], [1, 2, 3, 4], "{command}: put back");
    }
}

#[test]
fn a_user_who_keeps_changing_the_part_is_never_overwritten() {
    let (test, at) = ("a_user_who_keeps_changing", Meeting::new());
    let mut app = reached(a_block_open(test), &at);
    let model = AModel::at_work_on_the_screen(&mut app, &at);
    let gate = Gate::on(&mut app);
    let given = model.gives("start_sketch", a_sketch_of_the_model_s());
    let mut changes = 0;

    let read = loop {
        let read = frames_until(&mut app, "a try or an answer", |_| {
            match given.is_answered() {
                Some(read) => Some(Some(read)),
                None => (gate.begun_on().len() > changes).then_some(None),
            }
        });
        if let Some(read) = read {
            break read;
        }
        assert!(changes < 5, "it is tried again and again");
        a_sketch_by_hand(&mut app);
        changes += 1;
        gate.let_go(changes);
    };

    assert_eq!(read, Err(Refusal::ChangedMeanwhile.to_string()));
    assert_eq!(changes, 3, "once, then done again twice at most");
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", false); 3])
    );
}

#[test]
fn a_gesture_begun_while_a_command_computes_goes_to_its_end() {
    let (test, at) = ("a_gesture_begun_while_a_command_computes", Meeting::new());
    let (mut app, model) = a_block_and_a_model(test, &at);
    open_a_sketch(&mut app);
    let gate = Gate::on(&mut app);
    let given = model.gives("start_sketch", a_sketch_of_the_model_s());
    gate.wait_for_try(&mut app, 1);

    driver::start_a_line(&mut app);
    gate.let_go_of_all();
    still_waits(&mut app, &given);
    driver::click_at_sketch_point(&mut app, driver::A_POINT_BELOW_AND_RIGHT);
    driver::press(&mut app, egui::Key::Escape);
    answered(&mut app, given).expect("the line is drawn");

    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", false), ("line", false), ("sketch", true)])
    );
}

#[test]
fn a_part_left_for_another_while_a_command_computes_is_the_only_one_changed() {
    let (test, at) = ("a_part_left_for_another", Meeting::new());
    let mut app = reached(a_block_open(test), &at);
    let model = AModel::at_work_on_the_screen(&mut app, &at);
    let gate = Gate::on(&mut app);
    let given = model.gives("start_sketch", a_sketch_of_the_model_s());
    gate.wait_for_try(&mut app, 1);

    driver::click(&mut app, "Accueil");
    driver::open_the_recent_part(&mut app, "Autre");
    let another = std::fs::read(driver::the_part_s_file(test, "Autre")).expect("its file");
    gate.let_go_of_all();
    let report = answered(&mut app, given).expect("it is done where the part is");

    assert_eq!(report["done"], "in the file");
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", true)])
    );
    let sketched_on = |step: &Operation| matches!(step, Operation::CreateSketch { on: None, .. });
    let part = in_the_file(test, "Bloc");
    assert!(
        part.history
            .in_effect()
            .map(|(_, operation)| operation)
            .last()
            .is_some_and(sketched_on)
    );
    assert!(
        !driver::in_the_tree(&app, "Esquisse 1"),
        "it landed on « Autre »"
    );
    driver::click(&mut app, "Accueil");
    let after = std::fs::read(driver::the_part_s_file(test, "Autre")).expect("its file");
    assert!(after == another, "the file of « Autre » was written");
}

fn a_block_shown(test: &str, at: &Meeting) -> (App, AModel) {
    let mut app = reached(a_block_open(test), at);
    let model = AModel::at_work_on_the_screen(&mut app, at);
    (app, model)
}

fn a_dialog_is_open() -> String {
    Refusal::UserBusy(Busy::InADialog).to_string()
}

/// The dialog is closed: frames enough for whatever is left to land.
fn nothing_lands(app: &mut App, test: &str) {
    frames_for(app, Duration::from_millis(400));
    app.run();
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[]),
        "it landed after it was refused"
    );
}

#[test]
fn a_dialog_holds_up_no_work_on_another_file() {
    let (test, at) = ("a_dialog_holds_up_no_work", Meeting::new());
    let (_app, model) = a_block_shown(test, &at);

    for (name, arguments, place) in [
        ("open_part", json!({}), "on the screen"),
        ("create_part", json!({"name": "Beside"}), "in the file"),
        ("start_sketch", a_sketch_of_the_model_s(), "in the file"),
        ("describe_part", json!({}), "in the file"),
    ] {
        let read = model.gives(name, arguments).answered_with_no_frame();
        let report = read.unwrap_or_else(|said| panic!("{name} was refused: {said}"));
        assert_eq!(report["done"], place, "{name}");
    }
}

#[test]
fn a_command_given_while_a_dialog_is_open_is_refused_and_never_lands() {
    let (test, at) = ("given_while_a_dialog_is_open", Meeting::new());
    let (mut app, model) = a_block_shown(test, &at);
    app.state_mut()
        .wait_for_the_window_at_most(Duration::from_millis(300));

    for (name, arguments) in [
        ("start_sketch", a_sketch_of_the_model_s()),
        ("describe_part", json!({})),
    ] {
        let read = model.gives(name, arguments).answered_with_no_frame();
        assert_eq!(read, Err(a_dialog_is_open()), "{name}");
    }

    assert!(a_dialog_is_open().contains("a dialog"));
    app.state_mut().wait_for_the_window_at_most(LONG);
    nothing_lands(&mut app, test);
    let report = model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
    assert_eq!(report["done"], "on the screen");
}

#[test]
fn a_command_that_computed_while_a_dialog_opened_is_refused_and_never_lands() {
    let (test, at) = ("computed_while_a_dialog_opened", Meeting::new());
    let (mut app, model) = a_block_shown(test, &at);
    let gate = Gate::on(&mut app);
    let given = model.gives("start_sketch", a_sketch_of_the_model_s());
    gate.wait_for_try(&mut app, 1);
    app.state_mut()
        .wait_for_the_window_at_most(Duration::from_millis(300));

    gate.let_go_of_all();
    let read = given.answered_with_no_frame();

    assert_eq!(read, Err(a_dialog_is_open()));
    nothing_lands(&mut app, test);
}

#[test]
fn a_command_is_called_off_while_a_dialog_is_open() {
    let (test, at) = ("called_off_while_a_dialog_is_open", Meeting::new());
    let (mut app, model) = a_block_shown(test, &at);
    app.state_mut().wait_for_the_window_at_most(LONG);
    let given = model.gives("start_sketch", a_sketch_of_the_model_s());
    std::thread::sleep(Duration::from_millis(300));
    assert!(given.is_answered().is_none(), "it did not wait");

    given.call_off();

    let read = given.answered_with_no_frame();
    assert_eq!(read, Err(Refusal::CalledOff.to_string()));
    nothing_lands(&mut app, test);
}

#[test]
fn a_command_that_computes_for_long_is_no_dialog() {
    let (test, at) = ("computes_for_long", Meeting::new());
    let (mut app, model) = a_block_shown(test, &at);
    let gate = Gate::on(&mut app);
    app.state_mut()
        .wait_for_the_window_at_most(Duration::from_secs(1));
    let given = model.gives("start_sketch", a_sketch_of_the_model_s());
    gate.wait_for_try(&mut app, 1);

    for _ in 0..5 {
        still_waits(&mut app, &given);
    }
    gate.let_go_of_all();

    let report = answered(&mut app, given).expect("it computed for long");
    assert_eq!(report["done"], "on the screen");
}

#[test]
fn what_looks_is_answered_while_a_change_computes() {
    let (test, at) = ("what_looks_while_a_change_computes", Meeting::new());
    let (mut app, model) = a_block_shown(test, &at);
    let another = AModel::at_work_on_the_screen(&mut app, &at);
    let gate = Gate::on(&mut app);
    let change = model.gives("start_sketch", a_sketch_of_the_model_s());
    gate.wait_for_try(&mut app, 1);

    let look = another.gives("describe_part", json!({}));
    gate.wait_for_try(&mut app, 2);
    gate.let_go_alone(2);
    let told = answered(&mut app, look).expect("the part is described");

    assert_eq!(told["answer"]["steps"].as_array().map(Vec::len), Some(3));
    assert!(change.is_answered().is_none(), "the change is still held");
    let threads = gate.begun_on();
    assert_ne!(threads[0], threads[1], "one thread does both");
    gate.let_go_of_all();
    answered(&mut app, change).expect("the change lands");
    assert_eq!(sketches_of_the_model_s(test), 1);
}

#[test]
fn a_command_called_off_delays_none_of_those_after_it() {
    let (test, at) = ("called_off_delays_none", Meeting::new());
    let (mut app, model) = a_block_shown(test, &at);
    let gate = Gate::on(&mut app);
    for (name, arguments) in [
        ("start_sketch", a_sketch_of_the_model_s()),
        ("describe_part", json!({})),
    ] {
        let held = gate.begun_on().len() + 1;
        let given = model.gives(name, arguments.clone());
        gate.wait_for_try(&mut app, held);
        given.call_off();
        let read = answered(&mut app, given);
        assert_eq!(read, Err(Refusal::CalledOff.to_string()), "{name}");

        let next = model.gives(name, arguments);
        gate.wait_for_try(&mut app, held + 1);
        gate.let_go_alone(held + 1);
        answered(&mut app, next).unwrap_or_else(|said| panic!("{name}: {said}"));
    }

    gate.let_go_of_all();
    frames_for(&mut app, Duration::from_millis(400));
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", true)]),
        "the one called off landed"
    );
}

#[test]
fn no_more_than_eight_commands_compute_at_once() {
    let (test, at) = ("no_more_than_eight_compute", Meeting::new());
    let (mut app, model) = a_block_shown(test, &at);
    let gate = Gate::on(&mut app);

    for _ in 0..12 {
        let given = model.gives("start_sketch", a_sketch_of_the_model_s());
        frames_for(&mut app, Duration::from_millis(150));
        given.call_off();
        let read = answered(&mut app, given);
        assert_eq!(read, Err(Refusal::CalledOff.to_string()));
    }

    let left_behind = gate.begun_on().len();
    assert!((2..=8).contains(&left_behind), "{left_behind} at once");
    let given = model.gives("start_sketch", a_sketch_of_the_model_s());
    frames_for(&mut app, Duration::from_millis(150));
    gate.let_go_of_all();
    answered(&mut app, given).expect("a thread is free again");
    assert_eq!(sketches_of_the_model_s(test), 1);
}
