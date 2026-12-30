//! Closes #1368.
//! - On request, a text gives the history, the variables, and the faces, edges
//!   and dimensions, each with a name: over the stdin and stdout of the
//!   application's own binary, the text comes as it is, one line a thing —
//!   `over_stdio_a_text_gives_everything_with_its_name`; what each line holds is
//!   in `crates/mcp/tests/reading_a_part.rs`
//! - On request, four pictures (front, top, side, three-quarter) are given with
//!   those same names written on them: four PNG images, each after the line of
//!   text that says which view it is, the names written being names of the text
//!   — `over_stdio_four_pictures_come_each_after_its_line`; what is drawn is in
//!   `the_pictures_a_model_gets.rs`, where each name goes in
//!   `names_on_a_picture.rs`, what is asked for in
//!   `crates/mcp/tests/looking_at_a_part.rs`
//! - Every name given in the text or on a picture is accepted by the commands,
//!   and means the same thing there: each is given to a command and what comes
//!   back measured against what the text says of it —
//!   `over_stdio_every_name_of_the_text_and_of_the_pictures_is_taken`; on a
//!   part with one of everything, in `crates/mcp/tests/reading_a_part.rs`
//!
//! Besides what the issue asks: a part the server made has its picture for the
//! library, taken as the client leaves and not before —
//! `over_stdio_a_part_made_has_its_thumbnail`.
//!
//! In a result, `content` opens with the report as text, as every command
//! answers; then, for each view, a text block that names the view as the
//! argument does and an `image` block of type `image/png`. The report never
//! holds an image. For `read_part` one text block is the text itself, its lines
//! being lines.
//!
//! What draws wants a GPU adapter. Without one it prints that it was skipped
//! and passes, unless `CAO_REQUIRE_GPU=1` is set, which turns the skip into a
//! failure, as `crates/render/tests/lit_edges.rs` has it.

mod mcp_client;

use std::collections::BTreeSet;

use larissa_app::adapters::files::DiskFiles;
use larissa_part::PartDocument;
use mcp_client::{Client, Folder};
use serde_json::{Value, json};

/// A block of 40 by 30 by 10 with a round pocket, its length by a variable.
fn a_block_over(client: &mut Client, folder: &Folder) {
    client.initialize();
    let at = |x: f64, y: f64| json!({"x": x, "y": y});
    for (tool, arguments) in [
        (
            "create_part",
            json!({"name": "Bracket", "folder": folder.path()}),
        ),
        ("set_variable", json!({"name": "width", "value": 40})),
        ("start_sketch", json!({"plane": "xy"})),
        (
            "draw_rectangle",
            json!({"sketch": 1, "corner": at(0.0, 0.0), "opposite": at(40.0, 30.0)}),
        ),
        (
            "set_dimension",
            json!({"sketch": 1, "of": ["line 1"], "value": "width"}),
        ),
        (
            "extrude",
            json!({"sketch": 1, "distance": 10, "mode": "add"}),
        ),
    ] {
        done(client, tool, arguments);
    }
}

fn done(client: &mut Client, tool: &str, arguments: Value) -> Value {
    let result = client.result(tool, arguments);
    assert!(result["isError"] != true, "{tool} was refused: {result}");
    result
}

fn blocks(result: &Value) -> &[Value] {
    result["content"].as_array().expect("a list of blocks")
}

fn answer(client: &mut Client, tool: &str, arguments: Value) -> Value {
    let result = done(client, tool, arguments);
    let said = blocks(&result)[0]["text"].as_str().expect("a text first");
    let report: Value = serde_json::from_str(said).expect("the report is JSON");
    report["answer"].clone()
}

fn the_text(client: &mut Client) -> String {
    let result = done(client, "read_part", json!({}));
    let texts = blocks(&result).iter().filter_map(|b| b["text"].as_str());
    let text = texts.max_by_key(|text| text.lines().count());
    text.expect("a text").to_string()
}

/// The pictures of the open part; nothing where there is no GPU to draw them
/// with, which is said and is a failure where one is required.
fn looked_at(client: &mut Client, arguments: Value) -> Option<Value> {
    let result = client.result("look_at_part", arguments);
    if result["isError"] != true {
        return Some(result);
    }
    let said = blocks(&result)[0]["text"].as_str().unwrap_or_default();
    assert!(
        said.contains("graphics"),
        "look_at_part was refused, and not for want of a GPU: {said}"
    );
    is_let_go_without_a_gpu();
    None
}

