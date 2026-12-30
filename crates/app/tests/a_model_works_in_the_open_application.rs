//! A model works in the open application, the user sees it happen and carries on
//! by hand. The application is the driver's, on the real disk; the model's side
//! is a real session over the real socket, and once the real process of
//! `larissa-3d --mcp`. What the tests ask of the application is in
//! `a_model_beside/mod.rs`, and of the socket in
//! `the_way_between_the_two_processes.rs`. `main` hears the models at
//! `Address::of(&locations)`, and gives its server `TheApplication::at` the same.
//!
//! Closes #1369.
//! - A command of the model acts on the part open on the screen and shows as it
//!   lands. — `a_command_lands_on_the_screen_marked_and_saved_and_the_view_stays`,
//!   and from the real process
//!   `the_real_server_works_on_the_face_selected_in_the_open_application`, and
//!   with no `open_part` before it,
//!   `the_real_server_reads_the_selection_as_its_very_first_call`; said
//!   when its file could not be written,
//!   `a_part_that_could_not_be_written_is_said_so_and_written_with_the_next_command`.
//!   What lands while the user is at work, or in a dialog, in
//!   `a_model_waits_for_the_hand.rs`; the way between the two processes, in
//!   `the_way_between_the_two_processes.rs`; that a part is worked on where it is
//!   open, on the screen or in its file, in
//!   `crates/mcp/tests/a_part_open_on_the_screen.rs` and
//!   `crates/mcp/tests/the_application_goes_or_refuses.rs`
//! - A command may name the user's selection: "this face" is the face selected. —
//!   `the_real_server_works_on_the_face_selected_in_the_open_application`; each
//!   thing the hand selects, in `what_the_user_selected_on_the_screen.rs`; each
//!   command that takes it, in `crates/mcp/tests/what_the_user_selected.rs`
//! - A step made by the model is marked in the history. —
//!   `a_command_lands_on_the_screen_marked_and_saved_and_the_view_stays`; the word
//!   on each line, in `a_model_s_step_in_the_history.rs`; the mark kept through
//!   undo and the file, in
//!   `crates/part/tests/a_model_s_step_is_marked.rs`; every command marking what
//!   it makes, in `crates/mcp/tests/a_command_marks_what_it_makes.rs`
//! - The application shows that a model is working, and a button stops it. The
//!   steps it already made stay. — shown for the real process, until it ends, by
//!   `the_real_server_works_on_the_face_selected_in_the_open_application`; the
//!   button, and the steps that stay, by
//!   `stopped_a_model_changes_nothing_more_until_it_is_let_go_on` in
//!   `a_model_is_seen_and_stopped.rs`
//! - Ctrl+Z takes back the last thing done, whoever did it. — changed since by
//!   #1436, below: the user's own, by
//!   `undoing_takes_back_the_user_s_own_whatever_the_model_did_since`
//! - With no model connected, working by hand is unchanged. —
//!   `drawing_dimensioning_extruding_and_undoing_by_hand_are_what_they_were`,
//!   listening against not listening; at rest,
//!   `with_no_model_the_application_is_what_it_was` in
//!   `a_model_is_seen_and_stopped.rs`; the driver listens for nobody unless a test
//!   says so, so that every other test of this folder is the application by hand;
//!   the file of a part made by hand,
//!   `a_part_made_by_hand_is_written_as_it_was_before_the_marks` in
//!   `crates/part/tests/a_model_s_step_is_marked.rs`
//!
//! #1436, slice 1; the whole transcription is in
//! `crates/part/tests/each_undoes_their_own.rs`.
//! - Ctrl+Z, pressed after both worked, takes back the user's last change and
//!   leaves the model's; redo brings the user's back, and what the model undid
//!   itself is not the user's to redo. —
//!   `undoing_takes_back_the_user_s_own_whatever_the_model_did_since`; over what a
//!   model holds it asks as before, in `the_hand_off_what_a_model_holds.rs`
//! - « Annuler » is greyed when nothing is the user's, and Ctrl+Z does nothing; a
//!   click on a line of the history still goes back over the model's, and
//!   « Rétablir » forward. —
//!   `with_nothing_of_the_user_s_undo_is_greyed_and_a_click_still_goes_back`

mod a_model_beside;
mod driver;
#[cfg(unix)]
mod mcp_client;
mod meeting;

use a_model_beside::{
    AModel, BLOCK, a_block_open, a_sketch_by_hand, a_sketch_of_the_model_s, in_the_file,
    lines_and_their_mark, open_on, reached, the_block, the_block_then, what_stands,
};
use driver::App;
use glam::DVec3;
use larissa_part::Operation;
use meeting::Meeting;
use serde_json::json;

