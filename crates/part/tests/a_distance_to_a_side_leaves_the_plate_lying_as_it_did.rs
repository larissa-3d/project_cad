//! The distance from a hole to a side of its plate, retyped: the plate does
//! not turn, the hole stays inside, and no value typed before moves.
//!
//! Found by the review of the first cure of #1434, which had a distance from a
//! point to a trait take the trait by one of its ends. The plate drawn from
//! the origin turned by 15 to 23 degrees —
//! `a_plate_drawn_from_the_origin_does_not_turn_when_its_hole_is_placed` — so
//! did one hung on a fixed point —
//! `a_plate_hung_on_a_fixed_point_does_not_turn_and_the_point_stays` — and a
//! side sent further than the opposite one stood folded the plate over its
//! hole — `a_plate_does_not_fold_over_its_hole`.
//!
//! A value that says nothing about direction turns nothing
//! (`docs/agents/sketch/what_gives_way_first.md`). Before #1434 the plate did
//! turn, by 1.3 degrees at most from the origin and 1.5 where two opposite
//! distances are typed: that is what is allowed here, not what is wished for.

use glam::DVec2;
use larissa_part::history::{Operation, PointRef};
use larissa_part::{DimensionOutcome, Outcome, PartDocument, shapes};
use larissa_sketch::{
    Constraint, DimensionTarget, Element, LengthOutcome, PointId, SegmentId, Sketch, SketchAxis,
    WorkPlane,
};

const TOLERANCE: f64 = 1e-6;
/// The most a plate turned before #1434, in degrees, and a little over.
const HARDLY: f64 = 1.6;
const BOTTOM: SegmentId = SegmentId(0);
const RIGHT: SegmentId = SegmentId(1);
const TOP: SegmentId = SegmentId(2);
const LEFT: SegmentId = SegmentId(3);
const SIDES: [SegmentId; 4] = [BOTTOM, RIGHT, TOP, LEFT];

fn blank() -> PartDocument {
    let date = "2026-01-02T09:00:00Z".parse().expect("a date");
    let mut document = PartDocument::new("Plate", date);
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document
}

/// A rectangle from `corner` to `opposite`, with its right angles where it is
/// `square`, and a hole centred at `hole`: its centre.
fn a_plate_and_its_hole(
    document: &mut PartDocument,
    corner: PointRef,
    opposite: DVec2,
    square: bool,
    hole: DVec2,
) -> PointId {
    let opposite = PointRef::New(opposite);
    let laid = shapes::rectangle(&document.sketches()[0], 0, corner, opposite, false);
    for operation in laid.into_iter().take(if square { usize::MAX } else { 1 }) {
        document.apply(operation);
    }
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::New(hole),
        radius: 2.0,
        rim: Vec::new(),
        construction: false,
    });
    document.sketches()[0].circles()[0].center
}

fn typed(
    document: &mut PartDocument,
    hole: PointId,
    side: SegmentId,
    value: f64,
) -> Option<Outcome> {
    document.apply(Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::PointToSegment {
            point: hole,
            segment: side,
        },
        value: value.into(),
        placement: None,
    })
}

const LANDED: Option<Outcome> = Some(Outcome::Dimension(DimensionOutcome::Geometry(
    LengthOutcome::Exact,
)));

/// How far the hole stands from the line of a side, on which side of it.
fn across(sketch: &Sketch, hole: PointId, side: SegmentId) -> f64 {
    let (start, end) = sketch.endpoints(side);
    (end - start)
        .normalize()
        .perp_dot(sketch.point(hole) - start)
}

/// How far a side has turned, in degrees.
fn turned(before: &Sketch, after: &Sketch, side: SegmentId) -> f64 {
    let way = |sketch: &Sketch| {
        let (start, end) = sketch.endpoints(side);
        end - start
    };
    way(before).angle_to(way(after)).to_degrees().abs()
}

/// What a value retyped may not do to a plate: the hole out of it, a value
/// typed before moved.
fn wrong_with(
    before: &Sketch,
    after: &Sketch,
    hole: PointId,
    values: &[(SegmentId, f64)],
) -> Vec<String> {
    let mut wrong = Vec::new();
    for side in SIDES {
        let (was, is) = (across(before, hole, side), across(after, hole, side));
        if was * is <= 0.0 {
            wrong.push(format!(
                "the hole crossed {side:?}, from {was:.3} to {is:.3}"
            ));
        }
    }
    for (side, value) in values {
        let read = across(after, hole, *side).abs();
        if (read - value).abs() > TOLERANCE {
            wrong.push(format!("{side:?} is {read} from the hole for {value}"));
        }
    }
    wrong
}

