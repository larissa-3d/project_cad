//! Some of what a model did in one task is kept, and the rest taken back; and
//! the user's work resting on what goes is broken knowingly, or kept with it.
//!
//! #1436, slice 3; its Done when is transcribed in `each_undoes_their_own.rs`.
//! What a task taken back whole is, and why it is refused, is in
//! `a_model_s_task_is_taken_back.rs`; random orders of all this, every kind of
//! name among them, in `two_at_work_in_any_order.rs`; the boxes and the question
//! on the screen, in `crates/app/tests/keeping_a_part_of_a_model_s_task.rs`.
//!
//! - what rests on an operation, whatever the kind of name —
//!   `what_rests_on_each_operation_is_what_names_something_of_it`
//! - an operation done to the rest of what it names, an erase or a move of
//!   several, does not rest on it: taken back with no question, nothing said
//!   broken — `what_is_done_to_the_rest_rests_on_nothing_it_names`,
//!   `what_is_done_in_a_drawing_that_goes_rests_on_nothing_either`
//! - `what_a_line_kept_cannot_hold_without_is_kept_with_it`: what it names, all
//!   the way down; for matter, all the task did in the drawing it is raised from
//!   and under it; through what is not of the task too,
//!   `what_is_needed_through_the_user_s_work_is_kept_too`
//! - `the_part_is_then_as_if_the_rest_had_never_been_done`, and put back whole it
//!   is the part it was, live and opened again
//! - `taken_back_in_two_times_it_is_put_back_whole`
//! - `the_user_s_work_is_broken_all_the_same_or_kept_with_what_it_rests_on`,
//!   another task's too, live and opened again
//! - `ctrl_z_takes_back_what_was_broken_and_the_task_still_comes_back`
//! - `what_is_held_is_not_taken_back_all_the_same`
//!
//! The names asserted, on `PartDocument`, all by the numbers of operations:
//! ```text
//! resting_on(&self, going: &BTreeSet<u32>) -> Vec<u32>
//!     // what `NotMoved::RestedOn` says of the same: in effect and not of
//!     // `going`, in the order they were done
//! needed_by(&self, kept: &BTreeSet<u32>, of: &BTreeSet<u32>) -> BTreeSet<u32>
//!     // what is in effect of `of`, and `kept` cannot hold without; `kept` itself
//!     // is left out of it, and what is out of effect needs nothing
//! take_back_all_the_same(&mut self, operations: &BTreeSet<u32>) -> Result<(), NotMoved>
//!     // never `RestedOn`: what rested on it is broken until `put_back`
//! ```
//! `take_back` stays as it was, and refuses what is rested on. To keep a part of a
//! task is to take back the task less what is kept and what that needs; to keep
//! what the user's work rests on is the same, with `resting_on` for what is kept.

mod blocks;
mod two_at_work;

use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};

use blocks::{a_circle, a_plate, a_rectangle, a_section, holds, listed, raised};
use glam::{DVec2, DVec3};
use larissa_part::history::{
    BlendShape, CutAsked, CutChange, FaceAnchor, PatternChange, SectionAsked,
};
use larissa_part::{
    Formula, Hold, Holder, NotMoved, Operation, PartDocument, PointRef, VariableChange, VariableId,
};
use larissa_sketch::{
    ArcId, ChosenAxis, CircleId, Constraint, Corner, CornerCutId, DimensionTarget, Element,
    EllipseId, PointId, Selection, Support, WorkPlane,
};
use larissa_solid::EdgeName;
use two_at_work::{
    THE_MODEL, a_line, a_line_at, a_sketch, as_that_model, by_a_model, by_hand, in_effect,
    point_at, reopened, segment_at, standing,
};

type Does = fn(&PartDocument) -> Operation;

/// The drawing of the model's, and the one it lays on its matter.
const ITS: usize = 1;
const ON_TOP: usize = 2;

fn on_the_face_under(part: &PartDocument, x: f64, y: f64) -> Operation {
    let hit = (part.body()).ray_hit(DVec3::new(x, y, 1000.0), DVec3::NEG_Z);
    let face = hit.expect("a face there").face;
    let flat = part.body().plane_of(face).expect("the top is flat");
    let plane = WorkPlane::from_face(&flat.corners, flat.normal, DVec3::Y);
    let on = Some(FaceAnchor { face, up: DVec3::Y });
    Operation::CreateSketch { plane, on }
}

