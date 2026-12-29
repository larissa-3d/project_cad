//! What mcp · on_disk.rs is held to.
//!
//! A part whose design would not read back is never written, however it came to
//! be so: the file keeps what it held, and the part in memory too —
//! `a_design_that_would_not_read_back_is_not_written`.

use glam::DVec2;
use larissa_part::{InMemoryFiles, Operation, PointRef};
use larissa_sketch::WorkPlane;

use super::*;

#[test]
fn a_design_that_would_not_read_back_is_not_written() {
    let now = DateTime::from_timestamp(1_700_000_000, 0).expect("a date");
    let files = InMemoryFiles::default();
    let mut open =
        OnDisk::create(&files, Path::new("/parts"), "Bracket", now).expect("the part is made");
    let path = open.path().to_path_buf();
    let before = files.read(&path).expect("the file");
    let mut broken = open.document().clone();
    broken.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    broken.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::New(DVec2::new(5.0, 5.0)),
        radius: f64::INFINITY,
        rim: Vec::new(),
        construction: false,
    });

    let saved = open.save(&files, broken, now);

    assert!(saved.is_err(), "a design with an infinite radius was saved");
    assert_eq!(files.read(&path).expect("the file"), before);
    assert!(open.document().history.operations().is_empty());
    PartDocument::load(&files, &path).expect("the file still opens");
}
