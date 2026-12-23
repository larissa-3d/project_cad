//! What a STEP file kept in a history is held to. The criteria of #1196 are
//! transcribed in `crates/part/tests/an_import_is_made_a_part_of_its_own.rs`.

use std::f64::consts::PI;
use std::path::Path;

use super::*;
use crate::adapters::InMemoryFiles;
use crate::document::PartDocument;
use crate::ports::Files;

/// FreeCAD's box of 40 by 30 by 20 mm, bored through along Z by a hole of
/// radius 6.
const BOX_WITH_A_HOLE: &[u8] =
    include_bytes!("../../../../solid/tests/fixtures/a_box_with_a_hole_exported_by_freecad.step");

const BOX_WITH_A_HOLE_VOLUME: f64 = 40.0 * 30.0 * 20.0 - PI * 6.0 * 6.0 * 20.0;

fn is_the_box_with_a_hole(body: &Body) -> bool {
    (body.volume() - BOX_WITH_A_HOLE_VOLUME).abs() <= 1e-9 * BOX_WITH_A_HOLE_VOLUME
}

#[test]
fn two_clones_of_an_import_read_its_file_once() {
    let import = Import::new("box_with_a_hole.step", BOX_WITH_A_HOLE.to_vec());
    let clone = import.clone();

    let read = clone.body().expect("the clone reads the box");
    let read_again = import.body().expect("the import reads the box");

    assert!(
        is_the_box_with_a_hole(read),
        "the box is read as {} mm³, not {BOX_WITH_A_HOLE_VOLUME} mm³",
        read.volume()
    );
    assert!(
        std::ptr::eq(read, read_again),
        "the import read the file its clone had already read"
    );
}

fn has_read_its_file(part: &PartDocument) -> bool {
    let import = part.history.import().expect("the part stands on an import");
    import.read.get().is_some()
}

#[test]
fn a_part_opened_on_its_cache_has_not_read_the_step_file_again() {
    let files = InMemoryFiles::default();
    let now = "2026-12-23T10:00:00Z".parse().expect("a date");
    let step_file = Path::new("/imports/box_with_a_hole.step");
    files
        .write(step_file, BOX_WITH_A_HOLE)
        .expect("the STEP file is laid down");
    let part = PartDocument::imported(&files, step_file, now)
        .expect("the box opens")
        .made_editable(now)
        .expect("the box is made editable");
    let [saved, put_away] = ["/parts/saved.lpart", "/parts/put_away.lpart"].map(Path::new);
    part.save(&files, saved, now).expect("the part is saved");
    part.put_away(&files, put_away, now)
        .expect("the part is put away");

    let replayed = PartDocument::load(&files, saved).expect("the part saved opens");
    let mut cached = PartDocument::load(&files, put_away).expect("the part put away opens");

    assert!(
        has_read_its_file(&replayed),
        "a part opened with no geometry in its archive has not read its STEP file"
    );
    assert!(
        !has_read_its_file(&cached),
        "a part opened on its cache read its STEP file"
    );
    assert!(
        is_the_box_with_a_hole(cached.body()),
        "opened on its cache, the part holds {} mm³",
        cached.body().volume()
    );

    cached.rewind_to(1);
    assert!(
        has_read_its_file(&cached),
        "a part replayed has not read its STEP file"
    );
    assert!(
        is_the_box_with_a_hole(cached.body()),
        "opened on its cache then replayed, the part holds {} mm³",
        cached.body().volume()
    );
}
