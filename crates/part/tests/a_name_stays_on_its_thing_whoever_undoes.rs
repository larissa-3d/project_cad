//! What an operation names is the thing it was laid on, whoever undoes and
//! redoes around it, in whatever order.
//!
//! Slice 1 of #1436, second design: an operation names things by their rank,
//! and undoing out of order changes the ranks. The orders of undo proved to
//! rename in silence, `the user` and `the model` working on one part:
//! - a line's rank taken by another once redone —
//!   `a_size_redone_is_on_the_line_it_was_set_on`,
//!   `a_size_left_by_what_was_undone_goes_on_no_other_line`,
//!   `a_size_stays_on_its_line_once_the_user_comes_forward`
//! - a face's number moved by a corner rounded, then not —
//!   `a_drawing_on_a_face_is_on_it_again_once_the_fillet_is_undone`,
//!   `a_blend_is_on_its_edge_again_once_the_fillet_is_undone`
//! - what is left on a line an erase takes away once redone, the model having
//!   sized, held or moved it meanwhile: it does nothing, and is said broken —
//!   `what_a_redone_erase_leaves_on_nothing_is_said_broken`
//! - three rebuilds for one undo — in `one_rebuild_for_each_undo.rs`
//!
//! And with nothing out of order, nothing of it in the file:
//! `what_was_undone_and_put_back_leaves_no_byte_in_the_file`,
//! `a_part_with_nothing_out_of_order_says_nothing_of_it`. Of a part no model
//! came to, `a_part_made_by_hand_is_written_as_it_was_before_the_marks` in
//! `a_model_s_step_is_marked.rs` holds the bytes.
//!
//! The orders nobody thought of are in `two_at_work_in_any_order.rs`.

mod two_at_work;

use std::collections::BTreeSet;

use glam::{DVec2, DVec3};
use larissa_part::history::{BlendShape, FaceAnchor};
use larissa_part::{ExtrusionMode, Operation, PartDocument, PointRef, erasure_of};
use larissa_sketch::{
    Constraint, Corner, DimensionTarget, Element, SegmentId, Selection, WorkPlane,
};
use larissa_solid::EdgeName;
use serde_json::Value;
use two_at_work::{
    a_line, a_line_at, a_sketch, an_empty_part, by_a_model, by_hand, entry, point_at, reopened,
    saved, segment_at, standing, the_model_redoes, the_model_undoes, version_in,
};

const FROM_ABOVE: f64 = 1000.0;

fn a_size_on(segment: SegmentId, value: f64) -> Operation {
    Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Length(segment),
        value: value.into(),
        placement: None,
    }
}

/// Where the lines sized to that stand, by the place each starts at.
fn sized(part: &PartDocument, value: f64) -> Vec<DVec2> {
    let drawing = &part.sketches()[0];
    let sizes = drawing.dimensions().iter();
    let sizes = sizes.filter(|size| (size.value - value).abs() < 1e-9);
    let starts = sizes.map(|size| match size.target {
        DimensionTarget::Length(segment) => {
            assert!(!drawing.is_erased_segment(segment), "on nothing drawn");
            drawing.points()[drawing.segments()[segment.0].start.0]
        }
        other => panic!("not on a line: {other:?}"),
    });
    starts.collect()
}

fn undoes(part: &mut PartDocument, times: usize) {
    for time in 1..=times {
        assert!(part.undo(), "undone {time} times of {times}");
    }
}

fn redoes(part: &mut PartDocument, times: usize) {
    for time in 1..=times {
        assert!(part.redo(), "redone {time} times of {times}");
    }
}