fn is_let_go_without_a_gpu() {
    assert!(
        std::env::var("CAO_REQUIRE_GPU").as_deref() != Ok("1"),
        "no GPU adapter was found though CAO_REQUIRE_GPU=1 asks for one",
    );
    println!("skipped: no GPU adapter here to draw a picture with");
}

/// The lines that open with a name of that kind: the name, and what is said.
fn lines_of(text: &str, kind: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| line.trim().split_once(':'))
        .filter(|(name, _)| name.split(' ').next() == Some(kind) && name.contains(' '))
        .map(|(name, said)| (name.to_string(), said.trim().to_string()))
        .collect()
}

fn after(said: &str, word: &str) -> f64 {
    let mut words = said.split([' ', ',']).skip_while(|found| *found != word);
    let number = words.nth(1).unwrap_or_default();
    number
        .parse()
        .unwrap_or_else(|_| panic!("no number after {word} in {said:?}"))
}

#[test]
fn over_stdio_a_text_gives_everything_with_its_name() {
    let folder = Folder::new("a_text_gives_everything");
    let mut client = Client::start();
    a_block_over(&mut client, &folder);

    let text = the_text(&mut client);

    for (kind, there_are) in [
        ("step", 5),
        ("variable", 1),
        ("sketch", 1),
        ("dimension", 1),
        ("face", 6),
        ("edge", 12),
    ] {
        let lines = lines_of(&text, kind);
        let names: BTreeSet<&String> = lines.iter().map(|(name, _)| name).collect();
        assert_eq!(names.len(), there_are, "the {kind}s of:\n{text}");
    }
}

/// The bytes of a base64 text, as MCP carries an image.
fn decoded(text: &str) -> Vec<u8> {
    const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let (mut held, mut bits, mut bytes) = (0_u32, 0, Vec::new());
    for letter in text.bytes().filter(|letter| *letter != b'=') {
        let worth = LETTERS.iter().position(|known| *known == letter);
        held = (held << 6 | worth.expect("base64") as u32) & 0xFFFF;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((held >> bits) as u8);
        }
    }
    bytes
}

#[test]
fn over_stdio_four_pictures_come_each_after_its_line() {
    let folder = Folder::new("four_pictures_come");
    let mut client = Client::start();
    a_block_over(&mut client, &folder);
    let text = the_text(&mut client);
    let Some(result) = looked_at(&mut client, json!({})) else {
        return;
    };

    let blocks = blocks(&result);
    let images: Vec<usize> = (0..blocks.len())
        .filter(|rank| blocks[*rank]["type"] == "image")
        .collect();
    assert_eq!(images.len(), 4, "{} blocks came", blocks.len());
    for (rank, view) in images.iter().zip(["front", "top", "side", "three_quarter"]) {
        let image = &blocks[*rank];
        assert_eq!(image["mimeType"], "image/png");
        let bytes = decoded(image["data"].as_str().expect("its data"));
        let read = eframe::icon_data::from_png_bytes(&bytes).expect("a PNG that reads");
        assert!(read.width.max(read.height) >= 900, "{view} is small");
        let before = &blocks[rank.checked_sub(1).expect("a line comes first")];
        let line = before["text"].as_str().expect("a line of text before it");
        assert!(
            line.contains(view),
            "{view} comes after {line:?}, which does not name it"
        );
    }

    let said = blocks[0]["text"].as_str().expect("the report");
    assert!(
        said.len() < 10_000,
        "the report holds a picture: {} long",
        said.len()
    );
    let report: Value = serde_json::from_str(said).expect("the report is JSON");
    for view in report["answer"]["views"].as_array().expect("the views") {
        let written = view["written"].as_array().expect("names");
        assert!(!written.is_empty(), "no name is written: {view}");
        for name in written {
            let name = name.as_str().expect("a name");
            let has_a_line = text
                .lines()
                .any(|line| line.trim().starts_with(&format!("{name}:")));
            assert!(has_a_line, "{name} is on a picture and not in:\n{text}");
        }
    }
}