fn where_the_view_is(app: &App) -> [egui::Vec2; 4] {
    [
        DVec3::ZERO,
        DVec3::new(BLOCK.x, 0.0, 0.0),
        DVec3::new(0.0, BLOCK.y, BLOCK.z),
        BLOCK,
    ]
    .map(|point| driver::where_in_the_view(app, point))
}

#[test]
fn a_command_lands_on_the_screen_marked_and_saved_and_the_view_stays() {
    let (test, at) = ("a_command_lands_on_the_screen", Meeting::new());
    let mut app = reached(a_block_open(test), &at);
    let model = AModel::at_work_on_the_screen(&mut app, &at);
    let view = where_the_view_is(&app);
    let corner = |x: f64, y: f64| json!({"x": x, "y": y});

    for (name, arguments) in [
        ("start_sketch", json!({"plane": "xy"})),
        (
            "draw_rectangle",
            json!({"sketch": 2, "corner": corner(40.0, -50.0), "opposite": corner(60.0, -30.0)}),
        ),
        (
            "extrude",
            json!({"sketch": 2, "distance": 10, "mode": "add"}),
        ),
    ] {
        let lines = driver::steps(&app).len();
        let report = model.done(&mut app, name, arguments);
        assert_eq!(report["done"], "on the screen", "{name}");
        // One block, folded as the first of them lands.
        driver::unfold_the_blocks(&mut app);
        assert_eq!(
            driver::steps(&app).len(),
            lines + 1,
            "{name} shows as it lands"
        );
    }

    let expected = [
        ("1. Esquisse 1", false),
        ("2. Rectangle", false),
        ("3. Extrusion 1", false),
        ("4. Esquisse 2", true),
        ("5. Rectangle", true),
        ("6. Extrusion 2", true),
    ];
    assert_eq!(
        lines_and_their_mark(&app),
        expected.map(|(line, marked)| (line.to_string(), marked)),
        "as (the line, whether it reads « modèle »)"
    );
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", true), ("rectangle", true), ("extrusion", true)])
    );
    let (now, before) = (where_the_view_is(&app), view);
    for (now, before) in now.into_iter().zip(before) {
        assert!(
            (now - before).length() < 0.5,
            "the view moved: {before} to {now}"
        );
    }
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    driver::click_at_world_point(&mut app, DVec3::new(50.0, -40.0, 10.0));
    let written = app.state().what_the_measure_writes();
    assert!(
        written
            .iter()
            .any(|pill| pill.text.starts_with("Aire 400 mm²")),
        "the matter is not drawn: {written:?}"
    );
}

fn undo(app: &mut App) {
    driver::press_with_command(app, egui::Key::Z);
}

fn redo(app: &mut App) {
    driver::click(app, "Rétablir");
}