fn its_circle(part: &PartDocument) -> CircleId {
    let drawing = &part.sketches()[ITS];
    let mut circles = drawing.live_circles();
    let at = DVec2::new(100.0, 5.0);
    let found = circles.find(|(_, one)| drawing.points()[one.center.0].distance(at) < 1e-6);
    found.expect("its circle").0
}

fn largeur(part: &PartDocument) -> VariableId {
    part.variables().named("largeur").expect("its variable")
}

fn its_section(part: &PartDocument) -> SectionAsked {
    match a_section(-5.0) {
        Operation::SaveSection(asked) if part.sections().len() == 1 => asked,
        _ => panic!("one section"),
    }
}

fn turned(part: &PartDocument, degrees: f64) -> Operation {
    Operation::PatternChange(PatternChange {
        laid_by: part.patterns_of(ITS)[0],
        sketch: ITS,
        elements: vec![Element::Circle(its_circle(part))],
        centre: point_at(part, ITS, 110.0, 0.0),
        degrees: degrees.into(),
        count: 2.0.into(),
    })
}

/// What the model does in its task, 4 to 17: one of each kind of thing another
/// operation may name.
const DONE: [(u32, Does); 14] = [
    (4, |_| a_sketch()),
    (5, |_| a_rectangle(ITS, (60.0, 0.0), (80.0, 10.0))),
    (6, |_| a_circle(ITS, (100.0, 5.0), 4.0)),
    (7, |_| a_line(ITS, (110.0, 0.0), (130.0, 0.0))),
    (8, |_| Operation::AddArc {
        sketch: ITS,
        center: PointRef::New(DVec2::new(150.0, 0.0)),
        start: PointRef::New(DVec2::new(160.0, 0.0)),
        end: PointRef::New(DVec2::new(150.0, 10.0)),
        construction: false,
    }),
    (9, |_| Operation::AddEllipse {
        sketch: ITS,
        center: PointRef::New(DVec2::new(200.0, 0.0)),
        first: [190.0, 210.0].map(|x| PointRef::New(DVec2::new(x, 0.0))),
        second: [-5.0, 5.0].map(|y| PointRef::New(DVec2::new(200.0, y))),
        construction: false,
        drawn: None,
    }),
    (10, |part| Operation::Fillet {
        sketch: ITS,
        corners: vec![Corner::At(point_at(part, ITS, 60.0, 0.0))],
        radius: 2.0.into(),
        construction: false,
    }),
    (11, |part| Operation::CircularPattern {
        sketch: ITS,
        elements: vec![Element::Circle(its_circle(part))],
        centre: point_at(part, ITS, 110.0, 0.0),
        degrees: 90.0.into(),
        count: 2.0.into(),
    }),
    (12, |part| raised(part, ITS, (100.0, 5.0), 20.0)),
    (13, |_| a_section(-5.0)),
    (14, |_| {
        Operation::Variable(VariableChange::Added {
            name: "largeur".to_string(),
            formula: 20.0.into(),
        })
    }),
    (15, |part| Operation::SetDimension {
        sketch: ITS,
        target: DimensionTarget::Length(segment_at(part, ITS, 120.0, 0.0)),
        value: Formula::Variable(largeur(part)),
        placement: None,
    }),
    (16, |part| on_the_face_under(part, 100.0, 5.0)),
    (17, |_| a_circle(ON_TOP, (1.0, 1.0), 1.0)),
];

/// The plate of the user's, 1 to 3, then what the model does of [`DONE`] under
/// one hold of the plate.
fn with_done(kept: &BTreeSet<u32>) -> PartDocument {
    let mut part = a_plate();
    holds(&mut part, 3);
    for (_, does) in DONE.iter().filter(|(number, _)| kept.contains(number)) {
        let operation = does(&part);
        by_a_model(&mut part, operation);
    }
    part.release(THE_MODEL);
    part
}

