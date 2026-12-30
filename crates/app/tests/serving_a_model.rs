//! Closes #1367.
//! - Over MCP, with the application closed, a part is built with a dimensioned
//!   and constrained sketch, a variable, an extrusion, a revolution, a fillet, a
//!   chamfer and a pattern; then an earlier step is edited and another is
//!   undone: over the stdin and stdout of the application's own binary, the
//!   file it leaves read again and its volume worked out apart —
//!   `serving_over_stdio_a_whole_part_is_built_changed_and_undone`
//! - The file it leaves opens in the application with the same history steps as
//!   the same part drawn by hand: that very file is opened, the same part is
//!   drawn with the tools, and the two history panels read alike, line by line
//!   with what is written under each, the undone line among them; the steps in
//!   the two files are the same to the hundredth of a millimetre —
//!   `the_part_built_over_stdio_opens_with_the_history_of_the_one_drawn_by_hand`;
//!   the tools this part does not take are compared one by one in the
//!   `a_model_…_what_the_tools_….rs` files beside this one
//! - A refused command says why, and leaves the part and its file as they were:
//!   over stdio, on the whole part, a refusal of each kind of command, the bytes
//!   compared — `serving_over_stdio_a_refusal_leaves_the_file_alone`; every
//!   refusal of every command, with its words, the part in memory and what can
//!   be redone, is held in `crates/mcp/tests/`, by `Model::refused`
//! - A test fails when a tool of the application has no command — no test: here;
//!   it is `every_tool_has_its_command.rs`, whose two tables do not compile
//!   until a new tool or a new operation is answered, by
//!   `every_command_named_is_one_a_model_has` and
//!   `every_command_of_a_model_is_accounted_for`
//! - Claude Code, connected to the server, builds a part from a prompt — no
//!   test: Claude Code is a client of someone else's, which needs an account and
//!   the network, and answers another way each time; it is tried for real, by
//!   hand. What a client needs of the server, the tools listed each with its
//!   description and its schema and nothing but the protocol on stdout, is held
//!   by `serving_over_stdio_a_line_is_drawn_and_undone`

mod driver;
mod mcp_client;

use egui_kittest::kittest::{NodeT, Queryable};
use glam::{DVec2, DVec3};
use larissa_app::adapters::files::DiskFiles;
use larissa_part::{Operation, PartDocument};
use mcp_client::{Client, Folder};
use serde_json::{Value, json};
use std::path::Path;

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
    let operations = part
        .history
        .in_effect()
        .map(|(_, operation)| operation)
        .collect::<Vec<_>>();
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
    the_whole_part_over(&mut client, folder.path());
    let file = folder.path().join("Platine.lpart");
    let before = std::fs::read(&file).expect("the part is on disk");

    let line = |sketch: usize| json!({"sketch": sketch, "from": at(0.0, 0.0), "to": at(9.0, 0.0)});
    for (tool, arguments, why) in [
        ("draw_line", line(7), "sketch 7"),
        (
            "set_dimension",
            json!({"sketch": 1, "of": ["line 99"], "value": 5}),
            "line 99",
        ),
        (
            "extrude",
            json!({"sketch": 1, "areas": [at(900.0, 900.0)], "distance": 5, "mode": "add"}),
            "900",
        ),
        (
            "blend_edges",
            json!({"edges": ["edge 999"], "shape": "fillet", "size": 1}),
            "edge 999",
        ),
        ("delete_variable", json!({"name": "depth"}), "depth"),
        ("go_back_to_step", json!({"step": 99}), "99"),
        (
            "open_part",
            json!({"path": folder.path().join("Nowhere.lpart")}),
            "Nowhere.lpart",
        ),
    ] {
        // Another server each time, one refused three times in a row being blocked.
        let mut client = Client::start();
        client.initialize();
        done(&mut client, "open_part", json!({"path": file}));
        let told = done(&mut client, "describe_part", json!({}));
        let refused = client.call(tool, arguments);
        assert!(refused.is_error, "{tool} was accepted: {}", refused.text);
        assert!(
            refused.text.contains(why),
            "{tool} does not say what is wrong, {why}: {}",
            refused.text
        );
        assert!(
            std::fs::read(&file).expect("the part is still on disk") == before,
            "{tool}, refused, changed the file"
        );
        assert_eq!(
            done(&mut client, "describe_part", json!({})),
            told,
            "{tool}, refused, changed the part"
        );
    }
}

