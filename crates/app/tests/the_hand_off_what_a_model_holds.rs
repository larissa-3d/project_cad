//! Slice 3 of #1370: the user beside a model that holds a step. What touches it
//! does nothing and says so, what goes back over it asks first, and the rest is
//! free. The whole transcription, the names of what is held and the keys they go
//! by are in `a_model_holds_a_step_on_the_screen.rs`.
//!
//! - `a_gesture_on_what_is_held_does_nothing_and_says_so`: the sketch opened from
//!   its row or from its line, one that the step held stands on, a variable
//!   under it, a fillet reopened, a section shown, reopened or deleted, and
//!   anything at all with the whole part held. Refused as it opens, not once
//!   the user has worked in it
//! - `with_the_whole_part_held_the_hand_is_kept_off_each_kind_of_step`: the same
//!   gestures, and an extrusion reopened
//! - `ctrl_z_on_what_is_held_asks_and_no_changes_nothing`: « Laisser continuer »
//!   and Escape alike; no button of the question reads « Annuler », which is the
//!   undo's name
//! - `interrupted_the_model_loses_its_hold_and_the_undo_is_done`, the model being
//!   told both by one refusal
//! - `redoing_going_back_and_compacting_ask_too`: compacting asks this first, then
//!   its own question
//! - `a_command_waits_while_the_question_is_asked`: what would be undone does not
//!   change under the question
//! - `what_is_not_held_stays_free_while_the_model_works_and_both_land`
//!
//! The sentences, in `lang/fr.json`:
//! ```text
//! hold.refused          Le modèle travaille sur {what}
//! hold.interrupt_title  Interrompre le modèle ?
//! hold.interrupt_body   Le modèle travaille sur {what}.
//! hold.interrupt        Interrompre
//! hold.leave_it         Laisser continuer
//! ```
//! The refusal is the one the variables say already, by « variables.held », with
//! the names of here: « l'extrusion 1 » and no longer « l'étape 4 de
//! l'historique (…) ».

mod a_model_beside;
mod driver;
mod meeting;

use std::time::Duration;

use a_model_beside::held::{
    LINES, a_circle_in, a_model_holding, a_model_on, click_near, double_click_the_row,
    fold_the_history, held, held_off, lines_held, reopen_the_lost_post, the_part,
    the_part_with_a_post_lost, the_part_with_a_section, working_at,
};
use a_model_beside::{
    AModel, Gate, ON_THE_TOP, a_sketch_of_the_model_s, answered, in_the_file, the_block,
    what_stands,
};
use driver::App;
use larissa_mcp::{Busy, Refusal};
use larissa_part::PartDocument;
use meeting::Meeting;
use serde_json::{Value, json};

const QUESTION: &str = "Interrompre le modèle ?";
const LEAVE_IT: &str = "Laisser continuer";

type Hand = fn(&mut App);

fn asks(app: &App) -> bool {
    driver::reads(app, QUESTION)
}

fn answer(app: &mut App, button: &str) {
    let near = driver::where_it_reads(app, QUESTION)
        .unwrap_or_else(|| panic!("nothing is asked: {:?}", driver::said(app)));
    click_near(app, near, button);
}

fn from_its_menu(app: &mut App, row: &str, entry: &str) {
    driver::right_click(app, row);
    driver::click_the_button(app, entry);
}

/// Made on `part`, one of its edges rounded by the model: the history shows
/// seven lines, and the fillet is within reach on the block alone.
struct Gesture {
    called: &'static str,
    part: fn() -> PartDocument,
    hold: Value,
    what: &'static str,
    hand: Hand,
}

fn gestures() -> Vec<Gesture> {
    let gesture = |called, step: &str, what, hand| Gesture {
        called,
        part: the_part_with_a_section,
        hold: json!({ "step": step }),
        what,
        hand,
    };
    vec![
        gesture("its_row", "sketch 2", "l'esquisse 2", |app| {
            double_click_the_row(app, "Esquisse 2");
        }),
        gesture("its_line", "sketch 2", "l'esquisse 2", |app| {
            from_its_menu(app, LINES[4], "Modifier l'esquisse");
        }),
        gesture("the_sketch_under_it", "step 4", "l'extrusion 1", |app| {
            double_click_the_row(app, "Esquisse 1");
        }),
        gesture("a_variable", "step 4", "l'extrusion 1", |app| {
            driver::click_the_button(app, "Variables");
            driver::type_over(app, "40", "50");
            driver::press(app, egui::Key::Enter);
        }),
        Gesture {
            part: the_block,
            ..gesture("a_fillet", "step 4", "l'étape 4", |app| {
                let line = driver::steps(app).pop().expect("the line of the fillet");
                from_its_menu(app, &line, "Modifier le congé");
            })
        },
        gesture("the_eye_of_a_section", "section 1", "la coupe 1", |app| {
            fold_the_history(app);
            driver::click_the_button(app, "Afficher la coupe");
        }),
        gesture("a_section", "section 1", "la coupe 1", |app| {
            double_click_the_row(app, "Coupe 1");
        }),
        gesture("a_section_deleted", "section 1", "la coupe 1", |app| {
            fold_the_history(app);
            from_its_menu(app, "Coupe 1", "Supprimer");
        }),
        Gesture {
            called: "a_new_sketch",
            part: the_block,
            hold: json!({"whole_part": true}),
            what: "la pièce entière",
            hand: |app| {
                driver::bring_into_the_ribbon(app, "Nouvelle esquisse");
                driver::click(app, "Nouvelle esquisse");
                driver::click_at_world_point(app, ON_THE_TOP);
            },
        },
    ]
}

