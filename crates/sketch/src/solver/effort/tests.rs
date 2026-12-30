//! What a frame of a drag costs, counted rather than timed: the sweeps over
//! the whole drawing, and Newton's steps, each the cube of its equations.
//!
//! Closes #1407.
//! - The drag itself is not slower to the hand —
//!   `a_frame_of_a_drag_settles_in_no_more_sweeps`; what a dragged outline is
//!   once dropped, and once raised, is held in
//!   `crates/part/tests/an_outline_held_tangent_is_tangent_once_dragged.rs`

use glam::DVec2;

use crate::SketchAxis;
use crate::constraints::{Constraint, DimensionTarget};
use crate::laid_from::LaidFrom;
use crate::plane::WorkPlane;
use crate::sketch::{PointId, SegmentId, Sketch};

use super::{Effort, SO_FAR};

/// Lines joined in turn by arcs, each arc held tangent to the two it joins;
/// the lines along the axes, one after the other, and the first dimensioned.
fn an_outline(lines: &[[[f64; 2]; 2]], centres: &[[f64; 2]], axes: &[SketchAxis]) -> Sketch {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let ends: Vec<[PointId; 2]> = (lines.iter())
        .map(|ends| ends.map(|end| sketch.add_point(DVec2::from(end))))
        .collect();
    let sides: Vec<SegmentId> = (ends.iter())
        .map(|[start, end]| sketch.add_segment(*start, *end))
        .collect();
    for (segment, axis) in sides.iter().zip(axes) {
        sketch.add_constraint(Constraint::AxisParallel {
            segment: *segment,
            axis: *axis,
        });
    }
    for (rank, centre) in centres.iter().enumerate() {
        let next = (rank + 1) % lines.len();
        let centre = sketch.add_point(DVec2::from(*centre));
        let arc = sketch.add_arc(centre, ends[rank][1], ends[next][0]);
        for segment in [sides[rank], sides[next]] {
            sketch.add_constraint(Constraint::ArcTangent {
                arc,
                segment,
                at: None,
                from: LaidFrom::Curve,
            });
        }
    }
    let long = sketch.segment_length(sides[0]);
    sketch.set_dimension(DimensionTarget::Length(sides[0]), long, false);
    sketch
}

fn a_slot() -> Sketch {
    an_outline(
        &[[[14.0, 6.0], [26.0, 6.0]], [[26.0, 14.0], [14.0, 14.0]]],
        &[[26.0, 10.0], [14.0, 10.0]],
        &[SketchAxis::U],
    )
}

fn a_rounded_rectangle() -> Sketch {
    an_outline(
        &[
            [[7.0, 2.0], [29.0, 2.0]],
            [[33.0, 6.0], [33.0, 18.0]],
            [[29.0, 22.0], [7.0, 22.0]],
            [[3.0, 18.0], [3.0, 6.0]],
        ],
        &[[29.0, 6.0], [29.0, 18.0], [7.0, 18.0], [7.0, 6.0]],
        &[SketchAxis::U, SketchAxis::V, SketchAxis::U, SketchAxis::V],
    )
}

/// The work of every frame of the drags of each end of the first two lines,
/// four ways round, five frames each, from the drawing as it was pressed.
fn dragged(pressed: &Sketch) -> Effort {
    let before = SO_FAR.get();
    for line in &pressed.segments()[..2] {
        for point in [line.start, line.end] {
            let pull = pressed.pull(point, 1.0);
            for way in [0.1, 1.7, 3.2, 4.8] {
                for frame in 1..=5 {
                    let by = DVec2::from_angle(way) * 0.4 * f64::from(frame);
                    let landing = pressed.point(point) + by;
                    pressed.clone().settle_pulled(&pull, landing, 1.0);
                }
            }
        }
    }
    let [sweeps, steps] = SO_FAR.get();
    [sweeps - before[0], steps - before[1]]
}

/// What the eighty frames of each cost before #1407, and a twentieth more for
/// a machine that rounds a sine otherwise.
#[test]
fn a_frame_of_a_drag_settles_in_no_more_sweeps() {
    for (what, pressed, before) in [
        ("a slot", a_slot(), [651_538, 1_480]),
        (
            "a rounded rectangle",
            a_rounded_rectangle(),
            [693_139, 1_402],
        ),
    ] {
        let [sweeps, steps] = dragged(&pressed);
        assert!(
            sweeps * 20 <= before[0] * 21 && steps * 20 <= before[1] * 21,
            "{what}: {sweeps} sweeps and {steps} steps, where {before:?} were enough"
        );
    }
}
