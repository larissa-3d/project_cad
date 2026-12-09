//! A part written by the `zip` crate the reader is on opens, whole, and goes on
//! opening under every `zip` after it. The fixture
//! `tests/fixtures/a_part_written_by_zip_9.lpart` was written by
//! `PartDocument::put_away` at 0124cc80, at version 1 of the format, while
//! `larissa_part` was on `zip` 9.5.1, and is kept as those bytes: it is never to
//! be written again.
//!
//! Closes #1148 — the whole transcription is in
//! `crates/part/tests/a_part_is_saved_as_lpart.rs`; this is one of the guards
//! the review had written again on a file of version 1.
//! - found in review: a part written by the `zip` crate still opens after a
//!   bump of it, as #880 held it, on a file of version 1 —
//!   `a_part_written_by_zip_9_opens_and_replays_to_the_same_bracket`,
//!   `a_part_written_by_zip_9_hands_back_its_picture_whichever_way_it_is_read`
//!
//! What a lost `geometry.json` would cost cannot be seen from here: a part
//! whose cache does not read is replayed to the same body, by design.

use std::path::{Path, PathBuf};

use glam::DVec3;
use larissa_part::{FileError, Files, PartDocument, Picture};

struct Fixtures;

impl Files for Fixtures {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        std::fs::read(path).map_err(|_| FileError::Absent(path.to_path_buf()))
    }

    fn write(&self, path: &Path, _bytes: &[u8]) -> Result<(), FileError> {
        panic!("a fixture is never written again, and {path:?} was about to be")
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }
}

fn written_by_zip_9() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("a_part_written_by_zip_9.lpart")
}

/// Exact surfaces throughout: a block and a round hole, no faceting.
const TOLERANCE: f64 = 1e-9;

/// `thickness` at 10; a rectangle 40 by 20 on XY raised by `thickness`; a
/// circle of radius 5 at its middle on XY, cut 10 through it.
#[test]
fn a_part_written_by_zip_9_opens_and_replays_to_the_same_bracket() {
    let part = PartDocument::load(&Fixtures, &written_by_zip_9())
        .unwrap_or_else(|err| panic!("a part written by zip 9.5.1 no longer opens: {err:?}"));

    assert_eq!(part.name(), "Bracket");
    assert_eq!(
        part.metadata.id.to_string(),
        "f2472572-0ee5-41c2-81a1-0be099bf2432",
        "part.json came back as another part",
    );
    assert_eq!(
        part.metadata.created_at,
        "2026-11-11T09:00:00Z"
            .parse::<chrono::DateTime<chrono::Utc>>()
            .expect("a date"),
    );
    assert_eq!(
        part.history.operations().len(),
        7,
        "the history came back as {:?}",
        part.history.operations(),
    );
    assert_eq!(part.sketches().len(), 2, "both sketches are in the design");

    let (_, thickness) = part
        .variables()
        .size_of("thickness")
        .expect("design/variables.json holds `thickness`");
    assert!(
        (thickness - 10.0).abs() < TOLERANCE,
        "thickness expected 10, got {thickness}",
    );

    let volume = part.body().volume();
    let block_less_hole = 40.0 * 20.0 * 10.0 - std::f64::consts::PI * 5.0 * 5.0 * 10.0;
    assert!(
        (volume - block_less_hole).abs() < TOLERANCE,
        "the bracket expected {block_less_hole} mm³ once holed, got {volume}",
    );
    let (low, high) = part.body().bounds().expect("the bracket has matter");
    assert!(
        low.abs_diff_eq(DVec3::ZERO, TOLERANCE)
            && high.abs_diff_eq(DVec3::new(40.0, 20.0, 10.0), TOLERANCE),
        "the bracket expected from the origin to (40, 20, 10), got {low:?} to {high:?}",
    );
}

#[test]
fn a_part_written_by_zip_9_hands_back_its_picture_whichever_way_it_is_read() {
    let expected = Picture::new(2, 2, (0u8..16).map(|byte| byte * 16 + 1).collect())
        .expect("sixteen bytes fill two by two");

    let opened = PartDocument::load(&Fixtures, &written_by_zip_9())
        .unwrap_or_else(|err| panic!("a part written by zip 9.5.1 no longer opens: {err:?}"));
    let pulled_out = PartDocument::picture_in(&Fixtures, &written_by_zip_9());

    assert_eq!(opened.picture(), Some(&expected), "opening the part");
    assert_eq!(
        pulled_out.as_ref(),
        Some(&expected),
        "pulling the picture out on its own"
    );
}
