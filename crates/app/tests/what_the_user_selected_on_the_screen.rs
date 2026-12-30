//! Slice 3 of #1369: "this face" is what the user's own hand lit on the screen,
//! with the gestures there are already. What `selected` then stands for in each
//! command is held in `crates/mcp/tests/what_the_user_selected.rs`; here, that
//! the application says it, in the order it was picked. The whole transcription
//! is in `a_model_works_in_the_open_application.rs`, and what the tests ask of
//! the application in `a_model_beside/mod.rs`.
//!
//! What was selected last is what is said. It is still said once its tool is
//! put down, until something else is selected or the part changes, whoever
//! changed it. A command takes what is selected as it arrives, and keeps it for as
//! long as it waits or is done again.
//!
//! - `a_face_picked_with_mesurer_is_said_after_the_tool_is_put_down_and_until_the_part_changes`
//! - `an_edge_and_a_corner_picked_with_mesurer_are_said_in_their_order`
//! - `the_edges_chosen_for_conge_are_said_after_its_panel_is_closed_and_rounded_by_the_model`
//! - `a_line_selected_in_a_sketch_is_said_with_its_sketch_after_it_is_finished`
//! - `a_row_lit_in_the_panel_is_said_and_takes_the_place_of_the_face_before_it`
//! - `nothing_selected_is_refused_in_words`
//! - `a_command_that_waits_keeps_what_was_selected_as_it_came`
//! - `a_command_done_again_keeps_what_was_selected_as_it_came`
//! - `a_line_drawn_in_the_place_of_the_one_selected_is_never_taken_for_it`: undone
//!   and drawn otherwise while the command computed, the new line has the name of
//!   the old one; refused, `NotSelected::Gone`, and nothing is selected any more
//!   when it is given again. The model that gives it was told nothing of the part:
//!   one that was is refused first for what changed, as #1370 has it

mod a_model_beside;
mod driver;
mod meeting;

use a_model_beside::{
    AModel, BLOCK, Gate, ON_THE_TOP, OVER_THE_FRONT, OVER_THE_RIGHT, a_block_open,
    a_sketch_by_hand, answered, in_the_file, reached, still_waits, the_block_then, what_stands,
};
use driver::App;
use glam::DVec3;
use larissa_mcp::NotSelected;
use larissa_part::Operation;
use meeting::Meeting;
use serde_json::{Value, json};

fn open(test: &str, at: &Meeting) -> (App, AModel) {
    let mut app = reached(a_block_open(test), at);
    let model = AModel::at_work_on_the_screen(&mut app, at);
    (app, model)
}

/// The names of what is selected, and the sketch it is in.
fn selected(app: &mut App, model: &AModel) -> (Vec<String>, Value) {
    let report = model.done(app, "read_selection", json!({}));
    let names = report["answer"]["selected"].as_array().expect("a list");
    let names = names
        .iter()
        .map(|name| name.as_str().expect("a name").to_string());
    (names.collect(), report["answer"]["sketch"].clone())
}

fn nothing_is_selected(app: &mut App, model: &AModel, when: &str) {
    let said = model.refused(app, "read_selection", json!({}));
    assert_eq!(said, NotSelected::Nothing.to_string(), "{when}");
}

/// What `describe_body` says of the thing of that name.
fn told(app: &mut App, model: &AModel, kind: &str, name: &str) -> Value {
    let report = model.done(app, "describe_body", json!({}));
    let all = report["answer"][kind].as_array().expect("a list");
    let found = all.iter().find(|thing| thing["name"] == name);
    found
        .unwrap_or_else(|| panic!("no {name} in the part"))
        .clone()
}

fn place(told: &Value) -> DVec3 {
    let along = |axis: &str| told[axis].as_f64().expect("a coordinate");
    DVec3::new(along("x"), along("y"), along("z"))
}

fn middle_of(edge: &Value) -> DVec3 {
    (place(&edge["from"]) + place(&edge["to"])) / 2.0
}

fn escape_twice(app: &mut App) {
    driver::press(app, egui::Key::Escape);
    driver::press(app, egui::Key::Escape);
}

#[test]
fn a_face_picked_with_mesurer_is_said_after_the_tool_is_put_down_and_until_the_part_changes() {
    let at = Meeting::new();
    let (mut app, model) = open("a_face_picked_with_mesurer", &at);
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    driver::click_at_world_point(&mut app, ON_THE_TOP);

    let (names, sketch) = selected(&mut app, &model);
    assert_eq!((names.len(), &sketch), (1, &Value::Null), "{names:?}");
    let face = told(&mut app, &model, "faces", &names[0]);
    assert!(place(&face["normal"]).distance(DVec3::Z) < 1e-6, "{face}");
    assert!((place(&face["point"]).z - BLOCK.z).abs() < 1e-6, "{face}");

    escape_twice(&mut app);
    assert!(app.state().what_the_measure_writes().is_empty());
    assert_eq!(selected(&mut app, &model).0, names, "the tool is put down");

    a_sketch_by_hand(&mut app);
    nothing_is_selected(&mut app, &model, "the user changed the part");
}

