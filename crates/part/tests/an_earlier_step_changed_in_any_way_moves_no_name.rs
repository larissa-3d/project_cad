//! Whatever has an earlier step make another number of faces, or part another
//! number of pieces from them, what was laid on a later step stays where it is.
//! A hole added or erased is in
//! `a_name_stays_on_its_thing_when_an_earlier_step_changes.rs`, which transcribes
//! #1435; here is every other way in:
//! - a pattern given more copies, by a change or by a variable;
//! - a size, by hand or by a variable, that has a hole take in another;
//! - a depth that cuts right through what was grooved;
//! - a corner rounded, a cut taken off, a hole moved out, mirrored or trimmed;
//! - the outline opened, the step raising nothing any more;
//! - the step changed: other areas, another angle;
//! - a chamfer changed: more edges.
//!
//! - `an_earlier_step_changed_in_any_way_moves_no_name`
//! - `a_variable_that_loses_nothing_is_not_refused`
//! - `a_step_put_in_among_the_others_then_drilled_moves_no_name`
//! - `a_change_of_a_blend_keeps_the_edges_it_was_asked_on`: a change of a step names
//!   faces too, counted as they were when it was made
//! - `an_area_stays_the_one_that_was_raised`: what an extrusion names in its
//!   drawing, once a pattern before it lays more

mod a_change_beneath;
mod blocks;
mod two_at_work;

use a_change_beneath::{
    Block, Laid, Side, a_blend, a_block, a_box_drawn, a_circle_goes, a_sketch_below, edge_between,
    moved_in_any_way, none_moved,
};
use blocks::{a_circle, a_rectangle, raised};
use glam::{DVec2, DVec3};
use larissa_part::history::{BlendShape, CutChange, MirrorAsked, PatternChange};
use larissa_part::{
    ExtrusionMode, Formula, Operation, PartDocument, RevolutionAxis, VariableChange, VariableId,
};
use larissa_sketch::{
    ChosenAxis, CircleId, Corner, CornerCutId, DimensionTarget, Element, SegmentId, SketchAxis,
    WorkPlane,
};
use two_at_work::{a_sketch, an_empty_part, by_hand, point_at};

fn a_variable(part: &mut PartDocument, name: &str, value: f64) -> Formula {
    let added = VariableChange::Added {
        name: name.to_string(),
        formula: value.into(),
    };
    by_hand(part, Operation::Variable(added));
    part.variables().read(name).expect("a formula that reads")
}

fn set_to(name: &str, value: f64) -> VariableChange {
    VariableChange::Edited {
        variable: VariableId(0),
        name: name.to_string(),
        formula: value.into(),
    }
}

fn an_outline(part: &mut PartDocument) {
    by_hand(part, a_sketch());
    by_hand(part, a_rectangle(0, (0.0, 0.0), (100.0, 80.0)));
}

fn raised_whole(part: &mut PartDocument) {
    let plate = raised(part, 0, (1.0, 1.0), 10.0);
    by_hand(part, plate);
}

fn the_plate() -> Block {
    Block::new((0.0, 0.0, 0.0), (100.0, 80.0, 10.0))
}

/// The number of the last operation of that sort.
fn last(part: &PartDocument, is_it: fn(&Operation) -> bool) -> u32 {
    let history = &part.history;
    let place = history.operations().iter().rposition(is_it);
    let number = history.number_at(place.expect("one of them"));
    number.expect("in the list")
}

/// A hole repeated about the middle of the plate.
fn a_pattern(part: &mut PartDocument, count: Formula) {
    by_hand(part, a_circle(0, (30.0, 20.0), 3.0));
    let middle = Operation::AddPoint {
        sketch: 0,
        position: DVec2::new(50.0, 40.0),
        on: Vec::new(),
    };
    by_hand(part, middle);
    let pattern = Operation::CircularPattern {
        sketch: 0,
        elements: vec![Element::Circle(CircleId(0))],
        centre: point_at(part, 0, 50.0, 40.0),
        degrees: 40.0.into(),
        count,
    };
    by_hand(part, pattern);
}

