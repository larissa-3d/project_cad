//! What a model holds is shown in the application, and the user takes it back.
//! The application is the driver's, the model a real session over the real
//! socket (`a_model_beside/mod.rs`); the part tried on and what is read of a hold
//! are in `a_model_beside/held.rs`.
//!
//! Closes #1370.
//! - A model holds a step; what it does goes into that step, or right after it
//!   for a new one, while the user carries on further down. — no test:
//!   here, held on the screen by
//!   `what_is_not_held_stays_free_while_the_model_works_and_both_land` in
//!   `the_hand_off_what_a_model_holds.rs`; where the work goes, in
//!   `crates/mcp/tests/work_goes_in_where_a_step_is_held.rs`
//! - The lock covers the step and what it depends on, is widened to the whole
//!   part on request, and is shown on the screen. — shown,
//!   `the_pill_the_lines_and_the_rows_say_what_is_held` and
//!   `the_pill_names_each_kind_of_step`; what it keeps the hand off, in
//!   `the_hand_off_what_a_model_holds.rs`; what it covers, in
//!   `crates/part/tests/what_is_held_is_not_changed_by_hand.rs`
//! - The user can always take it back, also from a model that crashed. —
//!   `taken_back_the_step_is_the_user_s_and_the_model_is_told_once`; from one
//!   that does not answer,
//!   `taken_back_while_a_command_computes_nothing_of_it_lands`; its process gone,
//!   `a_hold_ends_with_its_server_and_with_a_stop`
//! - Every change, an undo included, raises the part's version number, and a
//!   command made on an old version is refused. — no test: here,
//!   held with no hold by
//!   `a_change_of_the_user_s_is_told_once_to_a_model_that_holds_nothing` in
//!   `a_model_waits_for_the_hand.rs`; the number, in
//!   `crates/part/tests/a_part_has_a_version.rs`; what the model reads,
//!   in `crates/mcp/tests/a_model_is_told_what_changed.rs`
//! - Ctrl+Z aimed at a held step asks first whether to interrupt the model. —
//!   no test: here, held by `ctrl_z_on_what_is_held_asks_and_no_changes_nothing` and
//!   `interrupted_the_model_loses_its_hold_and_the_undo_is_done` in
//!   `the_hand_off_what_a_model_holds.rs`
//! - A fillet and a chamfer can be inserted in the middle of the history. — no
//!   test: here, held by `crates/part/tests/a_blend_is_put_in_among_the_steps.rs`
//! - When the model's change breaks a later step of the user's, the application
//!   says so and the model is told. — no test: here, held by
//!   `a_step_of_the_user_s_broken_by_the_model_is_said_and_shown` in
//!   `a_model_breaks_a_step_of_the_user_s.rs`
//!
//! And what this slice settles besides:
//! - `two_models_hold_a_step_each_and_one_is_taken_back`
//! - a hold leaves the screen with the part: `another_part_opened_holds_nothing`,
//!   `a_model_gone_to_another_part_holds_nothing_here`; it is laid again by the
//!   model's next command, `a_hold_is_laid_again_on_an_application_started_since`
//! - `a_step_the_user_is_in_is_not_held`: the sketch open, or what stands on it
//! - one that cannot be laid says why, never that the user took it back:
//!   `a_hold_another_model_took_meanwhile_is_said_so`,
//!   `a_hold_whose_step_is_gone_is_said_so`
//!
//! The sentences, in `lang/fr.json`:
//! ```text
//! hold.pill             Un modèle travaille sur {what}
//! hold.take_back        Reprendre                         beside « Arrêter »
//! hold.mark             réservé                           on each line, stroke or
//!                                                         row held, or rested on
//! hold.sketch           l'esquisse {rank}
//! hold.extrusion        l'extrusion {rank}
//! hold.revolution       la révolution {rank}
//! hold.section          la coupe {rank}
//! hold.step             l'étape {rank}                    any other, by its line
//! hold.whole_part       la pièce entière                  as the variables say it
//! ```
//! The name is that of the step the model asked for, those it put in since left
//! out. Two models have a sentence and a « Reprendre » each.

mod a_model_beside;
mod driver;
mod meeting;

use std::time::Duration;

