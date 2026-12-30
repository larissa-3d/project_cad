//! Drawings with a distance from a point to a side, laid as the application
//! lays them, and what a value retyped changes in them.

use glam::DVec2;
use larissa_part::history::{Operation, PointRef};
use larissa_part::{DimensionOutcome, Outcome, PartDocument};
use larissa_sketch::{
    Constraint, DimensionTarget, Element, LengthOutcome, PointId, SegmentId, Sketch, Support,
    WorkPlane,
};

pub const LANDED: Option<Outcome> = Some(Outcome::Dimension(DimensionOutcome::Geometry(
    LengthOutcome::Exact,
)));

pub fn blank() -> PartDocument {
    let date = "2026-01-02T09:00:00Z".parse().expect("a date");
    let mut document = PartDocument::new("Plate", date);
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document
}

pub fn sketch(document: &PartDocument) -> &Sketch {
    &document.sketches()[0]
}

pub fn a_fixed_point(document: &mut PartDocument, position: DVec2) -> PointId {
    let point = PointId(sketch(document).points().len());
    document.apply(Operation::AddPoint {
        sketch: 0,
        position,
        on: Vec::new(),
    });
    rule(
        document,
        Constraint::Fixed {
            element: Element::Point(point),
        },
    );
    point
}

pub fn rule(document: &mut PartDocument, constraint: Constraint) {
    let refused = document.apply(Operation::Constrain {
        sketch: 0,
        constraint,
    });
    assert_eq!(refused, None, "{constraint:?} holds as it is drawn");
}

pub fn a_trait(document: &mut PartDocument, start: PointRef, end: PointRef) -> SegmentId {
    let segment = SegmentId(sketch(document).segments().len());
    document.apply(Operation::AddSegment {
        sketch: 0,
        start,
        end,
        construction: false,
    });
    segment
}

/// The traits through `places` one after the other, closed onto the first where
/// they are to be, each square to the next at the corners `square` names: the
/// one a trait ends at.
pub fn an_outline(
    document: &mut PartDocument,
    places: &[PointRef],
    closed: bool,
    square: &[usize],
) -> Vec<SegmentId> {
    let mut sides = Vec::new();
    let mut corners: Vec<PointRef> = places.to_vec();
    let count = if closed {
        places.len()
    } else {
        places.len() - 1
    };
    for side in 0..count {
        let next = (side + 1) % places.len();
        let drawn = a_trait(document, corners[side].clone(), corners[next].clone());
        let line = sketch(document).segments()[drawn.0];
        corners[side] = PointRef::Existing(line.start);
        corners[next] = PointRef::Existing(line.end);
        sides.push(drawn);
    }
    for corner in square {
        rule(
            document,
            Constraint::Perpendicular {
                first: sides[(corner + count - 1) % count],
                second: sides[*corner],
            },
        );
    }
    sides
}

pub fn a_circle(document: &mut PartDocument, center: DVec2, radius: f64) -> PointId {
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::New(center),
        radius,
        rim: Vec::new(),
        construction: false,
    });
    sketch(document).circles().last().expect("a circle").center
}

pub fn held_on(at: DVec2, side: SegmentId) -> PointRef {
    PointRef::Held {
        at,
        on: vec![Support::Segment(side)],
    }
}

pub fn to_the(segment: SegmentId, point: PointId) -> DimensionTarget {
    DimensionTarget::PointToSegment { point, segment }
}

pub fn typed(document: &mut PartDocument, target: DimensionTarget, value: f64) -> Option<Outcome> {
    document.apply(Operation::SetDimension {
        sketch: 0,
        target,
        value: value.into(),
        placement: None,
    })
}

/// How far the point that moved most stands from where it stood.
pub fn moved(before: &Sketch, after: &Sketch) -> f64 {
    (before.points().iter().zip(after.points()))
        .map(|(was, is)| was.distance(*is))
        .fold(0.0, f64::max)
}