fn with_more_copies(part: &PartDocument, count: f64) -> Operation {
    Operation::PatternChange(PatternChange {
        laid_by: last(part, |one| matches!(one, Operation::CircularPattern { .. })),
        sketch: 0,
        elements: vec![Element::Circle(CircleId(0))],
        centre: point_at(part, 0, 50.0, 40.0),
        degrees: 40.0.into(),
        count: count.into(),
    })
}

/// Beside a small one, which it takes in once it is wide enough.
fn a_hole_as_wide_as(part: &mut PartDocument, radius: Formula) {
    // The first size says what a unit is: it is not the one that changes.
    let first = Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Length(SegmentId(0)),
        value: 100.0.into(),
        placement: None,
    };
    by_hand(part, first);
    by_hand(part, a_circle(0, (60.0, 40.0), 5.0));
    by_hand(part, a_circle(0, (60.0, 50.0), 2.0));
    by_hand(part, as_wide_as(radius));
}

fn as_wide_as(radius: Formula) -> Operation {
    Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Radius(CircleId(0)),
        value: radius,
        placement: None,
    }
}

fn a_corner_rounded(part: &PartDocument) -> Operation {
    Operation::Fillet {
        sketch: 0,
        corners: vec![Corner::At(point_at(part, 0, 100.0, 80.0))],
        radius: 6.0.into(),
        construction: false,
    }
}

/// A groove from side to side, in a drawing of its own.
fn a_groove(part: &mut PartDocument, depth: Formula) {
    let sketch = a_sketch_below(part);
    let [low, high] = [DVec3::new(-5.0, 30.0, 0.0), DVec3::new(105.0, 40.0, 0.0)];
    a_box_drawn(part, sketch, low, high);
    let areas = part.areas_at(sketch, &[DVec2::new(50.0, 35.0)]);
    let cut = Operation::Extrude {
        sketch,
        areas,
        distance: depth,
        mode: ExtrusionMode::Cut,
    };
    by_hand(part, cut);
}

fn a_hole_a_variable_sizes(part: &mut PartDocument) {
    let radius = a_variable(part, "r", 5.0);
    an_outline(part);
    a_hole_as_wide_as(part, radius);
    raised_whole(part);
}

fn a_groove_a_variable_sizes(part: &mut PartDocument) {
    let depth = a_variable(part, "d", 4.0);
    an_outline(part);
    raised_whole(part);
    a_groove(part, depth);
}

/// A ring turned about the first axis of its drawing.
fn turned(part: &PartDocument, degrees: f64) -> Operation {
    Operation::Revolve {
        sketch: 0,
        areas: part.areas_at(0, &[DVec2::new(1.0, 1.0)]),
        axis: RevolutionAxis::Sketch(SketchAxis::V),
        angle: degrees.into(),
        mode: ExtrusionMode::Add,
    }
}

fn changed(raised_by: u32, to: Operation) -> Operation {
    let to = Box::new(to);
    Operation::EditMatter { raised_by, to }
}

fn the_first_raised(part: &PartDocument) -> u32 {
    let history = &part.history;
    let is_raised =
        |one: &Operation| matches!(one, Operation::Extrude { .. } | Operation::Revolve { .. });
    let place = history.operations().iter().position(is_raised);
    let number = history.number_at(place.expect("a step raised"));
    number.expect("in the list")
}

/// What is made before the block, and what is done to it after.
struct Case {
    what: &'static str,
    before: fn(&mut PartDocument),
    then: fn(&mut PartDocument),
}

