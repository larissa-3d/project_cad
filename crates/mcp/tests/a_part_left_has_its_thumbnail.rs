//! A part a model made shows in the library as one drawn by hand does: its
//! file holds a picture, `Pictures::thumbnail`, of the part as it was left.
//!
//! The picture is taken when the session leaves the part: another is opened or
//! created, or the session ends, which `serve` says by
//! `Session::leave(&mut self)`. A change takes none, so that a server killed
//! leaves the part whole without its picture.
//!
//! - `a_part_left_holds_the_picture_of_what_it_became`,
//!   `a_part_is_pictured_as_the_session_ends`
//! - one picture for a part, however many changes, and not before it is left —
//!   `a_change_takes_no_picture`
//! - the same part opened again is left too, and can still be changed —
//!   `a_part_opened_again_is_pictured_and_goes_on`
//! - without a GPU the part is saved all the same, and drawing is tried once in
//!   a session — `a_part_nobody_could_picture_is_saved_all_the_same`,
//!   `what_cannot_draw_is_asked_once`
//! - what something else wrote in the file meanwhile is not written over by a
//!   picture — `a_picture_never_goes_over_what_something_else_saved`; nor what
//!   the window wrote that is no step, the eye of a section or its own picture:
//!   the file is left byte for byte —
//!   `a_picture_never_goes_over_what_is_no_step_either`
//! - a disk that refuses the picture keeps nobody on the part —
//!   `a_picture_the_disk_refuses_holds_nothing_up`
//! - a part only read is not written to —
//!   `a_part_only_read_keeps_its_bytes`
//! - an import made a part is written once, its geometry and its picture with it
//!   — `an_import_made_editable_is_written_once_with_its_picture`

mod a_model_at_work;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use a_model_at_work::imports::{THE_STEP_FILE, the_block_in_step};
use a_model_at_work::matter::a_block;
use a_model_at_work::sections::{
    BESIDE_THE_STEPS, a_block_with_two_sections, is_written_by_the_window,
};
use a_model_at_work::{Disk, Model, line};
use larissa_mcp::{Asked, Command, NoPicture, Pictures, Taken};
use larissa_part::{Files, PartDocument, Picture};
use serde_json::json;

/// Draws a part as one pixel that says how many steps it is of, and counts how
/// often it was asked to.
#[derive(Clone, Default)]
struct Counting {
    taken: Arc<AtomicUsize>,
    is_blind: bool,
}

impl Counting {
    fn blind() -> Self {
        Self {
            is_blind: true,
            ..Self::default()
        }
    }

    fn taken(&self) -> usize {
        self.taken.load(Ordering::SeqCst)
    }
}

impl Pictures for Counting {
    fn take(&mut self, _: &Asked<'_>) -> Result<Vec<Taken>, NoPicture> {
        Err(NoPicture::NoGpu)
    }

    fn thumbnail(&mut self, part: &PartDocument) -> Option<Picture> {
        self.taken.fetch_add(1, Ordering::SeqCst);
        let steps = u8::try_from(part.history.in_effect().count()).expect("few steps");
        let picture = Picture::new(1, 1, vec![steps, 0, 0, 255]);
        picture.filter(|_| !self.is_blind)
    }
}

fn pictured_by(pictures: &Counting, disk: &Disk) -> Model {
    let session = Model::session_on(disk).with_pictures(pictures.clone());
    Model::served_by(session, disk.clone())
}

/// The steps the picture in that file is of; nothing when it holds none.
fn steps_pictured(disk: &Disk, path: &Path) -> Option<u8> {
    PartDocument::picture_in(disk, path).map(|picture| picture.pixels()[0])
}

/// Bracket, two lines and one taken back.
fn drawn(model: &mut Model) -> PathBuf {
    model.done("create_part", json!({"name": "Bracket"}));
    model.done("start_sketch", json!({"plane": "xy"}));
    model.done("draw_line", line((0.0, 0.0), (30.0, 0.0)));
    model.done("draw_line", line((0.0, 0.0), (0.0, 20.0)));
    model.done("undo", json!({}));
    model.path().to_path_buf()
}

fn drawn_and_left(model: &mut Model) -> PathBuf {
    let path = drawn(model);
    model.done("create_part", json!({"name": "Other"}));
    path
}

#[test]
fn a_part_left_holds_the_picture_of_what_it_became() {
    let disk = Disk::empty();
    let path = drawn_and_left(&mut pictured_by(&Counting::default(), &disk));

    assert_eq!(
        steps_pictured(&disk, &path),
        Some(2),
        "the picture is not of the last state"
    );
    let part = PartDocument::load(&disk, &path).expect("the part opens");
    assert_eq!(part.history.operations().len(), 3);
    assert_eq!(
        part.history.in_effect().count(),
        2,
        "the line undone can be redone"
    );
}

#[test]
fn a_change_takes_no_picture() {
    let (disk, pictures) = (Disk::empty(), Counting::default());
    let mut model = pictured_by(&pictures, &disk);

    let path = drawn(&mut model);

    assert_eq!(pictures.taken(), 0, "a picture is taken at a change");
    assert_eq!(steps_pictured(&disk, &path), None);
    model.refused("open_part", json!({"path": "/parts/Absent.lpart"}));
    model.done("create_part", json!({"name": "Other"}));
    assert_eq!(pictures.taken(), 1);
    assert_eq!(steps_pictured(&disk, &path), Some(2));
}

