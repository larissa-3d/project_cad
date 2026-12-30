//! The history as a model is told it, step by step.

use std::path::PathBuf;

use larissa_part::PartDocument;
use serde_json::{Value, json};

use super::copies::a_short_line;
use super::matter::part;
use super::{Disk, FOLDER, Model};

/// The steps of `describe_part`, each its number and its kind, the ones undone
/// left out.
pub fn steps_told(model: &mut Model) -> Vec<(u64, String)> {
    let part = part(model);
    part["steps"]
        .as_array()
        .expect("a list of steps")
        .iter()
        .filter(|step| step["undone"] == false)
        .map(|step| {
            let kind = step["kind"].as_str().expect("a kind");
            (step["step"].as_u64().expect("a number"), kind.to_string())
        })
        .collect()
}

/// The same part made by hand: each operation of `made` recorded as a tool
/// records it, then the file opened by a model that has done nothing yet.
pub fn by_the_user(made: Model) -> Model {
    let mut part = PartDocument::new("Bracket", chrono::Utc::now());
    for operation in made.in_the_file().history.operations() {
        part.apply(operation.clone());
    }
    let disk = Disk::empty();
    let path = PathBuf::from(FOLDER).join("Bracket.lpart");
    part.save(&disk, &path, chrono::Utc::now())
        .expect("the part is laid");
    let mut model = Model::on(disk);
    model.done("open_part", json!({"path": path}));
    model
}

/// The step of that number in `describe_part`.
pub fn step_of(model: &mut Model, number: u64) -> Value {
    let part = part(model);
    part["steps"]
        .as_array()
        .expect("a list of steps")
        .iter()
        .find(|step| step["step"] == number)
        .unwrap_or_else(|| panic!("no step {number} in {part}"))
        .clone()
}

/// "line 1" turned about the origin by step 3, three times a quarter turn
/// apart, then changed to four, which takes no step of its own.
pub fn a_pattern_changed() -> Model {
    let mut model = a_short_line();
    model.done(
        "circular_pattern",
        json!({
            "sketch": 1, "elements": ["line 1"], "centre": "origin",
            "count": 3, "angle_between": 90.0,
        }),
    );
    model.done("change_circular_pattern", json!({"step": 3, "count": 4}));
    model
}