/// The same with the whole part held, and an extrusion reopened.
fn gestures_on_the_whole_part() -> Vec<Gesture> {
    let reopened = Gesture {
        called: "an_extrusion",
        part: the_part_with_a_post_lost,
        hold: Value::Null,
        what: "",
        hand: reopen_the_lost_post,
    };
    let of_a_step = gestures().into_iter();
    let each = of_a_step
        .filter(|gesture| gesture.hold["step"].is_string())
        .chain([reopened]);
    each.map(|gesture| Gesture {
        hold: json!({"whole_part": true}),
        what: "la pièce entière",
        ..gesture
    })
    .collect()
}

/// What went wrong with that gesture, nothing when it was refused in words.
fn not_held_off(gesture: Gesture) -> Vec<String> {
    let Gesture {
        called,
        part,
        hold,
        what,
        hand,
    } = gesture;
    let kept = hold["step"].as_str().unwrap_or("all").replace(' ', "_");
    let (test, at) = (format!("held_off_{called}_{kept}"), Meeting::new());
    let (mut app, model) = a_model_on(&test, &at, part());
    let rounded = json!({"edges": ["edge 1"], "shape": "fillet", "size": 2});
    model.done(&mut app, "blend_edges", rounded);
    model.done(&mut app, "hold", hold);
    let before = in_the_file(&test, "Bloc");
    let said = held_off(what);
    assert!(!driver::reads(&app, &said), "{called}: before it is made");

    hand(&mut app);

    let after = in_the_file(&test, "Bloc");
    let wrong = [
        (!driver::reads(&app, &said), "nothing says why"),
        (driver::a_sketch_is_open(&app), "a sketch is open"),
        (driver::reads(&app, "Rayon :"), "the fillet is reopened"),
        (
            driver::the_extrusion_panel_is_open(&app),
            "the extrusion is reopened",
        ),
        (
            driver::a_button_reads(&app, "Inverser"),
            "the section is reopened",
        ),
        (after.history != before.history, "the part changed"),
        (
            after.section_choice(0) != before.section_choice(0),
            "the eye of the section changed",
        ),
        (held(&app) != [what], "the hold is gone, or not shown"),
    ];
    let wrong = wrong.into_iter().filter(|(is_so, _)| *is_so);
    wrong
        .map(|(_, wrong)| format!("{called}: {wrong}"))
        .collect()
}

#[test]
fn a_gesture_on_what_is_held_does_nothing_and_says_so() {
    let wrong: Vec<String> = gestures().into_iter().flat_map(not_held_off).collect();
    assert!(wrong.is_empty(), "\n  {}", wrong.join("\n  "));
}

#[test]
fn with_the_whole_part_held_the_hand_is_kept_off_each_kind_of_step() {
    let gestures = gestures_on_the_whole_part();
    let wrong: Vec<String> = gestures.into_iter().flat_map(not_held_off).collect();
    assert!(wrong.is_empty(), "\n  {}", wrong.join("\n  "));
}

#[test]
fn ctrl_z_on_what_is_held_asks_and_no_changes_nothing() {
    let (test, at) = ("ctrl_z_asks", Meeting::new());
    let (mut app, model) = a_model_holding(test, &at, "sketch 3");
    let answers: [Hand; 2] = [
        |app| answer(app, LEAVE_IT),
        |app| driver::press(app, egui::Key::Escape),
    ];

    for says_no in answers {
        driver::press_with_command(&mut app, egui::Key::Z);
        assert!(asks(&app), "nothing is asked: {:?}", driver::said(&app));
        assert_eq!(what_stands(test, "Bloc").len(), 9, "undone, and asked");
        says_no(&mut app);

        assert!(!asks(&app), "it is still asked");
        assert_eq!(what_stands(test, "Bloc").len(), 9);
        assert_eq!(held(&app), ["l'esquisse 3"]);
    }
    let report = model.done(&mut app, "draw_circle", a_circle_in(3));
    assert_eq!(working_at(&report), Some("sketch 3"));
}

#[test]
fn interrupted_the_model_loses_its_hold_and_the_undo_is_done() {
    let (test, at) = ("interrupted_the_model", Meeting::new());
    let (mut app, model) = a_model_holding(test, &at, "sketch 3");
    driver::press_with_command(&mut app, egui::Key::Z);

    answer(&mut app, "Interrompre");

    assert!(!asks(&app), "it is still asked");
    assert_eq!(what_stands(test, "Bloc").len(), 8, "the line is undone");
    assert!(held(&app).is_empty() && lines_held(&app).is_empty());
    let said = model.refused(&mut app, "draw_circle", a_circle_in(3));
    for word in ["the user", "sketch 3", "back", "undone: step 9: line"] {
        assert!(said.contains(word), "« {word} » is not said: {said}");
    }
    model.done(&mut app, "draw_circle", a_circle_in(3));
    driver::press_with_command(&mut app, egui::Key::Z);
    assert!(!asks(&app), "nothing is held any more");
    assert_eq!(what_stands(test, "Bloc").len(), 8, "the circle is undone");
}