fn all_done() -> PartDocument {
    let part = with_done(&(4..=17).collect());
    assert_eq!(task(&part, 0), (4..=17).collect(), "the fixture");
    part
}

/// The operations of the task of that rank.
fn task(part: &PartDocument, rank: usize) -> BTreeSet<u32> {
    let task = part.history.tasks().get(rank).expect("a task of that rank");
    task.operations.iter().copied().collect()
}

fn set(numbers: &[u32]) -> BTreeSet<u32> {
    numbers.iter().copied().collect()
}

/// What goes when that is kept of the first task: the rest, less what is needed.
fn going_but_for(part: &PartDocument, kept: &BTreeSet<u32>) -> BTreeSet<u32> {
    let all = task(part, 0);
    let needed = part.needed_by(kept, &all);
    &(&all - kept) - &needed
}

fn an_edge_of_its_top(part: &PartDocument) -> EdgeName {
    let hit = (part.body()).ray_hit(DVec3::new(100.0, 5.0, 1000.0), DVec3::NEG_Z);
    let top = hit.expect("its top").face as u32;
    let mut names = part.body().edge_names().into_iter();
    let edge = names.find(|name| name.between.iter().any(|side| side.contains(&top)));
    edge.expect("an edge of its top")
}

/// What the user does next, and those of the model's it rests on, each taken
/// alone.
const RESTS: [(&str, &[u32], Does); 18] = [
    ("nothing of the model's", &[], |_| {
        a_circle(0, (10.0, 15.0), 2.0)
    }),
    ("a line in its drawing", &[4], |_| a_line_at(ITS, 50.0)),
    ("a line from an end of its line", &[4, 7], |part| {
        Operation::AddSegment {
            sketch: ITS,
            start: PointRef::Existing(point_at(part, ITS, 130.0, 0.0)),
            end: PointRef::New(DVec2::new(140.0, 30.0)),
            construction: false,
        }
    }),
    ("a size on its circle", &[4, 6], |part| {
        Operation::SetDimension {
            sketch: ITS,
            target: DimensionTarget::Radius(its_circle(part)),
            value: 4.0.into(),
            placement: None,
        }
    }),
    ("a point on its arc", &[4, 8], |_| Operation::AddPoint {
        sketch: ITS,
        position: DVec2::new(150.0 + 50.0_f64.sqrt(), 50.0_f64.sqrt()),
        on: vec![Support::Arc(ArcId(0))],
    }),
    ("a point on its ellipse", &[4, 9], |_| Operation::AddPoint {
        sketch: ITS,
        position: DVec2::new(200.0, 5.0),
        on: vec![Support::Ellipse(EllipseId(0))],
    }),
    ("its fillet to another size", &[4, 5, 10], |_| {
        Operation::CutChange(CutChange::Reshape {
            sketch: ITS,
            cut: CornerCutId(0),
            value: CutAsked::Fillet(3.0.into()),
        })
    }),
    ("its circle seen from its line", &[4, 6, 7], |part| {
        Operation::Mirror {
            sketch: ITS,
            elements: vec![Element::Circle(its_circle(part))],
            axis: ChosenAxis::Trait(segment_at(part, ITS, 120.0, 0.0)),
        }
    }),
    ("its pattern turned", &[4, 6, 7, 11], |part| {
        turned(part, 80.0)
    }),
    ("its circle raised", &[4, 6], |part| {
        raised(part, ITS, (100.0, 5.0), 30.0)
    }),
    ("its matter to another height", &[4, 6, 12], |part| {
        Operation::EditMatter {
            raised_by: 12,
            to: Box::new(raised(part, ITS, (100.0, 5.0), 25.0)),
        }
    }),
    ("a drawing on its matter", &[4, 6, 12], |part| {
        on_the_face_under(part, 100.0, 5.0)
    }),
    ("an edge of its matter", &[4, 6, 12], |part| {
        Operation::Blend {
            edges: vec![an_edge_of_its_top(part)],
            shape: BlendShape::Fillet,
            size: 0.5.into(),
        }
    }),
    ("a drawing on its section", &[13], |part| {
        Operation::CreateSketchOnSection {
            section: 0,
            plane: (part.sections()[0].cutting_plane()).expect("it cuts"),
        }
    }),
    ("its section moved", &[13], |part| Operation::EditSection {
        section: 0,
        to: SectionAsked {
            offset: -7.0,
            ..its_section(part)
        },
    }),
    ("a size by its variable", &[14], |part| {
        Operation::SetDimension {
            sketch: 0,
            target: DimensionTarget::Length(segment_at(part, 0, 40.0, 15.0)),
            value: Formula::Variable(largeur(part)),
            placement: None,
        }
    }),
    ("its variable to another value", &[14], |part| {
        Operation::Variable(VariableChange::Edited {
            variable: largeur(part),
            name: "largeur".to_string(),
            formula: 21.0.into(),
        })
    }),
    ("a variable by its own", &[14], |part| {
        Operation::Variable(VariableChange::Added {
            name: "double".to_string(),
            formula: Formula::Variable(largeur(part)),
        })
    }),
];

