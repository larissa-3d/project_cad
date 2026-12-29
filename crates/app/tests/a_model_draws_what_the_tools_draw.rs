//! What a model's command leaves in a part is what the application's own tool
//! leaves when the same shape is drawn by hand: the same step, rules and rim
//! points included, to the hundredth of a millimetre.
//!
//! Each test draws in the application by clicks, reads the part it put away,
//! gives the same drawing to a model through `larissa_mcp`, and compares the
//! last step of the two.
//!
//! - rectangle: `a_rectangle_by_command_is_the_rectangle_of_the_tool`
//! - circle tangent to two lines:
//!   `a_circle_tangent_to_two_lines_by_command_is_that_of_the_tool`
//! - arc by its ends: `an_arc_through_a_point_by_command_is_that_of_the_tool`
//! - half ellipse by its ends:
//!   `a_half_ellipse_by_command_is_that_of_the_tool`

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

fn line_by_hand(app: &mut driver::App, from: DVec2, to: DVec2) {
    driver::click_exactly(app, "Ligne (L)");
    click_all(app, &[from, to]);
    driver::press(app, egui::Key::Escape);
}

/// A part named Plaque with one sketch on YZ, as the application starts one.
fn in_the_application(test: &str) -> driver::App {
    let mut app = driver::open_on(test, egui::vec2(1700.0, 1100.0));
    driver::create_a_part(&mut app, "Plaque");
    driver::start_a_sketch(&mut app);
    app
}

/// The step of the application's drawing, as it put it away.
fn put_away(app: &mut driver::App, test: &str) -> Vec<Operation> {
    driver::click_exactly(app, "Sélection (S)");
    driver::the_part_put_away(app, test, "Plaque")
        .history
        .applied_operations()
        .to_vec()
}

/// A part named Plaque with one sketch on YZ, given to a model.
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
        .applied_operations()
        .to_vec()
}

/// Every number rounded to the hundredth, so that a click and a command that
/// mean the same place are not told apart by the last bit.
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

/// The tool did draw what the test means to compare: a step that is not that
/// shape would make the comparison say nothing.
fn drew(by_hand: &[Operation], shape: fn(&Operation) -> bool) {
    let last = by_hand.last().expect("a step");
    let first = match last {
        Operation::Gesture(parts) => parts.first().expect("a part"),
        alone => alone,
    };
    assert!(shape(first), "the tool did not draw the shape: {last:?}");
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
fn a_rectangle_by_command_is_the_rectangle_of_the_tool() {
    let test = "a_rectangle_by_command";
    let mut app = in_the_application(test);
    driver::click_exactly(&mut app, "Rectangle (R)");
    click_all(&mut app, &[DVec2::new(20.0, 10.0), DVec2::new(60.0, 40.0)]);
    let by_hand = put_away(&mut app, test);
    drew(&by_hand, |step| {
        matches!(step, Operation::AddRectangle { .. })
    });

    let mut session = a_model_at_work();
    ask(
        &mut session,
        "draw_rectangle",
        json!({"sketch": 1, "corner": at(20.0, 10.0), "opposite": at(60.0, 40.0)}),
    );

    same_last_step(&by_hand, &the_model_s_steps(&session));
}

#[test]
fn a_circle_tangent_to_two_lines_by_command_is_that_of_the_tool() {
    let test = "a_tangent_circle_by_command";
    let mut app = in_the_application(test);
    line_by_hand(&mut app, DVec2::new(20.0, 20.0), DVec2::new(80.0, 20.0));
    line_by_hand(&mut app, DVec2::new(20.0, 20.0), DVec2::new(20.0, 80.0));
    driver::click(&mut app, "Cercles");
    driver::click_exactly(&mut app, "Tangent à deux droites");
    click_all(
        &mut app,
        &[
            DVec2::new(50.0, 20.0),
            DVec2::new(20.0, 50.0),
            DVec2::new(50.0, 50.0),
        ],
    );
    let by_hand = put_away(&mut app, test);
    drew(&by_hand, |step| matches!(step, Operation::AddCircle { .. }));

    let mut session = a_model_at_work();
    for (from, to) in [((20.0, 20.0), (80.0, 20.0)), ((20.0, 20.0), (20.0, 80.0))] {
        ask(
            &mut session,
            "draw_line",
            json!({"sketch": 1, "from": at(from.0, from.1), "to": at(to.0, to.1)}),
        );
    }
    ask(
        &mut session,
        "draw_tangent_circle",
        json!({"sketch": 1, "tangent_to": ["line 1", "line 2"], "near": at(50.0, 50.0)}),
    );

    same_last_step(&by_hand, &the_model_s_steps(&session));
}

#[test]
fn an_arc_through_a_point_by_command_is_that_of_the_tool() {
    let test = "an_arc_through_by_command";
    let mut app = in_the_application(test);
    driver::click(&mut app, "Arcs");
    driver::click_exactly(&mut app, "Deux bouts et un point traversé");
    click_all(
        &mut app,
        &[
            DVec2::new(60.0, 20.0),
            DVec2::new(20.0, 20.0),
            DVec2::new(40.0, 40.0),
        ],
    );
    let by_hand = put_away(&mut app, test);
    drew(&by_hand, |step| matches!(step, Operation::AddArc { .. }));

    let mut session = a_model_at_work();
    ask(
        &mut session,
        "draw_arc_through",
        json!({
            "sketch": 1,
            "from": at(60.0, 20.0),
            "to": at(20.0, 20.0),
            "through": at(40.0, 40.0),
        }),
    );

    same_last_step(&by_hand, &the_model_s_steps(&session));
}

#[test]
fn a_half_ellipse_by_command_is_that_of_the_tool() {
    let test = "a_half_ellipse_by_command";
    let mut app = in_the_application(test);
    driver::click(&mut app, "Ellipses");
    driver::click_exactly(&mut app, "Deux bouts et une flèche");
    click_all(
        &mut app,
        &[
            DVec2::new(20.0, 40.0),
            DVec2::new(60.0, 40.0),
            DVec2::new(40.0, 60.0),
        ],
    );
    let by_hand = put_away(&mut app, test);
    drew(&by_hand, |step| {
        matches!(step, Operation::AddEllipse { drawn: Some(_), .. })
    });

    let mut session = a_model_at_work();
    ask(
        &mut session,
        "draw_half_ellipse",
        json!({
            "sketch": 1,
            "first_from": at(20.0, 40.0),
            "first_to": at(60.0, 40.0),
            "rise": at(40.0, 60.0),
        }),
    );

    same_last_step(&by_hand, &the_model_s_steps(&session));
}
