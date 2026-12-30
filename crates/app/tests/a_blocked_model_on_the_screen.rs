//! What the window shows of a model blocked by its refusals, and what the model is
//! told of it. The Done when of #1371 is transcribed in
//! `crates/mcp/tests/what_the_user_undid_is_not_done_again.rs`; when a model is
//! blocked, and let go on, is in `a_model_blocked_by_its_refusals.rs`.
//!
//! - `why_it_is_blocked_is_read_whole_beside_the_drawing`: in a window as wide as
//!   half the screen of a laptop, each reason is written whole, a long one too, and
//!   the pills meet neither each other nor what else stands over the view
//! - `what_it_held_is_not_said_taken_back_by_the_user`: whatever it asks next, and
//!   once it is let go on
//! - `the_reason_stays_as_it_was_said_in_another_part`, and in the same one opened
//!   again
//! - `the_deletion_of_a_variable_is_said_as_the_history_says_it`
//!
//! What is proposed for `lang/fr.json`, some 50 letters where there were 65:
//! ```text
//! model_pill.blocked        Modèle bloqué, 3 refus : {why}
//! ```

mod a_model_beside;
mod driver;
mod meeting;

use a_model_beside::blocks::{TAKE_BACK, by_hand, stands};
use a_model_beside::held::{a_model_on, held, over_the_view};
use a_model_beside::{AModel, the_block};
use driver::App;
use larissa_part::{Operation, VariableChange};
use meeting::Meeting;
use serde_json::{Value, json};

const LET_IT_GO_ON: &str = "Laisser continuer";
const WANTS_AGAIN: &str = "Le modèle veut refaire ";

/// Half the screen of the laptop this was seen on, which leaves the view some 515
/// points.
const WINDOW: egui::Vec2 = egui::vec2(756.0, 949.0);