#[test]
fn what_rests_on_each_operation_is_what_names_something_of_it() {
    let made = all_done();
    let every = task(&made, 0);
    for (what, on, does) in RESTS {
        let mut part = made.clone();
        let operation = does(&part);
        let number = by_hand(&mut part, operation);
        for (when, part) in [("live", &part), ("opened again", &reopened(&part))] {
            let stands_on = every.iter().copied();
            let stands_on =
                stands_on.filter(|one| part.resting_on(&set(&[*one])).contains(&number));
            assert_eq!(stands_on.collect::<Vec<_>>(), on, "{what}, {when}");
            let expected = match on.is_empty() {
                true => vec![],
                false => vec![number],
            };
            assert_eq!(part.resting_on(&every), expected, "{what}, {when}");
        }
        assert!(part.undo(), "{what}");
        assert!(part.resting_on(&every).is_empty(), "{what}, undone");
    }
    assert!(made.resting_on(&set(&[13])).is_empty(), "its section");
    assert_eq!(made.resting_on(&set(&[14])), [15], "its variable");
    assert_eq!(made.resting_on(&set(&[7])), [11, 15], "its line");
    assert_eq!(made.resting_on(&set(&[7, 11])), [15], "and its pattern");
}

/// Those kept, and what they cannot hold without.
const NEEDED: [(&[u32], &[u32]); 12] = [
    (&[], &[]),
    (&[4], &[]),
    (&[6], &[4]),
    (&[10], &[4, 5]),
    (&[11], &[4, 6, 7]),
    (&[13], &[]),
    (&[14], &[]),
    (&[15], &[4, 7, 14]),
    (&[6, 13, 15], &[4, 7, 14]),
    (&[12], &[4, 5, 6, 7, 8, 9, 10, 11, 14, 15]),
    (&[16], &[4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 15]),
    (&[17], &[4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 15, 16]),
];

#[test]
fn what_a_line_kept_cannot_hold_without_is_kept_with_it() {
    let part = all_done();
    for part in [&part, &reopened(&part)] {
        let every = task(part, 0);
        for (kept, needed) in NEEDED {
            assert_eq!(part.needed_by(&set(kept), &every), set(needed), "{kept:?}");
        }
        assert_eq!(part.needed_by(&set(&[3]), &every), set(&[]), "the plate");
        let but_the_circle = &every - &set(&[6]);
        let needed = part.needed_by(&set(&[11]), &but_the_circle);
        assert_eq!(needed, set(&[4, 7]), "of what is asked about alone");
    }
}

#[test]
fn what_is_needed_through_the_user_s_work_is_kept_too() {
    let line_from = |part: &PartDocument, x: f64, y: f64| Operation::AddSegment {
        sketch: 1,
        start: PointRef::Existing(point_at(part, 1, x, y)),
        end: PointRef::New(DVec2::new(x + 20.0, y + 50.0)),
        construction: false,
    };
    let mut part = a_plate();
    by_hand(&mut part, a_sketch());
    holds(&mut part, 1);
    let first = by_a_model(&mut part, a_line_at(1, 100.0));
    let beside = by_a_model(&mut part, a_line_at(1, 120.0));
    let from_it = line_from(&part, 30.0, 100.0);
    by_hand(&mut part, from_it);
    let from_the_user_s = line_from(&part, 50.0, 150.0);
    let last = by_a_model(&mut part, from_the_user_s);
    part.release(THE_MODEL);
    assert_eq!(task(&part, 0), set(&[first, beside, last]), "the fixture");

    assert_eq!(
        part.needed_by(&set(&[last]), &task(&part, 0)),
        set(&[first])
    );
}