/// What the command answers, its refusal failing the test.
fn done(client: &mut Client, tool: &str, arguments: Value) -> Value {
    let called = client.call(tool, arguments);
    assert!(!called.is_error, "{tool} was refused: {}", called.text);
    serde_json::from_str(&called.text)
        .unwrap_or_else(|error| panic!("{tool} answers no JSON ({error}): {}", called.text))
}

fn at(x: f64, y: f64) -> Value {
    json!({"x": x, "y": y})
}

fn vector(value: &Value) -> DVec3 {
    let along = |axis: &str| value[axis].as_f64().expect("a coordinate");
    DVec3::new(along("x"), along("y"), along("z"))
}

/// The edge of the part whose two ends stand at those x, y or z, read again as
/// a model does after each change.
fn the_edge_where(client: &mut Client, both_ends: impl Fn(DVec3) -> bool) -> Value {
    let body = done(client, "describe_body", json!({}))["answer"].clone();
    body["edges"]
        .as_array()
        .expect("a list of edges")
        .iter()
        .find(|edge| both_ends(vector(&edge["from"])) && both_ends(vector(&edge["to"])))
        .unwrap_or_else(|| panic!("no such edge in {body}"))["name"]
        .clone()
}

fn is(one: f64, other: f64) -> bool {
    (one - other).abs() < 1e-6
}

/// A plate of 160 by 120, 10 thick by the variable `depth`, four holes of
/// radius 20 turned about its middle, beside a ring turned about the first
/// axis; two of the plate's edges rounded and chamfered, the round then made
/// wider, and a chamfer of the ring's rim undone. It is drawn at two
/// millimetres a unit, by a first dimension of 160 on a side drawn 80 long.
fn the_whole_part_over(client: &mut Client, folder: &Path) {
    done(
        client,
        "create_part",
        json!({"name": "Platine", "folder": folder}),
    );
    for (tool, arguments) in [
        ("set_variable", json!({"name": "depth", "value": 10})),
        ("start_sketch", json!({"plane": "yz"})),
        (
            "draw_rectangle",
            json!({"sketch": 1, "corner": at(20.0, 20.0), "opposite": at(100.0, 80.0)}),
        ),
        ("draw_point", json!({"sketch": 1, "at": at(60.0, 50.0)})),
        (
            "draw_circle",
            json!({"sketch": 1, "center": at(75.0, 50.0), "radius": 10}),
        ),
        (
            "circular_pattern",
            json!({
                "sketch": 1, "elements": ["circle 1"], "centre": "point 5",
                "count": 4, "angle_between": 90,
            }),
        ),
        (
            "draw_rectangle",
            json!({"sketch": 1, "corner": at(-10.0, 10.0), "opposite": at(10.0, 30.0)}),
        ),
        (
            "set_dimension",
            json!({"sketch": 1, "of": ["line 1"], "value": 160}),
        ),
        (
            "add_rule",
            json!({"sketch": 1, "rule": "parallel", "of": ["line 1", "x axis"]}),
        ),
        (
            "extrude",
            json!({
                "sketch": 1, "areas": [at(50.0, 50.0)], "distance": "depth", "mode": "add",
            }),
        ),
        (
            "revolve",
            json!({
                "sketch": 1, "areas": [at(10.0, 40.0)], "axis": "x axis", "angle": 360,
                "mode": "add",
            }),
        ),
    ] {
        done(client, tool, arguments);
    }
    let top = the_edge_where(client, |end| is(end.x, 10.0) && is(end.z, 160.0));
    let rounded = done(
        client,
        "blend_edges",
        json!({"edges": [top], "shape": "fillet", "size": 2}),
    );
    let bottom = the_edge_where(client, |end| {
        is(end.x, 10.0) && is(end.z, 40.0) && end.y > 39.0
    });
    done(
        client,
        "blend_edges",
        json!({"edges": [bottom], "shape": "chamfer", "size": 3}),
    );
    done(
        client,
        "change_edge_blend",
        json!({"step": rounded["answer"]["step"], "size": 4}),
    );
    let rim = the_edge_where(client, |end| {
        is(end.y, -20.0) && is(end.x.hypot(end.z), 60.0)
    });
    done(
        client,
        "blend_edges",
        json!({"edges": [rim], "shape": "chamfer", "size": 1}),
    );
    done(client, "undo", json!({}));
}

