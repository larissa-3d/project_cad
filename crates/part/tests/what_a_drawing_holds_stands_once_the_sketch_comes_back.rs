//! A drawing of one, what the other named in it, and the sketch taken out from
//! under that and put back: each name is on its own thing again.
//!
//! Beyond the *Done when* of #1435, which
//! `a_name_stays_on_its_thing_when_an_earlier_step_changes.rs` transcribes. Found
//! in review, on a part put away and opened again: what is undone while its drawing
//! is out is counted there where nothing is drawn, and that is what it was read
//! under for good. The one who drew the sketch undoes it, the other undoes and
//! redoes what names something in it, then the sketch comes back:
//! - `a_name_of_the_user_s_in_a_sketch_of_the_model_s`
//! - `a_name_of_the_model_s_in_a_sketch_of_the_user_s`
//!
//! each for a rule, a size, a copy, a corner cut and a trim, the part being gone on
//! with live, saved and opened, or put away and opened.

mod a_change_beneath;
mod a_damaged_part;
mod blocks;
mod two_at_work;

use a_change_beneath::put_away_and_opened;
use a_damaged_part::Hand;
use glam::DVec2;
use larissa_part::history::{ChamferAsked, MirrorAsked};
use larissa_part::{Operation, PartDocument, PointRef, trim_at};
use larissa_sketch::{
    ChosenAxis, Constraint, Corner, DimensionTarget, Element, SegmentId, SketchAxis,
};
use two_at_work::{
    a_line, a_sketch, an_empty_part, point_at, reopened, segment_at, standing, the_model_redoes,
    the_model_undoes,
};

fn undoes(by: Hand, part: &mut PartDocument) -> bool {
    match by {
        Hand::User => part.undo(),
        Hand::Model => the_model_undoes(part),
    }
}

fn redoes(by: Hand, part: &mut PartDocument) -> bool {
    match by {
        Hand::User => part.redo(),
        Hand::Model => the_model_redoes(part),
    }
}

/// The two lines the rule is between, no other being so.
fn two_lines(part: &PartDocument) -> [SegmentId; 2] {
    [
        segment_at(part, 0, 25.0, 11.0),
        segment_at(part, 0, 25.0, 34.0),
    ]
}

type Names = fn(&PartDocument) -> Operation;

const NAMES: [(&str, Names); 6] = [
    ("a rule", |part| {
        let [first, second] = two_lines(part);
        let constraint = Constraint::Parallel { first, second };
        Operation::Constrain {
            sketch: 0,
            constraint,
        }
    }),
    ("a size", |part| Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Length(two_lines(part)[1]),
        value: 47.0.into(),
        placement: None,
    }),
    ("a copy", |part| Operation::Mirror {
        sketch: 0,
        elements: vec![Element::Segment(two_lines(part)[1])],
        axis: ChosenAxis::Sketch(SketchAxis::V),
    }),
    ("a copy held", |part| {
        Operation::HeldMirror(MirrorAsked {
            sketch: 0,
            elements: vec![Element::Segment(two_lines(part)[1])],
            axis: ChosenAxis::Sketch(SketchAxis::V),
        })
    }),
    ("a corner cut", |part| Operation::Chamfer {
        sketch: 0,
        corners: vec![Corner::At(point_at(part, 0, 40.0, 12.0))],
        mode: ChamferAsked::Equal(3.0.into()),
        construction: false,
    }),
    ("a trim", |part| {
        let line = Element::Segment(two_lines(part)[1]);
        let end = DVec2::new(11.0, 30.0 + 8.0 / 30.0);
        trim_at(&part.sketches()[0], 0, line, end).expect("a piece to trim")
    }),
];

/// Two lines, one that meets the first at a corner, and one across the second.
fn drawn(sketch_by: Hand, lines_by: Hand) -> PartDocument {
    let mut part = an_empty_part();
    sketch_by.does(&mut part, a_sketch());
    lines_by.does(&mut part, a_line(0, (10.0, 10.0), (40.0, 12.0)));
    lines_by.does(&mut part, a_line(0, (10.0, 30.0), (40.0, 38.0)));
    let from_the_corner = Operation::AddSegment {
        sketch: 0,
        start: PointRef::Existing(point_at(&part, 0, 40.0, 12.0)),
        end: PointRef::New(DVec2::new(60.0, -20.0)),
        construction: false,
    };
    lines_by.does(&mut part, from_the_corner);
    lines_by.does(&mut part, a_line(0, (18.0, 20.0), (19.0, 50.0)));
    part
}

type Goes = fn(&PartDocument) -> PartDocument;

const GONE_ON_WITH: [(&str, Goes); 3] = [
    ("live", PartDocument::clone),
    ("saved and opened", reopened),
    ("put away and opened", put_away_and_opened),
];

fn stands_once_the_sketch_is_back(sketch_by: Hand, lines_by: Hand) {
    let mut wrong = Vec::new();
    for (what, names) in NAMES {
        let mut whole = drawn(sketch_by, lines_by);
        let bare = standing(&whole);
        let operation = names(&whole);
        lines_by.does(&mut whole, operation);
        let meant = standing(&whole);
        assert!(whole.broken_steps().is_empty(), "{what}: the fixture");
        assert_ne!(bare, meant, "{what} is seen");

        for (how, goes) in GONE_ON_WITH {
            let mut part = goes(&whole);
            assert!(undoes(sketch_by, &mut part), "{what}, {how}");
            assert!(undoes(lines_by, &mut part), "{what}, {how}");
            assert!(redoes(lines_by, &mut part), "{what}, {how}");
            assert!(redoes(sketch_by, &mut part), "{what}, {how}");
            for (when, read) in [
                ("live", part.clone()),
                ("opened again", reopened(&part)),
                ("put away and opened again", put_away_and_opened(&part)),
            ] {
                let is = standing(&read);
                if is != meant {
                    wrong.push(format!(
                        "{what}, gone on with {how}, read {when}: {} said broken\n    {:?}\n    not {:?}",
                        is.broken, is.drawings, meant.drawings
                    ));
                }
            }
        }
    }
    let first = wrong.first().cloned().unwrap_or_default();
    let all: Vec<&str> = wrong.iter().filter_map(|one| one.lines().next()).collect();
    assert!(wrong.is_empty(), "{all:#?}\n{first}");
}

#[test]
fn a_name_of_the_user_s_in_a_sketch_of_the_model_s() {
    stands_once_the_sketch_is_back(Hand::Model, Hand::User);
}

#[test]
fn a_name_of_the_model_s_in_a_sketch_of_the_user_s() {
    stands_once_the_sketch_is_back(Hand::User, Hand::Model);
}
