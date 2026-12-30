//! A model sends again what the user undid: it is refused, the window says what
//! it wanted to do again, and the user alone allows it there.
//!
//! The Done when of #1371 is transcribed in
//! `crates/mcp/tests/what_the_user_undid_is_not_done_again.rs`, with what is a
//! redo and what is not; that a model refused three times is blocked, in
//! `a_model_blocked_by_its_refusals.rs`.
//!
//! - `each_way_to_undo_is_known_and_said_in_the_window`: « Tout annuler »,
//!   « Annuler le reste » and a click back
//! - `an_extrusion_or_a_revolution_is_said_by_its_name_in_the_tree`, as the line
//!   of the history has it, and so is it once the model is blocked by it
//! - `allowed_in_the_window_it_is_done_once_and_refused_again_once_undone`: by
//!   « Autoriser », which does nothing by itself and writes nothing in the file;
//!   the model sends its command again
//! - `allowed_while_it_is_computed_again_it_is_done`, and nothing is counted
//! - `another_model_is_refused_it_too_and_what_is_allowed_is_for_any`
//! - `the_message_goes_as_it_has_no_more_to_say`: put aside by « Ignorer », which
//!   allows nothing; replaced by the next one; gone once the user puts the thing
//!   back, or closes the part
//! - `what_is_allowed_is_forgotten_with_the_part_closed`
//!
//! The message floats with the pills over the view, its line worded as that of the
//! history is, its number included since it still stands there, undone. The
//! sentences, in `lang/fr.json`:
//! ```text
//! model_pill.wants_again   Le modèle veut refaire {line}
//! model_pill.allow         Autoriser
//! model_pill.put_aside     Ignorer
//! ```

mod a_model_beside;
mod driver;
mod meeting;

use a_model_beside::blocks::{PUT_BACK, TAKE_BACK, stands};
use a_model_beside::held::a_model_on;
use a_model_beside::{AModel, Gate, answered, the_block};
use driver::App;
use meeting::Meeting;
use serde_json::{Value, json};

const WANTS_AGAIN: &str = "Le modèle veut refaire ";
const ALLOW: &str = "Autoriser";
const PUT_ASIDE: &str = "Ignorer";

const FIRST: &str = "4. Cercle";
const SECOND: &str = "5. Cercle";

fn a_circle(along: f64) -> Value {
    json!({"sketch": 1, "center": {"x": along, "y": 200.0}, "radius": 5.0})
}

/// The line the window says a model wants to do again.
fn wanted_again(app: &App) -> Option<String> {
    let mut said = driver::said(app).into_iter();
    said.find_map(|text| Some(text.strip_prefix(WANTS_AGAIN)?.to_string()))
}

fn is_refused(app: &mut App, model: &AModel, along: f64) {
    model.done(app, "describe_part", json!({}));
    let said = model.refused(app, "draw_circle", a_circle(along));
    for word in ["the user undid your", "circle", "sketch 1", "application"] {
        assert!(said.contains(word), "« {word} » is not said: {said}");
    }
}

/// The block, and as many circles of the model's, from 4 on.
fn circles_drawn(test: &str, at: &Meeting, count: u32) -> (App, AModel) {
    let (mut app, model) = a_model_on(test, at, the_block());
    for rank in 1..=count {
        let circle = a_circle(100.0 * f64::from(rank));
        model.done(&mut app, "draw_circle", circle);
    }
    (app, model)
}

fn take_all_back(app: &mut App) {
    driver::click_the_block(app, 0);
    driver::click_in_the_history(app, TAKE_BACK);
}

/// One circle, 4, taken back with its task.
fn one_taken_back(test: &str, at: &Meeting) -> (App, AModel) {
    let (mut app, model) = circles_drawn(test, at, 1);
    take_all_back(&mut app);
    assert_eq!(stands(test), [1, 2, 3], "the fixture");
    (app, model)
}