type Asked = (&'static str, Value);

fn a_circle(sketch: u32) -> Asked {
    let circle = json!({"sketch": sketch, "center": {"x": 100.0, "y": 200.0}, "radius": 5.0});
    ("draw_circle", circle)
}

fn is_refused(app: &mut App, model: &AModel, (name, arguments): &Asked, times: usize) {
    for _ in 0..times {
        model.refused(app, name, arguments.clone());
    }
}

/// The whole sentence of the pill of a blocked model.
fn blocked(app: &App) -> Option<String> {
    let mut said = driver::said(app).into_iter();
    said.find(|text| text.starts_with("Modèle") && text.contains("3 refus"))
}

/// The user takes out all the model did, of which it is told.
fn is_taken_back(app: &mut App, model: &AModel) {
    driver::unfold_the_blocks(app);
    driver::click_in_the_history(app, TAKE_BACK);
    model.done(app, "describe_part", json!({}));
}

/// Whether a text is painted, and all of it.
fn is_written_whole(app: &App, said: &str) -> bool {
    fn is_there(shape: &egui::Shape, said: &str) -> bool {
        match shape {
            egui::Shape::Vec(group) => group.iter().any(|shape| is_there(shape, said)),
            egui::Shape::Text(text) => text.galley.text() == said && !text.galley.elided,
            _ => false,
        }
    }
    let mut painted = app.output().shapes.iter();
    painted.any(|clipped| is_there(&clipped.shape, said))
}

/// What is wrong with the pills in that window: `said` cut short or left out, or a
/// piece of what stands over the view that leaves it or meets another.
fn wrong_with(app: &mut App, said: &[String]) -> Vec<String> {
    app.set_size(WINDOW);
    app.run();
    let width = driver::the_view_s_width(app);
    assert!((500.0..530.0).contains(&width), "the fixture: {width}");
    let mut wrong = Vec::new();
    for text in said {
        if !is_written_whole(app, text) {
            wrong.push(format!("« {text} » is cut short"));
        }
    }
    let over = over_the_view(app);
    for (rank, (text, at)) in over.iter().enumerate() {
        if !driver::stands_inside_the_view(app, *at) {
            wrong.push(format!("« {text} » leaves the view"));
        }
        let mut others = over[rank + 1..].iter();
        if let Some((other, _)) = others.find(|(_, other)| other.intersects(*at)) {
            wrong.push(format!("« {text} » meets « {other} »"));
        }
    }
    let buttons = over.iter().filter(|(text, _)| text == LET_IT_GO_ON).count();
    if buttons != 1 {
        wrong.push(format!("{buttons} « {LET_IT_GO_ON} »: {over:?}"));
    }
    wrong
}

const LONG: &str = "diametre_du_percage";

/// Blocks a model for each reason there is, and says what else is to be read then;
/// with another at work, which it hands back.
type Blocks = fn(&mut App, &Meeting, &AModel) -> (Option<String>, Option<AModel>);

const REASONS: [(&str, &str, Blocks); 4] = [
    ("a_circle_undone", "5. Cercle", |app, _, model| {
        let circle = a_circle(1);
        model.done(app, circle.0, circle.1.clone());
        is_taken_back(app, model);
        is_refused(app, model, &circle, 3);
        (Some(format!("{WANTS_AGAIN}5. Cercle")), None)
    }),
    ("a_long_line", LONG, |app, _, model| {
        let deletion = ("delete_variable", json!({"name": LONG}));
        model.done(app, deletion.0, deletion.1.clone());
        is_taken_back(app, model);
        is_refused(app, model, &deletion, 3);
        let wanted = format!("{WANTS_AGAIN}5. Variable {LONG} supprimée");
        (Some(wanted), None)
    }),
    ("held_by_another", "esquisse 1", |app, at, model| {
        let another = AModel::at_work_on_the_screen(app, at);
        another.done(app, "hold", json!({"step": "sketch 1"}));
        is_refused(app, model, &a_circle(1), 3);
        let pill = "Un modèle travaille sur l'esquisse 1".to_string();
        (Some(pill), Some(another))
    }),
    ("any_other", "pièce", |app, _, model| {
        is_refused(app, model, &a_circle(99), 3);
        (None, None)
    }),
];

fn the_block_and_a_variable() -> larissa_part::PartDocument {
    let mut part = the_block();
    let added = VariableChange::Added {
        name: LONG.to_string(),
        formula: 7.0.into(),
    };
    by_hand(&mut part, Operation::Variable(added));
    part
}

#[test]
fn why_it_is_blocked_is_read_whole_beside_the_drawing() {
    let mut all_wrong = Vec::new();
    for (named, word, blocks) in REASONS {
        let (test, at) = (format!("read_whole_{named}"), Meeting::new());
        let (mut app, model) = a_model_on(&test, &at, the_block_and_a_variable());
        let (besides, _another) = blocks(&mut app, &at, &model);
        let why = blocked(&app).unwrap_or_else(|| panic!("{named}: {:?}", driver::said(&app)));
        assert!(why.contains(word), "{named}, not named: {why}");
        let said: Vec<String> = std::iter::once(why).chain(besides).collect();

        let wrong = wrong_with(&mut app, &said).into_iter();

        all_wrong.extend(wrong.map(|wrong| format!("{named}: {wrong}")));
    }
    assert!(all_wrong.is_empty(), "\n  {}", all_wrong.join("\n  "));
}

/// What the model reads of it, done or refused.
fn read(app: &mut App, model: &AModel, (name, arguments): Asked) -> String {
    match model.asks(app, name, arguments) {
        Ok(report) => report.to_string(),
        Err(said) => said,
    }
}

#[test]
fn what_it_held_is_not_said_taken_back_by_the_user() {
    let looks: Asked = ("describe_part", json!({}));
    let nexts: [(&str, bool, Asked); 4] = [
        ("looks", false, looks.clone()),
        ("draws", false, a_circle(1)),
        ("looks_let_go_on", true, looks),
        ("draws_let_go_on", true, a_circle(1)),
    ];
    let mut wrong = Vec::new();
    for (named, is_let_go_on, next) in nexts {
        let (test, at) = (format!("not_taken_back_{named}"), Meeting::new());
        let (mut app, model) = a_model_on(&test, &at, the_block());
        model.done(&mut app, "hold", json!({"step": "sketch 1"}));
        is_refused(&mut app, &model, &a_circle(99), 3);
        assert!(held(&app).is_empty(), "{named}: it holds something still");
        if is_let_go_on {
            driver::click_the_button(&mut app, LET_IT_GO_ON);
        }

        let said = [next, a_circle(1)].map(|asked| read(&mut app, &model, asked));

        if said
            .iter()
            .any(|said| said.contains("the user took") || said.contains("taken_back"))
        {
            wrong.push(format!("{named}: {said:?}"));
        }
        if !is_let_go_on && !said.iter().any(|said| said.contains("you are blocked")) {
            wrong.push(format!("{named}, not told it is blocked: {said:?}"));
        }
    }
    assert!(wrong.is_empty(), "\n  {}", wrong.join("\n  "));
}

#[test]
fn the_reason_stays_as_it_was_said_in_another_part() {
    let (test, at) = ("the_reason_stays", Meeting::new());
    let (mut app, model) = a_model_on(test, &at, the_block());
    let (name, arguments) = a_circle(1);
    model.done(&mut app, name, arguments);
    is_taken_back(&mut app, &model);
    is_refused(&mut app, &model, &a_circle(1), 3);
    let why = blocked(&app).expect("it is blocked");
    assert!(why.contains("4. Cercle"), "the fixture: {why}");

    for part in ["Autre", "Bloc"] {
        driver::click(&mut app, "Accueil");
        driver::open_the_recent_part(&mut app, part);
        let now = blocked(&app);
        assert_eq!(now.as_deref(), Some(why.as_str()), "in « {part} »");
    }
    driver::click_the_button(&mut app, LET_IT_GO_ON);
    assert_eq!(blocked(&app), None);
    assert_eq!(stands(test), [1, 2, 3]);
}

#[test]
fn the_deletion_of_a_variable_is_said_as_the_history_says_it() {
    let (test, at) = ("a_deletion_undone", Meeting::new());
    let (mut app, model) = a_model_on(test, &at, the_block_and_a_variable());
    let deletion = ("delete_variable", json!({"name": LONG}));
    model.done(&mut app, deletion.0, deletion.1.clone());
    driver::unfold_the_blocks(&mut app);
    let line = format!("5. Variable {LONG} supprimée");
    let lines = driver::steps(&app);
    assert!(lines.contains(&line), "the fixture: {lines:?}");
    is_taken_back(&mut app, &model);

    is_refused(&mut app, &model, &deletion, 1);

    let said = format!("{WANTS_AGAIN}{line}");
    assert!(driver::reads(&app, &said), "{:?}", driver::said(&app));
}