use a_model_beside::held::{
    AT_WORK, LINES, STOP, TAKE_BACK, a_circle_in, a_model_holding, a_model_on,
    double_click_the_row, fold_the_history, held, is_marked, is_the_user_s, lines_held, take_back,
    the_part, the_part_with_a_section, working_at,
};
use a_model_beside::{
    AModel, Gate, a_sketch_of_the_model_s, answered, frames_until, in_the_file, reached,
};
use driver::App;
use larissa_mcp::{Busy, Refusal};
use meeting::Meeting;
use serde_json::json;

fn until_nothing_is_held(app: &mut App) {
    frames_until(app, "the hold to be gone", |app| {
        held(app).is_empty().then_some(())
    });
}

#[test]
fn the_pill_the_lines_and_the_rows_say_what_is_held() {
    let at = Meeting::new();
    let (mut app, model) = a_model_on("what_is_held_is_said", &at, the_part());
    assert_eq!(driver::steps(&app), LINES, "the fixture");

    model.done(&mut app, "hold", json!({"step": "step 7"}));

    assert_eq!(held(&app), ["l'extrusion 2"]);
    for button in [TAKE_BACK, STOP] {
        let at = driver::where_it_reads(&app, button);
        let at = at.unwrap_or_else(|| panic!("no « {button} »"));
        assert!(driver::stands_inside_the_view(&app, at), "« {button} »");
    }
    assert_eq!(lines_held(&app), LINES[4..7]);
    fold_the_history(&mut app);
    let rows = [
        "Esquisse 1",
        "Extrusion 1",
        "Esquisse 2",
        "Extrusion 2",
        "Esquisse 3",
    ];
    let marked = rows.map(|row| is_marked(&app, row));
    assert_eq!(marked, [false, false, true, true, false], "{rows:?}");
    driver::open_the_history(&mut app);

    model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
    assert_eq!(held(&app), ["l'extrusion 2"]);
    assert_eq!(lines_held(&app).len(), 4, "the sketch it put in is held");

    model.done(&mut app, "release", json!({}));
    assert!(held(&app).is_empty(), "{:?}", held(&app));
    assert!(driver::reads(&app, AT_WORK) && !driver::reads(&app, TAKE_BACK));
    assert!(lines_held(&app).is_empty(), "{:?}", lines_held(&app));
}

#[test]
fn the_pill_names_each_kind_of_step() {
    let at = Meeting::new();
    let (mut app, model) = a_model_on("each_kind_of_step", &at, the_part_with_a_section());
    let rounded = json!({"edges": ["edge 1"], "shape": "fillet", "size": 2});
    model.done(&mut app, "blend_edges", rounded);

    for (asked, what) in [
        (json!({"step": "sketch 2"}), "l'esquisse 2"),
        (json!({"step": "step 4"}), "l'extrusion 1"),
        (json!({"step": "section 1"}), "la coupe 1"),
        (json!({"step": "step 10"}), "l'étape 10"),
        (json!({"whole_part": true}), "la pièce entière"),
    ] {
        model.done(&mut app, "hold", asked);
        assert_eq!(held(&app), [what]);
    }
    assert_eq!(lines_held(&app), driver::steps(&app), "the whole part");
}

#[test]
fn taken_back_the_step_is_the_user_s_and_the_model_is_told_once() {
    let (test, at) = ("taken_back", Meeting::new());
    let (mut app, model) = a_model_holding(test, &at, "sketch 2");
    assert!(!is_the_user_s(&mut app, "Esquisse 2"), "it is held");

    take_back(&mut app, "l'esquisse 2");

    assert!(held(&app).is_empty() && driver::reads(&app, AT_WORK));
    assert!(lines_held(&app).is_empty(), "{:?}", lines_held(&app));
    assert!(is_the_user_s(&mut app, "Esquisse 2"), "it was taken back");
    let said = model.refused(&mut app, "draw_circle", a_circle_in(2));
    assert_eq!(said, Refusal::TakenBack("sketch 2".to_string()).to_string());
    assert_eq!(in_the_file(test, "Bloc").sketches()[1].circles().len(), 0);

    let report = model.done(&mut app, "draw_circle", a_circle_in(2));
    assert_eq!(working_at(&report), None);
    assert_eq!(in_the_file(test, "Bloc").sketches()[1].circles().len(), 1);
}

