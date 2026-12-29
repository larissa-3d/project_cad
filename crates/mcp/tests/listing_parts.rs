//! A model finds the parts there are, as the library's column shows them.
//!
//! `list_parts {folder?}`: the folder parts are kept in when left out, the one
//! `create_part` puts them in. Answers `folder` and `parts`, each with its
//! `name` and the `path` `open_part` takes, those of the folders under it
//! included, a folder's own after those under it and each run in the order the
//! library shows. What the library lists is listed: parts and STEP files, no
//! STL. It works with nothing open, and closes nothing. With no folder to look
//! in, the sentence asks for one, `folder`.
//!
//! - `the_parts_of_the_folder_and_those_under_it_are_listed`
//! - `another_folder_is_looked_in_when_named`
//! - `a_library_not_started_yet_is_empty`
//! - `with_no_folder_of_its_own_the_folder_is_asked_for`

mod a_model_at_work;

use std::path::Path;

use a_model_at_work::matter::a_block;
use a_model_at_work::{Disk, FOLDER, Model};
use larissa_mcp::{Command, Session};
use larissa_part::Files;
use serde_json::{Value, json};

fn listed(model: &mut Model, asked: Value) -> Value {
    model
        .done("list_parts", asked)
        .answer
        .expect("list_parts answers with the parts")
}

fn entry(name: &str, path: &str) -> Value {
    json!({"name": name, "path": path})
}

#[test]
fn the_parts_of_the_folder_and_those_under_it_are_listed() {
    let mut model = a_block();
    for path in [
        "/parts/bracket.step",
        "/parts/mesh.stl",
        "/parts/notes.txt",
        "/elsewhere/Hidden.lpart",
    ] {
        model
            .disk
            .write(Path::new(path), b"some file")
            .expect("the file is laid");
    }
    let mut other = model.beside();
    other.done(
        "create_part",
        json!({"name": "Axle", "folder": "/parts/Pedal"}),
    );

    let answer = listed(&mut model, json!({}));

    assert_eq!(answer["folder"], FOLDER);
    assert_eq!(
        answer["parts"],
        json!([
            entry("Axle", "/parts/Pedal/Axle.lpart"),
            entry("Bracket", "/parts/Bracket.lpart"),
            entry("bracket.step", "/parts/bracket.step"),
        ])
    );
    model.done("draw_point", json!({"sketch": 1, "at": {"x": 1, "y": 1}}));
    let first = answer["parts"][0]["path"].clone();
    model.done("open_part", json!({"path": first}));
}

#[test]
fn another_folder_is_looked_in_when_named() {
    let model = a_block();
    let mut other = model.beside();
    other.done(
        "create_part",
        json!({"name": "Axle", "folder": "/elsewhere"}),
    );

    let answer = listed(&mut model.beside(), json!({"folder": "/elsewhere"}));

    assert_eq!(
        answer,
        json!({
            "folder": "/elsewhere",
            "parts": [entry("Axle", "/elsewhere/Axle.lpart")],
        })
    );
}

#[test]
fn a_library_not_started_yet_is_empty() {
    let answer = listed(&mut Model::new(), json!({}));
    assert_eq!(answer, json!({"folder": FOLDER, "parts": []}));
}

#[test]
fn with_no_folder_of_its_own_the_folder_is_asked_for() {
    let mut session = Session::new(Disk::empty(), chrono::Utc::now, None);
    let asked = Command::read("list_parts", json!({})).expect("list_parts is a command");
    let said = session
        .carry_out(asked)
        .expect_err("there is nowhere to look")
        .to_string();
    assert!(said.contains("folder"), "{said}");
}