#[test]
fn the_part_is_then_as_if_the_rest_had_never_been_done() {
    let goes_on = |part: &mut PartDocument| {
        by_hand(part, a_circle(0, (10.0, 15.0), 2.0));
    };
    for (kept, needed) in NEEDED {
        let what = format!("{kept:?} kept");
        let mut before = all_done();
        goes_on(&mut before);
        let all_kept = &set(kept) | &set(needed);
        let mut alone = with_done(&all_kept);
        goes_on(&mut alone);
        let mut part = before.clone();
        let going = going_but_for(&part, &set(kept));

        assert_eq!(part.take_back(&going), Ok(()), "{what}");

        assert_eq!(part.version(), before.version() + 1, "{what}");
        assert_eq!(standing(&part), standing(&alone), "{what}");
        assert!(part.broken_steps().is_empty(), "{what}");
        for mut part in [reopened(&part), part] {
            assert_eq!(standing(&part), standing(&alone), "{what}");
            let whole = task(&part, 0);
            assert_eq!(whole, task(&before, 0), "{what}: still one task");
            assert_eq!(part.put_back(&whole), Ok(()), "{what}");
            assert_eq!(part.history, before.history, "{what}, put back");
            assert_eq!(standing(&part), standing(&before), "{what}, put back");
        }
    }
}

#[test]
fn taken_back_in_two_times_it_is_put_back_whole() {
    let before = all_done();
    let mut part = before.clone();
    let rest = going_but_for(&part, &set(&[6, 13]));
    assert_eq!(part.take_back(&rest), Ok(()));
    let shown = "1 2 3 [4 -5 6 -7 -8 -9 -10 -11 -12 -14 -15 -16 -17]+";
    assert_eq!(listed(&part).replace('*', ""), shown);
    let of_the_rest = part.needed_by(&set(&[6, 12]), &task(&part, 0));
    assert_eq!(of_the_rest, set(&[4]), "what is out needs nothing");

    assert_eq!(part.take_back(&set(&[13])), Ok(()), "one more");
    assert!(part.sections().is_empty());
    let mut again = reopened(&part);
    for part in [&mut part, &mut again] {
        assert!(!part.redo(), "it is no redo");
        let whole = task(part, 0);
        assert_eq!(part.put_back(&whole), Ok(()));
        assert_eq!(part.history, before.history);
        assert_eq!(standing(part), standing(&before));
        assert_eq!(part.put_back(&whole), Err(NotMoved::Nothing));
    }
}

/// Those of [`RESTS`] that no longer hold without what the model did: what was
/// written from its variable keeps its value, and what changed one of its own
/// has nothing left to change.
const BROKEN_WITHOUT: [&str; 8] = [
    "a line from an end of its line",
    "a size on its circle",
    "a point on its arc",
    "a point on its ellipse",
    "its circle seen from its line",
    "its circle raised",
    "a drawing on its matter",
    "an edge of its matter",
];

/// The same done by the user, or by another model in a task of its own.
fn done_next(part: &mut PartDocument, does: Does, by_another_task: bool) -> u32 {
    let operation = does(part);
    if !by_another_task {
        return by_hand(part, operation);
    }
    assert_eq!(part.hold(Holder(2), Hold::WholePart), Ok(()));
    let number = as_that_model(part, Holder(2), |copy| by_hand(copy, operation));
    part.release(Holder(2));
    assert_eq!(task(part, 1), set(&[number]), "the fixture");
    number
}

fn is_told_broken(part: &PartDocument, number: u32) -> bool {
    let adrift = (0..part.sketches().len())
        .any(|sketch| part.step_of_sketch(sketch) == Some(number) && part.is_adrift(sketch));
    adrift || part.broken_steps().contains(&number)
}