#[test]
fn taken_back_while_a_command_computes_nothing_of_it_lands() {
    let (test, at) = ("taken_back_while_it_computes", Meeting::new());
    let (mut app, model) = a_model_holding(test, &at, "sketch 2");
    let gate = Gate::on(&mut app);
    let given = model.gives("draw_circle", a_circle_in(2));
    gate.wait_for_try(&mut app, 1);

    take_back(&mut app, "l'esquisse 2");
    assert!(held(&app).is_empty(), "at once, whatever the model does");
    gate.let_go_of_all();

    let taken = Refusal::TakenBack("sketch 2".to_string()).to_string();
    assert_eq!(answered(&mut app, given), Err(taken));
    assert!(held(&app).is_empty(), "it is held again");
    assert_eq!(in_the_file(test, "Bloc").sketches()[1].circles().len(), 0);
    model.done(&mut app, "draw_circle", a_circle_in(2));
}

#[test]
fn two_models_hold_a_step_each_and_one_is_taken_back() {
    let at = Meeting::new();
    let (mut app, one) = a_model_holding("two_models_hold", &at, "sketch 2");
    let another = AModel::at_work_on_the_screen(&mut app, &at);
    for step in ["sketch 2", "step 7"] {
        let said = another.refused(&mut app, "hold", json!({ "step": step }));
        assert!(said.contains("another model holds sketch 2"), "{said}");
    }

    another.done(&mut app, "hold", json!({"step": "sketch 3"}));
    assert_eq!(held(&app), ["l'esquisse 2", "l'esquisse 3"]);
    let mut lines = LINES[4..6].to_vec();
    lines.extend(&LINES[7..]);
    assert_eq!(lines_held(&app), lines);

    take_back(&mut app, "l'esquisse 2");
    assert_eq!(held(&app), ["l'esquisse 3"]);
    let report = another.done(&mut app, "draw_circle", a_circle_in(3));
    assert_eq!(working_at(&report), Some("sketch 3"));
    let said = one.refused(&mut app, "draw_circle", a_circle_in(2));
    assert_eq!(said, Refusal::TakenBack("sketch 2".to_string()).to_string());

    drop(another);
    until_nothing_is_held(&mut app);
    assert!(driver::reads(&app, AT_WORK), "the first is still there");
    assert!(is_the_user_s(&mut app, "Esquisse 3"));
}

#[test]
fn a_hold_ends_with_its_server_and_with_a_stop() {
    let at = Meeting::new();
    let (mut app, gone) = a_model_holding("a_hold_ends_with_its_server", &at, "sketch 2");
    assert_eq!(held(&app), ["l'esquisse 2"]);
    drop(gone);
    until_nothing_is_held(&mut app);
    assert!(is_the_user_s(&mut app, "Esquisse 2"), "its server is gone");

    let model = AModel::at_work_on_the_screen(&mut app, &at);
    model.done(&mut app, "hold", json!({"step": "sketch 2"}));
    assert_eq!(held(&app), ["l'esquisse 2"]);
    driver::click_the_button(&mut app, STOP);
    until_nothing_is_held(&mut app);
    assert!(driver::reads(&app, "Modèle arrêté"));
    assert!(lines_held(&app).is_empty(), "{:?}", lines_held(&app));
    assert!(is_the_user_s(&mut app, "Esquisse 2"), "it is stopped");

    driver::click_the_button(&mut app, "Laisser continuer");
    let told = model.done(&mut app, "describe_part", json!({}));
    assert_eq!(working_at(&told), None);
    assert!(held(&app).is_empty(), "held again on its own");
}

#[test]
fn another_part_opened_holds_nothing() {
    let at = Meeting::new();
    let (mut app, _model) = a_model_holding("another_part_opened", &at, "sketch 2");
    assert_eq!(held(&app), ["l'esquisse 2"]);

    driver::click(&mut app, "Accueil");
    driver::open_the_recent_part(&mut app, "Autre");
    assert!(held(&app).is_empty(), "on « Autre »: {:?}", held(&app));

    driver::click(&mut app, "Accueil");
    driver::open_the_recent_part(&mut app, "Bloc");
    assert!(held(&app).is_empty(), "back on « Bloc »: {:?}", held(&app));
    assert!(is_the_user_s(&mut app, "Esquisse 2"));
}

