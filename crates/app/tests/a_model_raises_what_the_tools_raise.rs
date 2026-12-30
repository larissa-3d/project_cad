//! What a model's `extrude`, `blend_edges` and `start_sketch` on a face leave
//! in a part is what the application's Ajout de matière, Congé and a click on a
//! face leave when the same is done by hand: the same last step, to the
//! hundredth of a millimetre, and the same matter in the file.
//!
//! The sibling of `a_model_mirrors_and_patterns_what_the_tools_do.rs`.
//!
//! - a rectangle raised by 10: `an_extrusion_by_command_is_that_of_the_tool`
//! - an edge of the block rounded by 2:
//!   `a_fillet_of_an_edge_by_command_is_that_of_the_tool`
//! - a sketch started on a face of the block, the axes the view gives by hand
//!   being those of the command's rule:
//!   `a_sketch_on_a_face_by_command_lies_as_by_hand`

mod driver;

use chrono::{DateTime, Utc};
use glam::DVec3;
use larissa_mcp::{Command, Session};
use larissa_part::{InMemoryFiles, Operation, PartDocument};
use serde_json::{Value, json};

fn long_ago() -> DateTime<Utc> {
    DateTime::from_timestamp(1_700_000_000, 0).expect("a date that exists")
}

fn ask(session: &mut Session<InMemoryFiles>, name: &str, arguments: Value) -> Value {
    let command = Command::read(name, arguments).unwrap_or_else(|said| panic!("{name}: {said}"));
    session
        .carry_out(command)
        .unwrap_or_else(|said| panic!("{name} was refused: {said}"))
        .answer
        .unwrap_or_default()
}