#[test]
fn undoing_takes_back_the_user_s_own_whatever_the_model_did_since() {
    let (by_hand, by_the_model) = (("sketch", false), ("sketch", true));
    for (test, first, second, [the_model_s, the_user_s]) in [
        (
            "undoing_after_the_model_s",
            by_the_model,
            by_hand,
            ["Esquisse 2", "Esquisse 3"],
        ),
        (
            "undoing_before_the_model_s",
            by_hand,
            by_the_model,
            ["Esquisse 3", "Esquisse 2"],
        ),
    ] {
        let at = Meeting::new();
        let mut app = reached(a_block_open(test), &at);
        let model = AModel::at_work_on_the_screen(&mut app, &at);
        for step in [first, second] {
            match step == by_the_model {
                true => {
                    model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
                }
                false => a_sketch_by_hand(&mut app),
            }
        }
        let stands = |steps: &[(&'static str, bool)], app: &App, when: &str| {
            assert_eq!(what_stands(test, "Bloc"), the_block_then(steps), "{when}");
            let shown = [the_model_s, the_user_s].map(|name| driver::in_the_tree(app, name));
            let expected = [by_the_model, by_hand].map(|step| steps.contains(&step));
            assert_eq!(shown, expected, "{when}");
        };
        stands(&[first, second], &app, "both done");
        assert!(!driver::is_enabled(&app, "Rétablir"));

        undo(&mut app);
        stands(&[by_the_model], &app, "undone");
        redo(&mut app);
        stands(&[first, second], &app, "redone");
        driver::click(&mut app, "Annuler");
        stands(&[by_the_model], &app, "undone by the button");
        redo(&mut app);
        stands(&[first, second], &app, "redone again");

        model.done(&mut app, "describe_part", json!({}));
        model.done(&mut app, "undo", json!({}));
        stands(&[by_hand], &app, "undone by the model");
        assert!(
            !driver::is_enabled(&app, "Rétablir"),
            "what the model undid is the user's to redo"
        );
        model.done(&mut app, "redo", json!({}));
        stands(&[first, second], &app, "redone by the model");
    }
}

#[test]
fn with_nothing_of_the_user_s_undo_is_greyed_and_a_click_still_goes_back() {
    let (test, at) = ("nothing_of_the_user_s", Meeting::new());
    let mut part = the_block();
    part.history.sign_as_a_model(0);
    let mut app = reached(open_on(test, part), &at);
    let block = [("sketch", true), ("rectangle", true), ("extrusion", true)];
    assert_eq!(what_stands(test, "Bloc"), block);

    assert!(!driver::is_enabled(&app, "Annuler"), "it is offered");
    undo(&mut app);
    assert_eq!(what_stands(test, "Bloc"), block, "the model's was undone");

    driver::unfold_the_blocks(&mut app);
    driver::click_in_the_history(&mut app, "2. Rectangle");
    assert_eq!(what_stands(test, "Bloc"), block[..2]);
    assert!(!driver::is_enabled(&app, "Annuler"));
    redo(&mut app);
    assert_eq!(what_stands(test, "Bloc"), block, "the user undid it");

    a_sketch_by_hand(&mut app);
    assert!(driver::is_enabled(&app, "Annuler"), "one is the user's");
    undo(&mut app);
    assert_eq!(what_stands(test, "Bloc"), block);
    assert!(!driver::is_enabled(&app, "Annuler"), "none is any more");
}

/// What the user reads and what the file holds, the history unfolded.
#[derive(Debug, PartialEq)]
struct Worked {
    lines: Vec<(String, bool)>,
    on_screen: Vec<String>,
    said: Vec<String>,
    operations: Vec<Operation>,
    in_effect: usize,
}

/// A block drawn and extruded, a line dimensioned in a second sketch, then the
/// dimension undone.
fn worked_by_hand(app: &mut App, test: &str) -> Worked {
    let dimensions = || in_the_file(test, "Bloc").sketches()[1].dimensions().len();
    driver::make_a_block(app);
    driver::bring_into_the_ribbon(app, "Nouvelle esquisse");
    driver::start_a_sketch(app);
    driver::draw_a_segment(app);
    driver::pick_the_dimension_tool(app);
    driver::click_at_sketch_point(app, driver::ON_THE_SEGMENT);
    driver::click_at_sketch_point(app, driver::WHERE_ITS_DIMENSION_GOES);
    driver::press(app, egui::Key::Enter);
    driver::press(app, egui::Key::Escape);
    driver::finish_the_sketch(app);
    assert_eq!(dimensions(), 1, "the fixture lays a dimension");
    undo(app);
    assert_eq!(dimensions(), 0, "the dimension is undone");
    driver::open_the_history(app);
    let part = in_the_file(test, "Bloc");
    Worked {
        lines: lines_and_their_mark(app),
        on_screen: driver::on_screen(app),
        said: driver::said(app),
        operations: part.history.operations().to_vec(),
        in_effect: part.history.in_effect().count(),
    }
}

#[test]
fn drawing_dimensioning_extruding_and_undoing_by_hand_are_what_they_were() {
    let at = Meeting::new();
    let (alone, listened) = ("by_hand_alone", "by_hand_listened_for");
    let mut apart = driver::open(alone);
    let mut app = reached(driver::open(listened), &at);

    let expected = worked_by_hand(&mut apart, alone);
    let worked = worked_by_hand(&mut app, listened);

    assert_eq!(worked, expected);
    assert!(
        worked.lines.iter().all(|(_, marked)| !marked),
        "a step made by hand is marked: {:?}",
        worked.lines
    );
    let bodies = [alone, listened].map(|test| in_the_file(test, "Bloc").body().volume());
    assert!(bodies[0] > 1.0, "the fixture raises matter");
    assert!((bodies[1] - bodies[0]).abs() < 1e-9, "{bodies:?}");
}

#[test]
fn a_part_that_could_not_be_written_is_said_so_and_written_with_the_next_command() {
    let (test, at) = ("a_part_that_could_not_be_written", Meeting::new());
    let mut app = reached(a_block_open(test), &at);
    let model = AModel::at_work_on_the_screen(&mut app, &at);
    let file = driver::the_part_s_file(test, "Bloc");
    std::fs::remove_file(&file).expect("the file is there");
    std::fs::create_dir(&file).expect("nothing is written over a folder");

    let report = model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());

    assert_eq!(report["done"], "on the screen");
    let notes = report["notes"].as_array().expect("a note");
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert_eq!(notes[0]["note"], "not_saved");
    let why = notes[0]["why"].as_str().expect("why");
    assert!(why.contains("Bloc.lpart"), "which file is not said: {why}");
    assert!(
        why.contains("the exchange with") || why.contains("the system refused"),
        "not in the words a model reads: {why}"
    );
    assert!(driver::in_the_tree(&app, "Esquisse 2"), "it is not shown");

    std::fs::remove_dir(&file).expect("the folder is empty");
    let report = model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
    assert!(report["notes"].is_null(), "{report}");
    assert_eq!(
        what_stands(test, "Bloc"),
        the_block_then(&[("sketch", true); 2])
    );
}

