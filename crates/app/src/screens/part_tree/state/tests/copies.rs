//! What the tree lists of the copies a mirror and a rectangular pattern lay.
//!
//! Part of #931, criterion 8: only the circular pattern is listed once with its
//! copies under it; the mirror and the rectangular pattern keep their copies
//! among the strokes, as loose traits, until they follow —
//! `a_mirror_and_a_rectangular_pattern_list_their_copies_among_the_strokes`.

use larissa_part::history::RepeatsAsked;
use larissa_sketch::{ChosenAxis, SketchAxis};

use super::*;

#[test]
fn a_mirror_and_a_rectangular_pattern_list_their_copies_among_the_strokes() {
    let mut document = PartDocument::new("Test", at("2026-01-02T09:00:00Z"));
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(2.0, 1.0)),
        end: PointRef::New(DVec2::new(6.0, 1.0)),
        construction: false,
    });
    document.apply(Operation::Mirror {
        sketch: 0,
        elements: vec![Element::Segment(SegmentId(0))],
        axis: ChosenAxis::Sketch(SketchAxis::V),
    });
    document.apply(Operation::RectangularPattern {
        sketch: 0,
        elements: vec![Element::Segment(SegmentId(0))],
        direction: ChosenAxis::Sketch(SketchAxis::U),
        along: RepeatsAsked {
            step: 10.0.into(),
            count: 3.0.into(),
        },
        across: RepeatsAsked {
            step: 5.0.into(),
            count: 1.0.into(),
        },
    });
    let laid = document.sketches()[0].live_segments().count();
    assert!(laid >= 4, "the original, its mirror and the run of copies");

    let tree = PartTree::of(&document, &french());

    let names: Vec<&str> = tree.sketches[0]
        .strokes
        .iter()
        .map(|stroke| stroke.name.as_str())
        .collect();
    let expected: Vec<String> = (1..=laid).map(|rank| format!("Trait {rank}")).collect();
    assert_eq!(
        names, expected,
        "every copy is a loose trait of the sketch, as it is today"
    );
}