#[test]
fn the_user_s_work_is_broken_all_the_same_or_kept_with_what_it_rests_on() {
    for (what, on, does) in RESTS.into_iter().skip(1) {
        for by_another_task in [false, true] {
            let what = format!("{what}, by another task: {by_another_task}");
            let mut before = all_done();
            let number = done_next(&mut before, does, by_another_task);
            let resting = before.resting_on(&task(&before, 0));
            assert_eq!(resting, [number], "{what}: the fixture");

            let mut part = before.clone();
            let whole = task(&part, 0);
            assert_eq!(part.take_back_all_the_same(&whole), Ok(()), "{what}");
            assert_eq!(part.version(), before.version() + 1, "{what}");
            let mut again = reopened(&part);
            assert_eq!(standing(&again), standing(&part), "{what}, opened again");
            for part in [&mut part, &mut again] {
                assert!(in_effect(part).contains(&number), "{what}: it stays");
                if BROKEN_WITHOUT.iter().any(|one| what.starts_with(one)) {
                    assert!(is_told_broken(part, number), "{what}: not said broken");
                }
                assert_eq!(
                    part.take_back_all_the_same(&whole),
                    Err(NotMoved::Nothing),
                    "{what}"
                );
                assert_eq!(part.put_back(&whole), Ok(()), "{what}");
                assert_eq!(part.history, before.history, "{what}, put back");
                assert_eq!(standing(part), standing(&before), "{what}, put back");
                assert!(!is_told_broken(part, number), "{what}, put back");
            }

            let mut part = before.clone();
            let going = going_but_for(&part, &set(&[number]));
            assert!(
                going.is_disjoint(&set(on)),
                "{what}: it rests on {on:?}, and {going:?} go"
            );
            assert!(going.contains(&17), "{what}: nothing rests on the last");
            assert_eq!(part.take_back(&going), Ok(()), "{what}, kept");
            assert!(!is_told_broken(&part, number), "{what}, kept");
            assert_eq!(part.put_back(&whole), Ok(()), "{what}, kept");
            assert_eq!(part.history, before.history, "{what}, kept, put back");
        }
    }
}

#[test]
fn ctrl_z_takes_back_what_was_broken_and_the_task_still_comes_back() {
    let made = all_done();
    let mut part = made.clone();
    let taller = raised(&part, ITS, (100.0, 5.0), 30.0);
    let number = by_hand(&mut part, taller);
    let before = part.clone();
    let whole = task(&part, 0);
    assert_eq!(part.take_back_all_the_same(&whole), Ok(()));
    assert_eq!(part.broken_steps(), set(&[number]));

    assert!(part.undo(), "the user's extrusion");
    assert!(part.broken_steps().is_empty());
    assert_eq!(standing(&part), standing(&a_plate()));
    assert_eq!(part.put_back(&whole), Ok(()));
    assert_eq!(standing(&part), standing(&made));
    assert!(part.redo(), "the user's extrusion");
    assert_eq!(standing(&part), standing(&before));
}

#[test]
fn what_is_held_is_not_taken_back_all_the_same() {
    let mut part = all_done();
    by_hand(&mut part, a_line_at(ITS, 50.0));
    assert_eq!(part.hold(Holder(2), Hold::Step(4)), Ok(()));
    let before = part.clone();
    let whole = task(&part, 0);

    assert_eq!(part.take_back_all_the_same(&whole), Err(NotMoved::Held));

    assert_eq!(part.take_held_off().map(|off| off.by), Some(Holder(2)));
    assert_eq!(part.history, before.history);
    assert_eq!(part.version(), before.version());
    assert_eq!(part.resting_on(&whole).len(), 1, "read, held or not");
    assert!(part.take_held_off().is_none(), "nothing was refused");
}

fn erased(sketch: usize, selection: &[Selection]) -> Operation {
    larissa_part::erasure_of(sketch, selection).expect("something to erase")
}

fn line_at(part: &PartDocument, sketch: usize, x: f64, y: f64) -> Selection {
    Selection::Element(Element::Segment(segment_at(part, sketch, x, y)))
}

