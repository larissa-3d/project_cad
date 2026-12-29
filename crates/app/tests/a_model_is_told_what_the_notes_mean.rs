//! A report names its notes and explains none: what each means is in the
//! `instructions` a client is given when it connects, and hands to the model.
//!
//! They hold a line for each note there is, `` `name`: `` then what it means in
//! five words at least, the notes read off `crates/mcp/src/report.rs` so that a
//! new one is asked for its line. That of `built_on_a_hair` says it is "exact
//! enough to use" and what `harmless` tells. They say too what `held` and
//! `joined` are in the report of a shape.
//!
//! - `every_note_is_explained_to_a_client_that_connects`
//! - `a_step_built_on_a_hair_is_said_exact_enough_to_use`
//! - `what_a_shape_is_held_by_is_explained`

mod mcp_client;

use mcp_client::Client;

fn instructions() -> String {
    let initialized = Client::start().initialize();
    initialized["result"]["instructions"]
        .as_str()
        .unwrap_or_else(|| panic!("the server gives no instructions: {initialized}"))
        .to_string()
}

/// The notes there are, as a report writes them.
fn notes() -> Vec<String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../mcp/src/report.rs");
    let source = std::fs::read_to_string(path).expect("the reports are there");
    let (_, notes) = source
        .split_once("pub enum Note {")
        .expect("the notes are an enum of that file");
    let (notes, _) = notes.split_once("\n}").expect("the enum closes");
    notes
        .lines()
        .filter_map(|line| line.strip_prefix("    "))
        .filter(|line| line.starts_with(|first: char| first.is_ascii_uppercase()))
        .map(|line| {
            let mut name = String::new();
            for character in line.chars().take_while(char::is_ascii_alphanumeric) {
                if character.is_ascii_uppercase() && !name.is_empty() {
                    name.push('_');
                }
                name.push(character.to_ascii_lowercase());
            }
            name
        })
        .collect()
}

/// What the instructions say after that name, on its line.
fn explained<'a>(instructions: &'a str, name: &str) -> Option<&'a str> {
    let opening = format!("`{name}`:");
    instructions
        .lines()
        .find_map(|line| line.split_once(&opening))
        .map(|(_, said)| said)
}

#[test]
fn every_note_is_explained_to_a_client_that_connects() {
    let notes = notes();
    assert!(
        notes.contains(&"scale_defined".to_string()) && notes.len() > 10,
        "the notes are not read off their enum: {notes:?}"
    );
    let instructions = instructions();
    let unexplained: Vec<&String> = notes
        .iter()
        .filter(|name| {
            explained(&instructions, name).is_none_or(|said| said.split_whitespace().count() < 5)
        })
        .collect();
    assert!(unexplained.is_empty(), "{unexplained:?} go unexplained");
}

#[test]
fn a_step_built_on_a_hair_is_said_exact_enough_to_use() {
    let instructions = instructions();
    let said = explained(&instructions, "built_on_a_hair").expect("the note is explained");
    assert!(said.contains("exact enough to use"), "{said}");
    assert!(said.contains("`harmless`"), "{said}");
}

#[test]
fn what_a_shape_is_held_by_is_explained() {
    let instructions = instructions();
    for field in ["held", "joined"] {
        assert!(
            instructions.contains(&format!("`{field}`")),
            "{field} goes unexplained: {instructions}"
        );
    }
}
