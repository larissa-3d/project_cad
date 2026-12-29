//! Slice 3 of #1369: a command of a model and the hand of the user on one part.
//! A command does not cut a gesture short, the user's work is never lost to one
//! that computes meanwhile, and nothing lands on a part it was not given for.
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
//! - `what_is_not_a_gesture_holds_no_command`: measuring, a lit row, a sketch
//!   open with a tool in hand and nothing begun
//! - `a_change_of_the_user_s_while_a_command_computes_is_kept_with_it`: the
//!   command is done again on the part as it became, off the thread of the window
//! - `a_user_who_keeps_changing_the_part_is_never_overwritten`: tried three times,
//!   then refused
//! - `a_gesture_begun_while_a_command_computes_goes_to_its_end`
//! - `a_part_left_for_another_while_a_command_computes_is_the_only_one_changed`:
//!   the application answers `NotOpen`, and the server does it in the file, which
//!   the report says

mod a_model_beside;
mod driver;
mod meeting;

use std::time::Duration;

use a_model_beside::{
    AModel, Gate, ON_THE_TOP, a_block_open, a_sketch_by_hand, a_sketch_of_the_model_s, answered,
    frames_until, in_the_file, open_a_sketch_on_the_top, reached, still_waits, the_block_then,
    what_stands,
};
use driver::App;
use glam::DVec3;
use larissa_mcp::{Busy, Refusal};
use larissa_part::Operation;
use meeting::Meeting;
use serde_json::json;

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

/// The user is in the middle of something, which `end` ends.
fn waits_for(test: &str, app: &mut App, model: &AModel, busy: Busy, end: impl FnOnce(&mut App)) {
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

    let report = answered(app, given).expect("the gesture is over");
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

    waits_for(test, &mut app, &model, Busy::Dragging, |app| {
        app.event(egui::Event::PointerButton {
            pos: there,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        app.run();
    });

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

    waits_for(test, &mut app, &model, Busy::Drawing, |app| {
        driver::click_at_sketch_point(app, driver::A_POINT_BELOW_AND_RIGHT);
        driver::press(app, egui::Key::Escape);
    });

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

    waits_for(test, &mut app, &model, Busy::TypingAValue, |app| {
        driver::press(app, egui::Key::Enter);
        driver::press(app, egui::Key::Escape);
    });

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

    waits_for(test, &mut app, &model, Busy::InAPanel, |app| {
        driver::click(app, "Appliquer");
    });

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

    waits_for(test, &mut app, &model, Busy::InAPanel, |app| {
        driver::click_the_button(app, "Annuler");
        assert!(!driver::the_extrusion_panel_is_open(app), "it is closed");
    });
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

    waits_for(test, &mut app, &model, Busy::ReopeningAStep, |app| {
        driver::click_the_button(app, "Annuler");
    });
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

    waits_for(test, &mut app, &model, Busy::AtAnEarlierStep, |app| {
        driver::click_the_button(app, "Étape 2");
    });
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
            .applied_operations()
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