/// Sketch 3 is held, its line undone: 8 steps in effect, and one to redo.
fn a_line_undone_in_what_is_held(test: &str, at: &Meeting) -> (App, AModel) {
    let (mut app, model) = a_model_on(test, at, the_part());
    driver::press_with_command(&mut app, egui::Key::Z);
    model.done(&mut app, "hold", json!({"step": "sketch 3"}));
    assert_eq!(what_stands(test, "Bloc").len(), 8);
    (app, model)
}

#[test]
fn redoing_going_back_and_compacting_ask_too() {
    // How many steps each leaves; compacting writes them otherwise.
    let ways: [(&str, Hand, usize); 3] = [
        ("redo", |app| driver::click(app, "Rétablir"), 9),
        (
            "going_back",
            |app| driver::click_the_button(app, LINES[3]),
            4,
        ),
        (
            "compacting",
            |app| driver::click_the_button(app, "Compacter l'historique…"),
            8,
        ),
    ];
    for (way, hand, left) in ways {
        let (test, at) = (format!("asks_{way}"), Meeting::new());
        let (mut app, _model) = a_line_undone_in_what_is_held(&test, &at);

        hand(&mut app);
        assert!(asks(&app), "{way}: {:?}", driver::said(&app));
        answer(&mut app, LEAVE_IT);
        assert_eq!(what_stands(&test, "Bloc").len(), 8, "{way}");
        assert_eq!(driver::steps(&app).len(), 9, "{way}");
        assert_eq!(held(&app), ["l'esquisse 3"], "{way}");

        hand(&mut app);
        answer(&mut app, "Interrompre");
        assert!(held(&app).is_empty(), "{way}");
        if way == "compacting" {
            assert!(driver::reads(&app, "Compacter l'historique ?"));
            driver::click_exactly(&mut app, "Compacter");
            assert!(!driver::is_enabled(&app, "Rétablir"), "nothing compacted");
            continue;
        }
        assert_eq!(what_stands(&test, "Bloc").len(), left, "{way}");
    }
}

#[test]
fn a_command_waits_while_the_question_is_asked() {
    let (test, at) = ("waits_while_it_is_asked", Meeting::new());
    let (mut app, model) = a_model_holding(test, &at, "sketch 3");
    app.state_mut().wait_for_the_hand_at_most(Duration::ZERO);
    driver::press_with_command(&mut app, egui::Key::Z);
    assert!(asks(&app), "nothing is asked: {:?}", driver::said(&app));

    let said = model.refused(&mut app, "draw_circle", a_circle_in(3));

    assert_eq!(said, Refusal::UserBusy(Busy::InAPanel).to_string());
    assert!(asks(&app), "the question went away by itself");
    answer(&mut app, LEAVE_IT);
    model.done(&mut app, "draw_circle", a_circle_in(3));
}

#[test]
fn what_is_not_held_stays_free_while_the_model_works_and_both_land() {
    let (test, at) = ("what_is_not_held_stays_free", Meeting::new());
    let (mut app, model) = a_model_holding(test, &at, "sketch 2");
    let gate = Gate::on(&mut app);
    let given = model.gives("draw_circle", a_circle_in(2));
    gate.wait_for_try(&mut app, 1);

    double_click_the_row(&mut app, "Esquisse 3");
    assert!(driver::a_sketch_is_open(&app), "sketch 3 is not held");
    driver::draw_a_segment(&mut app);
    driver::press_with_command(&mut app, egui::Key::Z);
    assert!(!asks(&app), "the user undoes a line of their own");
    driver::draw_a_segment(&mut app);
    driver::finish_the_sketch(&mut app);
    gate.let_go_of_all();
    let report = answered(&mut app, given).expect("the user worked further down");

    let notes = report["notes"].as_array().cloned().unwrap_or_default();
    let is_told = |note: &Value| note["note"] == "changed_further_on";
    assert!(notes.iter().any(is_told), "{report}");
    assert_eq!(held(&app), ["l'esquisse 2"]);
    let part = in_the_file(test, "Bloc");
    assert_eq!(part.sketches()[1].circles().len(), 1, "the model's");
    assert_eq!(part.sketches()[2].segments().len(), 2, "the user's");

    driver::click_the_button(&mut app, "Variables");
    driver::type_over(&mut app, "40", "50");
    driver::press(&mut app, egui::Key::Enter);
    let depth = in_the_file(test, "Bloc")
        .body()
        .bounds()
        .expect("matter")
        .1
        .z;
    assert!((depth - 50.0).abs() < 1e-9, "the block is {depth} high");
    model.refused(&mut app, "start_sketch", a_sketch_of_the_model_s());
    model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
}
