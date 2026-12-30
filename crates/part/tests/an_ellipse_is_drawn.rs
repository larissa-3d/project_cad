//! An ellipse, laid with its two axes, kept through everything a history does.
//!
//! Closes #412.
//! - an ellipse is one step in the history, undone in one go —
//!   `one_step_lays_the_ellipse_its_two_axes_and_its_five_points`,
//!   `one_undo_takes_back_the_whole_ellipse`
//! - saved and read back — `the_history_reads_back_the_ellipse_it_wrote`,
//!   `a_drawing_read_back_holds_its_ellipse`

use chrono::{DateTime, Utc};
use glam::DVec2;
use larissa_part::{Operation, PartDocument, PointRef};
use larissa_sketch::{EllipseId, WorkPlane};

fn at(text: &str) -> DateTime<Utc> {
    text.parse().expect("a date")
}

fn an_ellipse() -> Operation {
    Operation::AddEllipse {
        sketch: 0,
        center: PointRef::New(DVec2::new(50.0, 20.0)),
        first: [
            PointRef::New(DVec2::new(20.0, 20.0)),
            PointRef::New(DVec2::new(80.0, 20.0)),
        ],
        second: [
            PointRef::New(DVec2::new(50.0, 10.0)),
            PointRef::New(DVec2::new(50.0, 30.0)),
        ],
        construction: false,
        drawn: None,
    }
}

/// A sketch holding one ellipse, 60 wide and 20 high, about (50, 20).
fn a_document_with_an_ellipse() -> PartDocument {
    let mut document = PartDocument::new("Test", at("2026-09-22T09:00:00Z"));
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(an_ellipse());
    document
}

#[test]
fn one_step_lays_the_ellipse_its_two_axes_and_its_five_points() {
    let document = a_document_with_an_ellipse();
    let drawing = &document.sketches()[0];

    assert_eq!(drawing.live_ellipses().count(), 1);
    let construction: Vec<bool> = drawing
        .live_segments()
        .map(|(_, segment)| segment.construction)
        .collect();
    assert_eq!(construction, [true, true], "the two axes, as construction");
    assert_eq!(drawing.live_points().count(), 6, "the origin and five more");
}

#[test]
fn one_undo_takes_back_the_whole_ellipse() {
    let mut document = a_document_with_an_ellipse();

    document.undo();

    let drawing = &document.sketches()[0];
    assert_eq!(drawing.live_ellipses().count(), 0);
    assert_eq!(drawing.live_segments().count(), 0);
    assert_eq!(drawing.live_points().count(), 1, "the origin alone");
}

#[test]
fn the_history_reads_back_the_ellipse_it_wrote() {
    let written = serde_json::to_string(&an_ellipse()).expect("written");

    let read: Operation = serde_json::from_str(&written).expect("read back");

    assert_eq!(
        serde_json::to_string(&read).expect("written again"),
        written
    );
}

#[test]
fn a_drawing_read_back_holds_its_ellipse() {
    let document = a_document_with_an_ellipse();
    let drawing = &document.sketches()[0];

    let written = serde_json::to_string(drawing).expect("written");
    let read: larissa_sketch::Sketch = serde_json::from_str(&written).expect("read back");

    assert_eq!(read.live_ellipses().count(), 1);
    assert_eq!(
        read.ellipse_draft(EllipseId(0)),
        drawing.ellipse_draft(EllipseId(0))
    );
}
