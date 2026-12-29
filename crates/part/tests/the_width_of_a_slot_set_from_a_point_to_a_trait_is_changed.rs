//! The width of a slot, set from an end of one side to the other side, can be
//! changed as the same width set between two points can.
//!
//! Closes #1434.
//! - with one tangency and with both, from either end, the widths 8.1, 7.9, 7,
//!   9, 5 and 12 are taken, typed and by variable, and the 12 long line and
//!   the tangencies hold —
//!   `the_width_of_two_lines_joined_by_a_half_circle_is_changed_from_either_end`
//! - the same on a whole slot, turned and moved away from the origin —
//!   `the_width_of_a_whole_slot_is_changed_wherever_it_stands`
//! - a value that contradicts another rule is still refused, and nothing
//!   moves —
//!   `a_width_another_value_rules_out_is_refused_and_nothing_moves`,
//!   `a_width_another_value_already_holds_is_only_read`
//!
//! What a value moves, and what it leaves, is held beside the settling:
//! `crates/sketch/src/sketch/settling/nearest/tests.rs`.

use glam::DVec2;
use larissa_part::history::{Operation, PointRef};
use larissa_part::{
    Broken, DimensionOutcome, Formula, Outcome, PartDocument, Refused, VariableChange, VariableId,
};
use larissa_sketch::{
    ArcId, Constraint, DimensionTarget, LaidFrom, LengthOutcome, PointId, SegmentId, WorkPlane,
};

const TOLERANCE: f64 = 1e-6;
const WIDTHS: [f64; 6] = [8.1, 7.9, 7.0, 9.0, 5.0, 12.0];
const NEAR: SegmentId = SegmentId(0);
const FAR: SegmentId = SegmentId(1);
const LANDED: Option<Outcome> = Some(Outcome::Dimension(DimensionOutcome::Geometry(
    LengthOutcome::Exact,
)));

/// Which arc is held tangent to which line.
type Tangencies = &'static [(usize, SegmentId)];
const ONE: Tangencies = &[(0, FAR)];
const BOTH: Tangencies = &[(0, NEAR), (0, FAR)];
const WHOLE: Tangencies = &[(0, NEAR), (0, FAR), (1, FAR), (1, NEAR)];

/// Two lines 8 apart, the first held 12 long, joined by a half circle at one
/// end — at both where the second arc is held — and the variable `width` at 8.
/// Drawn about `at`, turned by `turned`.
fn drawn(held: Tangencies, turned: f64, at: DVec2) -> PartDocument {
    let date = "2026-01-02T09:00:00Z".parse().expect("a date");
    let mut document = PartDocument::new("Slot", date);
    document
        .change_variable(VariableChange::Added {
            name: "width".to_string(),
            formula: Formula::Number(8.0),
        })
        .expect("a width");
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    let place =
        |x: f64, y: f64| PointRef::New(at + DVec2::from_angle(turned).rotate(DVec2::new(x, y)));
    for (start, end) in [
        (place(-6.0, -4.0), place(6.0, -4.0)),
        (place(6.0, 4.0), place(-6.0, 4.0)),
    ] {
        document.apply(Operation::AddSegment {
            sketch: 0,
            start,
            end,
            construction: false,
        });
    }
    let [near, far] = lines(&document);
    let ends = [
        (place(6.0, 0.0), near[1], far[0]),
        (place(-6.0, 0.0), far[1], near[0]),
    ];
    let arcs = held.iter().map(|(arc, _)| arc + 1).max().expect("an arc");
    for (center, start, end) in ends.into_iter().take(arcs) {
        document.apply(Operation::AddArc {
            sketch: 0,
            center,
            start: PointRef::Existing(start),
            end: PointRef::Existing(end),
            construction: false,
        });
    }
    for (arc, segment) in held {
        let refused = document.apply(Operation::Constrain {
            sketch: 0,
            constraint: Constraint::ArcTangent {
                arc: ArcId(*arc),
                segment: *segment,
                at: None,
                from: LaidFrom::Curve,
            },
        });
        assert_eq!(refused, None, "arc {arc} is held tangent to {segment:?}");
    }
    typed(&mut document, DimensionTarget::Length(NEAR), 12.0);
    document
}

