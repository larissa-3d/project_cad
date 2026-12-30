//! What a model's `set_variable`, `rename_variable` and `delete_variable` leave
//! in a part is what the application's Variables panel leaves when the same is
//! done by hand: the same entries of the history, one for each change.
//!
//! The sibling of `a_model_draws_what_the_tools_draw.rs`.
//!
//! - a variable made, written again, renamed and retired:
//!   `a_variable_by_command_is_that_of_the_panel`

mod driver;

use chrono::{DateTime, Utc};
use larissa_mcp::{Command, Session};
use larissa_part::{InMemoryFiles, Operation};
use serde_json::{Value, json};

fn long_ago() -> DateTime<Utc> {
    DateTime::from_timestamp(1_700_000_000, 0).expect("a date that exists")
}

fn ask(session: &mut Session<InMemoryFiles>, name: &str, arguments: Value) {
    let command = Command::read(name, arguments).unwrap_or_else(|said| panic!("{name}: {said}"));
    session
        .carry_out(command)
        .unwrap_or_else(|said| panic!("{name} was refused: {said}"));
}

#[test]
fn a_variable_by_command_is_that_of_the_panel() {
    let test = "a_variable_by_command";
    let mut app = driver::open(test);
    driver::create_a_part(&mut app, "Platine");
    driver::click_the_button(&mut app, "Variables");
    driver::type_into(&mut app, "nom", "width");
    driver::type_into(&mut app, "formule", "120");
    driver::click_exactly(&mut app, "Ajouter");
    driver::type_over(&mut app, "120", "200");
    driver::press(&mut app, egui::Key::Enter);
    driver::type_over(&mut app, "width", "span");
    driver::press(&mut app, egui::Key::Enter);
    driver::click_exactly(&mut app, "Retirer");
    let by_hand = driver::the_part_put_away(&mut app, test, "Platine")
        .history
        .in_effect()
        .map(|(_, operation)| operation.clone())
        .collect::<Vec<_>>();
    assert!(
        matches!(
            by_hand.as_slice(),
            [
                Operation::Variable(_),
                Operation::Variable(_),
                Operation::Variable(_),
                Operation::Variable(_)
            ]
        ),
        "the panel did not leave a made, a written, a renamed and a retired variable: {by_hand:?}"
    );

    let mut session = Session::new(InMemoryFiles::default(), long_ago, Some("/parts".into()));
    ask(&mut session, "create_part", json!({"name": "Platine"}));
    ask(
        &mut session,
        "set_variable",
        json!({"name": "width", "value": 120.0}),
    );
    ask(
        &mut session,
        "set_variable",
        json!({"name": "width", "value": 200.0}),
    );
    ask(
        &mut session,
        "rename_variable",
        json!({"name": "width", "new_name": "span"}),
    );
    ask(&mut session, "delete_variable", json!({"name": "span"}));

    let by_command = session
        .document()
        .expect("a part is open")
        .history
        .in_effect()
        .map(|(_, operation)| operation.clone())
        .collect::<Vec<_>>();
    assert_eq!(by_hand, by_command);
}
