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
//!   `a_model_gone_to_another_part_holds_nothing_here`; and never comes back by
//!   itself, the model being told once why it holds nothing any more:
//!   `a_hold_lost_as_the_part_was_closed_is_told_whatever_was_opened_since`,
//!   `a_hold_taken_back_does_not_come_back_with_the_part`,
//!   `a_hold_is_not_laid_again_on_an_application_started_since`,
//!   `a_hold_taken_back_as_a_look_computes_does_not_come_back`; and never goes to
//!   the file: `a_hold_over_is_over_in_the_file_too`
//! - what the user changed is told by the same refusal as the hold that is over:
//!   `a_change_then_a_step_taken_back_under_a_command_is_one_refusal`,
//!   `a_change_on_an_application_started_since_is_told_with_the_hold_lost`
//! - ended by « Arrêter », a look tells it as a change would, with what changed:
//!   `a_hold_ended_by_a_stop_is_told_to_a_look_too`
//! - `a_hold_left_while_a_dialog_is_open_ends_with_the_next_command`, though
//!   that one is of another part
//! - `open_part` on the part it knew says what the user changed:
//!   `the_part_opened_again_says_what_the_user_changed`
//! - one taken in the file, that no screen had, is laid as the part is opened:
//!   `a_hold_taken_in_the_file_is_laid_as_the_part_is_opened`; but not under the
//!   user: `a_hold_taken_in_the_file_is_not_laid_on_a_step_the_user_is_in`
//! - « Reprendre » is told until the server says no more that it holds, an answer
//!   being lost when the command is called off as it comes:
//!   `taken_back_is_told_until_the_server_says_no_more_that_it_holds`
//! - no command done loses a hold:
//!   `a_step_that_cannot_join_what_is_held_is_refused_and_both_keep_theirs`
//! - `a_step_the_user_is_in_is_not_held`: the sketch open, or what stands on it;
//!   a new step that would rest on it is refused by its name:
//!   `a_fillet_that_would_rest_on_the_sketch_the_user_is_in_names_it`
//!
//! `Question::Do` says beside `held` whether that was on a screen already,
//! `laid: bool`, for an application that knows nothing of it:
//! `crates/mcp/tests/what_the_two_sides_say.rs`.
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
    AServer, AT_WORK, LINES, STOP, TAKE_BACK, a_circle_in, a_model_holding, a_model_on,
    double_click_the_row, fold_the_history, held, is_marked, is_the_user_s, lines_held,
    reopen_the_lost_post, started_again_on_the_part, take_back, the_part,
    the_part_with_a_post_lost, the_part_with_a_section, working_at,
};
use a_model_beside::{
    AModel, Gate, a_sketch_by_hand, a_sketch_of_the_model_s, answered, frames_for, frames_until,
    in_the_file, reached, the_block, what_stands,
};
use driver::App;
use larissa_mcp::{Busy, Refusal};
use larissa_part::PartDocument;
use meeting::Meeting;
use serde_json::{Value, json};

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
    driver::unfold_the_blocks(&mut app);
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
    driver::unfold_the_blocks(&mut app);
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
    for word in ["the user", "sketch 2", "back"] {
        assert!(said.contains(word), "« {word} » is not said: {said}");
    }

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
    let said = model.refused(&mut app, "describe_part", json!({}));
    assert!(said.contains("you hold nothing any more"), "{said}");
    let told = model.done(&mut app, "describe_part", json!({}));
    assert_eq!(working_at(&told), None);
    assert!(held(&app).is_empty(), "held again on its own");
}

#[test]
fn a_hold_ended_by_a_stop_is_told_to_a_look_too() {
    let at = Meeting::new();
    let (mut app, model) = a_model_holding("stopped_then_a_look", &at, "sketch 2");
    a_sketch_by_hand(&mut app);
    driver::click_the_button(&mut app, STOP);
    until_nothing_is_held(&mut app);

    let said = model.refused(&mut app, "describe_part", json!({}));

    for word in ["the user", "you hold nothing any more", "step 10: sketch 4"] {
        assert!(said.contains(word), "« {word} » is not said: {said}");
    }
    let looked = model.done(&mut app, "describe_part", json!({}));
    let notes = looked["notes"].to_string();
    assert!(
        !notes.contains("changed") && !notes.contains("taken_back"),
        "told twice: {looked}"
    );
    driver::click_the_button(&mut app, "Laisser continuer");
    let report = model.done(&mut app, "draw_circle", a_circle_in(2));
    assert_eq!(working_at(&report), None);
}