const EACH_WAY: [Case; 16] = [
    Case {
        what: "a pattern given two more copies",
        before: |part| {
            an_outline(part);
            a_pattern(part, 3.0.into());
            raised_whole(part);
        },
        then: |part| {
            let more = with_more_copies(part, 5.0);
            by_hand(part, more);
        },
    },
    // Refused by `change_variable`, matter being raised from the drawing: the
    // change is recorded as a file may hold it.
    Case {
        what: "a pattern counted by a variable, set higher",
        before: |part| {
            let count = a_variable(part, "n", 3.0);
            an_outline(part);
            a_pattern(part, count);
            raised_whole(part);
        },
        then: |part| {
            by_hand(part, Operation::Variable(set_to("n", 5.0)));
        },
    },
    Case {
        what: "a hole as wide as a variable, set to take in another",
        before: a_hole_a_variable_sizes,
        then: |part| {
            by_hand(part, Operation::Variable(set_to("r", 12.0)));
        },
    },
    Case {
        what: "a hole given a size that takes in another",
        before: |part| {
            an_outline(part);
            a_hole_as_wide_as(part, 5.0.into());
            raised_whole(part);
        },
        then: |part| {
            by_hand(part, as_wide_as(12.0.into()));
        },
    },
    Case {
        what: "a hole moved out of the outline",
        before: |part| {
            an_outline(part);
            by_hand(part, a_circle(0, (85.0, 40.0), 5.0));
            raised_whole(part);
        },
        then: |part| {
            let points = vec![point_at(part, 0, 85.0, 40.0)];
            let by = DVec2::new(25.0, 0.0);
            let sketch = 0;
            by_hand(part, Operation::MoveMany { sketch, points, by });
        },
    },
    Case {
        what: "a groove as deep as a variable, set right through",
        before: a_groove_a_variable_sizes,
        then: |part| {
            by_hand(part, Operation::Variable(set_to("d", 12.0)));
        },
    },
    Case {
        what: "a groove given a depth that takes it right through",
        before: |part| {
            an_outline(part);
            raised_whole(part);
            a_groove(part, 4.0.into());
        },
        then: |part| {
            let groove = |one: &Operation| {
                matches!(
                    one,
                    Operation::Extrude {
                        mode: ExtrusionMode::Cut,
                        sketch: 1,
                        ..
                    }
                )
            };
            let groove = last(part, groove);
            let Some(Operation::Extrude { areas, .. }) = part.raised_as(groove).cloned() else {
                panic!("the groove is an extrusion");
            };
            let to = Operation::Extrude {
                sketch: 1,
                areas,
                distance: 12.0.into(),
                mode: ExtrusionMode::Cut,
            };
            by_hand(part, changed(groove, to));
        },
    },
    Case {
        what: "a corner rounded",
        before: |part| {
            an_outline(part);
            raised_whole(part);
        },
        then: |part| {
            let rounded = a_corner_rounded(part);
            by_hand(part, rounded);
        },
    },
    Case {
        what: "a rounded corner made sharp again",
        before: |part| {
            an_outline(part);
            let rounded = a_corner_rounded(part);
            by_hand(part, rounded);
            raised_whole(part);
        },
        then: |part| {
            let taken_off = CutChange::TakeOff {
                sketch: 0,
                cuts: vec![CornerCutId(0)],
            };
            by_hand(part, Operation::CutChange(taken_off));
        },
    },
    Case {
        what: "a hole mirrored",
        before: |part| {
            by_hand(part, a_sketch());
            by_hand(part, a_rectangle(0, (-50.0, 0.0), (50.0, 80.0)));
            by_hand(part, a_circle(0, (30.0, 20.0), 3.0));
            raised_whole(part);
        },
        then: |part| {
            let mirrored = MirrorAsked {
                sketch: 0,
                elements: vec![Element::Circle(CircleId(0))],
                axis: ChosenAxis::Sketch(SketchAxis::V),
            };
            by_hand(part, Operation::HeldMirror(mirrored));
        },
    },
    Case {
        what: "a hole trimmed whole",
        before: |part| {
            an_outline(part);
            by_hand(part, a_circle(0, (30.0, 20.0), 3.0));
            raised_whole(part);
        },
        then: |part| {
            let trimmed = Operation::TrimCircle {
                sketch: 0,
                circle: CircleId(0),
                between: None,
            };
            by_hand(part, trimmed);
        },
    },
    Case {
        what: "a side of the outline erased, the step raising nothing",
        before: |part| {
            an_outline(part);
            raised_whole(part);
        },
        then: |part| {
            let erased = Operation::EraseMany {
                sketch: 0,
                elements: vec![Element::Segment(SegmentId(1))],
                dimensions: Vec::new(),
                constraints: Vec::new(),
            };
            by_hand(part, erased);
        },
    },
    Case {
        what: "a step changed to raise two areas",
        before: |part| {
            an_outline(part);
            by_hand(part, a_rectangle(0, (120.0, 0.0), (140.0, 80.0)));
            raised_whole(part);
        },
        then: |part| {
            let areas = part.areas_at(0, &[DVec2::new(1.0, 1.0), DVec2::new(130.0, 40.0)]);
            let to = Operation::Extrude {
                sketch: 0,
                areas,
                distance: 10.0.into(),
                mode: ExtrusionMode::Add,
            };
            let plate = the_first_raised(part);
            by_hand(part, changed(plate, to));
        },
    },
    Case {
        what: "a hole through what is turned",
        before: |part| {
            an_outline(part);
            let ring = turned(part, 90.0);
            by_hand(part, ring);
        },
        then: |part| {
            by_hand(part, a_circle(0, (50.0, 40.0), 5.0));
        },
    },
    Case {
        what: "a turn brought to a full one",
        before: |part| {
            an_outline(part);
            let ring = turned(part, 90.0);
            by_hand(part, ring);
        },
        then: |part| {
            let ring = the_first_raised(part);
            let to = turned(part, 360.0);
            by_hand(part, changed(ring, to));
        },
    },
    Case {
        what: "a chamfer given another edge",
        before: |part| {
            an_outline(part);
            raised_whole(part);
            let edge = edge_between(part.body(), &the_plate(), [Side::Top, Side::Front]);
            by_hand(part, a_blend(vec![edge], BlendShape::Chamfer, 1.0));
        },
        then: |part| {
            let chamfer = part.history.number_at(3).expect("the chamfer");
            let reopened = part.step_reopened(chamfer);
            let sides = [[Side::Top, Side::Front], [Side::Top, Side::Back]];
            let edges = sides.map(|sides| edge_between(reopened.body(), &the_plate(), sides));
            let to = a_blend(edges.to_vec(), BlendShape::Chamfer, 1.0);
            by_hand(part, changed(chamfer, to));
        },
    },
];