#[test]
fn serving_over_stdio_a_whole_part_is_built_changed_and_undone() {
    let folder = Folder::new("a_whole_part");
    let mut client = Client::start();
    client.initialize();

    the_whole_part_over(&mut client, folder.path());

    assert!(client.close_and_wait(), "the server ended on a failure");
    let part = the_part_in(&folder);
    let pi = std::f64::consts::PI;
    let plate = (160.0 * 120.0 - 4.0 * pi * 400.0) * 10.0;
    let ring = pi * (60.0_f64.powi(2) - 20.0_f64.powi(2)) * 40.0;
    let rounded_off = (1.0 - pi / 4.0) * 16.0 * 160.0;
    let cut_off = 3.0 * 3.0 / 2.0 * 160.0;
    let expected = plate + ring - rounded_off - cut_off;
    let held = part.body().volume() * part.scale().powi(3);
    assert!(
        (held - expected).abs() < 1e-6 * expected,
        "the file holds {held} mm3, not {expected}"
    );
    let operations = part.history.operations();
    assert_eq!(part.history.in_effect().count(), operations.len() - 1);
    assert!(
        matches!(operations.last(), Some(Operation::Blend { .. })),
        "the chamfer undone can be redone: {operations:?}"
    );
    assert!(
        matches!(
            part.history
                .in_effect()
                .map(|(_, operation)| operation)
                .last(),
            Some(Operation::EditMatter { .. })
        ),
        "the edit is the last step in effect: {operations:?}"
    );
}

fn click_all(app: &mut driver::App, places: &[DVec2]) {
    for place in places {
        driver::click_at_sketch_point(app, *place);
    }
}

/// The edge of the part whose middle that is, taken with a tool of edges and
/// given a size.
fn blend_by_hand(app: &mut driver::App, tool: &str, middle: DVec3, field: &str, size: &str) {
    driver::click_the_button(app, "Extrusion");
    driver::click_exactly(app, tool);
    driver::click_at_world_point(app, middle);
    driver::type_beside(app, field, size);
    driver::click(app, "Appliquer");
}