#[test]
fn a_hold_left_while_a_dialog_is_open_ends_with_the_next_command() {
    let at = Meeting::new();
    let (mut app, model) = a_model_holding("left_under_a_dialog", &at, "sketch 2");
    app.state_mut()
        .wait_for_the_window_at_most(Duration::from_millis(300));
    let left = model.gives("create_part", json!({"name": "Beside"}));
    let left = left.answered_with_no_frame();
    left.unwrap_or_else(|said| panic!("create_part was refused: {said}"));
    app.state_mut()
        .wait_for_the_window_at_most(Duration::from_secs(20));
    frames_for(&mut app, Duration::from_millis(400));
    assert_eq!(held(&app), ["l'esquisse 2"], "the window heard nothing");

    let report = model.done(&mut app, "describe_part", json!({}));

    assert_eq!(report["done"], "in the file", "it is of « Beside »");
    assert!(held(&app).is_empty(), "still held: {:?}", held(&app));
    assert!(lines_held(&app).is_empty(), "{:?}", lines_held(&app));
    assert!(is_the_user_s(&mut app, "Esquisse 2"));
}

#[test]
fn the_part_opened_again_says_what_the_user_changed() {
    let mut untold = Vec::new();
    for by_another in [false, true] {
        let (test, at) = (format!("opened_again_{by_another}"), Meeting::new());
        let (mut app, model) = a_model_on(&test, &at, the_part());
        model.done(&mut app, "describe_part", json!({}));
        a_sketch_by_hand(&mut app);
        if by_another {
            model.done(&mut app, "create_part", json!({"name": "Beside"}));
        }

        let opened = model.done(&mut app, "open_part", json!({}));

        let notes = opened["notes"].to_string();
        if !notes.contains("step 10: sketch 4") {
            untold.push(format!("by another: {by_another}, {opened}"));
            continue;
        }
        let again = model.done(&mut app, "open_part", json!({}));
        assert!(!again["notes"].to_string().contains("changed"), "{again}");
        let drawn = model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
        assert!(!drawn["notes"].to_string().contains("changed"), "{drawn}");
    }
    assert!(untold.is_empty(), "\n  {}", untold.join("\n  "));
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

/// The model draws in sketch 2 and is refused, which is said once; then it
/// works on, holding nothing, and the sketch is the user's.
fn is_told_once_that_it_holds_nothing(app: &mut App, model: &AModel, what: &str) -> String {
    assert!(held(app).is_empty(), "{what}: held on its own");

    let said = model.refused(app, "draw_circle", a_circle_in(2));

    assert!(said.contains("you hold nothing any more"), "{what}: {said}");
    assert!(held(app).is_empty(), "{what}: held again");
    let report = model.done(app, "draw_circle", a_circle_in(2));
    assert_eq!(working_at(&report), None, "{what}");
    assert!(held(app).is_empty(), "{what}: held by the next command");
    assert!(is_the_user_s(app, "Esquisse 2"), "{what}");
    said
}

fn close_the_part_and_open_it_again(app: &mut App, by_the_other: bool) {
    driver::click(app, "Accueil");
    if by_the_other {
        driver::open_the_recent_part(app, "Autre");
        driver::click(app, "Accueil");
    }
    driver::open_the_recent_part(app, "Bloc");
}

#[test]
fn a_hold_lost_as_the_part_was_closed_is_told_whatever_was_opened_since() {
    for by_the_other in [false, true] {
        let (test, at) = (format!("lost_as_it_closed_{by_the_other}"), Meeting::new());
        let (mut app, model) = a_model_holding(&test, &at, "sketch 2");

        close_the_part_and_open_it_again(&mut app, by_the_other);

        let said = is_told_once_that_it_holds_nothing(&mut app, &model, &test);
        assert!(said.contains("closed and opened again"), "{said}");
    }
}

#[test]
fn a_hold_taken_back_does_not_come_back_with_the_part() {
    type TakesBack = fn(&mut App);
    let ways: [(&str, TakesBack); 2] = [
        ("reprendre", |app| take_back(app, "l'esquisse 2")),
        ("arreter", |app| {
            driver::click_the_button(app, STOP);
            until_nothing_is_held(app);
            driver::click_the_button(app, "Laisser continuer");
        }),
    ];
    for (way, takes_back) in ways {
        for by_the_other in [false, true] {
            let (test, at) = (format!("no_way_back_{way}_{by_the_other}"), Meeting::new());
            let (mut app, model) = a_model_holding(&test, &at, "sketch 2");
            takes_back(&mut app);

            close_the_part_and_open_it_again(&mut app, by_the_other);

            let said = is_told_once_that_it_holds_nothing(&mut app, &model, &test);
            let taken = Refusal::TakenBack("sketch 2".to_string()).to_string();
            assert_eq!(said, taken, "{test}");
        }
    }
}

#[test]
fn a_hold_is_not_laid_again_on_an_application_started_since() {
    type Before = fn(&str, &Meeting) -> (App, AModel);
    let ways: [(&str, Before); 3] = [
        ("held", |test, at| a_model_holding(test, at, "sketch 2")),
        ("taken_back", |test, at| {
            let (mut app, model) = a_model_holding(test, at, "sketch 2");
            take_back(&mut app, "l'esquisse 2");
            (app, model)
        }),
        ("laid_by_a_command_refused", |test, at| {
            let (mut app, model) = a_hold_taken_in_the_file(test, at);
            app.state_mut().wait_for_the_hand_at_most(Duration::ZERO);
            driver::click_exactly(&mut app, "Extrusion");
            driver::click_exactly(&mut app, "Congé");
            let said = model.refused(&mut app, "draw_circle", a_circle_in(2));
            assert_eq!(said, Refusal::UserBusy(Busy::InAPanel).to_string());
            assert_eq!(held(&app), ["l'esquisse 2"], "the fixture lays it");
            (app, model)
        }),
    ];
    for (way, before) in ways {
        let (test, at) = (format!("started_since_{way}"), Meeting::new());
        let (app, model) = before(&test, &at);

        let mut app = started_again_on_the_part(app, &test, &at);

        let said = is_told_once_that_it_holds_nothing(&mut app, &model, way);
        assert!(said.contains("closed"), "{way}, no cause is said: {said}");
    }
}

#[test]
fn a_hold_over_is_over_in_the_file_too() {
    type Ends = fn(&mut App);
    let ways: [(&str, Ends); 3] = [
        ("reprendre", |app| take_back(app, "l'esquisse 2")),
        ("arreter", |app| {
            driver::click_the_button(app, STOP);
            until_nothing_is_held(app);
            driver::click_the_button(app, "Laisser continuer");
        }),
        ("accueil", |_| {}),
    ];
    for (way, ends) in ways {
        let (test, at) = (format!("over_in_the_file_{way}"), Meeting::new());
        let (mut app, model) = a_model_holding(&test, &at, "sketch 2");
        ends(&mut app);
        driver::click(&mut app, "Accueil");

        let said = model.refused(&mut app, "draw_circle", a_circle_in(2));

        assert!(said.contains("you hold nothing any more"), "{way}: {said}");
        let circles = || in_the_file(&test, "Bloc").sketches()[1].circles().len();
        assert_eq!(circles(), 0, "{way}: refused, and done");
        let report = model.done(&mut app, "draw_circle", a_circle_in(2));
        assert_eq!(report["done"], "in the file", "{way}");
        assert_eq!(working_at(&report), None, "{way}");
        assert_eq!(circles(), 1, "{way}");
    }
}

#[test]
fn a_hold_taken_back_as_a_look_computes_does_not_come_back() {
    let (test, at) = ("taken_back_as_a_look_computes", Meeting::new());
    let (mut app, model) = a_hold_taken_in_the_file(test, &at);
    let gate = Gate::on(&mut app);
    let look = model.gives("describe_part", json!({}));
    gate.wait_for_try(&mut app, 1);
    assert_eq!(held(&app), ["l'esquisse 2"], "the look lays it");

    take_back(&mut app, "l'esquisse 2");
    driver::click(&mut app, "Accueil");
    gate.let_go_of_all();
    let told = answered(&mut app, look).expect_err("the hold is over");
    assert!(told.contains("you hold nothing any more"), "{told}");

    driver::open_the_recent_part(&mut app, "Bloc");
    let report = model.done(&mut app, "draw_circle", a_circle_in(2));
    assert_eq!(working_at(&report), None);
    assert!(held(&app).is_empty(), "it came back: {:?}", held(&app));
}

/// Refused once with why nothing is held any more and with that line, then done.
fn is_told_both_at_once(app: &mut App, model: &AModel, (said, words): (String, &[&str])) {
    for word in words {
        assert!(said.contains(word), "« {word} » is not said: {said}");
    }
    let report = model.done(app, "draw_circle", a_circle_in(2));
    assert_eq!(working_at(&report), None);
    let notes = report["notes"].to_string();
    for note in ["changed", "taken_back"] {
        assert!(!notes.contains(note), "told twice: {report}");
    }
}

#[test]
fn a_change_then_a_step_taken_back_under_a_command_is_one_refusal() {
    let at = Meeting::new();
    let (mut app, model) = a_model_holding("changed_then_taken_back", &at, "sketch 2");
    a_sketch_by_hand(&mut app);
    let gate = Gate::on(&mut app);
    let given = model.gives("draw_circle", a_circle_in(2));
    gate.wait_for_try(&mut app, 1);

    take_back(&mut app, "l'esquisse 2");
    gate.let_go_of_all();

    let said = answered(&mut app, given).expect_err("it was taken back");
    let words = &["the user took sketch 2 back", "step 10: sketch 4"];
    is_told_both_at_once(&mut app, &model, (said, words));
}

#[test]
fn a_change_on_an_application_started_since_is_told_with_the_hold_lost() {
    let (test, at) = ("started_since_and_changed", Meeting::new());
    let (app, model) = a_model_holding(test, &at, "sketch 2");
    let mut app = started_again_on_the_part(app, test, &at);
    a_sketch_by_hand(&mut app);

    let said = model.refused(&mut app, "draw_circle", a_circle_in(2));

    let words = &["closed", "you hold nothing any more", "step 10: sketch 4"];
    is_told_both_at_once(&mut app, &model, (said, words));
}

#[test]
fn a_hold_taken_in_the_file_is_laid_as_the_part_is_opened() {
    for is_started_again in [false, true] {
        let (test, at) = (format!("laid_as_opened_{is_started_again}"), Meeting::new());
        let (mut app, model) = a_hold_taken_in_the_file(&test, &at);
        if is_started_again {
            app = started_again_on_the_part(app, &test, &at);
        }

        let report = model.done(&mut app, "draw_circle", a_circle_in(2));

        assert_eq!(working_at(&report), Some("sketch 2"), "{test}");
        assert_eq!(held(&app), ["l'esquisse 2"], "{test}");
        assert!(!is_the_user_s(&mut app, "Esquisse 2"), "{test}: it is held");
    }
}

/// A step held in the file, and how the user goes in and out of it.
struct GoneInto {
    called: &'static str,
    part: fn() -> PartDocument,
    step: &'static str,
    goes_in: fn(&mut App),
    is_in: fn(&App) -> bool,
    comes_out: fn(&mut App),
}

#[test]
fn a_hold_taken_in_the_file_is_not_laid_on_a_step_the_user_is_in() {
    let steps = [
        GoneInto {
            called: "a_sketch",
            part: the_part,
            step: "sketch 2",
            goes_in: |app| double_click_the_row(app, "Esquisse 2"),
            is_in: driver::a_sketch_is_open,
            comes_out: driver::finish_the_sketch,
        },
        GoneInto {
            called: "an_extrusion",
            part: the_part_with_a_post_lost,
            step: "step 7",
            goes_in: reopen_the_lost_post,
            is_in: driver::the_extrusion_panel_is_open,
            comes_out: |app| driver::click_the_button(app, "Annuler"),
        },
        GoneInto {
            called: "a_fillet",
            part: the_block,
            step: "step 4",
            goes_in: |app| {
                driver::unfold_the_blocks(app);
                let line = driver::steps(app).pop().expect("the line of the fillet");
                driver::right_click(app, &line);
                driver::click_the_button(app, "Modifier le congé");
            },
            is_in: |app| driver::reads(app, "Rayon :"),
            comes_out: |app| driver::click_the_button(app, "Annuler"),
        },
    ];
    let wrong: Vec<String> = steps.into_iter().filter_map(laid_under_the_user).collect();
    assert!(wrong.is_empty(), "\n  {}", wrong.join("\n  "));
}

fn laid_under_the_user(into: GoneInto) -> Option<String> {
    let GoneInto { called, step, .. } = into;
    let (test, at) = (format!("laid_under_the_user_{called}"), Meeting::new());
    let (mut app, model) = a_model_on(&test, &at, (into.part)());
    if called == "a_fillet" {
        let rounded = json!({"edges": ["edge 1"], "shape": "fillet", "size": 2});
        model.done(&mut app, "blend_edges", rounded);
    }
    holds_in_the_file(&mut app, &model, step);
    app.state_mut().wait_for_the_hand_at_most(Duration::ZERO);
    (into.goes_in)(&mut app);
    assert!((into.is_in)(&app), "{called}: the fixture goes in");

    let said = model.refused(&mut app, "start_sketch", a_sketch_of_the_model_s());

    if !said.contains("you hold nothing any more") || !held(&app).is_empty() {
        return Some(format!("{called}: holds {:?}, told {said}", held(&app)));
    }
    assert!(said.contains("the user is in"), "{called}: {said}");
    assert!((into.is_in)(&app), "{called}: closed on the user");
    (into.comes_out)(&mut app);
    let report = model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
    assert_eq!(working_at(&report), None, "{called}");
    None
}

#[test]
fn taken_back_is_told_until_the_server_says_no_more_that_it_holds() {
    let (test, at) = ("told_until_it_is_heard", Meeting::new());
    let mut app = reached(a_model_beside::open_on(test, the_part()), &at);
    let mut server = AServer::beside(&at);
    let mut given = |app: &mut App, command: (&str, Value), held: &Value| {
        let laid = !held.is_null();
        server.gives(app, command, json!({"held": held, "laid": laid}))
    };
    let holds = || ("hold", json!({"step": "sketch 2"}));
    let draws = || ("draw_circle", a_circle_in(2));
    let what_is_held = |answer: Value| {
        assert!(answer["done"].is_object(), "it was not done: {answer}");
        answer["done"]["held"].clone()
    };
    let sketch_2 = what_is_held(given(&mut app, holds(), &Value::Null));
    assert_eq!(held(&app), ["l'esquisse 2"]);
    take_back(&mut app, "l'esquisse 2");

    let taken = Refusal::TakenBack("sketch 2".to_string()).to_string();
    for time in ["first", "answer lost", "lost again"] {
        let answer = given(&mut app, draws(), &sketch_2);
        assert_eq!(answer["refused_once"]["said"], taken, "{time}: {answer}");
        assert_eq!(answer["refused_once"]["held"], Value::Null, "{time}");
        assert!(held(&app).is_empty(), "{time}: held again");
    }
    assert_eq!(in_the_file(test, "Bloc").sketches()[1].circles().len(), 0);

    let after = what_is_held(given(&mut app, draws(), &Value::Null));
    assert_eq!(after, Value::Null);
    let again = what_is_held(given(&mut app, holds(), &Value::Null));
    assert_eq!(what_is_held(given(&mut app, draws(), &again)), sketch_2);
    assert_eq!(held(&app), ["l'esquisse 2"], "held anew");
}

#[test]
fn a_step_that_cannot_join_what_is_held_is_refused_and_both_keep_theirs() {
    let (test, at) = ("it_cannot_join", Meeting::new());
    let (mut app, model) = a_model_holding(test, &at, "sketch 3");
    let another = AModel::at_work_on_the_screen(&mut app, &at);
    another.done(&mut app, "hold", json!({"step": "step 4"}));
    let both = ["l'esquisse 3", "l'extrusion 1"];
    assert_eq!(held(&app), both);

    let rounded = json!({"edges": ["edge 1"], "shape": "fillet", "size": 2});
    let said = model.refused(&mut app, "blend_edges", rounded);

    assert!(said.contains("another model holds step 4"), "{said}");
    assert_eq!(what_stands(test, "Bloc").len(), 9, "refused, and done");
    assert_eq!(held(&app), both);
    let report = model.done(&mut app, "draw_circle", a_circle_in(3));
    assert_eq!(working_at(&report), Some("sketch 3"));
    assert_eq!(held(&app), both);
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
        // Another each time, one refused three times in a row being blocked.
        let another = AModel::at_work_on_the_screen(&mut app, &at);
        let said = another.refused(&mut app, "hold", asked);
        assert_eq!(said, Refusal::UserBusy(Busy::ReopeningAStep).to_string());
        assert!(driver::a_sketch_is_open(&app), "it was closed on the user");
    }

    model.done(&mut app, "hold", json!({"step": "sketch 3"}));
    driver::finish_the_sketch(&mut app);
    model.done(&mut app, "hold", json!({"step": "sketch 2"}));
    assert_eq!(held(&app), ["l'esquisse 2"]);
}