fn live_and_opened_again(part: &PartDocument) -> [(&'static str, PartDocument); 2] {
    [("live", part.clone()), ("opened again", reopened(part))]
}

#[test]
fn a_size_redone_is_on_the_line_it_was_set_on() {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch());
    by_a_model(&mut part, a_line_at(0, 10.0));
    by_hand(&mut part, a_line_at(0, 20.0));
    by_hand(&mut part, a_line_at(0, 30.0));
    let size = a_size_on(segment_at(&part, 0, 15.0, 20.0), 44.0);
    by_hand(&mut part, size);

    undoes(&mut part, 4);
    assert!(the_model_undoes(&mut part));
    redoes(&mut part, 4);

    for (when, part) in live_and_opened_again(&part) {
        let on = sized(&part, 44.0);
        assert_eq!(on.len(), 1, "{when}: the line at y = 20 is there to size");
        assert!((on[0].y - 20.0).abs() < 1e-6, "{when}: on the line {on:?}");
    }
}

#[test]
fn a_size_left_by_what_was_undone_goes_on_no_other_line() {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_line_at(0, 0.0));
    let from_its_end = Operation::AddSegment {
        sketch: 0,
        start: PointRef::Existing(point_at(&part, 0, 30.0, 0.0)),
        end: PointRef::New(DVec2::new(30.0, 40.0)),
        construction: false,
    };
    by_a_model(&mut part, from_its_end);
    by_a_model(&mut part, a_line(0, (100.0, 0.0), (130.0, 0.0)));
    let size = a_size_on(segment_at(&part, 0, 30.0, 20.0), 47.0);
    let size = by_a_model(&mut part, size);

    undoes(&mut part, 2);
    redoes(&mut part, 1);

    for (when, part) in live_and_opened_again(&part) {
        let on = sized(&part, 47.0);
        assert!(on.is_empty(), "{when}: on the line that starts at {on:?}");
        assert!(part.broken_steps().contains(&size), "{when}: not told");
    }
}

#[test]
fn what_a_redone_erase_leaves_on_nothing_is_said_broken() {
    type Lays = fn(&PartDocument) -> Operation;
    let cases: [(&str, Lays); 3] = [
        ("a size", |part| {
            a_size_on(segment_at(part, 0, 15.0, 20.0), 47.0)
        }),
        ("a rule", |part| Operation::Constrain {
            sketch: 0,
            constraint: Constraint::Parallel {
                first: segment_at(part, 0, 15.0, 10.0),
                second: segment_at(part, 0, 15.0, 20.0),
            },
        }),
        ("a move", |part| Operation::MoveSegment {
            sketch: 0,
            segment: segment_at(part, 0, 15.0, 20.0),
            by: DVec2::new(5.0, 2.0),
        }),
    ];
    let mut silent = Vec::new();
    for (what, lays) in cases {
        let mut part = an_empty_part();
        by_hand(&mut part, a_sketch());
        by_hand(&mut part, a_line_at(0, 10.0));
        by_hand(&mut part, a_line(0, (0.0, 20.0), (30.0, 20.0)));
        let line = Element::Segment(segment_at(&part, 0, 15.0, 20.0));
        let erased = erasure_of(0, &[Selection::Element(line)]);
        by_hand(&mut part, erased.expect("something to erase"));
        undoes(&mut part, 1);
        let operation = lays(&part);
        let laid = by_a_model(&mut part, operation);
        assert!(part.broken_steps().is_empty(), "{what}: the fixture");

        redoes(&mut part, 1);

        for (when, part) in live_and_opened_again(&part) {
            if !part.broken_steps().contains(&laid) {
                silent.push(format!("{what}, {when}"));
            }
        }
        assert!(the_model_undoes(&mut part));
        assert!(part.broken_steps().is_empty(), "{what}: undone");
    }
    assert!(silent.is_empty(), "not told: {silent:?}");
}