/// The block of `driver::a_block`, given to a model: its corners are read off
/// the one done by hand, whose clicks were pulled onto the grid and the axis.
fn a_block_by_command(by_hand: &PartDocument) -> Session<InMemoryFiles> {
    let (low, high) = by_hand.body().bounds().expect("the block holds matter");
    let inside = driver::ON_THE_BLOCK;
    let mut session = Session::new(InMemoryFiles::default(), long_ago, Some("/parts".into()));
    ask(&mut session, "create_part", json!({"name": "Bloc"}));
    ask(&mut session, "start_sketch", json!({"plane": "yz"}));
    ask(
        &mut session,
        "draw_rectangle",
        json!({
            "sketch": 1,
            "corner": {"x": low.y, "y": high.z},
            "opposite": {"x": high.y, "y": low.z},
        }),
    );
    ask(
        &mut session,
        "extrude",
        json!({
            "sketch": 1,
            "areas": [{"x": inside.x, "y": inside.y}],
            "distance": 10.0,
            "mode": "add",
        }),
    );
    session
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

fn same_last_step(by_hand: &PartDocument, session: &Session<InMemoryFiles>) {
    let by_command = session.document().expect("a part is open");
    let (hand, command) = (
        by_hand
            .history
            .in_effect()
            .map(|(_, operation)| operation)
            .collect::<Vec<_>>(),
        by_command
            .history
            .in_effect()
            .map(|(_, operation)| operation)
            .collect::<Vec<_>>(),
    );
    assert_eq!(
        hand.len(),
        command.len(),
        "the two parts do not have as many steps: {hand:?} against {command:?}"
    );
    assert_eq!(
        rounded(hand.last().expect("a step")),
        rounded(command.last().expect("a step")),
        "the command leaves another step than the tool"
    );
    let (hand, command) = (by_hand.body().volume(), by_command.body().volume());
    assert!(
        (hand - command).abs() <= 1e-6 * hand,
        "the tool holds {hand} and the command {command}"
    );
}

/// The two ends of the edge at the top of the face looking along x, of the
/// block standing on yz.
fn the_near_top(part: &PartDocument) -> [DVec3; 2] {
    let (low, high) = part.body().bounds().expect("the block holds matter");
    [DVec3::new(high.x, low.y, high.z), high]
}

fn vector(value: &Value) -> DVec3 {
    let along = |axis: &str| value[axis].as_f64().expect("a coordinate");
    DVec3::new(along("x"), along("y"), along("z"))
}

#[test]
fn an_extrusion_by_command_is_that_of_the_tool() {
    let test = "an_extrusion_by_command";
    let mut app = driver::a_block(test);
    let by_hand = driver::the_part_put_away(&mut app, test, "Bloc");
    assert!(
        matches!(
            by_hand
                .history
                .in_effect()
                .map(|(_, operation)| operation)
                .last(),
            Some(Operation::Extrude { .. })
        ),
        "the tool did not raise the block"
    );

    same_last_step(&by_hand, &a_block_by_command(&by_hand));
}

#[test]
fn a_fillet_of_an_edge_by_command_is_that_of_the_tool() {
    let test = "a_fillet_of_an_edge_by_command";
    let mut app = driver::a_block(test);
    driver::click_exactly(&mut app, "Extrusion");
    driver::click_exactly(&mut app, "Congé");
    let path = driver::the_part_s_file(test, "Bloc");
    let block = PartDocument::load(&larissa_app::adapters::files::DiskFiles, &path)
        .expect("the block is saved");
    let [from, to] = the_near_top(&block);
    driver::click_at_world_point(&mut app, (from + to) / 2.0);
    driver::type_beside(&mut app, "Rayon :", "2");
    driver::click(&mut app, "Appliquer");
    let by_hand = driver::the_part_put_away(&mut app, test, "Bloc");
    assert!(
        matches!(
            by_hand
                .history
                .in_effect()
                .map(|(_, operation)| operation)
                .last(),
            Some(Operation::Blend { .. })
        ),
        "the tool did not round the edge"
    );

    let mut session = a_block_by_command(&by_hand);
    let [from, to] = the_near_top(session.document().expect("a part is open"));
    let body = ask(&mut session, "describe_body", json!({}));
    let near = |one: DVec3, other: DVec3| one.distance(other) < 1e-6;
    let edge = body["edges"]
        .as_array()
        .expect("a list of edges")
        .iter()
        .find(|edge| {
            let ends = [vector(&edge["from"]), vector(&edge["to"])];
            (near(ends[0], from) && near(ends[1], to)) || (near(ends[0], to) && near(ends[1], from))
        })
        .unwrap_or_else(|| panic!("no edge from {from} to {to} in {body}"));
    ask(
        &mut session,
        "blend_edges",
        json!({"edges": [edge["name"]], "shape": "fillet", "size": 2.0}),
    );

    same_last_step(&by_hand, &session);
}

#[test]
fn a_sketch_on_a_face_by_command_lies_as_by_hand() {
    let test = "a_sketch_on_a_face_by_command";
    let mut app = driver::a_block(test);
    driver::click(&mut app, "Nouvelle esquisse");
    let inside = driver::ON_THE_BLOCK;
    driver::click_at_world_point(&mut app, DVec3::new(10.0, inside.x, inside.y));
    let by_hand = driver::the_part_put_away(&mut app, test, "Bloc");
    assert!(
        matches!(
            by_hand
                .history
                .in_effect()
                .map(|(_, operation)| operation)
                .last(),
            Some(Operation::CreateSketch { on: Some(_), .. })
        ),
        "the click did not start a sketch on the face"
    );

    let mut session = a_block_by_command(&by_hand);
    let body = ask(&mut session, "describe_body", json!({}));
    let face = body["faces"]
        .as_array()
        .expect("a list of faces")
        .iter()
        .find(|face| vector(&face["normal"]).distance(DVec3::X) < 1e-6)
        .unwrap_or_else(|| panic!("no face looks along x in {body}"));
    ask(&mut session, "start_sketch", json!({"face": face["name"]}));

    same_last_step(&by_hand, &session);
}
