//! Files another program wrote, laid on the disk for a model to open.

use std::path::{Path, PathBuf};

use larissa_part::{Files, PartDocument};
use serde_json::json;

use super::matter::{a_block, circle, rectangle};
use super::{Disk, Model};

/// Away from the folder parts are kept in.
pub const THE_STEP_FILE: &str = "/imports/bracket.step";
pub const THE_STL_FILE: &str = "/imports/bracket.stl";

fn the_part_of(model: &Model) -> PartDocument {
    model.in_the_file()
}

/// The STEP file of the block, 40 by 30 by 10: 12000 mm3 within six faces.
pub fn the_block_in_step() -> String {
    larissa_solid::step::of(the_part_of(&a_block()).body(), 1.0).expect("the block is written")
}

/// Its STL file: twelve triangles.
pub fn the_block_in_stl() -> Vec<u8> {
    larissa_solid::stl::of(the_part_of(&a_block()).body(), 0.02, 1.0).expect("the block is covered")
}

/// The STL file with its last triangle taken out: a mesh with a hole.
pub fn the_block_with_a_hole_in_its_mesh() -> Vec<u8> {
    let mut bytes = the_block_in_stl();
    bytes.truncate(bytes.len() - 50);
    let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]);
    bytes[80..84].copy_from_slice(&(count - 1).to_le_bytes());
    bytes
}

/// A STEP file of two solids: the block, and a post of radius 5 by 10 standing
/// 60 along x, the instances of the second numbered past the first's.
pub fn two_solids_in_step() -> String {
    const APART: usize = 100_000;
    let mut post = Model::with_a_sketch();
    circle(&mut post, 1, (60.0, 15.0), 5.0);
    post.done(
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
    );
    let second =
        larissa_solid::step::of(the_part_of(&post).body(), 1.0).expect("the post is written");
    let first = the_block_in_step();
    let (_, data) = second.split_once("DATA;").expect("a data section");
    let (data, _) = data.rsplit_once("ENDSEC;").expect("it closes");
    let mut pieces = data.split('#');
    let mut renumbered = pieces.next().unwrap_or_default().to_owned();
    for piece in pieces {
        let end = piece
            .find(|character: char| !character.is_ascii_digit())
            .expect("a number is followed by something");
        let number: usize = piece[..end].parse().expect("an instance number");
        renumbered += &format!("#{}{}", number + APART, &piece[end..]);
    }
    let (before, after) = first.rsplit_once("ENDSEC;").expect("the data closes");
    format!("{before}{renumbered}ENDSEC;{after}")
}

/// A model with nothing open, that file on its disk.
pub fn beside_a_file(path: &str, bytes: &[u8]) -> Model {
    let disk = Disk::empty();
    disk.write(Path::new(path), bytes)
        .expect("the file is laid");
    Model::on(disk)
}

/// The block's STEP file, open.
pub fn a_step_file_open() -> Model {
    let mut model = beside_a_file(THE_STEP_FILE, the_block_in_step().as_bytes());
    model.done("open_part", json!({"path": THE_STEP_FILE}));
    model
}

/// The block's STL file, open, its numbers in millimetres.
pub fn an_stl_file_open() -> Model {
    let mut model = beside_a_file(THE_STL_FILE, &the_block_in_stl());
    model.done(
        "open_part",
        json!({"path": THE_STL_FILE, "mm_per_unit": 1.0}),
    );
    model
}

/// The part the block's STEP file becomes, at `/parts/bracket.lpart`.
pub fn an_import_made_editable() -> Model {
    let mut model = a_step_file_open();
    model.done("make_import_editable", json!({}));
    model
}

/// A plate of 20 by 20 and nothing raised: a part holding no matter.
pub fn a_drawing_alone() -> Model {
    let mut model = Model::with_a_sketch();
    rectangle(&mut model, 1, (0.0, 0.0), (20.0, 20.0));
    model
}

/// The bytes of a file of the model's disk.
pub fn read(model: &Model, path: impl Into<PathBuf>) -> Vec<u8> {
    let path = path.into();
    model
        .disk
        .read(&path)
        .unwrap_or_else(|error| panic!("{} is not read: {error}", path.display()))
}

/// Holds a sentence to words, none of them the debug form of a case.
pub fn names_no_case(said: &str) {
    for debugged in [
        "Malformed",
        "NoSolid",
        "TooShort",
        "CountOff",
        "Unfinished",
        "Unread",
        "Unheld",
        "Faceted",
        "Uncovered",
        "SeveralBodies",
        "Triangles",
        "NotAPart",
        "Taken",
        "{",
    ] {
        assert!(!said.contains(debugged), "{debugged} is said: {said}");
    }
}
