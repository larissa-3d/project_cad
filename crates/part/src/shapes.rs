//! What each shape of the drawing tools is laid as: the operations that make
//! it, once the geometry is settled and each place has said what it refers to.
//!
//! The same for a tool pointed by hand and for a command a model gives, so that
//! a shape drawn either way leaves the same step: the same right angles on a
//! rectangle, the same rim points and tangencies on a circle, the same operands
//! on an ellipse.

use glam::DVec2;
use larissa_sketch::{
    ArcDraft, CircleId, CircleMode, Constraint, EllipseDraft, EllipseMode, Found, LaidFrom,
    SegmentId, Sketch, rectangle_corners, rim_of, rise_of,
};

use crate::history::{Operation, PointRef};

/// A rectangle by two opposite corners, and the three right angles that make
/// it one, in the order its sides are laid.
pub fn rectangle(
    sketch: &Sketch,
    index: usize,
    corner: PointRef,
    opposite: PointRef,
    construction: bool,
) -> Vec<Operation> {
    let first = sketch.segments().len();
    let sides: [SegmentId; 4] = std::array::from_fn(|offset| SegmentId(first + offset));
    let drawn = Operation::AddRectangle {
        sketch: index,
        corner,
        opposite,
        construction,
    };
    let rules = rectangle_corners(sides)
        .into_iter()
        .map(|constraint| Operation::Constrain {
            sketch: index,
            constraint,
        });
    std::iter::once(drawn).chain(rules).collect()
}

/// What a circle was drawn from, once it is settled as a centre and a radius:
/// the mode, the places it was given, and where it was pointed last, which
/// together say what stays on its rim.
pub struct Drawn<'a> {
    pub mode: CircleMode,
    pub found: Found,
    pub places: &'a [DVec2],
    pub cursor: DVec2,
}

/// A circle, the points clicked on its rim kept as such, and one tangency for
/// each trait it was drawn against, in the order they were touched. `refer`
/// says what a place refers to: a point already there is joined.
pub fn circle(
    sketch: &Sketch,
    index: usize,
    drawn: Drawn<'_>,
    touched: &[SegmentId],
    construction: bool,
    mut refer: impl FnMut(DVec2) -> PointRef,
) -> Vec<Operation> {
    let circle_id = CircleId(sketch.circles().len());
    let center = refer(drawn.found.centre);
    let rim = rim_of(drawn.mode, drawn.places, drawn.cursor, drawn.found)
        .into_iter()
        .map(&mut refer)
        .collect();
    let circle = Operation::AddCircle {
        sketch: index,
        center,
        radius: drawn.found.radius,
        rim,
        construction,
    };
    let tangencies = touched.iter().map(|segment| Operation::Constrain {
        sketch: index,
        constraint: Constraint::Tangent {
            circle: circle_id,
            segment: *segment,
            at: None,
            from: LaidFrom::Nowhere,
        },
    });
    std::iter::once(circle).chain(tangencies).collect()
}

/// An arc, each of its three points reusing a point already there.
pub fn arc(
    index: usize,
    drawn: ArcDraft,
    construction: bool,
    mut refer: impl FnMut(DVec2) -> PointRef,
) -> Operation {
    Operation::AddArc {
        sketch: index,
        center: refer(drawn.centre),
        start: refer(drawn.start),
        end: refer(drawn.end),
        construction,
    }
}

/// An ellipse as the operands the operation takes: its centre and the ends of
/// both axes, and for one placed from the two ends of its first axis, the half
/// on the side of `cursor` that is drawn.
///
/// Only the places actually pointed at reuse what is under them. The others
/// are worked out rather than aimed at, and a point that happens to lie near
/// one of them would tie the ellipse to whatever holds it.
pub fn ellipse(
    index: usize,
    mode: EllipseMode,
    drawn: EllipseDraft,
    cursor: DVec2,
    construction: bool,
    mut refer: impl FnMut(DVec2) -> PointRef,
) -> Operation {
    let across = drawn.second_axis();
    let (center, first) = match mode {
        EllipseMode::ByCentre => (
            refer(drawn.centre),
            [
                PointRef::New(drawn.centre - drawn.first),
                refer(drawn.centre + drawn.first),
            ],
        ),
        EllipseMode::ByEnds => (
            PointRef::New(drawn.centre),
            [
                refer(drawn.centre - drawn.first),
                refer(drawn.centre + drawn.first),
            ],
        ),
    };
    // Placed from its two ends, the second axis is laid out from the centre to
    // the rise rather than across the curve: the other half of it would stand
    // where nothing is drawn, and the figure it carries is the rise itself.
    let second = match mode {
        EllipseMode::ByCentre => [drawn.centre - across, drawn.centre + across].map(PointRef::New),
        EllipseMode::ByEnds => [
            center.clone(),
            PointRef::New(drawn.centre + rise_of(drawn, cursor).reach(drawn)),
        ],
    };
    // The stretch runs between the very points the first axis stands on, named
    // by the same references, so that laying it does not put a second point on
    // top of each end.
    let stretch = match mode {
        EllipseMode::ByCentre => None,
        EllipseMode::ByEnds => Some(
            rise_of(drawn, cursor)
                .between()
                .map(|rank| first[rank].clone()),
        ),
    };
    Operation::AddEllipse {
        sketch: index,
        center,
        first,
        second,
        construction,
        drawn: stretch,
    }
}