/// The two ends of each line.
fn lines(document: &PartDocument) -> [[PointId; 2]; 2] {
    [NEAR, FAR].map(|line| {
        let line = document.sketches()[0].segments()[line.0];
        [line.start, line.end]
    })
}

fn typed(document: &mut PartDocument, target: DimensionTarget, value: f64) -> Option<Outcome> {
    set(document, target, value.into())
}

fn set(document: &mut PartDocument, target: DimensionTarget, value: Formula) -> Option<Outcome> {
    document.apply(Operation::SetDimension {
        sketch: 0,
        target,
        value,
        placement: None,
    })
}

fn width_changed(document: &mut PartDocument, value: f64) -> Result<(), Refused> {
    document.change_variable(VariableChange::Edited {
        variable: VariableId(0),
        name: "width".to_string(),
        formula: Formula::Number(value),
    })
}

/// The width set from the variable, on a copy of the drawing.
fn with_its_width(document: &PartDocument, target: DimensionTarget) -> PartDocument {
    let mut document = document.clone();
    let width = document.variables().read("width").expect("the width reads");
    let landed = set(&mut document, target, width);
    assert_eq!(landed, LANDED, "{target:?} set from the variable");
    document
}

/// What is not as it was asked: the width, the first line's length, the
/// tangencies.
fn off(
    document: &PartDocument,
    held: Tangencies,
    target: DimensionTarget,
    value: f64,
) -> Vec<String> {
    let sketch = &document.sketches()[0];
    let measured = |target| document.measured(0, target).expect("it is measured");
    let mut read = vec![
        ("the width", measured(target), value),
        ("the line", measured(DimensionTarget::Length(NEAR)), 12.0),
    ];
    for (arc, segment) in held {
        let (start, end) = sketch.endpoints(*segment);
        let centre = sketch.point(sketch.arcs()[*arc].center);
        let away = (end - start).normalize().perp_dot(centre - start).abs();
        read.push(("a tangency", away, sketch.arc_radius(ArcId(*arc))));
    }
    read.into_iter()
        .filter(|(_, read, asked)| (read - asked).abs() >= TOLERANCE)
        .map(|(what, read, asked)| format!("{what} is {read} for {asked}"))
        .collect()
}

/// Every width of the list set through each of `ways`, by the variable and
/// typed: what was refused or came out wrong.
fn widths_not_taken(
    document: &PartDocument,
    held: Tangencies,
    ways: &[(&str, DimensionTarget)],
) -> Vec<String> {
    let mut complaints = Vec::new();
    for (way, target) in ways {
        let set = with_its_width(document, *target);
        for value in WIDTHS {
            let mut changed = set.clone();
            match width_changed(&mut changed, value) {
                Ok(()) => complaints.extend(
                    off(&changed, held, *target, value)
                        .iter()
                        .map(|off| format!("{way}, {value} by the variable: {off}")),
                ),
                Err(_) => complaints.push(format!("{way}, {value} by the variable: refused")),
            }
            let mut retyped = set.clone();
            match typed(&mut retyped, *target, value) {
                LANDED => complaints.extend(
                    off(&retyped, held, *target, value)
                        .iter()
                        .map(|off| format!("{way}, {value} typed: {off}")),
                ),
                other => complaints.push(format!("{way}, {value} typed: {other:?}")),
            }
        }
    }
    complaints
}

fn between(from: PointId, to: PointId) -> DimensionTarget {
    DimensionTarget::Distance { from, to }
}

fn to_the(segment: SegmentId, point: PointId) -> DimensionTarget {
    DimensionTarget::PointToSegment { point, segment }
}

