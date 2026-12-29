//! What a dimension reads, in one place for whoever writes it: the canvas, the
//! description a model is given and the pictures it looks at (#1368).
//!
//! ```text
//! /// Of one that drives, the value given; of one that only reads, what the
//! /// drawing measures now. Nothing where there is no dimension.
//! PartDocument::shown_value(&self, sketch: usize, target: DimensionTarget) -> Option<f64>
//! ```

use chrono::Utc;
use glam::DVec2;
use larissa_part::{Operation, PartDocument, PointRef};
use larissa_sketch::{DimensionTarget, PointId, SegmentId, WorkPlane};

const TOLERANCE: f64 = 1e-6;

#[test]
fn a_driven_dimension_shows_its_measure_and_a_driving_one_its_value() {
    let mut part = PartDocument::new("Bracket", Utc::now());
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    part.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(10.0, 10.0)),
        end: PointRef::New(DVec2::new(110.0, 10.0)),
        construction: false,
    });
    let ends = part.sketches()[0].segments()[0];
    let length = DimensionTarget::Length(SegmentId(0));
    let gap = DimensionTarget::Distance {
        from: ends.start,
        to: ends.end,
    };
    let mut give = |target, value: f64| {
        part.apply(Operation::SetDimension {
            sketch: 0,
            target,
            value: value.into(),
            placement: None,
        });
    };
    give(length, 40.0);
    give(gap, 99.0);
    give(length, 60.0);

    let laid = |target| part.sketches()[0].dimension_of(target).expect("it is laid");
    assert!(!laid(length).driven && laid(gap).driven);
    for target in [length, gap] {
        let shown = part.shown_value(0, target).expect("a value is shown");
        assert!((shown - 60.0).abs() < TOLERANCE, "{target:?}: {shown}");
    }
    let never_laid = DimensionTarget::Distance {
        from: PointId(0),
        to: ends.end,
    };
    assert_eq!(part.shown_value(0, never_laid), None);
    assert_eq!(part.shown_value(7, length), None);
}
