//! Sections as a model is told them and as the file keeps them.

use chrono::Utc;
use larissa_part::{PartDocument, Picture, SavedSection};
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

/// The same with section 2 above it, and the eye of section 1 opened by hand.
pub fn a_block_with_two_sections() -> Model {
    let mut model = a_block_with_a_section();
    model.done("save_section", json!({"plane": "xy", "distance": 8.0}));
    is_written_by_the_window(&model, |part| part.open_section_by_hand(0));
    model
}

/// What the window does to that part and is no step of it.
pub type NoStep = (&'static str, fn(&mut PartDocument));

/// The part of `a_block_with_two_sections` as the window may write it with the
/// same steps: an eye shut, one opened, which gives the other back to the rule,
/// one given back alone, and what goes in the file as the part is closed.
pub const BESIDE_THE_STEPS: [NoStep; 4] = [
    ("an eye shut", |part| {
        part.set_section_choice(0, Some(false));
    }),
    ("another eye opened", |part| part.open_section_by_hand(1)),
    ("an eye left to the rule", |part| {
        part.set_section_choice(0, None);
    }),
    ("its picture and its geometry", |part| {
        part.set_picture(Picture::new(1, 1, vec![1, 2, 3, 255]));
    }),
];

/// The window opened the part, did that, and closed it.
pub fn is_written_by_the_window(model: &Model, does: impl FnOnce(&mut PartDocument)) {
    let mut part = model.in_the_file();
    does(&mut part);
    let written = part.put_away(&model.disk, model.path(), Utc::now());
    written.expect("the part is saved");
}

/// Whether the eyes of the two sections were opened or shut by hand.
pub fn eyes(part: &PartDocument) -> [Option<bool>; 2] {
    [0, 1].map(|section| part.section_choice(section))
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