#[test]
fn each_way_to_undo_is_known_and_said_in_the_window() {
    type Undoes = fn(&mut App);
    let ways: [(&str, Undoes, &[u32]); 3] = [
        ("the_whole_task", take_all_back, &[1, 2, 3]),
        (
            "all_but_a_line",
            |app| {
                driver::click_the_block(app, 0);
                driver::tick(app, FIRST);
                driver::click_in_the_history(app, "Annuler le reste");
            },
            &[1, 2, 3, 4],
        ),
        (
            "a_click_back",
            |app| driver::click_in_the_history(app, "3. Extrusion 1"),
            &[1, 2, 3],
        ),
    ];
    for (way, undoes, left) in ways {
        let (test, at) = (format!("wanted_again_after_{way}"), Meeting::new());
        let (mut app, model) = circles_drawn(&test, &at, 2);
        undoes(&mut app);
        assert_eq!(stands(&test), left, "{way}: the fixture");
        assert_eq!(wanted_again(&app), None, "{way}: nothing was asked yet");

        is_refused(&mut app, &model, 200.0);

        assert_eq!(stands(&test), left, "{way}: the part changed");
        assert_eq!(wanted_again(&app).as_deref(), Some(SECOND), "{way}");
        for button in [ALLOW, PUT_ASIDE] {
            let at = driver::where_it_reads(&app, button);
            let at = at.unwrap_or_else(|| panic!("{way}: no « {button} »"));
            assert!(driver::stands_inside_the_view(&app, at), "{way}: {button}");
        }
    }
}

#[test]
fn an_extrusion_or_a_revolution_is_said_by_its_name_in_the_tree() {
    let raised = json!({"sketch": 1, "distance": 60.0, "mode": "add"});
    let turned = json!({"sketch": 1, "axis": "y axis", "angle": 90.0, "mode": "add"});
    let cases = [
        ("extrude", raised, "4. Extrusion 2"),
        ("revolve", turned, "4. Révolution 2"),
    ];
    for (name, arguments, line) in cases {
        let (test, at) = (format!("the_line_of_{name}"), Meeting::new());
        let (mut app, model) = a_model_on(&test, &at, the_block());
        model.done(&mut app, name, arguments.clone());
        driver::unfold_the_blocks(&mut app);
        let lines = driver::steps(&app);
        assert!(
            lines.iter().any(|one| one == line),
            "the fixture: {lines:?}"
        );
        driver::click_in_the_history(&mut app, TAKE_BACK);
        model.done(&mut app, "describe_part", json!({}));

        let again = |app: &mut App| model.refused(app, name, arguments.clone());
        let said = again(&mut app);
        assert!(said.contains("the user undid your"), "{said}");
        assert_eq!(wanted_again(&app).as_deref(), Some(line));

        again(&mut app);
        again(&mut app);
        let blocked = format!("vous avez annulé {line}");
        let all = driver::said(&app);
        assert!(all.iter().any(|text| text.ends_with(&blocked)), "{all:?}");
    }
}

#[test]
fn allowed_in_the_window_it_is_done_once_and_refused_again_once_undone() {
    let (test, at) = ("allowed_in_the_window", Meeting::new());
    let (mut app, model) = one_taken_back(test, &at);
    is_refused(&mut app, &model, 100.0);
    let file = driver::the_part_s_file(test, "Bloc");
    let before = std::fs::read(&file).expect("its file");

    driver::click_the_button(&mut app, ALLOW);

    assert!(!driver::reads(&app, ALLOW), "it is allowed already");
    assert_eq!(stands(test), [1, 2, 3], "nothing is done by itself");
    let after = std::fs::read(&file).expect("its file");
    assert!(after == before, "it is written in the file");
    model.done(&mut app, "draw_circle", a_circle(100.0));
    assert_eq!(stands(test), [1, 2, 3, 5]);
    assert_eq!(wanted_again(&app), None, "it is done");

    driver::unfold_the_blocks(&mut app);
    driver::click_in_the_history(&mut app, TAKE_BACK);
    assert_eq!(stands(test), [1, 2, 3], "the fixture");
    is_refused(&mut app, &model, 100.0);

    let wanted = wanted_again(&app).expect("it is asked again");
    assert!(wanted.ends_with("Cercle"), "{wanted}");
    assert_eq!(stands(test), [1, 2, 3]);
}