/// The ends of the lines of 30 from the left edge at those heights.
fn ends_at(part: &PartDocument, sketch: usize, heights: &[f64]) -> Vec<PointId> {
    let ends = heights.iter().flat_map(|y| [(0.0, *y), (30.0, *y)]);
    ends.map(|(x, y)| point_at(part, sketch, x, y)).collect()
}

fn moved(sketch: usize, points: Vec<PointId>) -> Operation {
    Operation::MoveMany {
        sketch,
        points,
        by: DVec2::new(3.0, 7.0),
    }
}

fn turned_about_the_origin(sketch: usize, points: Vec<PointId>) -> Operation {
    Operation::TurnShape {
        sketch,
        points,
        about: DVec2::ZERO,
        angle: 0.3,
    }
}

fn as_long_as_the_user_s(part: &PartDocument) -> Constraint {
    Constraint::Equal {
        first: segment_at(part, ITS, 15.0, 100.0),
        second: segment_at(part, ITS, 15.0, 120.0),
    }
}

/// The user's: the plate, then sketch 2 with a line, at 100, and a rectangle, 4
/// to 6. The model's, in it: a line at 120, its size, a rule on it, and the corner
/// of the rectangle rounded, 7 to 10.
fn among_the_user_s_lines(with_the_model_s: bool) -> PartDocument {
    let mut part = a_plate();
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_line_at(ITS, 100.0));
    by_hand(&mut part, a_rectangle(ITS, (60.0, 0.0), (80.0, 10.0)));
    if !with_the_model_s {
        return part;
    }
    holds(&mut part, 4);
    by_a_model(&mut part, a_line_at(ITS, 120.0));
    let line = segment_at(&part, ITS, 15.0, 120.0);
    let size = Operation::SetDimension {
        sketch: ITS,
        target: DimensionTarget::Length(line),
        value: 30.0.into(),
        placement: None,
    };
    by_a_model(&mut part, size);
    let alike = Operation::Constrain {
        sketch: ITS,
        constraint: as_long_as_the_user_s(&part),
    };
    by_a_model(&mut part, alike);
    let corner = Operation::Fillet {
        sketch: ITS,
        corners: vec![Corner::At(point_at(&part, ITS, 60.0, 0.0))],
        radius: 2.0.into(),
        construction: false,
    };
    by_a_model(&mut part, corner);
    part.release(THE_MODEL);
    assert_eq!(task(&part, 0), set(&[7, 8, 9, 10]), "the fixture");
    part
}

type DoneAlone = fn(&PartDocument) -> Option<Operation>;

/// What the user does to theirs and to the model's in one go; and to what is left
/// of it where the model did nothing.
const DONE_TO_THE_REST: [(&str, Does, DoneAlone); 9] = [
    (
        "two lines erased",
        |part| {
            let both = [100.0, 120.0].map(|y| line_at(part, ITS, 15.0, y));
            erased(ITS, &both)
        },
        |part| Some(erased(ITS, &[line_at(part, ITS, 15.0, 100.0)])),
    ),
    (
        "its line erased",
        |part| erased(ITS, &[line_at(part, ITS, 15.0, 120.0)]),
        |_| None,
    ),
    (
        "its size erased",
        |part| {
            let line = segment_at(part, ITS, 15.0, 120.0);
            erased(ITS, &[Selection::Dimension(DimensionTarget::Length(line))])
        },
        |_| None,
    ),
    (
        "its rule erased",
        |part| erased(ITS, &[Selection::Rule(as_long_as_the_user_s(part))]),
        |_| None,
    ),
    (
        "two lines moved",
        |part| moved(ITS, ends_at(part, ITS, &[100.0, 120.0])),
        |part| Some(moved(ITS, ends_at(part, ITS, &[100.0]))),
    ),
    (
        "its line moved whole",
        |part| moved(ITS, ends_at(part, ITS, &[120.0])),
        |_| None,
    ),
    (
        "two lines turned",
        |part| turned_about_the_origin(ITS, ends_at(part, ITS, &[100.0, 120.0])),
        |part| Some(turned_about_the_origin(ITS, ends_at(part, ITS, &[100.0]))),
    ),
    (
        "its fillet taken off",
        |_| erased(ITS, &[Selection::Cut(CornerCutId(0))]),
        |_| None,
    ),
    (
        "its fillet taken off and a line erased, in one gesture",
        |part| {
            let line = line_at(part, ITS, 15.0, 100.0);
            let gesture = erased(ITS, &[Selection::Cut(CornerCutId(0)), line]);
            assert!(matches!(gesture, Operation::Gesture(_)), "the fixture");
            gesture
        },
        |part| Some(erased(ITS, &[line_at(part, ITS, 15.0, 100.0)])),
    ),
];

