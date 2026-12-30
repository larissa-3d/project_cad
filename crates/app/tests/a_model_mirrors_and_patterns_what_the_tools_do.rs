//! What a model's `mirror` and `circular_pattern` leave in a part is what the
//! application's Symétrie and Réseau circulaire leave when the same thing is
//! done by hand: the same last step, to the hundredth of a millimetre.
//!
//! The sibling of `a_model_trims_and_rounds_what_the_tools_do.rs`, with the
//! tools that lay copies. The commands are `mirror {sketch, elements, axis}`
//! and `circular_pattern {sketch, elements, centre, count, angle_between}`.
//!
//! - a line mirrored across the sketch's first axis:
//!   `a_mirror_by_command_is_that_of_the_tool`
//! - a line turned four times a quarter turn about one of its ends:
//!   `a_circular_pattern_by_command_is_that_of_the_tool`

mod driver;

use chrono::{DateTime, Utc};
use glam::DVec2;
use larissa_mcp::{Command, Session};
use larissa_part::{InMemoryFiles, Operation};
use serde_json::{Value, json};

fn long_ago() -> DateTime<Utc> {
    DateTime::from_timestamp(1_700_000_000, 0).expect("a date that exists")
}

fn at(x: f64, y: f64) -> Value {
    json!({"x": x, "y": y})
}

fn click_all(app: &mut driver::App, places: &[DVec2]) {
    for place in places {
        driver::click_at_sketch_point(app, *place);
    }
}

fn in_the_application(test: &str) -> driver::App {
    let mut app = driver::open_on(test, egui::vec2(1920.0, 1100.0));
    driver::create_a_part(&mut app, "Plaque");
    driver::start_a_sketch(&mut app);
    app
}

fn put_away(app: &mut driver::App, test: &str) -> Vec<Operation> {
    driver::click_exactly(app, "Sélection (S)");
    driver::the_part_put_away(app, test, "Plaque")
        .history
        .in_effect()
        .map(|(_, operation)| operation.clone())
        .collect::<Vec<_>>()
}

fn a_model_at_work() -> Session<InMemoryFiles> {
    let mut session = Session::new(InMemoryFiles::default(), long_ago, Some("/parts".into()));
    ask(&mut session, "create_part", json!({"name": "Plaque"}));
    ask(&mut session, "start_sketch", json!({"plane": "yz"}));
    session
}

fn ask(session: &mut Session<InMemoryFiles>, name: &str, arguments: Value) {
    let command = Command::read(name, arguments).unwrap_or_else(|said| panic!("{name}: {said}"));
    session
        .carry_out(command)
        .unwrap_or_else(|said| panic!("{name} was refused: {said}"));
}

fn the_model_s_steps(session: &Session<InMemoryFiles>) -> Vec<Operation> {
    session
        .document()
        .expect("a part is open")
        .history
        .in_effect()
        .map(|(_, operation)| operation.clone())
        .collect::<Vec<_>>()
}

fn rounded(step: &Operation) -> Value {
    fn round(value: Value) -> Value {
        match value {
            Value::Number(number) => match number.as_f64() {
                Some(float) if number.is_f64() => json!((float * 100.0).round() / 100.0 + 0.0),
                _ => Value::Number(number),
            },
            Value::Array(items) => Value::Array(items.into_iter().map(round).collect()),
            Value::Object(fields) => {
                Value::Object(fields.into_iter().map(|(k, v)| (k, round(v))).collect())
            }
            other => other,
        }
    }
    round(serde_json::to_value(step).expect("a step is written"))
}

fn same_last_step(by_hand: &[Operation], by_command: &[Operation]) {
    assert_eq!(
        by_hand.len(),
        by_command.len(),
        "the two drawings do not have as many steps: {by_hand:?} against {by_command:?}"
    );
    assert_eq!(
        rounded(by_hand.last().expect("a step")),
        rounded(by_command.last().expect("a step")),
        "the command leaves another step than the tool"
    );
}

#[test]
fn a_mirror_by_command_is_that_of_the_tool() {
    let test = "a_mirror_by_command";
    let mut app = in_the_application(test);
    driver::click_exactly(&mut app, "Ligne (L)");
    click_all(&mut app, &[DVec2::new(20.0, 20.0), DVec2::new(80.0, 20.0)]);
    driver::press(&mut app, egui::Key::Escape);
    driver::click(&mut app, "Symétrie");
    click_all(&mut app, &[DVec2::new(50.0, 20.0)]);
    driver::press(&mut app, egui::Key::Enter);
    click_all(&mut app, &[DVec2::new(25.0, 0.0)]);
    driver::press(&mut app, egui::Key::Enter);
    let by_hand = put_away(&mut app, test);
    assert!(
        matches!(by_hand.last(), Some(Operation::HeldMirror(_))),
        "the tool did not mirror: {by_hand:?}"
    );

    let mut session = a_model_at_work();
    ask(
        &mut session,
        "draw_line",
        json!({"sketch": 1, "from": at(20.0, 20.0), "to": at(80.0, 20.0)}),
    );
    ask(
        &mut session,
        "mirror",
        json!({"sketch": 1, "elements": ["line 1"], "axis": "x axis"}),
    );

    same_last_step(&by_hand, &the_model_s_steps(&session));
}

#[test]
fn a_circular_pattern_by_command_is_that_of_the_tool() {
    let test = "a_circular_pattern_by_command";
    let mut app = in_the_application(test);
    driver::click_exactly(&mut app, "Ligne (L)");
    click_all(&mut app, &[DVec2::new(20.0, 20.0), DVec2::new(80.0, 20.0)]);
    driver::press(&mut app, egui::Key::Escape);
    driver::click_the_ribbon_button_named(&mut app, "Réseau circulaire");
    click_all(&mut app, &[DVec2::new(50.0, 20.0)]);
    driver::press(&mut app, egui::Key::Enter);
    click_all(&mut app, &[DVec2::new(20.0, 20.0)]);
    for _ in 0..3 {
        driver::press(&mut app, egui::Key::Enter);
    }
    let by_hand = put_away(&mut app, test);
    assert!(
        matches!(by_hand.last(), Some(Operation::CircularPattern { .. })),
        "the tool did not lay the pattern: {by_hand:?}"
    );

    let mut session = a_model_at_work();
    ask(
        &mut session,
        "draw_line",
        json!({"sketch": 1, "from": at(20.0, 20.0), "to": at(80.0, 20.0)}),
    );
    ask(
        &mut session,
        "circular_pattern",
        json!({
            "sketch": 1, "elements": ["line 1"], "centre": "point 1",
            "count": 4, "angle_between": 90.0,
        }),
    );

    same_last_step(&by_hand, &the_model_s_steps(&session));
}