/// A plate 60 by 40 hung by its corner on `corner`, its hole a little left of
/// its middle, laid out towards `quarter`: every distance to a side retyped.
fn what_turns_a_hung_plate(start: &PartDocument, corner: PointId, quarter: DVec2) -> Vec<String> {
    let mut complaints = Vec::new();
    let from = start.sketches()[0].point(corner);
    let mut document = start.clone();
    let hole = a_plate_and_its_hole(
        &mut document,
        PointRef::Existing(corner),
        from + DVec2::new(60.0, 40.0) * quarter,
        true,
        from + DVec2::new(25.0, 20.0) * quarter,
    );
    for side in SIDES {
        let mut set = document.clone();
        let drawn = across(&set.sketches()[0], hole, side).abs();
        assert!(
            typed(&mut set, hole, side, drawn).is_some(),
            "the first value says how big the drawing is"
        );
        for value in [5.0, 10.0, 30.0] {
            let what = format!("towards {quarter}, {side:?} at {value}");
            let mut changed = set.clone();
            let answer = typed(&mut changed, hole, side, value);
            if answer != LANDED {
                complaints.push(format!("{what}: {answer:?}"));
                continue;
            }
            let (before, after) = (&set.sketches()[0], &changed.sketches()[0]);
            let mut wrong = wrong_with(before, after, hole, &[(side, value)]);
            let by = turned(before, after, BOTTOM);
            if by > HARDLY {
                wrong.push(format!("the plate turned by {by:.2} degrees"));
            }
            let moved = after.point(corner).distance(from);
            if moved > TOLERANCE {
                wrong.push(format!("its corner moved by {moved}"));
            }
            complaints.extend(wrong.iter().map(|wrong| format!("{what}: {wrong}")));
        }
    }
    complaints
}

#[test]
fn a_plate_drawn_from_the_origin_does_not_turn_when_its_hole_is_placed() {
    let mut complaints = Vec::new();
    for quarter in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        complaints.extend(what_turns_a_hung_plate(
            &blank(),
            Sketch::ORIGIN,
            DVec2::from(quarter),
        ));
    }
    assert!(complaints.is_empty(), "{}", complaints.join("\n"));
}

#[test]
fn a_plate_hung_on_a_fixed_point_does_not_turn_and_the_point_stays() {
    let mut document = blank();
    document.apply(Operation::AddPoint {
        sketch: 0,
        position: DVec2::new(10.0, 7.0),
        on: Vec::new(),
    });
    let corner = PointId(1);
    document.apply(Operation::Constrain {
        sketch: 0,
        constraint: Constraint::Fixed {
            element: Element::Point(corner),
        },
    });
    let complaints = what_turns_a_hung_plate(&document, corner, DVec2::ONE);
    assert!(complaints.is_empty(), "{}", complaints.join("\n"));
}

/// What else the plate of `a_plate_does_not_fold_over_its_hole` is given.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Given {
    Square,
    NotSquare,
    Left,
    LeftAndRight,
    Level,
}

#[test]
fn a_plate_does_not_fold_over_its_hole() {
    let mut complaints = Vec::new();
    for given in [
        Given::Square,
        Given::NotSquare,
        Given::Left,
        Given::LeftAndRight,
        Given::Level,
    ] {
        let mut document = blank();
        let hole = a_plate_and_its_hole(
            &mut document,
            PointRef::New(DVec2::new(-30.0, -15.0)),
            DVec2::new(30.0, 25.0),
            given != Given::NotSquare,
            DVec2::new(3.0, 5.0),
        );
        let mut values = vec![(TOP, 20.0), (BOTTOM, 20.0)];
        match given {
            Given::Left => values.push((LEFT, 33.0)),
            Given::LeftAndRight => values.extend([(LEFT, 33.0), (RIGHT, 27.0)]),
            Given::Square | Given::NotSquare | Given::Level => {}
        }
        for (side, value) in &values {
            assert!(typed(&mut document, hole, *side, *value).is_some());
        }
        if given == Given::Level {
            let refused = document.apply(Operation::Constrain {
                sketch: 0,
                constraint: Constraint::AxisParallel {
                    segment: BOTTOM,
                    axis: SketchAxis::U,
                },
            });
            assert_eq!(refused, None, "the bottom is held level");
        }
        for side in [BOTTOM, TOP] {
            for value in [5.0, 38.0, 45.0, 60.0, 100.0] {
                let what = format!("{given:?}, {side:?} at {value}");
                let mut changed = document.clone();
                let answer = typed(&mut changed, hole, side, value);
                if answer != LANDED {
                    complaints.push(format!("{what}: {answer:?}"));
                    continue;
                }
                let mut now = values.clone();
                now.iter_mut()
                    .filter(|(typed, _)| *typed == side)
                    .for_each(|(_, typed)| *typed = value);
                let (before, after) = (&document.sketches()[0], &changed.sketches()[0]);
                let mut wrong = wrong_with(before, after, hole, &now);
                let by = turned(before, after, BOTTOM);
                if given != Given::NotSquare && by > HARDLY {
                    wrong.push(format!("the plate turned by {by:.2} degrees"));
                }
                complaints.extend(wrong.iter().map(|wrong| format!("{what}: {wrong}")));
            }
        }
    }
    assert!(complaints.is_empty(), "{}", complaints.join("\n"));
}