#[test]
fn over_stdio_every_name_of_the_text_and_of_the_pictures_is_taken() {
    let folder = Folder::new("every_name_is_taken");
    let mut client = Client::start();
    a_block_over(&mut client, &folder);
    let text = the_text(&mut client);

    for (kind, measure) in [("face", "area"), ("edge", "length")] {
        for (name, said) in lines_of(&text, kind) {
            let held = answer(&mut client, "measure", json!({"of": [name]}));
            let held = held[measure].as_f64().expect("a measure");
            assert!(
                (after(&said, measure) - held).abs() < 0.02,
                "{name} is said to be {said:?}, and measures {held}"
            );
        }
    }

    if let Some(result) = looked_at(&mut client, json!({"names": ["faces", "edges", "corners"]})) {
        let said = blocks(&result)[0]["text"].as_str().expect("the report");
        let report: Value = serde_json::from_str(said).expect("the report is JSON");
        let views = report["answer"]["views"].as_array().expect("the views");
        let told: BTreeSet<&str> = views
            .iter()
            .flat_map(|view| ["written", "hidden", "left_off", "not_drawn"].map(|list| &view[list]))
            .flat_map(|list| list.as_array().expect("names"))
            .map(|name| name.as_str().expect("a name"))
            .collect();
        assert_eq!(told.len(), 6 + 12 + 8, "{told:?}");
        for name in told {
            let of = match (name.starts_with("corner"), name) {
                (false, _) => json!([name]),
                (true, "corner 1") => json!([name, "corner 2"]),
                (true, _) => json!([name, "corner 1"]),
            };
            answer(&mut client, "measure", json!({"of": of}));
        }
    }

    let variables = lines_of(&text, "variable");
    let variable = variables[0].0.strip_prefix("variable ").expect("its name");
    let wider = json!({"name": variable, "value": 50});
    done(&mut client, "set_variable", wider);
    let dimension = &lines_of(&the_text(&mut client), "dimension")[0];
    assert!(
        dimension.1.contains("line 1") && dimension.1.contains("= 50"),
        "the variable is not the one line 1 is written from: {dimension:?}"
    );
    let line = json!({"sketch": 1, "of": ["line 1"]});
    let length = answer(&mut client, "measure", line)["length"].clone();
    assert!((length.as_f64().expect("a length") - 50.0).abs() < 1e-6);
    let (dimension, sketch) = dimension.0.split_once(" of sketch ").expect("its sketch");
    let sketch: u32 = sketch.parse().expect("a number");
    done(
        &mut client,
        "erase",
        json!({"sketch": sketch, "of": [dimension]}),
    );
    assert!(lines_of(&the_text(&mut client), "dimension").is_empty());

    let steps = lines_of(&text, "step");
    let sketched: usize = steps[1].0["step ".len()..].parse().expect("a number");
    assert!(steps[1].1.starts_with("sketch"), "{steps:?}");
    done(&mut client, "go_back_to_step", json!({"step": sketched}));
    let left = the_text(&mut client);
    let in_effect = lines_of(&left, "step");
    let in_effect = in_effect
        .iter()
        .filter(|(_, said)| !said.contains("undone"));
    assert_eq!(in_effect.count(), sketched, "{left}");
}

#[test]
fn over_stdio_a_part_made_has_its_thumbnail() {
    let folder = Folder::new("a_thumbnail");
    let mut client = Client::start();
    a_block_over(&mut client, &folder);
    let can_draw = looked_at(&mut client, json!({"views": ["front"]})).is_some();
    let before = PartDocument::load(&DiskFiles, &folder.the_part()).expect("the part opens");
    assert!(
        before.picture().is_none(),
        "a picture is taken at each change"
    );
    assert!(client.close_and_wait(), "the server ended on a failure");

    let part = PartDocument::load(&DiskFiles, &folder.the_part()).expect("the part opens");
    assert_eq!(part.history.in_effect().count(), 5);
    if !can_draw {
        assert_eq!(part.picture(), None);
        return;
    }
    let picture = part.picture().expect("the part has no picture");
    let ground = &picture.pixels()[..4];
    assert!(
        picture.pixels().chunks(4).any(|pixel| pixel != ground),
        "the picture is of nothing"
    );
}