/// Away from what is made before it.
fn the_block() -> Block {
    Block::new((300.0, 0.0, 0.0), (40.0, 20.0, 10.0))
}

fn laid_on_a_block(part: &mut PartDocument) -> Laid {
    let mut laid = Laid::default();
    let sketch = a_sketch_below(part);
    a_block(part, sketch, &the_block());
    laid.on_the_block(part, &the_block());
    laid.on_its_top_in_two(part, &the_block());
    assert_eq!(laid.lost(part), [""; 0], "the fixture");
    laid
}

fn faces_and_pieces(part: &PartDocument) -> (usize, usize) {
    (part.body().faces_end(), part.body().pieces_end())
}

#[test]
fn an_earlier_step_changed_in_any_way_moves_no_name() {
    let mut wrong = Vec::new();
    for Case { what, before, then } in EACH_WAY {
        let mut part = an_empty_part();
        before(&mut part);
        let laid = laid_on_a_block(&mut part);
        let whole = part.clone();
        then(&mut part);
        let (was, now) = (faces_and_pieces(&whole), faces_and_pieces(&part));
        assert_ne!(was, now, "{what}: it numbers its faces as before");
        wrong.extend(moved_in_any_way(&laid, &whole, &part, what));
    }
    none_moved(wrong);
}

/// `change_variable` refuses what loses a face or an edge: here none is.
#[test]
fn a_variable_that_loses_nothing_is_not_refused() {
    type Before = fn(&mut PartDocument);
    let cases: [(&str, Before); 2] = [
        ("r", a_hole_a_variable_sizes),
        ("d", a_groove_a_variable_sizes),
    ];
    let mut refused = Vec::new();
    for (name, before) in cases {
        let mut part = an_empty_part();
        before(&mut part);
        let laid = laid_on_a_block(&mut part);
        let whole = part.clone();
        match part.change_variable(set_to(name, 12.0)) {
            Ok(()) => none_moved(moved_in_any_way(&laid, &whole, &part, name)),
            Err(why) => refused.push(format!("{name}: {why:?}")),
        }
    }
    assert!(refused.is_empty(), "refused: {refused:#?}");
}