/// An edge of the post, at its top, by the name the model gives it.
fn an_edge_of_the_post(app: &mut App, model: &AModel) -> String {
    let body = model.done(app, "describe_body", json!({}));
    let edges = body["answer"]["edges"].as_array().expect("the edges");
    let is_there = |end: &Value| {
        let read = |axis: &str| end[axis].as_f64().expect("a number");
        read("x") > 139.0 && (read("z") - 10.0).abs() < 1e-6
    };
    let found = edges
        .iter()
        .find(|edge| is_there(&edge["from"]) && is_there(&edge["to"]));
    let found = found.unwrap_or_else(|| panic!("no edge over the post: {edges:?}"));
    found["name"].as_str().expect("a name").to_string()
}

#[test]
fn a_fillet_that_would_rest_on_the_sketch_the_user_is_in_names_it() {
    let (test, at) = ("a_fillet_on_the_sketch_open", Meeting::new());
    let (mut app, model) = a_model_holding(test, &at, "sketch 3");
    app.state_mut().wait_for_the_hand_at_most(Duration::ZERO);
    let edge = an_edge_of_the_post(&mut app, &model);
    let rounded = || json!({"edges": [edge], "shape": "fillet", "size": 2});
    double_click_the_row(&mut app, "Esquisse 2");
    assert!(driver::a_sketch_is_open(&app), "the fixture opens it");

    let said = model.refused(&mut app, "blend_edges", rounded());

    for word in ["the user", "sketch 2"] {
        assert!(said.contains(word), "« {word} » is not said: {said}");
    }
    assert!(driver::a_sketch_is_open(&app), "it was closed on the user");
    assert_eq!(what_stands(test, "Bloc").len(), 9, "refused, and done");
    assert_eq!(held(&app), ["l'esquisse 3"]);
    driver::finish_the_sketch(&mut app);
    model.done(&mut app, "blend_edges", rounded());
}

/// « Bloc » open, and a model that held sketch 2 in its file, before it was on
/// the screen; it said nothing since.
fn a_hold_taken_in_the_file(test: &str, at: &Meeting) -> (App, AModel) {
    let (mut app, model) = a_model_on(test, at, the_part());
    holds_in_the_file(&mut app, &model, "sketch 2");
    (app, model)
}

/// The part is closed, that step of it held in its file, and it is opened again.
fn holds_in_the_file(app: &mut App, model: &AModel, step: &str) {
    driver::click(app, "Accueil");
    let report = model.done(app, "hold", json!({ "step": step }));
    assert_eq!(report["done"], "in the file");
    assert_eq!(working_at(&report), Some(step));
    driver::open_the_recent_part(app, "Bloc");
    driver::open_the_history(app);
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