#[test]
fn the_width_of_two_lines_joined_by_a_half_circle_is_changed_from_either_end() {
    let mut complaints = Vec::new();
    for (name, held) in [("one tangency", ONE), ("both tangencies", BOTH)] {
        let document = drawn(held, 0.0, DVec2::ZERO);
        let [near, far] = lines(&document);
        let two_points = [("point to point", between(near[1], far[0]))];
        assert_eq!(
            widths_not_taken(&document, held, &two_points),
            Vec::<String>::new(),
            "{name}: the drawing holds these widths"
        );
        let ways = [
            ("from the joined end", to_the(NEAR, far[0])),
            ("from the free end", to_the(NEAR, far[1])),
        ];
        let found = widths_not_taken(&document, held, &ways);
        complaints.extend(found.iter().map(|found| format!("{name}, {found}")));
    }
    assert!(complaints.is_empty(), "{}", complaints.join("\n"));
}

#[test]
fn the_width_of_a_whole_slot_is_changed_wherever_it_stands() {
    let mut complaints = Vec::new();
    for (turned, at) in [
        (0.0, DVec2::ZERO),
        (0.0, DVec2::new(30.0, 20.0)),
        (0.3, DVec2::new(1.7, 5.3)),
        (2.0, DVec2::new(-40.0, 25.0)),
    ] {
        let name = format!("turned {turned} at {at}");
        let document = drawn(WHOLE, turned, at);
        let [near, far] = lines(&document);
        let two_points = [("point to point", between(near[1], far[0]))];
        assert_eq!(
            widths_not_taken(&document, WHOLE, &two_points),
            Vec::<String>::new(),
            "{name}: the drawing holds these widths"
        );
        let ways = [
            (
                "the far line's start to the near line",
                to_the(NEAR, far[0]),
            ),
            ("the far line's end to the near line", to_the(NEAR, far[1])),
            (
                "the near line's start to the far line",
                to_the(FAR, near[0]),
            ),
            ("the near line's end to the far line", to_the(FAR, near[1])),
        ];
        let found = widths_not_taken(&document, WHOLE, &ways);
        complaints.extend(found.iter().map(|found| format!("{name}, {found}")));
    }
    assert!(complaints.is_empty(), "{}", complaints.join("\n"));
}

#[test]
fn a_width_another_value_rules_out_is_refused_and_nothing_moves() {
    for held in [ONE, BOTH, WHOLE] {
        let mut document = drawn(held, 0.3, DVec2::new(1.7, 5.3));
        let [near, far] = lines(&document);
        // The far line starts 14.42 from a point of the near one: it cannot
        // stand further than that from the line.
        let across = typed(&mut document, between(near[0], far[0]), 208_f64.sqrt());
        assert_eq!(across, LANDED, "{held:?}: the value across the slot");
        let width = to_the(NEAR, far[0]);
        let set = with_its_width(&document, width);
        let points = set.sketches()[0].points();

        for value in [15.0, 40.0, 0.0, -9.0] {
            let what = format!("{held:?}, {value}");
            let mut changed = set.clone();
            assert_eq!(
                width_changed(&mut changed, value),
                Err(Refused::Breaks(vec![Broken::Dimension {
                    sketch: 0,
                    target: width
                }])),
                "{what} by the variable"
            );
            assert_eq!(changed.sketches()[0].points(), points, "{what}");

            let mut retyped = set.clone();
            assert_ne!(typed(&mut retyped, width, value), LANDED, "{what} typed");
            assert_eq!(retyped.sketches()[0].points(), points, "{what} typed");
        }
    }
}

#[test]
fn a_width_another_value_already_holds_is_only_read() {
    for held in [BOTH, WHOLE] {
        let mut document = drawn(held, 0.0, DVec2::ZERO);
        let [near, far] = lines(&document);
        assert_eq!(typed(&mut document, between(near[1], far[0]), 8.0), LANDED);
        let points = document.sketches()[0].points().to_vec();
        for value in [8.0, 9.0, 5.0] {
            let answer = typed(&mut document, to_the(NEAR, far[0]), value);
            assert_eq!(
                answer,
                Some(Outcome::Dimension(DimensionOutcome::Reference)),
                "{held:?}, {value}"
            );
            assert_eq!(document.sketches()[0].points(), points, "{held:?}, {value}");
        }
    }
}