/// The same part with the tools, in the order a hand would.
fn the_whole_part_by_hand(test: &str) -> driver::App {
    let mut app = driver::open_on(test, egui::vec2(1920.0, 1100.0));
    driver::create_a_part(&mut app, "Platine");
    driver::click_the_button(&mut app, "Variables");
    driver::type_into(&mut app, "nom", "depth");
    driver::type_into(&mut app, "formule", "10");
    driver::click_exactly(&mut app, "Ajouter");
    driver::click_the_button(&mut app, "Variables");
    driver::start_a_sketch(&mut app);

    driver::click(&mut app, "Rectangle (R)");
    click_all(&mut app, &[DVec2::new(20.0, 20.0), DVec2::new(100.0, 80.0)]);
    driver::press(&mut app, egui::Key::Escape);
    driver::click(&mut app, "Point (P)");
    click_all(&mut app, &[DVec2::new(60.0, 50.0)]);
    driver::press(&mut app, egui::Key::Escape);
    driver::click(&mut app, "Cercle (C)");
    click_all(&mut app, &[DVec2::new(75.0, 50.0), DVec2::new(85.0, 50.0)]);
    driver::press(&mut app, egui::Key::Escape);
    driver::click_the_ribbon_button_named(&mut app, "Réseau circulaire");
    click_all(&mut app, &[DVec2::new(75.0, 60.0)]);
    driver::press(&mut app, egui::Key::Enter);
    click_all(&mut app, &[DVec2::new(60.0, 50.0)]);
    for _ in 0..3 {
        driver::press(&mut app, egui::Key::Enter);
    }
    driver::press(&mut app, egui::Key::Escape);
    driver::click(&mut app, "Rectangle (R)");
    click_all(&mut app, &[DVec2::new(-10.0, 10.0), DVec2::new(10.0, 30.0)]);
    driver::press(&mut app, egui::Key::Escape);
    driver::pick_the_dimension_tool(&mut app);

    click_all(&mut app, &[DVec2::new(35.0, 20.0), DVec2::new(35.0, 12.0)]);
    let read = driver::fields(&app)
        .first()
        .cloned()
        .expect("the dimension's field, holding what the side measures");
    driver::type_over(&mut app, &read, "160");
    driver::press(&mut app, egui::Key::Enter);
    driver::press(&mut app, egui::Key::Escape);
    driver::click_exactly(&mut app, "Contraintes \u{2304}");
    driver::click_exactly(&mut app, "Parallèle");
    click_all(&mut app, &[DVec2::new(35.0, 20.0), DVec2::new(35.0, 0.0)]);
    app.run();
    driver::press(&mut app, egui::Key::Escape);
    driver::finish_the_sketch(&mut app);

    driver::click_the_button(&mut app, "Extrusion");
    driver::click_in_the_ribbon(&mut app, "Ajout de matière");
    driver::click_at_world_point(&mut app, DVec3::new(0.0, 25.0, 25.0));
    driver::type_the_depth(&mut app, "depth");
    driver::click(&mut app, "Appliquer");
    driver::click_in_the_ribbon(&mut app, "Ajout de matière");
    driver::click_at_world_point(&mut app, DVec3::new(0.0, 5.0, 20.0));
    driver::click(&mut app, "Autour d'un axe");
    driver::click(&mut app, "axe horizontal");
    assert!(
        driver::fields(&app).contains(&"360".to_string()),
        "the panel does not start on a whole turn: {:?}",
        driver::fields(&app)
    );
    driver::click(&mut app, "Appliquer");
    driver::press(&mut app, egui::Key::Escape);

    let near = |y: f64, z: f64| DVec3::new(5.0, y, z);
    blend_by_hand(&mut app, "Congé", near(60.0, 80.0), "Rayon :", "2");
    blend_by_hand(&mut app, "Chanfrein", near(60.0, 20.0), "Distance :", "3");
    driver::open_the_history(&mut app);
    let line = driver::steps(&app)
        .into_iter()
        .find(|line| line.ends_with("Arête arrondie"))
        .unwrap_or_else(|| panic!("no edge was rounded: {:?}", driver::steps(&app)));
    scroll_the_history_to(&mut app, &line);
    driver::right_click(&mut app, &line);
    driver::click_the_button(&mut app, "Modifier le congé");
    driver::type_beside(&mut app, "Rayon :", "4");
    driver::click(&mut app, "Appliquer");
    let rim = DVec3::new(0.0, -10.0, 30.0);
    blend_by_hand(&mut app, "Chanfrein", rim, "Distance :", "1");
    driver::press_with_command(&mut app, egui::Key::Z);
    app
}

/// The room the Part panel keeps under the history's list.
const UNDER_THE_LIST: f32 = 8.0;

/// The history rolled down until that line stands wholly in the window: its
/// list is short, and a line past its end takes no click.
fn scroll_the_history_to(app: &mut driver::App, line: &str) {
    let over = driver::where_it_reads(app, "Historique").expect("the history's header");
    let first = driver::steps(app).remove(0);
    let list = driver::where_it_reads(app, &first).expect("its first line");
    app.hover_at(egui::pos2(over.center().x, list.center().y));
    for _ in 0..40 {
        let end = app.ctx.content_rect().bottom() - UNDER_THE_LIST;
        let at = driver::where_it_reads(app, line).expect("the line");
        if at.bottom() <= end {
            return;
        }
        app.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -20.0),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
        });
        app.run();
    }
    panic!("the history does not roll down to « {line} »");
}