#[test]
fn a_size_stays_on_its_line_once_the_user_comes_forward() {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch());
    by_a_model(&mut part, a_line(0, (0.0, 0.0), (30.0, 0.0)));
    by_a_model(&mut part, a_line(0, (100.0, 0.0), (130.0, 0.0)));
    assert!(the_model_undoes(&mut part));
    let from_the_end_of_a = Operation::AddSegment {
        sketch: 0,
        start: PointRef::Existing(point_at(&part, 0, 30.0, 0.0)),
        end: PointRef::New(DVec2::new(30.0, 40.0)),
        construction: false,
    };
    by_hand(&mut part, from_the_end_of_a);
    part.rewind_to(1);
    by_a_model(&mut part, a_line(0, (200.0, 0.0), (230.0, 0.0)));
    let size = a_size_on(segment_at(&part, 0, 215.0, 0.0), 47.0);
    by_a_model(&mut part, size);

    part.rewind_to(part.history.operations().len());

    for (when, part) in live_and_opened_again(&part) {
        let on = sized(&part, 47.0);
        assert_eq!(on.len(), 1, "{when}: the model's last line is there");
        assert!(on[0].x > 150.0, "{when}: on the line that starts at {on:?}");
    }
}

fn a_block(part: &mut PartDocument, sketch: usize, x: f64) -> u32 {
    let rectangle = Operation::AddRectangle {
        sketch,
        corner: PointRef::New(DVec2::new(x, 0.0)),
        opposite: PointRef::New(DVec2::new(x + 30.0, 20.0)),
        construction: false,
    };
    by_hand(part, rectangle);
    let areas = part.areas_at(sketch, &[DVec2::new(x + 15.0, 10.0)]);
    assert_eq!(areas.len(), 1, "the rectangle encloses its area");
    let raised = Operation::Extrude {
        sketch,
        areas,
        distance: 10.0.into(),
        mode: ExtrusionMode::Add,
    };
    by_hand(part, raised)
}

/// A block A from a drawing of its own, and a block B from another.
fn two_blocks() -> PartDocument {
    let mut part = an_empty_part();
    for (sketch, x) in [(0, 0.0), (1, 100.0)] {
        by_hand(&mut part, a_sketch());
        a_block(&mut part, sketch, x);
    }
    part
}

fn face_met(part: &PartDocument, from: DVec3, going: DVec3) -> usize {
    let met = part.body().ray_hit(from, going);
    met.expect("a face there").face
}

/// Rounds a corner of A's drawing, which gives A one more side.
fn a_corner_of_a_is_rounded(part: &mut PartDocument) {
    let rounded = Operation::Fillet {
        sketch: 0,
        corners: vec![Corner::At(point_at(part, 0, 30.0, 0.0))],
        radius: 4.0.into(),
        construction: false,
    };
    let faces = part.body().faces_end();
    by_hand(part, rounded);
    assert_eq!(part.body().faces_end(), faces + 1, "A has one more side");
}

#[test]
fn a_drawing_on_a_face_is_on_it_again_once_the_fillet_is_undone() {
    let mut part = two_blocks();
    let face = face_met(&part, DVec3::new(115.0, 10.0, FROM_ABOVE), DVec3::NEG_Z);
    let top = part.body().plane_of(face).expect("the top is flat");
    let plane = WorkPlane::from_face(&top.corners, top.normal, DVec3::Y);
    let on = Some(FaceAnchor { face, up: DVec3::Y });
    by_hand(&mut part, Operation::CreateSketch { plane, on });
    let meant = part.sketches()[2].plane;
    assert!((meant.origin.z - 10.0).abs() < 1e-9, "on B's top");
    a_corner_of_a_is_rounded(&mut part);
    by_a_model(&mut part, a_line(1, (200.0, 0.0), (230.0, 0.0)));

    undoes(&mut part, 1);

    for (when, part) in live_and_opened_again(&part) {
        let now = part.sketches()[2].plane;
        assert_eq!(now, meant, "{when}: on another face");
        assert!(!part.is_adrift(2), "{when}: its face is there");
    }
}

fn the_front_edge_of_b_s_top(part: &PartDocument) -> EdgeName {
    let sides = [
        (DVec3::new(115.0, 10.0, FROM_ABOVE), DVec3::NEG_Z),
        (DVec3::new(115.0, -FROM_ABOVE, 5.0), DVec3::Y),
    ];
    let sides = sides.map(|(from, going)| face_met(part, from, going) as u32);
    let mut names = part.body().edge_names().into_iter();
    let between = names.find(|name| {
        let lies_on = |face| name.between.iter().any(|side| side.contains(face));
        sides.iter().all(lies_on)
    });
    between.expect("an edge between the two")
}

