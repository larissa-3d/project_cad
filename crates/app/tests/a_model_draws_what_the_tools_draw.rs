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
//! - a value typed on a line, which gives the part its scale, then on another,
//!   which moves the drawing: the same value, the same scale and the same
//!   points, wherever the annotation was put —
//!   `a_dimension_typed_by_command_is_that_of_the_tool`
//! - a perpendicular rule on two lines: the same step and the same points —
//!   `a_perpendicular_by_command_is_that_of_the_tool`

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
        .in_effect()
        .map(|(_, operation)| operation.clone())
        .collect::<Vec<_>>()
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
        .in_effect()
        .map(|(_, operation)| operation.clone())
        .collect::<Vec<_>>()
}

/// Every number rounded to the hundredth, so that a click and a command that
/// mean the same place are not told apart by the last bit.
fn rounded(step: &Operation) -> Value {
    rounded_value(serde_json::to_value(step).expect("a step is written"))
}

fn rounded_value(thing: Value) -> Value {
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
    round(thing)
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

/// The same step with no place for its annotation, which a click puts
/// wherever the view has it and a command leaves to the model.
fn without_placement(step: &Operation) -> Operation {
    match step {
        Operation::SetDimension {
            sketch,
            target,
            value,
            ..
        } => Operation::SetDimension {
            sketch: *sketch,
            target: *target,
            value: value.clone(),
            placement: None,
        },
        other => other.clone(),
    }
}

fn the_model_s_part(session: &Session<InMemoryFiles>) -> &larissa_part::PartDocument {
    session.document().expect("a part is open")
}

fn type_a_value_on(app: &mut driver::App, on: DVec2, put_at: DVec2, value: &str) {
    driver::pick_the_dimension_tool(app);
    driver::click_at_sketch_point(app, on);
    driver::click_at_sketch_point(app, put_at);
    let read = driver::fields(app)
        .first()
        .cloned()
        .expect("the dimension's field, holding what the line measures");
    driver::type_over(app, &read, value);
    driver::press(app, egui::Key::Enter);
    driver::press(app, egui::Key::Escape);
}

#[test]
fn a_dimension_typed_by_command_is_that_of_the_tool() {
    let test = "a_dimension_typed_by_command";
    let mut app = in_the_application(test);
    line_by_hand(&mut app, DVec2::new(20.0, 20.0), DVec2::new(80.0, 20.0));
    line_by_hand(&mut app, DVec2::new(20.0, 70.0), DVec2::new(80.0, 70.0));
    type_a_value_on(
        &mut app,
        DVec2::new(50.0, 20.0),
        DVec2::new(50.0, 40.0),
        "30",
    );
    type_a_value_on(
        &mut app,
        DVec2::new(50.0, 70.0),
        DVec2::new(50.0, 90.0),
        "45",
    );
    driver::click_exactly(&mut app, "Sélection (S)");
    let part = driver::the_part_put_away(&mut app, test, "Plaque");
    let by_hand = part
        .history
        .in_effect()
        .map(|(_, operation)| operation.clone())
        .collect::<Vec<_>>();
    assert!(
        matches!(
            by_hand.last().map(without_placement),
            Some(Operation::SetDimension { .. })
        ),
        "the tool did not lay a dimension: {by_hand:?}"
    );

    let mut session = a_model_at_work();
    for (from, to) in [((20.0, 20.0), (80.0, 20.0)), ((20.0, 70.0), (80.0, 70.0))] {
        ask(
            &mut session,
            "draw_line",
            json!({"sketch": 1, "from": at(from.0, from.1), "to": at(to.0, to.1)}),
        );
    }
    ask(
        &mut session,
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 30.0}),
    );
    ask(
        &mut session,
        "set_dimension",
        json!({"sketch": 1, "of": ["line 2"], "value": 45.0}),
    );

    let by_command = the_model_s_steps(&session);
    // On a part that already has a scale, laying a dimension by hand records
    // it at the measured value and typing then records a second step; a
    // command is one step. So the hand leaves one more step, and the steps
    // are held equal where both leave one: the lines and the first dimension,
    // then the last step, which is the typed value in both.
    assert_eq!(
        by_hand.len(),
        by_command.len() + 1,
        "{by_hand:?} against {by_command:?}"
    );
    let first_dimension = 3;
    for (hand, command) in by_hand[..first_dimension]
        .iter()
        .zip(&by_command[..first_dimension])
    {
        assert_eq!(
            rounded(&without_placement(hand)),
            rounded(&without_placement(command)),
            "the command leaves another step than the tool"
        );
    }
    assert_eq!(
        rounded(&without_placement(by_hand.last().expect("a step"))),
        rounded(&without_placement(by_command.last().expect("a step"))),
        "the command does not set the value the tool sets last"
    );
    let model = the_model_s_part(&session);
    assert_eq!(
        rounded_value(serde_json::to_value(part.scale()).expect("written")),
        rounded_value(serde_json::to_value(model.scale()).expect("written")),
        "the two parts are not worth the same millimetres"
    );
    assert_eq!(
        rounded_value(serde_json::to_value(part.sketches()[0].points()).expect("written")),
        rounded_value(serde_json::to_value(model.sketches()[0].points()).expect("written")),
        "the drawing is not where the tool left it"
    );
}

#[test]
fn a_perpendicular_by_command_is_that_of_the_tool() {
    let test = "a_perpendicular_by_command";
    let mut app = in_the_application(test);
    line_by_hand(&mut app, DVec2::new(20.0, 20.0), DVec2::new(80.0, 20.0));
    line_by_hand(&mut app, DVec2::new(40.0, 50.0), DVec2::new(60.0, 90.0));
    driver::click_exactly(&mut app, "Contraintes \u{2304}");
    driver::click_exactly(&mut app, "Perpendiculaire");
    click_all(&mut app, &[DVec2::new(50.0, 20.0), DVec2::new(50.0, 70.0)]);
    app.run();
    driver::click_exactly(&mut app, "Sélection (S)");
    let part = driver::the_part_put_away(&mut app, test, "Plaque");
    let by_hand = part
        .history
        .in_effect()
        .map(|(_, operation)| operation.clone())
        .collect::<Vec<_>>();
    drew(&by_hand, |step| matches!(step, Operation::Constrain { .. }));

    let mut session = a_model_at_work();
    for (from, to) in [((20.0, 20.0), (80.0, 20.0)), ((40.0, 50.0), (60.0, 90.0))] {
        ask(
            &mut session,
            "draw_line",
            json!({"sketch": 1, "from": at(from.0, from.1), "to": at(to.0, to.1)}),
        );
    }
    ask(
        &mut session,
        "add_rule",
        json!({"sketch": 1, "rule": "perpendicular", "of": ["line 1", "line 2"]}),
    );

    same_last_step(&by_hand, &the_model_s_steps(&session));
    assert_eq!(
        rounded_value(serde_json::to_value(part.sketches()[0].points()).expect("written")),
        rounded_value(
            serde_json::to_value(the_model_s_part(&session).sketches()[0].points())
                .expect("written")
        ),
        "the lines are not where the tool left them"
    );
}
