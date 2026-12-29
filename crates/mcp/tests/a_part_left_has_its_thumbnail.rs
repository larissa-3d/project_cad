//! A part a model made shows in the library as one drawn by hand does: its
//! file holds a picture, `Pictures::thumbnail`, of the part as it was left.
//!
//! When it is taken, after each command or as the session leaves the part, is
//! not held here: it is looked for once the session is on another part.
//!
//! - `a_part_left_holds_the_picture_of_what_it_became`
//! - without a GPU the part is saved all the same —
//!   `a_part_nobody_could_picture_is_saved_all_the_same`
//! - what something else wrote in the file meanwhile is not written over by a
//!   picture — `a_picture_never_goes_over_what_something_else_saved`
//! - a part only read is not written to —
//!   `a_part_only_read_keeps_its_bytes`

mod a_model_at_work;

use std::path::PathBuf;

use a_model_at_work::matter::a_block;
use a_model_at_work::{Disk, Model, line};
use larissa_mcp::{Asked, NoPicture, Pictures, Taken};
use larissa_part::{Files, PartDocument, Picture};
use serde_json::json;

/// Draws a part as one pixel that says how many steps it is of.
struct Counting;

impl Pictures for Counting {
    fn take(&mut self, _: &Asked<'_>) -> Result<Vec<Taken>, NoPicture> {
        Err(NoPicture::NoGpu)
    }

    fn thumbnail(&mut self, part: &PartDocument) -> Option<Picture> {
        let steps = u8::try_from(part.history.applied()).expect("few steps");
        Picture::new(1, 1, vec![steps, 0, 0, 255])
    }
}

struct Blind;

impl Pictures for Blind {
    fn take(&mut self, _: &Asked<'_>) -> Result<Vec<Taken>, NoPicture> {
        Err(NoPicture::NoGpu)
    }

    fn thumbnail(&mut self, _: &PartDocument) -> Option<Picture> {
        None
    }
}

fn pictured_by(pictures: impl Pictures + Send + 'static, disk: &Disk) -> Model {
    let session = Model::session_on(disk).with_pictures(pictures);
    Model::served_by(session, disk.clone())
}

/// Bracket drawn, two lines and one taken back, then left for another part.
fn drawn_and_left(model: &mut Model) -> PathBuf {
    model.done("create_part", json!({"name": "Bracket"}));
    model.done("start_sketch", json!({"plane": "xy"}));
    model.done("draw_line", line((0.0, 0.0), (30.0, 0.0)));
    model.done("draw_line", line((0.0, 0.0), (0.0, 20.0)));
    model.done("undo", json!({}));
    let path = model.path().to_path_buf();
    model.done("create_part", json!({"name": "Other"}));
    path
}

#[test]
fn a_part_left_holds_the_picture_of_what_it_became() {
    let disk = Disk::empty();
    let path = drawn_and_left(&mut pictured_by(Counting, &disk));

    let picture = PartDocument::picture_in(&disk, &path).expect("the file holds a picture");

    assert_eq!(
        picture.pixels()[0],
        2,
        "the picture is not of the last state"
    );
    let part = PartDocument::load(&disk, &path).expect("the part opens");
    assert_eq!(part.history.operations().len(), 3);
    assert_eq!(part.history.applied(), 2, "the line undone can be redone");
}

#[test]
fn a_part_nobody_could_picture_is_saved_all_the_same() {
    let [blind, pictured] = [Disk::empty(), Disk::empty()];
    let path = drawn_and_left(&mut pictured_by(Blind, &blind));
    drawn_and_left(&mut pictured_by(Counting, &pictured));

    assert_eq!(PartDocument::picture_in(&blind, &path), None);
    let [without, with] =
        [&blind, &pictured].map(|disk| PartDocument::load(disk, &path).expect("the part opens"));
    assert_eq!(without.history.operations(), with.history.operations());
    assert_eq!(without.history.applied(), with.history.applied());
}

#[test]
fn a_picture_never_goes_over_what_something_else_saved() {
    let disk = Disk::empty();
    let mut model = pictured_by(Counting, &disk);
    model.done("create_part", json!({"name": "Bracket"}));
    model.done("start_sketch", json!({"plane": "xy"}));
    let path = model.path().to_path_buf();
    let mut the_application = Model::on(disk.clone());
    the_application.done("open_part", json!({"path": path}));
    the_application.done("draw_line", line((0.0, 0.0), (0.0, 20.0)));
    let saved = disk.read(&path).expect("the file is there");

    model.done("create_part", json!({"name": "Other"}));
    drop(model);

    assert!(
        disk.read(&path).expect("the file is there") == saved,
        "a picture went over what the application saved"
    );
}

#[test]
fn a_part_only_read_keeps_its_bytes() {
    let block = a_block();
    let before = block.disk_bytes();
    let mut model = pictured_by(Counting, &block.disk);

    model.done("open_part", json!({"path": block.path()}));
    model.done("describe_part", json!({}));
    model.done("create_part", json!({"name": "Other"}));

    assert!(block.disk_bytes() == before, "reading wrote the file");
}