#[test]
fn a_blend_is_on_its_edge_again_once_the_fillet_is_undone() {
    let mut part = two_blocks();
    let chamfered = Operation::Blend {
        edges: vec![the_front_edge_of_b_s_top(&part)],
        shape: BlendShape::Chamfer,
        size: 2.0.into(),
    };
    let chamfered = by_hand(&mut part, chamfered);
    let meant = standing(&part);
    a_corner_of_a_is_rounded(&mut part);
    by_a_model(&mut part, a_line(1, (200.0, 0.0), (230.0, 0.0)));

    undoes(&mut part, 1);

    for (when, part) in live_and_opened_again(&part) {
        let broken = part.broken_steps();
        assert!(!broken.contains(&chamfered), "{when}: the blend is lost");
        let now = standing(&part);
        assert_eq!(now.volume, meant.volume, "{when}: on another edge");
        assert_eq!(now.faces, meant.faces, "{when}: on another edge");
    }
}

const ENTRIES: [&str; 4] = [
    "part.json",
    "design/history.json",
    "design/sketch-0/steps.json",
    "design/variables.json",
];

fn written(part: &PartDocument) -> Vec<String> {
    let files = saved(part);
    ENTRIES.iter().map(|name| entry(&files, name)).collect()
}

/// Both at work in one drawing, each on what the other drew, nothing undone.
fn both_worked() -> PartDocument {
    let mut part = an_empty_part();
    let width = larissa_part::VariableChange::Added {
        name: "width".to_string(),
        formula: 40.0.into(),
    };
    by_hand(&mut part, Operation::Variable(width));
    by_hand(&mut part, a_sketch());
    by_a_model(&mut part, a_line_at(0, 10.0));
    by_hand(&mut part, a_line_at(0, 20.0));
    let on_the_model_s = a_size_on(segment_at(&part, 0, 15.0, 10.0), 44.0);
    by_hand(&mut part, on_the_model_s);
    let on_the_user_s = a_size_on(segment_at(&part, 0, 15.0, 20.0), 47.0);
    by_a_model(&mut part, on_the_user_s);
    by_hand(&mut part, a_line_at(0, 30.0));
    part
}

#[test]
fn what_was_undone_and_put_back_leaves_no_byte_in_the_file() {
    let whole = both_worked();
    let before = written(&whole);
    let mut part = whole.clone();
    for _ in 0..2 {
        assert!(the_model_undoes(&mut part));
        undoes(&mut part, 1);
    }
    assert_ne!(written(&part), before, "it says what is out");
    assert_eq!(version_in(&saved(&part)), 3);

    for _ in 0..2 {
        redoes(&mut part, 1);
        assert!(the_model_redoes(&mut part));
    }

    assert_eq!(written(&part), before);
    assert_eq!(written(&reopened(&part)), before, "opened again");
    assert_eq!(part.history, whole.history);
}

#[test]
fn a_part_with_nothing_out_of_order_says_nothing_of_it() {
    let known = [
        "steps",
        "variables",
        "by_a_model",
        "applied",
        "last_operation_number",
        "last_sketch_number",
        "tasks",
    ];
    let known: BTreeSet<&str> = known.into();
    let whole = both_worked();
    let mut undone_at_the_end = whole.clone();
    undoes(&mut undone_at_the_end, 1);
    for (what, part) in [("whole", whole), ("its last undone", undone_at_the_end)] {
        let files = saved(&part);
        let index = entry(&files, "design/history.json");
        let index: Value = serde_json::from_str(&index).expect("JSON");
        let said = index.as_object().expect("an object").keys();
        let said: BTreeSet<&str> = said.map(String::as_str).collect();
        assert_eq!(said, known, "{what}");
        assert_eq!(version_in(&files), 1, "{what}");
    }
}