#[test]
fn an_edge_and_a_corner_picked_with_mesurer_are_said_in_their_order() {
    let at = Meeting::new();
    let (mut app, model) = open("an_edge_and_a_corner_picked", &at);
    let corner = BLOCK;
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    driver::click_at_world_point(&mut app, OVER_THE_FRONT);
    driver::click_at_world_point(&mut app, corner);

    let (names, _) = selected(&mut app, &model);

    assert_eq!(names.len(), 2, "{names:?}");
    let edge = told(&mut app, &model, "edges", &names[0]);
    assert!(middle_of(&edge).distance(OVER_THE_FRONT) < 1e-6, "{edge}");
    let standing = told(&mut app, &model, "corners", &names[1]);
    assert!(place(&standing["at"]).distance(corner) < 1e-6, "{standing}");
}

#[test]
fn the_edges_chosen_for_conge_are_said_after_its_panel_is_closed_and_rounded_by_the_model() {
    let (test, at) = ("the_edges_chosen_for_conge", Meeting::new());
    let (mut app, model) = open(test, &at);
    driver::click_exactly(&mut app, "Extrusion");
    driver::click_exactly(&mut app, "Congé");
    driver::click_at_world_point(&mut app, OVER_THE_RIGHT);
    let command = egui::Modifiers::COMMAND;
    driver::click_at_world_point_with(&mut app, OVER_THE_FRONT, command);

    let (names, _) = selected(&mut app, &model);
    assert_eq!(names.len(), 2, "{names:?}");
    for (name, over) in names.iter().zip([OVER_THE_RIGHT, OVER_THE_FRONT]) {
        let edge = told(&mut app, &model, "edges", name);
        assert!(middle_of(&edge).distance(over) < 1e-6, "{edge}");
    }

    driver::click_the_button(&mut app, "Annuler");
    assert_eq!(selected(&mut app, &model).0, names, "the panel is closed");

    let rounded = json!({"edges": ["selected"], "shape": "fillet", "size": 3});
    model.done(&mut app, "blend_edges", rounded);
    let part = in_the_file(test, "Bloc");
    let last = part
        .history
        .in_effect()
        .map(|(_, operation)| operation)
        .last()
        .cloned();
    assert!(
        matches!(&last, Some(Operation::Blend { edges, .. }) if edges.len() == 2),
        "{last:?}"
    );
    nothing_is_selected(&mut app, &model, "the model changed the part");
}

#[test]
fn a_line_selected_in_a_sketch_is_said_with_its_sketch_after_it_is_finished() {
    let (test, at) = ("a_line_selected_in_a_sketch", Meeting::new());
    let mut app = reached(driver::a_block(test), &at);
    let model = AModel::at_work_on_the_screen(&mut app, &at);
    driver::bring_into_the_ribbon(&mut app, "Nouvelle esquisse");
    driver::start_a_sketch(&mut app);
    driver::draw_a_segment(&mut app);
    driver::click(&mut app, "Sélection (S)");
    nothing_is_selected(&mut app, &model, "a sketch is open and nothing taken");

    driver::click_at_sketch_point(&mut app, driver::ON_THE_SEGMENT);
    let the_line = (vec!["line 1".to_string()], json!(2));
    assert_eq!(selected(&mut app, &model), the_line);
    driver::finish_the_sketch(&mut app);
    assert_eq!(
        selected(&mut app, &model),
        the_line,
        "the sketch is finished"
    );

    let erased = json!({"sketch": 2, "of": ["selected"]});
    model.done(&mut app, "erase", erased);
    assert_eq!(what_stands(test, "Bloc").last(), Some(&("erased", true)));
    assert!(
        !driver::in_the_tree(&app, "Trait 1"),
        "it is still on the screen"
    );
}

#[test]
fn a_row_lit_in_the_panel_is_said_and_takes_the_place_of_the_face_before_it() {
    let at = Meeting::new();
    let (mut app, model) = open("a_row_lit_in_the_panel", &at);
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    driver::click_at_world_point(&mut app, ON_THE_TOP);
    escape_twice(&mut app);
    let (names, _) = selected(&mut app, &model);
    assert!(names[0].starts_with("face "), "{names:?}");

    driver::click_exactly(&mut app, "Esquisse 1");
    driver::click_the_button(&mut app, "Trait 2");
    assert!(app.state().the_row_lit_by_a_click().is_some());

    let the_line = (vec!["line 2".to_string()], json!(1));
    assert_eq!(selected(&mut app, &model), the_line);
}

