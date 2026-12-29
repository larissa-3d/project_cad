//! Sections as a model is told them and as the file keeps them.

use larissa_part::SavedSection;
use serde_json::{Value, json};

use super::Model;
use super::matter::{a_block, a_rectangle, part, the_top};

/// What `describe_part` lists under `sections`.
pub fn sections_told(model: &mut Model) -> Vec<Value> {
    let part = part(model);
    part["sections"]
        .as_array()
        .unwrap_or_else(|| panic!("the description lists no sections: {part}"))
        .clone()
}

/// The sections the file keeps, found on the part read again.
pub fn sections_in_the_file(model: &Model) -> Vec<SavedSection> {
    model.in_the_file().sections()
}

/// The one section the file keeps.
pub fn the_section(model: &Model) -> SavedSection {
    match sections_in_the_file(model).as_slice() {
        [only] => *only,
        others => panic!("the file does not keep one section: {others:?}"),
    }
}

/// The block 40 by 30 by 10, and section 1 across it, level, 5 up.
pub fn a_block_with_a_section() -> Model {
    let mut model = a_block();
    model.done("save_section", json!({"plane": "xy", "distance": 5.0}));
    model
}

/// The rectangle raised by the variable `depth`, at 10, by step 4, and section
/// 1 laid 4 under its top face.
pub fn a_section_under_the_top() -> Model {
    let mut model = a_rectangle();
    model.done("set_variable", json!({"name": "depth", "value": 10.0}));
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": "depth", "mode": "add"}),
    );
    let top = the_top(&mut model);
    model.done("save_section", json!({"face": top, "distance": -4.0}));
    model
}