#[test]
fn allowed_while_it_is_computed_again_it_is_done() {
    let (test, at) = ("allowed_while_computed", Meeting::new());
    let (mut app, model) = one_taken_back(test, &at);
    is_refused(&mut app, &model, 100.0);
    is_refused(&mut app, &model, 100.0);
    let gate = Gate::on(&mut app);
    let given = model.gives("draw_circle", a_circle(100.0));
    gate.wait_for_try(&mut app, 1);

    driver::click_the_button(&mut app, ALLOW);
    gate.let_go_of_all();

    let read = answered(&mut app, given);
    assert!(read.is_ok(), "allowed, and refused: {read:?}");
    assert_eq!(stands(test), [1, 2, 3, 5]);
    assert_eq!(wanted_again(&app), None);
    assert!(!driver::says(&app, "3 refus"), "{:?}", driver::said(&app));
}

#[test]
fn another_model_is_refused_it_too_and_what_is_allowed_is_for_any() {
    let (test, at) = ("another_model_is_refused_it_too", Meeting::new());
    let (mut app, model) = one_taken_back(test, &at);
    let another = AModel::at_work_on_the_screen(&mut app, &at);

    is_refused(&mut app, &another, 100.0);

    assert_eq!(wanted_again(&app).as_deref(), Some(FIRST));
    is_refused(&mut app, &model, 100.0);
    driver::click_the_button(&mut app, ALLOW);
    another.done(&mut app, "draw_circle", a_circle(100.0));
    assert_eq!(stands(test), [1, 2, 3, 5]);
}

#[test]
fn the_message_goes_as_it_has_no_more_to_say() {
    let (test, at) = ("the_message_goes", Meeting::new());
    let (mut app, model) = circles_drawn(test, &at, 2);
    take_all_back(&mut app);
    is_refused(&mut app, &model, 100.0);
    assert_eq!(wanted_again(&app).as_deref(), Some(FIRST));

    is_refused(&mut app, &model, 200.0);
    let all = driver::said(&app);
    let messages = all.iter().filter(|text| text.starts_with(WANTS_AGAIN));
    assert_eq!(messages.count(), 1, "the last takes the place: {all:?}");
    assert_eq!(wanted_again(&app).as_deref(), Some(SECOND));

    driver::click_the_button(&mut app, PUT_ASIDE);
    assert_eq!(wanted_again(&app), None, "put aside");
    model.done(&mut app, "draw_circle", a_circle(300.0));
    is_refused(&mut app, &model, 200.0);
    assert_eq!(wanted_again(&app).as_deref(), Some(SECOND), "asked again");

    driver::click_in_the_history(&mut app, PUT_BACK);
    assert_eq!(wanted_again(&app), None, "the user put it back");

    driver::click_in_the_history(&mut app, "3. Extrusion 1");
    is_refused(&mut app, &model, 200.0);
    assert_eq!(wanted_again(&app).as_deref(), Some(SECOND));
    driver::click(&mut app, "Accueil");
    assert_eq!(wanted_again(&app), None, "the part is closed");
    driver::open_the_recent_part(&mut app, "Bloc");
    assert_eq!(wanted_again(&app), None, "it is another opening of it");
}

#[test]
fn what_is_allowed_is_forgotten_with_the_part_closed() {
    let (test, at) = ("allowed_then_closed", Meeting::new());
    let (mut app, model) = one_taken_back(test, &at);
    is_refused(&mut app, &model, 100.0);
    driver::click_the_button(&mut app, ALLOW);

    driver::click(&mut app, "Accueil");
    driver::open_the_recent_part(&mut app, "Bloc");
    is_refused(&mut app, &model, 100.0);

    assert_eq!(stands(test), [1, 2, 3]);
}