#[test]
fn a_part_is_pictured_as_the_session_ends() {
    let (disk, pictures) = (Disk::empty(), Counting::default());
    let mut session = Model::session_on(&disk).with_pictures(pictures.clone());
    for (name, arguments) in [
        ("create_part", json!({"name": "Bracket"})),
        ("start_sketch", json!({"plane": "xy"})),
    ] {
        Command::read(name, arguments)
            .and_then(|command| session.carry_out(command))
            .unwrap_or_else(|refusal| panic!("{name}: {refusal}"));
    }
    let path = Path::new("/parts/Bracket.lpart");
    assert_eq!(steps_pictured(&disk, path), None);

    session.leave();

    assert_eq!(steps_pictured(&disk, path), Some(1));
    session.leave();
    assert_eq!(pictures.taken(), 1, "a part left is left once");
}

#[test]
fn a_part_opened_again_is_pictured_and_goes_on() {
    let (disk, pictures) = (Disk::empty(), Counting::default());
    let mut model = pictured_by(&pictures, &disk);
    let path = drawn(&mut model);

    model.done("open_part", json!({"path": path}));

    assert_eq!(steps_pictured(&disk, &path), Some(2));
    assert_eq!(pictures.taken(), 1, "one picture is enough for one leaving");
    model.done("draw_line", line((5.0, 5.0), (30.0, 5.0)));
    assert_eq!(model.in_the_file().history.in_effect().count(), 3);
}

#[test]
fn a_part_nobody_could_picture_is_saved_all_the_same() {
    let [blind, pictured] = [Disk::empty(), Disk::empty()];
    let path = drawn_and_left(&mut pictured_by(&Counting::blind(), &blind));
    drawn_and_left(&mut pictured_by(&Counting::default(), &pictured));

    assert_eq!(steps_pictured(&blind, &path), None);
    let [without, with] =
        [&blind, &pictured].map(|disk| PartDocument::load(disk, &path).expect("the part opens"));
    assert_eq!(without.history.operations(), with.history.operations());
    assert_eq!(
        without.history.in_effect().count(),
        with.history.in_effect().count()
    );
}

#[test]
fn what_cannot_draw_is_asked_once() {
    let blind = Counting::blind();
    let mut model = pictured_by(&blind, &Disk::empty());

    for name in ["One", "Two", "Three"] {
        model.done("create_part", json!({"name": name}));
        model.done("start_sketch", json!({"plane": "xy"}));
    }
    model.done("create_part", json!({"name": "Four"}));

    assert_eq!(blind.taken(), 1, "a drawing that failed is tried again");
}

#[test]
fn a_picture_never_goes_over_what_something_else_saved() {
    let disk = Disk::empty();
    let mut model = pictured_by(&Counting::default(), &disk);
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
fn a_picture_never_goes_over_what_is_no_step_either() {
    let mut written_over = Vec::new();
    for (what, does) in BESIDE_THE_STEPS {
        for is_the_same_part in [false, true] {
            let made = a_block_with_two_sections();
            let path = json!({"path": made.path()});
            let mut model = pictured_by(&Counting::default(), &made.disk);
            model.done("open_part", path.clone());
            model.done("start_sketch", json!({"plane": "xz"}));
            is_written_by_the_window(&made, does);
            let saved = made.disk_bytes();

            match is_the_same_part {
                true => model.done("open_part", path),
                false => model.done("create_part", json!({"name": "Other"})),
            };

            if made.disk_bytes() != saved {
                written_over.push(format!("{what}, opened again: {is_the_same_part}"));
            }
        }
    }
    assert!(
        written_over.is_empty(),
        "a picture went over\n  {}",
        written_over.join("\n  ")
    );
}

#[test]
fn a_picture_the_disk_refuses_holds_nothing_up() {
    let block = a_block();
    let mut model = pictured_by(&Counting::default(), &block.disk);
    let path = drawn(&mut model);
    let before = block.disk.read(&path).expect("the file is there");

    block.disk.refuse_writes(true);
    model.done("open_part", json!({"path": block.path()}));

    assert!(block.disk.read(&path).expect("the file is there") == before);
}

#[test]
fn a_part_only_read_keeps_its_bytes() {
    let block = a_block();
    let before = block.disk_bytes();
    let mut model = pictured_by(&Counting::default(), &block.disk);

    model.done("open_part", json!({"path": block.path()}));
    model.done("describe_part", json!({}));
    model.done("create_part", json!({"name": "Other"}));

    assert!(block.disk_bytes() == before, "reading wrote the file");
}

#[test]
fn an_import_made_editable_is_written_once_with_its_picture() {
    let disk = Disk::empty();
    disk.write(THE_STEP_FILE.as_ref(), the_block_in_step().as_bytes())
        .expect("the file is laid");
    let mut model = pictured_by(&Counting::default(), &disk);
    model.done("open_part", json!({"path": THE_STEP_FILE}));
    let before = disk.writes();

    model.done("make_import_editable", json!({}));

    assert_eq!(disk.writes() - before, 1, "the part is written twice");
    assert_eq!(steps_pictured(&disk, model.path()), Some(1));
    let holds_its_geometry = model
        .disk_bytes()
        .windows(b"geometry.json".len())
        .any(|bytes| bytes == b"geometry.json");
    assert!(holds_its_geometry, "the part is computed at each opening");
}