/// Every line of the history panel, with what is written under it. A line
/// rolled out of sight keeps its place in the tree, where the window's bottom
/// bar may stand too: what is under a line starts where it does under the first.
fn the_history_read(app: &mut driver::App) -> Vec<(String, String)> {
    driver::open_the_history(app);
    driver::unfold_the_blocks(app);
    let under = |line: &str| -> Vec<(f32, String)> {
        let at = driver::where_it_reads(app, line).expect("the line");
        app.get_all_by(|_| true)
            .filter(|node| node.accesskit_node().bounding_box().is_some())
            .filter(|node| at.expand(0.5).contains_rect(node.rect()))
            .filter_map(|node| Some((node.rect().left(), node.accesskit_node().value()?)))
            .collect()
    };
    let lines = driver::steps(app);
    let (starts, _) = under(&lines[0]).remove(0);
    lines
        .iter()
        .map(|line| {
            let written = under(line)
                .into_iter()
                .find(|(left, _)| (left - starts).abs() < 0.5)
                .unwrap_or_else(|| panic!("nothing is written under « {line} »"));
            (line.clone(), written.1)
        })
        .collect()
}

/// A step to the hundredth, without the place a click gave its annotation.
fn rounded(step: &Operation) -> Value {
    fn round(value: Value) -> Value {
        match value {
            Value::Number(number) => match number.as_f64() {
                Some(float) if number.is_f64() => json!((float * 100.0).round() / 100.0 + 0.0),
                _ => Value::Number(number),
            },
            Value::Array(items) => Value::Array(items.into_iter().map(round).collect()),
            Value::Object(fields) => Value::Object(
                fields
                    .into_iter()
                    .filter(|(name, _)| name != "placement")
                    .map(|(name, value)| (name, round(value)))
                    .collect(),
            ),
            other => other,
        }
    }
    round(serde_json::to_value(step).expect("a step is written"))
}

#[test]
fn the_part_built_over_stdio_opens_with_the_history_of_the_one_drawn_by_hand() {
    let test = "the_history_of_the_one_drawn_by_hand";
    let mut by_hand = the_whole_part_by_hand(test);
    let drawn = the_history_read(&mut by_hand);

    let opened_in = "the_history_of_the_one_built_over_stdio";
    let mut opened = driver::open_given(opened_in, "Platine.lpart", |path| {
        let mut client = Client::start();
        client.initialize();
        the_whole_part_over(&mut client, path.parent().expect("a folder holds it"));
        assert!(client.close_and_wait(), "the server ended on a failure");
    });
    driver::hold_the_canvas(&mut opened);
    let built = the_history_read(&mut opened);

    assert_eq!(drawn.len(), 15, "{drawn:#?}");
    assert_eq!(built, drawn, "the model's part, then the one drawn by hand");

    // A number is spent for good, even by what a hand lays and takes back, so the
    // step changed is told by where it stands.
    let load = |path: &Path| PartDocument::load(&DiskFiles, path).expect("the part opens");
    let model_s = load(&driver::where_it_is_laid(opened_in, "Platine.lpart"));
    let hand_s = driver::the_part_put_away(&mut by_hand, test, "Platine");
    let steps = |part: &PartDocument| -> Vec<Value> {
        let operations = part.history.operations();
        operations
            .iter()
            .map(|operation| {
                let mut step = rounded(operation);
                if let Operation::EditMatter { raised_by, .. } = operation {
                    let changed = part.history.position_of(*raised_by);
                    step["EditMatter"]["raised_by"] =
                        json!({"index": changed.expect("it is there")});
                }
                step
            })
            .collect()
    };
    assert_eq!(steps(&model_s), steps(&hand_s), "by command, then by hand");
    assert_eq!(
        model_s.history.in_effect().count(),
        hand_s.history.in_effect().count()
    );
}