#[test]
fn nothing_selected_is_refused_in_words() {
    let at = Meeting::new();
    let (mut app, model) = open("nothing_selected", &at);

    nothing_is_selected(&mut app, &model, "nothing was ever selected");
    let said = model.refused(&mut app, "start_sketch", json!({"face": "selected"}));
    assert_eq!(said, NotSelected::Nothing.to_string());
}

/// The hand picks the top of the block with « Mesurer », then puts it down.
fn pick_the_top(app: &mut App) {
    driver::click_in_the_ribbon(app, "Mesurer");
    driver::click_at_world_point(app, ON_THE_TOP);
    escape_twice(app);
}

/// The last sketch of the block lies on its top.
fn the_last_sketch_is_on_the_top(test: &str) {
    let part = in_the_file(test, "Bloc");
    let plane = part.sketches().last().expect("a sketch").plane;
    let origin = plane.to_world(glam::DVec2::ZERO);
    assert!((origin.z - BLOCK.z).abs() < 1e-9, "elsewhere: {plane:?}");
    assert!(
        plane.normal().distance(DVec3::Z) < 1e-9,
        "elsewhere: {plane:?}"
    );
}

#[test]
fn a_command_that_waits_keeps_what_was_selected_as_it_came() {
    let (test, at) = ("a_command_that_waits_keeps", Meeting::new());
    let (mut app, model) = open(test, &at);
    pick_the_top(&mut app);
    driver::click_exactly(&mut app, "Extrusion");
    driver::click_exactly(&mut app, "Congé");
    let given = model.gives("start_sketch", json!({"face": "selected"}));
    still_waits(&mut app, &given);

    driver::click_at_world_point(&mut app, OVER_THE_FRONT);
    assert_eq!(app.state().the_edges_chosen().len(), 1, "an edge is chosen");
    driver::click_the_button(&mut app, "Annuler");

    answered(&mut app, given).expect("the face was selected as it came");
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", true)])
    );
    the_last_sketch_is_on_the_top(test);
}

#[test]
fn a_command_done_again_keeps_what_was_selected_as_it_came() {
    let (test, at) = ("a_command_done_again_keeps", Meeting::new());
    let (mut app, model) = open(test, &at);
    pick_the_top(&mut app);
    let gate = Gate::on(&mut app);
    let given = model.gives("start_sketch", json!({"face": "selected"}));
    gate.wait_for_try(&mut app, 1);

    a_sketch_by_hand(&mut app);
    gate.let_go_of_all();

    answered(&mut app, given).expect("no face changed its name");
    assert_eq!(gate.begun_on().len(), 2, "it was done again");
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", false), ("sketch", true)])
    );
    the_last_sketch_is_on_the_top(test);
}

#[test]
fn a_line_drawn_in_the_place_of_the_one_selected_is_never_taken_for_it() {
    let (test, at) = ("a_line_drawn_in_the_place_of_another", Meeting::new());
    let mut app = reached(driver::a_block(test), &at);
    let model = AModel::at_work_on_the_screen(&mut app, &at);
    let another = AModel::at_work_on_the_screen(&mut app, &at);
    driver::bring_into_the_ribbon(&mut app, "Nouvelle esquisse");
    driver::start_a_sketch(&mut app);
    driver::draw_a_segment(&mut app);
    driver::click(&mut app, "Sélection (S)");
    driver::click_at_sketch_point(&mut app, driver::ON_THE_SEGMENT);
    let the_line = (vec!["line 1".to_string()], json!(2));
    assert_eq!(selected(&mut app, &another), the_line);
    let gate = Gate::on(&mut app);
    let given = model.gives("erase", json!({"sketch": 2, "of": ["selected"]}));
    gate.wait_for_try(&mut app, 1);

    driver::press_with_command(&mut app, egui::Key::Z);
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", false)]),
        "the line is undone"
    );
    driver::start_a_line(&mut app);
    driver::click_at_sketch_point(&mut app, driver::A_POINT_FURTHER_ALONG);
    driver::press(&mut app, egui::Key::Escape);
    let drawn_again = the_block_then(&[("sketch", false), ("line", false)]);
    assert_eq!(what_stands(test, "Bloc"), drawn_again);
    gate.let_go_of_all();

    let read = answered(&mut app, given);
    assert_eq!(read, Err(NotSelected::Gone.to_string()));
    // Another model, which was refused nothing: the first would be warned besides.
    let again = json!({"sketch": 2, "of": ["selected"]});
    another.done(&mut app, "describe_part", json!({}));
    let said = another.refused(&mut app, "erase", again);
    assert_eq!(said, NotSelected::Nothing.to_string());
    assert_eq!(what_stands(test, "Bloc"), drawn_again, "it was erased");
}