#[test]
fn a_step_put_in_among_the_others_then_drilled_moves_no_name() {
    let mut part = an_empty_part();
    an_outline(&mut part);
    raised_whole(&mut part);
    // Not on the halves of a face a cut parts: which of them keeps its number is
    // the kernel's choice, and the boss alone turns it, no count being changed.
    let (mut laid, block) = (Laid::default(), the_block());
    let sketch = a_sketch_below(&mut part);
    a_block(&mut part, sketch, &block);
    laid.on_the_block(&mut part, &block);
    let whole = part.clone();

    // After the sketch and the extrusion of the plate.
    let plane = WorkPlane {
        origin: DVec3::new(0.0, 0.0, 10.0),
        ..WorkPlane::XY
    };
    part.insert_after(1, Operation::CreateSketch { plane, on: None });
    let sketch = part.sketches().len() - 1;
    by_hand(&mut part, a_rectangle(sketch, (20.0, 20.0), (60.0, 60.0)));
    let boss = raised(&part, sketch, (21.0, 21.0), 5.0);
    part.insert_after(2, boss);
    none_moved(moved_in_any_way(&laid, &whole, &part, "a boss put in"));

    let edge = [Side::Left, Side::Back];
    let after = "the chamfer laid after the boss";
    laid.chamfer(&mut part, after, &block, edge);
    let with_the_boss = part.clone();
    by_hand(&mut part, a_circle(sketch, (40.0, 40.0), 5.0));
    let what = "the boss drilled";
    let mut wrong = moved_in_any_way(&laid, &with_the_boss, &part, what);
    by_hand(&mut part, a_circle(0, (80.0, 60.0), 5.0));
    let what = "the boss and the plate drilled";
    wrong.extend(moved_in_any_way(&laid, &with_the_boss, &part, what));
    none_moved(wrong);
}

#[test]
fn a_change_of_a_blend_keeps_the_edges_it_was_asked_on() {
    let mut part = an_empty_part();
    an_outline(&mut part);
    by_hand(&mut part, a_circle(0, (30.0, 20.0), 3.0));
    raised_whole(&mut part);
    let block = the_block();
    let sketch = a_sketch_below(&mut part);
    a_block(&mut part, sketch, &block);
    let mut laid = Laid::default();
    let front = edge_between(part.body(), &block, [Side::Top, Side::Front]);
    let front = a_blend(vec![front], BlendShape::Chamfer, 1.0);
    let chamfer = laid.step(&mut part, "the chamfer of an edge, then of another", front);
    by_hand(&mut part, a_circle(0, (70.0, 20.0), 3.0));
    let reopened = part.step_reopened(chamfer);
    let back = edge_between(reopened.body(), &block, [Side::Top, Side::Back]);
    let to = a_blend(vec![back], BlendShape::Chamfer, 2.0);
    by_hand(&mut part, changed(chamfer, to));
    assert_eq!(laid.lost(&part), [""; 0], "changed to the other edge");
    let whole = part.clone();

    let mut wrong = Vec::new();
    by_hand(&mut part, a_rectangle(0, (60.0, 60.0), (70.0, 70.0)));
    wrong.extend(moved_in_any_way(&laid, &whole, &part, "a square added"));
    a_circle_goes(&mut part, 0, (30.0, 20.0));
    wrong.extend(moved_in_any_way(&laid, &whole, &part, "then a hole erased"));
    none_moved(wrong);
}

/// Two studs of one drawing beside a pattern, the second alone raised.
#[test]
fn an_area_stays_the_one_that_was_raised() {
    let mut part = an_empty_part();
    let count = a_variable(&mut part, "n", 3.0);
    by_hand(&mut part, a_sketch());
    a_pattern(&mut part, count);
    by_hand(&mut part, a_circle(0, (150.0, 0.0), 4.0));
    by_hand(&mut part, a_circle(0, (170.0, 0.0), 6.0));
    let mut laid = Laid::default();
    let stud = raised(&part, 0, (170.0, 0.0), 10.0);
    laid.step(&mut part, "the stud", stud);
    let whole = part.clone();
    let holes = part.sketches()[0].circles().len();

    by_hand(&mut part, Operation::Variable(set_to("n", 5.0)));

    assert_eq!(part.sketches()[0].circles().len(), holes + 2, "two more");
    assert_eq!(part.body().volume(), whole.body().volume(), "the same stud");
    none_moved(moved_in_any_way(&laid, &whole, &part, "two more copies"));
}