#[test]
fn a_model_gone_to_another_part_holds_nothing_here() {
    let at = Meeting::new();
    let (mut app, model) = a_model_holding("a_model_gone_to_another_part", &at, "sketch 2");
    assert_eq!(held(&app), ["l'esquisse 2"]);

    model.done(&mut app, "create_part", json!({"name": "Beside"}));

    until_nothing_is_held(&mut app);
    assert!(is_the_user_s(&mut app, "Esquisse 2"));
}

#[test]
fn a_hold_is_laid_again_on_an_application_started_since() {
    let (test, at) = ("a_hold_is_laid_again", Meeting::new());
    let (app, model) = a_model_holding(test, &at, "sketch 2");
    drop(app);
    let mut app = reached(driver::open_again(test), &at);
    driver::open_the_recent_part(&mut app, "Bloc");
    assert!(held(&app).is_empty(), "no model spoke to it yet");

    let report = model.done(&mut app, "draw_circle", a_circle_in(2));

    assert_eq!(working_at(&report), Some("sketch 2"));
    assert_eq!(held(&app), ["l'esquisse 2"]);
    assert!(!is_the_user_s(&mut app, "Esquisse 2"), "it is held");
}

#[test]
fn a_step_the_user_is_in_is_not_held() {
    let at = Meeting::new();
    let (mut app, model) = a_model_on("a_step_the_user_is_in", &at, the_part());
    app.state_mut().wait_for_the_hand_at_most(Duration::ZERO);
    double_click_the_row(&mut app, "Esquisse 2");
    assert!(driver::a_sketch_is_open(&app), "the fixture opens it");

    for asked in [
        json!({"step": "sketch 2"}),
        json!({"step": "step 7"}),
        json!({"whole_part": true}),
    ] {
        let said = model.refused(&mut app, "hold", asked);
        assert_eq!(said, Refusal::UserBusy(Busy::ReopeningAStep).to_string());
        assert!(driver::a_sketch_is_open(&app), "it was closed on the user");
    }

    model.done(&mut app, "hold", json!({"step": "sketch 3"}));
    driver::finish_the_sketch(&mut app);
    model.done(&mut app, "hold", json!({"step": "sketch 2"}));
    assert_eq!(held(&app), ["l'esquisse 2"]);
}

/// « Bloc » open, and a model that held sketch 2 in its file, before it was on
/// the screen; it said nothing since.
fn a_hold_taken_in_the_file(test: &str, at: &Meeting) -> (App, AModel) {
    let (mut app, model) = a_model_on(test, at, the_part());
    driver::click(&mut app, "Accueil");
    let report = model.done(&mut app, "hold", json!({"step": "sketch 2"}));
    assert_eq!(working_at(&report), Some("sketch 2"));
    driver::open_the_recent_part(&mut app, "Bloc");
    driver::open_the_history(&mut app);
    (app, model)
}

#[test]
fn a_hold_another_model_took_meanwhile_is_said_so() {
    let at = Meeting::new();
    let (mut app, model) = a_hold_taken_in_the_file("another_model_took_it", &at);
    let another = AModel::at_work_on_the_screen(&mut app, &at);
    another.done(&mut app, "hold", json!({"step": "sketch 2"}));

    let said = model.refused(&mut app, "start_sketch", a_sketch_of_the_model_s());

    assert!(said.contains("another model holds sketch 2"), "{said}");
    assert!(!said.contains("the user"), "{said}");
    let report = model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
    assert_eq!(working_at(&report), None, "it holds nothing any more");
}

#[test]
fn a_hold_whose_step_is_gone_is_said_so() {
    let at = Meeting::new();
    let (mut app, model) = a_hold_taken_in_the_file("the_step_held_is_gone", &at);
    driver::click_the_button(&mut app, LINES[3]);

    let said = model.refused(&mut app, "start_sketch", a_sketch_of_the_model_s());

    assert!(said.contains("gone"), "{said}");
    assert!(!said.contains("the user took"), "{said}");
    let report = model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
    assert_eq!(working_at(&report), None, "it holds nothing any more");
}
