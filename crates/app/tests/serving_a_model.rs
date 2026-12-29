//! Closes #1367.
//! - Over MCP, with the application closed, a part is built with a dimensioned
//!   and constrained sketch, a variable, an extrusion, a revolution, a fillet, a
//!   chamfer and a pattern; then an earlier step is edited and another is
//!   undone — no test: put off, the slices of #1367 reach it one by one. The
//!   first, the binary serving over real stdio with a line drawn and undone, is
//!   held by serving_over_stdio_a_line_is_drawn_and_undone; the rest is built
//!   on it and the last slice names the whole scenario here
//! - The file it leaves opens in the application with the same history steps as
//!   the same part drawn by hand — no test: put off to a later slice
//! - A refused command says why, and leaves the part and its file as they were
//!   — no test: put off to a later slice, which holds every refusal; the first
//!   one, over stdio, is already tried in serving_over_stdio_a_refusal_leaves_the_file_alone
//! - A test fails when a tool of the application has no command — no test: put
//!   off to the coverage slice
//! - Claude Code, connected to the server, builds a part from a prompt — no
//!   test: Claude Code is a client of someone else's, tried by hand

mod mcp_client;

use larissa_app::adapters::files::DiskFiles;
use larissa_part::{Operation, PartDocument};
use mcp_client::{Client, Folder};
use serde_json::{Value, json};

fn the_part_in(folder: &Folder) -> PartDocument {
    PartDocument::load(&DiskFiles, &folder.the_part()).expect("the file the server left opens")
}

#[test]
fn serving_over_stdio_a_line_is_drawn_and_undone() {
    let folder = Folder::new("a_line_is_drawn_and_undone");
    let mut client = Client::start();

    let initialized = client.initialize();
    assert!(
        initialized["result"]["capabilities"]["tools"].is_object(),
        "the server does not announce tools: {initialized}"
    );

    let tools = client.tools();
    assert!(!tools.is_empty(), "the server lists no tool");
    for tool in &tools {
        let name = tool["name"].as_str().unwrap_or_default();
        assert!(
            !tool["description"]
                .as_str()
                .unwrap_or_default()
                .trim()
                .is_empty(),
            "the tool {name:?} has no description"
        );
        assert_eq!(
            tool["inputSchema"]["type"], "object",
            "the tool {name:?} has no object schema: {tool}"
        );
    }
    let listed: Vec<&str> = tools
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    for wanted in ["create_part", "start_sketch", "draw_line", "undo"] {
        assert!(
            listed.contains(&wanted),
            "{wanted} is not listed: {listed:?}"
        );
    }

    let made = client.call(
        "create_part",
        json!({"name": "Bracket", "folder": folder.path()}),
    );
    assert!(!made.is_error, "create_part was refused: {}", made.text);
    let started = client.call("start_sketch", json!({"plane": "xy"}));
    assert!(
        !started.is_error,
        "start_sketch was refused: {}",
        started.text
    );
    let first = client.call(
        "draw_line",
        json!({"sketch": 1, "from": {"x": 0, "y": 0}, "to": {"x": 30, "y": 0}}),
    );
    assert!(
        !first.is_error,
        "the first line was refused: {}",
        first.text
    );
    let undone = client.call("undo", json!({}));
    assert!(!undone.is_error, "undo was refused: {}", undone.text);
    let second = client.call(
        "draw_line",
        json!({"sketch": 1, "from": {"x": 0, "y": 0}, "to": {"x": 0, "y": 20}}),
    );
    assert!(
        !second.is_error,
        "the second line was refused: {}",
        second.text
    );

    let part = the_part_in(&folder);
    let operations = part.history.applied_operations();
    assert_eq!(
        operations.len(),
        2,
        "a sketch and the second line were asked for, and nothing else: {operations:?}"
    );
    assert!(
        matches!(operations[0], Operation::CreateSketch { .. }),
        "the first step is the sketch: {operations:?}"
    );
    let Operation::AddSegment { sketch, end, .. } = &operations[1] else {
        panic!("the second step is the line drawn after the undo: {operations:?}");
    };
    assert_eq!(*sketch, 0, "the line is in the first sketch");
    let larissa_part::PointRef::Held { at, on } = end else {
        panic!("the end at (0, 20) lies on the sketch's y axis and is held there: {operations:?}");
    };
    assert!(
        at.distance(glam::DVec2::new(0.0, 20.0)) < 1e-9,
        "the line that stays is the one drawn after the undo, up to (0, 20): {at:?}"
    );
    assert_eq!(
        *on,
        vec![larissa_sketch::Support::Axis(larissa_sketch::SketchAxis::V)],
        "the end is held on the y axis and on nothing else, as a click there would hold it"
    );

    assert!(
        client.close_and_wait(),
        "closing stdin must end the process with success"
    );
    for line in &client.every_line {
        let message: Value = serde_json::from_str(line)
            .unwrap_or_else(|error| panic!("a line of stdout is not JSON ({error}): {line:?}"));
        assert_eq!(
            message["jsonrpc"], "2.0",
            "not a JSON-RPC message: {line:?}"
        );
    }
}

#[test]
fn serving_over_stdio_a_refusal_leaves_the_file_alone() {
    let folder = Folder::new("a_refusal_leaves_the_file_alone");
    let mut client = Client::start();
    client.initialize();
    let made = client.call(
        "create_part",
        json!({"name": "Bracket", "folder": folder.path()}),
    );
    assert!(!made.is_error, "create_part was refused: {}", made.text);
    let before = std::fs::read(folder.the_part()).expect("the part is on disk");

    let refused = client.call(
        "draw_line",
        json!({"sketch": 7, "from": {"x": 0, "y": 0}, "to": {"x": 10, "y": 0}}),
    );

    assert!(
        refused.is_error,
        "a line in a sketch that does not exist was accepted"
    );
    assert!(
        !refused.text.trim().is_empty(),
        "a refusal says why, and this one says nothing"
    );
    assert_eq!(
        before,
        std::fs::read(folder.the_part()).expect("the part is still on disk"),
        "a refused command changed the file"
    );
}