#[cfg(unix)]
mod the_real_process {
    use std::path::Path;
    use std::sync::mpsc;
    use std::thread;

    use larissa_app::adapters::local_socket::Address;
    use larissa_prefs::Locations;
    use serde_json::Value;

    use super::*;
    use crate::a_model_beside::{ON_THE_TOP, frames_until};
    use crate::mcp_client::Client;

    /// Where the platform keeps things for a user whose home folder is there.
    fn a_user_at(home: &Path) -> Locations {
        let (config, data) = match cfg!(target_os = "macos") {
            true => {
                let both = home.join("Library/Application Support/dev.cao.cao");
                (both.clone(), both)
            }
            false => (home.join(".config/cao"), home.join(".local/share/cao")),
        };
        Locations {
            config,
            data,
            documents: None,
        }
    }

    /// The frames of the application go on while the process is asked.
    fn done(app: &mut App, mut client: Client, tool: &'static str, with: Value) -> (Client, Value) {
        let (sender, answered) = mpsc::channel();
        let asked = thread::spawn(move || {
            let called = client.call(tool, with);
            let _ = sender.send(());
            (client, called)
        });
        frames_until(app, tool, |_| {
            (answered.try_recv().is_ok() || asked.is_finished()).then_some(())
        });
        let (client, called) = asked.join().expect("the process answers");
        assert!(!called.is_error, "{tool} was refused: {}", called.text);
        let told = serde_json::from_str(&called.text).expect("JSON");
        (client, told)
    }

    #[test]
    fn the_real_server_works_on_the_face_selected_in_the_open_application() {
        let (test, home) = ("the_real_server_works_on_the_face", Meeting::new());
        let mut app = a_block_open(test);
        let ctx = app.ctx.clone();
        let address = Address::of(&a_user_at(home.folder()));
        app.state_mut().be_reached_at(&address, &ctx);
        driver::click_in_the_ribbon(&mut app, "Mesurer");
        driver::click_at_world_point(&mut app, ON_THE_TOP);
        let mut client = Client::start_at_home(home.folder());
        client.initialize();

        let (client, _) = done(&mut app, client, "open_part", json!({}));
        let face = json!({"face": "selected"});
        let (client, told) = done(&mut app, client, "start_sketch", face);

        assert_eq!(told["done"], "on the screen", "{told}");
        driver::unfold_the_blocks(&mut app);
        assert_eq!(
            lines_and_their_mark(&app).last(),
            Some(&("4. Esquisse 2".to_string(), true))
        );
        assert!(driver::reads(&app, "Un modèle travaille sur cette pièce"));
        let part = in_the_file(test, "Bloc");
        let plane = part.sketches()[1].plane;
        let (origin, across) = (plane.to_world(glam::DVec2::ZERO), plane.normal());
        assert!(
            (origin.z - BLOCK.z).abs() < 1e-9,
            "not on the top: {plane:?}"
        );
        assert!(
            across.distance(DVec3::Z) < 1e-9,
            "not on the top: {plane:?}"
        );

        drop(client);
        frames_until(&mut app, "the pill to go with the process", |app| {
            (!driver::reads(app, "Un modèle travaille sur cette pièce")).then_some(())
        });
    }

    #[test]
    fn the_real_server_reads_the_selection_as_its_very_first_call() {
        let (test, home) = ("the_real_server_reads_the_selection", Meeting::new());
        let mut app = a_block_open(test);
        let ctx = app.ctx.clone();
        let address = Address::of(&a_user_at(home.folder()));
        app.state_mut().be_reached_at(&address, &ctx);
        driver::click_in_the_ribbon(&mut app, "Mesurer");
        driver::click_at_world_point(&mut app, ON_THE_TOP);
        let mut client = Client::start_at_home(home.folder());
        client.initialize();

        let (_client, told) = done(&mut app, client, "read_selection", json!({}));

        assert_eq!(told["done"], "on the screen", "{told}");
        let selected = told["answer"]["selected"]
            .as_array()
            .expect("the names selected");
        assert_eq!(selected.len(), 1, "{told}");
    }
}