/// That operation of number `number` does not keep the task of the part, which
/// goes with no question, leaves what `alone` is, and comes back whole.
fn goes_with_no_question(before: &PartDocument, number: u32, alone: &PartDocument, what: &str) {
    let whole = task(before, 0);
    for before in [before, &reopened(before)] {
        assert_eq!(before.resting_on(&whole), [0_u32; 0], "{what}");
        for one in &whole {
            let on_it = before.resting_on(&set(&[*one]));
            assert!(!on_it.contains(&number), "{what}: on {one} alone");
        }
        let mut part = before.clone();
        assert_eq!(part.take_back(&whole), Ok(()), "{what}");
        assert!(in_effect(&part).contains(&number), "{what}: it stays");
        for part in [&part, &reopened(&part)] {
            assert!(!is_told_broken(part, number), "{what}: said broken");
            assert_eq!(standing(part), standing(alone), "{what}");
        }
        assert_eq!(part.put_back(&whole), Ok(()), "{what}");
        assert_eq!(part.history, before.history, "{what}, put back");
        assert_eq!(standing(&part), standing(before), "{what}, put back");
    }
}

#[test]
fn what_is_done_to_the_rest_rests_on_nothing_it_names() {
    let mut wrong = Vec::new();
    for (what, does, does_alone) in DONE_TO_THE_REST {
        for by_another_task in [false, true] {
            let mut before = among_the_user_s_lines(true);
            let number = done_next(&mut before, does, by_another_task);
            let mut alone = among_the_user_s_lines(false);
            if let Some(operation) = does_alone(&alone) {
                by_hand(&mut alone, operation);
            }
            let what = format!("{what}, by another task: {by_another_task}");
            let holds = || goes_with_no_question(&before, number, &alone, &what);
            if catch_unwind(AssertUnwindSafe(holds)).is_err() {
                wrong.push(what.clone());
            }
        }
    }
    assert!(wrong.is_empty(), "rests on the task: {wrong:#?}");
}

/// The same with nothing of the user's in the drawing, which goes with the task.
const DONE_IN_ITS_DRAWING: [(&str, Does); 5] = [
    ("two of its shapes erased", |part| {
        let arc = Selection::Element(Element::Arc(ArcId(0)));
        erased(ITS, &[line_at(part, ITS, 120.0, 0.0), arc])
    }),
    ("two of its shapes moved", |part| {
        let ends = [(130.0, 0.0), (100.0, 5.0)];
        moved(ITS, ends.map(|(x, y)| point_at(part, ITS, x, y)).to_vec())
    }),
    ("two of its points turned", |part| {
        let ends = [(130.0, 0.0), (100.0, 5.0)];
        let ends = ends.map(|(x, y)| point_at(part, ITS, x, y));
        turned_about_the_origin(ITS, ends.to_vec())
    }),
    ("its fillet taken off", |_| {
        erased(ITS, &[Selection::Cut(CornerCutId(0))])
    }),
    ("its fillet and its arc erased", |_| {
        let arc = Selection::Element(Element::Arc(ArcId(0)));
        erased(ITS, &[Selection::Cut(CornerCutId(0)), arc])
    }),
];

#[test]
fn what_is_done_in_a_drawing_that_goes_rests_on_nothing_either() {
    let mut wrong = Vec::new();
    for (what, does) in DONE_IN_ITS_DRAWING {
        let mut before = all_done();
        let number = done_next(&mut before, does, false);
        let holds = || goes_with_no_question(&before, number, &a_plate(), what);
        if catch_unwind(AssertUnwindSafe(holds)).is_err() {
            wrong.push(what);
        }
    }
    assert!(wrong.is_empty(), "rests on the task: {wrong:#?}");
}
