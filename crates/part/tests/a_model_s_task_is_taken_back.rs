//! What a model did in one task is taken back whole by the user, and put back.
//!
//! #1436, slice 2; its Done when is transcribed in `each_undoes_their_own.rs`,
//! and what a task is in `a_model_s_task_is_one_block.rs`.
//!
//! - the part is then what it would be without it, and once put back what it
//!   was; what the user goes on doing meanwhile stays —
//!   `a_task_taken_back_was_never_done_and_put_back_is_as_it_was`
//! - `what_the_model_undid_itself_does_not_come_with_its_task`
//! - nor does it once its task is taken back, by the model's redo, its
//!   `go_back_to_step` or a click of the user's; put back, it is the model's to
//!   redo again — `a_piece_the_model_had_undone_stays_out_with_its_task`
//! - Ctrl+Z before and after: each has its own, and neither moves the other —
//!   `undo_and_redo_leave_a_task_taken_back_where_it_is`
//! - nor does a click in the list —
//!   `a_click_in_the_list_does_not_bring_a_task_back`; and one on the line the
//!   part stands at changes nothing —
//!   `a_click_on_the_line_the_part_stands_at_changes_nothing`
//! - with something of the user's resting on it, or of another task's: refused,
//!   nothing done, naming it — `what_rests_on_a_task_keeps_it_and_is_named`; the
//!   question asked then, and some of a task kept, in
//!   `a_part_of_a_model_s_task_is_kept.rs`
//! - what does not rest on it, though it comes after —
//!   `what_only_comes_after_a_task_does_not_keep_it`
//! - held, or under what is held: refused as an undo is, before anything rests on
//!   it is said — `a_task_under_a_hold_is_not_taken_back`
//! - a variable whose name was taken since —
//!   `a_variable_whose_name_was_taken_is_not_put_back`
//! - two tasks — `each_task_goes_and_comes_by_itself`
//! - what the model does next is another task, with no hold too: taking one back
//!   is something the user did — `a_task_taken_back_takes_nothing_more_in`
//! - `the_file_keeps_a_task_taken_back`
//!
//! The names asserted, on `PartDocument`:
//! ```text
//! take_back(&mut self, operations: &BTreeSet<u32>) -> Result<(), NotMoved>
//! put_back(&mut self, operations: &BTreeSet<u32>) -> Result<(), NotMoved>
//! pub enum NotMoved {
//!     Nothing,             // nothing of it is in effect, or was taken back
//!     Held,                // by whom, `take_held_off` says
//!     RestedOn(Vec<u32>),  // operations in effect, in the order they were done:
//!                          // what names something of it, or breaks without it
//!     NameTaken(String),
//! }
//! ```
//! A set and not a task, for some of it to be kept. What `take_back` takes is
//! what is in effect; `put_back` brings that back and nothing else: not what the
//! model undid, nor what went out by a click. No redo brings it back, the user's
//! nor a model's. Each is one change of the version, and one refused is none.

mod blocks;
mod two_at_work;

use std::collections::BTreeSet;

use blocks::{
    a_circle, a_plate, a_plate_drilled_beside_the_user, a_rectangle, a_section, back_to, holds,
    listed, raised,
};
use glam::DVec3;
use larissa_part::history::{FaceAnchor, Line};
use larissa_part::{Formula, Hold, Holder, NotMoved, Operation, PartDocument, VariableChange};
use larissa_sketch::{DimensionTarget, Element, Selection, WorkPlane};
use two_at_work::{
    THE_MODEL, a_line_at, a_sketch, as_that_model, as_the_model, by_a_model, by_hand, in_effect,
    reopened, saved, segment_at, standing, the_model_redoes, the_model_undoes, version_in,
};

/// The operations of the task of that rank.
fn task(part: &PartDocument, rank: usize) -> BTreeSet<u32> {
    let task = part.history.tasks().get(rank).expect("a task of that rank");
    task.operations.iter().copied().collect()
}

fn takes_back(part: &mut PartDocument, rank: usize) -> Result<(), NotMoved> {
    let operations = task(part, rank);
    part.take_back(&operations)
}

fn puts_back(part: &mut PartDocument, rank: usize) -> Result<(), NotMoved> {
    let operations = task(part, rank);
    part.put_back(&operations)
}

type Does = fn(&mut PartDocument);

/// What the user has before the model comes, besides the plate: sketch 2, two
/// lines and a size on the first.
fn a_start() -> PartDocument {
    let mut part = a_plate();
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_line_at(1, 100.0));
    by_hand(&mut part, a_line_at(1, 110.0));
    let size = a_length(&part, (15.0, 100.0), 30.0);
    by_hand(&mut part, size);
    part
}

fn a_length(part: &PartDocument, middle: (f64, f64), value: impl Into<Formula>) -> Operation {
    Operation::SetDimension {
        sketch: 1,
        target: DimensionTarget::Length(segment_at(part, 1, middle.0, middle.1)),
        value: value.into(),
        placement: None,
    }
}

fn a_variable(name: &str) -> Operation {
    Operation::Variable(VariableChange::Added {
        name: name.to_string(),
        formula: 12.0.into(),
    })
}

/// What the user does while the model works, or once it is done: nothing of it
/// stands on the model's.
fn the_user_goes_on(part: &mut PartDocument) {
    let own = part.sketches().len();
    by_hand(part, a_sketch());
    by_hand(part, a_rectangle(own, (200.0, 0.0), (220.0, 10.0)));
    let slab = raised(part, own, (201.0, 1.0), 4.0);
    by_hand(part, slab);
    by_hand(part, a_line_at(1, 150.0));
    let size = a_length(part, (15.0, 150.0), 25.0);
    by_hand(part, size);
}

/// What each task does, and the step it holds.
fn what_tasks_do() -> Vec<(&'static str, u32, Does)> {
    vec![
        ("drills the plate", 1, |part| {
            by_a_model(part, a_circle(0, (10.0, 15.0), 5.0));
            by_a_model(part, a_circle(0, (30.0, 15.0), 2.0));
        }),
        ("draws among the user's", 4, |part| {
            by_a_model(part, a_line_at(1, 120.0));
            by_a_model(part, a_circle(1, (100.0, 100.0), 5.0));
        }),
        ("raises a drawing of its own", 3, |part| {
            let own = part.sketches().len();
            by_a_model(part, a_sketch());
            by_a_model(part, a_rectangle(own, (60.0, 0.0), (80.0, 10.0)));
            let block = raised(part, own, (61.0, 1.0), 20.0);
            by_a_model(part, block);
        }),
        ("erases what is the user's", 4, |part| {
            let line = segment_at(part, 1, 15.0, 110.0);
            let gone = [Selection::Element(Element::Segment(line))];
            let erased = larissa_part::erasure_of(1, &gone).expect("something to erase");
            by_a_model(part, erased);
        }),
        ("sizes by a variable of its own", 4, |part| {
            by_a_model(part, a_variable("largeur"));
            let variable = part.variables().live().last().expect("a variable").0;
            let size = a_length(part, (15.0, 110.0), Formula::Variable(variable));
            by_a_model(part, size);
        }),
        ("keeps a section", 1, |part| {
            by_a_model(part, a_section(-5.0));
        }),
    ]
}

/// The part with that task or without it; `meanwhile`, the user works before the
/// model lets go, and once more after.
fn worked_on(held: u32, works: Option<Does>, meanwhile: bool) -> PartDocument {
    let mut part = a_start();
    if let Some(works) = works {
        holds(&mut part, held);
        works(&mut part);
        part.release(THE_MODEL);
    }
    if meanwhile {
        the_user_goes_on(&mut part);
    }
    part
}

#[test]
fn a_task_taken_back_was_never_done_and_put_back_is_as_it_was() {
    for (what, held, works) in what_tasks_do() {
        for meanwhile in [false, true] {
            let what = format!("{what}, the user goes on: {meanwhile}");
            let before = worked_on(held, Some(works), meanwhile);
            let without = worked_on(held, None, meanwhile);
            assert_ne!(standing(&before), standing(&without), "{what}: the fixture");
            let mut part = before.clone();

            assert_eq!(takes_back(&mut part, 0), Ok(()), "{what}");

            assert_eq!(part.version(), before.version() + 1, "{what}");
            assert_eq!(standing(&part), standing(&without), "{what}");
            assert_eq!(standing(&reopened(&part)), standing(&without), "{what}");
            assert_eq!(takes_back(&mut part, 0), Err(NotMoved::Nothing), "{what}");
            assert_eq!(part.version(), before.version() + 1, "{what}, twice");

            let mut later = part.clone();
            assert_eq!(puts_back(&mut part, 0), Ok(()), "{what}");
            assert_eq!(standing(&part), standing(&before), "{what}, put back");
            assert_eq!(part.history, before.history, "{what}, put back");
            assert_eq!(puts_back(&mut part, 0), Err(NotMoved::Nothing), "{what}");

            by_hand(&mut later, a_line_at(1, 170.0));
            let (mut with_it, mut alone) = (before, without);
            by_hand(&mut with_it, a_line_at(1, 170.0));
            by_hand(&mut alone, a_line_at(1, 170.0));
            assert_eq!(standing(&later), standing(&alone), "{what}, worked on");
            assert_eq!(puts_back(&mut later, 0), Ok(()), "{what}, worked on");
            assert_eq!(
                standing(&later),
                standing(&with_it),
                "{what}, put back later"
            );
        }
    }
}

#[test]
fn what_the_model_undid_itself_does_not_come_with_its_task() {
    let mut part = a_plate();
    holds(&mut part, 1);
    by_a_model(&mut part, a_circle(0, (10.0, 15.0), 5.0));
    by_a_model(&mut part, a_circle(0, (20.0, 15.0), 3.0));
    by_hand(&mut part, a_sketch());
    assert!(the_model_undoes(&mut part));
    by_a_model(&mut part, a_circle(0, (30.0, 15.0), 2.0));
    by_a_model(&mut part, a_circle(0, (35.0, 15.0), 1.0));
    assert!(the_model_undoes(&mut part));
    part.release(THE_MODEL);
    assert_eq!(listed(&part), "1 2 [4 -5 7 -8] 3 6*");

    assert_eq!(takes_back(&mut part, 0), Ok(()));
    assert_eq!(listed(&part), "1 2 [-4 -5 -7 -8]+ 3 6*");
    assert_eq!(puts_back(&mut part, 0), Ok(()));
    assert_eq!(listed(&part), "1 2 [4 -5 7 -8] 3 6*");
}

#[test]
fn undo_and_redo_leave_a_task_taken_back_where_it_is() {
    let mut part = a_plate_drilled_beside_the_user();
    assert!(part.undo(), "the line of the user's");
    assert_eq!(takes_back(&mut part, 0), Ok(()));
    assert_eq!(listed(&part), "1 2 [-4 -6]+ 3 5* -7");
    assert!(!the_model_redoes(&mut part), "it is the user's to put back");
    assert!(part.redo(), "the user's line");
    assert_eq!(listed(&part), "1 2 [-4 -6]+ 3 5 7*");
    assert!(!part.redo(), "nothing else is redone");
    assert!(part.undo() && part.undo());
    assert_eq!(listed(&part), "1 2 [-4 -6]+ 3* -5 -7");
    assert_eq!(puts_back(&mut part, 0), Ok(()));
    assert_eq!(listed(&part), "1 2 [4 6] 3* -5 -7");
    assert!(part.redo() && part.redo(), "the user's own is still there");
    assert_eq!(listed(&part), "1 2 [4 6] 3 5 7*");

    // Undone under the model's, and taken back all the same.
    for _ in 0..5 {
        assert!(part.undo());
    }
    assert_eq!(listed(&part), "-1 -2 [4 6*] -3 -5 -7");
    assert_eq!(takes_back(&mut part, 0), Ok(()));
    assert!(in_effect(&part).is_empty());
    while part.redo() {}
    assert_eq!(listed(&part), "1 2 [-4 -6]+ 3 5 7*");

    // What the user records leaves the task to be put back.
    assert!(part.undo());
    by_hand(&mut part, a_line_at(1, 130.0));
    assert_eq!(listed(&part), "1 2 [-4 -6]+ 3 5 8*");
    assert_eq!(puts_back(&mut part, 0), Ok(()));
    assert_eq!(listed(&part), "1 2 [4 6] 3 5 8*");
}

#[test]
fn a_click_in_the_list_does_not_bring_a_task_back() {
    let mut part = a_plate_drilled_beside_the_user();
    assert_eq!(takes_back(&mut part, 0), Ok(()));
    for (line, shown) in [(2, "1 2* [-4 -6]+ -3 -5 -7"), (7, "1 2 [-4 -6]+ 3 5 7*")] {
        let place = back_to(&part, line);
        part.stand_after(place);
        assert_eq!(listed(&part), shown, "a click on {line}");
    }

    let mut part = a_plate_drilled_beside_the_user();
    let place = back_to(&part, 2);
    part.stand_after(place);
    assert_eq!(
        takes_back(&mut part, 0),
        Err(NotMoved::Nothing),
        "out already"
    );
    assert_eq!(
        puts_back(&mut part, 0),
        Err(NotMoved::Nothing),
        "by a click"
    );
}

/// The plate, 1 to 3; the model holds sketch 1 and drills it by 4 and, once the
/// user drew 5 and 6, by 7, which it takes back itself.
fn a_plate_with_a_piece_undone() -> PartDocument {
    let mut part = a_plate();
    holds(&mut part, 1);
    by_a_model(&mut part, a_circle(0, (10.0, 15.0), 5.0));
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_line_at(1, 100.0));
    by_a_model(&mut part, a_circle(0, (30.0, 15.0), 2.0));
    assert!(the_model_undoes(&mut part));
    part.release(THE_MODEL);
    assert_eq!(listed(&part), "1 2 [4 -7] 3 5 6*");
    part
}

/// The model goes back, or forward again, to the line of that operation.
fn the_model_goes_to(part: &mut PartDocument, number: u32) {
    let lines: Vec<Line> = part.history.lines().collect();
    let is_there = |line: &&Line| part.history.number_at(line.position) == Some(number);
    let place = lines.iter().find(is_there).expect("its line").back_to;
    as_the_model(part, |copy| copy.rewind_to(place));
}

fn clicks_on(part: &mut PartDocument, line: u32) {
    let place = back_to(part, line);
    part.stand_after(place);
}

#[test]
fn a_piece_the_model_had_undone_stays_out_with_its_task() {
    const AS_IT_WAS: &str = "1 2 [-4 -7]+ 3 5 6*";
    let ways: [(&str, Does, &str); 6] = [
        (
            "the model's redo",
            |part| {
                the_model_redoes(part);
            },
            AS_IT_WAS,
        ),
        (
            "its go_back_to_step",
            |part| the_model_goes_to(part, 7),
            AS_IT_WAS,
        ),
        (
            "a click on the current line",
            |part| clicks_on(part, 6),
            AS_IT_WAS,
        ),
        (
            "a click back, then forward",
            |part| {
                clicks_on(part, 2);
                clicks_on(part, 6);
            },
            AS_IT_WAS,
        ),
        (
            "a click on the piece",
            |part| clicks_on(part, 7),
            "1 2* [-4 -7]+ -3 -5 -6",
        ),
        (
            "the user's redo",
            |part| {
                assert!(part.undo());
                while part.redo() {}
            },
            AS_IT_WAS,
        ),
    ];
    let before = a_plate_with_a_piece_undone();
    let whole = task(&before, 0);
    // What the application takes back is what is in effect alone.
    let in_effect_of_it = before.rest_of(before.history.tasks()[0].number, &BTreeSet::new());
    assert_eq!(in_effect_of_it, BTreeSet::from([4]), "the fixture");
    let mut wrong = Vec::new();
    for (taken, operations) in [("whole", &whole), ("what is in effect", &in_effect_of_it)] {
        let mut taken_back = before.clone();
        assert_eq!(taken_back.take_back(operations), Ok(()));
        assert_eq!(listed(&taken_back), AS_IT_WAS);
        for (opened, taken_back) in [("live", &taken_back), ("again", &reopened(&taken_back))] {
            for (way, does, shown) in ways {
                let mut part = taken_back.clone();
                does(&mut part);
                let reads = listed(&part);
                if reads != shown {
                    wrong.push(format!("{taken}, {opened}, {way}: {reads}"));
                }
            }
            let mut part = taken_back.clone();
            assert_eq!(part.put_back(&whole), Ok(()));
            assert_eq!(part.history, before.history, "{taken}, {opened}, put back");
            assert!(the_model_redoes(&mut part), "its own again");
            assert_eq!(listed(&part), "1 2 [4 7] 3 5 6*");
        }
    }
    assert!(wrong.is_empty(), "came back: {wrong:#?}");
}

#[test]
fn a_click_on_the_line_the_part_stands_at_changes_nothing() {
    let the_user_s_undone = || {
        let mut part = a_plate();
        by_hand(&mut part, a_sketch());
        by_hand(&mut part, a_line_at(1, 100.0));
        by_a_model(&mut part, a_circle(0, (30.0, 15.0), 2.0));
        assert!(part.undo());
        part
    };
    type Made = fn() -> PartDocument;
    let cases: [(&str, Made, u32, &str); 4] = [
        (
            "nothing out",
            a_plate_drilled_beside_the_user,
            7,
            "1 2 [4 6] 3 5 7*",
        ),
        (
            "the model undid one",
            a_plate_with_a_piece_undone,
            6,
            "1 2 [4 -7] 3 5 6*",
        ),
        (
            "the user undid one",
            the_user_s_undone,
            6,
            "1 2 3 4 -5 [6*]",
        ),
        (
            "and the task is taken back",
            || {
                let mut part = a_plate_with_a_piece_undone();
                assert_eq!(takes_back(&mut part, 0), Ok(()));
                part
            },
            6,
            "1 2 [-4 -7]+ 3 5 6*",
        ),
    ];
    let mut wrong = Vec::new();
    for (what, made, line, shown) in cases {
        let before = made();
        assert_eq!(listed(&before), shown, "{what}: the fixture");
        let mut part = before.clone();

        clicks_on(&mut part, line);

        if part.history != before.history || part.version() != before.version() {
            wrong.push(format!("{what}: {shown} became {}", listed(&part)));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Sketch 3 raised, on the plate, by the model that held the plate, 8 to 10.
fn a_block_of_the_model_s() -> PartDocument {
    worked_on(3, Some(what_tasks_do()[2].2), false)
}

fn on_the_face_met(part: &PartDocument, from: DVec3) -> Operation {
    let hit = part.body().ray_hit(from, DVec3::NEG_Z);
    let face = hit.expect("a face there").face;
    let flat = part.body().plane_of(face).expect("the top is flat");
    let plane = WorkPlane::from_face(&flat.corners, flat.normal, DVec3::Y);
    let on = Some(FaceAnchor { face, up: DVec3::Y });
    Operation::CreateSketch { plane, on }
}

#[test]
fn what_rests_on_a_task_keeps_it_and_is_named() {
    type Works = fn() -> PartDocument;
    let block = a_block_of_the_model_s;
    let sized: Works = || worked_on(4, Some(what_tasks_do()[4].2), false);
    let drawn: Works = || worked_on(4, Some(what_tasks_do()[1].2), false);
    type Rests = fn(&PartDocument) -> Operation;
    let cases: [(&str, Works, Rests); 6] = [
        ("an extrusion of its drawing", block, |part| {
            raised(part, 2, (61.0, 1.0), 30.0)
        }),
        ("a line in its drawing", block, |_| a_line_at(2, 50.0)),
        ("a drawing on its matter", block, |part| {
            on_the_face_met(part, DVec3::new(70.0, 5.0, 1000.0))
        }),
        ("its matter raised to another height", block, |part| {
            Operation::EditMatter {
                raised_by: 10,
                to: Box::new(raised(part, 2, (61.0, 1.0), 25.0)),
            }
        }),
        ("a size on its line", drawn, |part| {
            a_length(part, (15.0, 120.0), 40.0)
        }),
        ("a size by its variable", sized, |part| {
            let variable = part.variables().live().last().expect("a variable").0;
            a_length(part, (15.0, 100.0), Formula::Variable(variable))
        }),
    ];
    for (what, made, rests) in cases {
        for by_another_task in [false, true] {
            let mut part = made();
            let operation = rests(&part);
            let number = match by_another_task {
                false => by_hand(&mut part, operation),
                true => {
                    let held = part.hold(Holder(2), Hold::Step(4));
                    assert_eq!(held, Ok(()), "{what}: the fixture");
                    let number =
                        as_that_model(&mut part, Holder(2), |copy| by_hand(copy, operation));
                    part.release(Holder(2));
                    number
                }
            };
            let before = part.clone();

            let refused = takes_back(&mut part, 0);

            let what = format!("{what}, by another task: {by_another_task}");
            assert_eq!(refused, Err(NotMoved::RestedOn(vec![number])), "{what}");
            assert_eq!(part.history, before.history, "{what}");
            assert_eq!(part.version(), before.version(), "{what}");
            assert_eq!(standing(&part), standing(&before), "{what}");
        }
    }

    let mut part = block();
    let taller = raised(&part, 2, (61.0, 1.0), 30.0);
    by_hand(&mut part, taller);
    assert!(part.undo());
    assert_eq!(
        takes_back(&mut part, 0),
        Ok(()),
        "undone, it rests on nothing"
    );
}

#[test]
fn what_only_comes_after_a_task_does_not_keep_it() {
    // On the top of the plate, which the block is beside and was made before.
    let mut part = a_block_of_the_model_s();
    let beside = on_the_face_met(&part, DVec3::new(20.0, 15.0, 1000.0));
    by_hand(&mut part, beside);
    assert_eq!(takes_back(&mut part, 0), Ok(()));
    assert!(part.broken_steps().is_empty());
    assert!((0..part.sketches().len()).all(|sketch| !part.is_adrift(sketch)));

    // On the top of the plate the model drilled.
    let mut part = worked_on(1, Some(what_tasks_do()[0].2), false);
    let on_top = on_the_face_met(&part, DVec3::new(2.0, 2.0, 1000.0));
    by_hand(&mut part, on_top);
    let volume = a_plate().body().volume();
    assert!(part.body().volume() < volume - 1.0, "it is drilled");
    assert_eq!(takes_back(&mut part, 0), Ok(()));
    assert!((part.body().volume() - volume).abs() < 1e-6);
}

#[test]
fn a_task_under_a_hold_is_not_taken_back() {
    let mut part = a_block_of_the_model_s();
    let on_it = raised(&part, 2, (61.0, 1.0), 30.0);
    by_hand(&mut part, on_it);
    for (by, hold) in [
        (THE_MODEL, Hold::Step(8)),
        (Holder(2), Hold::Step(10)),
        (Holder(2), Hold::WholePart),
    ] {
        assert_eq!(part.hold(by, hold), Ok(()));
        let before = part.version();
        assert_eq!(takes_back(&mut part, 0), Err(NotMoved::Held), "{hold:?}");
        let held_off = part.take_held_off().expect("why");
        assert_eq!((held_off.by, held_off.hold), (by, hold));
        assert_eq!(part.version(), before, "{hold:?}");
        part.release(by);
    }
    assert!(matches!(
        takes_back(&mut part, 0),
        Err(NotMoved::RestedOn(_))
    ));

    let mut part = a_plate_drilled_beside_the_user();
    assert_eq!(takes_back(&mut part, 0), Ok(()));
    assert_eq!(part.hold(THE_MODEL, Hold::Step(1)), Ok(()));
    assert_eq!(puts_back(&mut part, 0), Err(NotMoved::Held));
    assert!(part.take_held_off().is_some());
    part.release(THE_MODEL);
    assert_eq!(part.hold(THE_MODEL, Hold::Step(5)), Ok(()));
    assert_eq!(puts_back(&mut part, 0), Ok(()), "beside what is held");
}

#[test]
fn a_variable_whose_name_was_taken_is_not_put_back() {
    let mut part = worked_on(4, Some(what_tasks_do()[4].2), false);
    assert_eq!(takes_back(&mut part, 0), Ok(()));
    by_hand(&mut part, a_variable("largeur"));
    let before = part.clone();

    let refused = puts_back(&mut part, 0);

    assert_eq!(refused, Err(NotMoved::NameTaken("largeur".to_string())));
    assert_eq!(part.history, before.history);
    assert_eq!(part.version(), before.version());
    assert!(part.undo(), "the user's variable");
    assert_eq!(puts_back(&mut part, 0), Ok(()));
}

#[test]
fn each_task_goes_and_comes_by_itself() {
    let mut part = a_plate_drilled_beside_the_user();
    assert_eq!(part.hold(Holder(2), Hold::Step(1)), Ok(()));
    as_that_model(&mut part, Holder(2), |copy| {
        by_hand(copy, a_circle(0, (20.0, 25.0), 1.0))
    });
    part.release(Holder(2));

    assert_eq!(takes_back(&mut part, 0), Ok(()));
    assert_eq!(listed(&part), "1 2 [-4 -6]+ [8] 3 5 7*");
    assert_eq!(takes_back(&mut part, 1), Ok(()));
    assert_eq!(listed(&part), "1 2 [-4 -6]+ [-8]+ 3 5 7*");
    assert_eq!(puts_back(&mut part, 0), Ok(()));
    assert_eq!(listed(&part), "1 2 [4 6] [-8]+ 3 5 7*");
}

#[test]
fn a_task_taken_back_takes_nothing_more_in() {
    let mut part = a_plate();
    by_a_model(&mut part, a_circle(0, (10.0, 15.0), 5.0));
    assert_eq!(takes_back(&mut part, 0), Ok(()));
    by_a_model(&mut part, a_circle(0, (30.0, 15.0), 2.0));
    assert_eq!(listed(&part), "1 2 3 [-4]+ [5*]");
    assert_eq!(puts_back(&mut part, 0), Ok(()));
    assert_eq!(listed(&part), "1 2 3 [4] [5*]");
}

#[test]
fn the_file_keeps_a_task_taken_back() {
    let mut part = a_plate_drilled_beside_the_user();
    assert_eq!(takes_back(&mut part, 0), Ok(()));
    assert_eq!(
        version_in(&saved(&part)),
        3,
        "an older application refuses it"
    );

    let mut again = reopened(&part);

    assert_eq!(listed(&again), "1 2 [-4 -6]+ 3 5 7*");
    assert_eq!(again.history, part.history);
    assert!(!again.redo(), "it is no redo");
    assert_eq!(puts_back(&mut again, 0), Ok(()));
    assert_eq!(listed(&again), "1 2 [4 6] 3 5 7*");
    assert_eq!(version_in(&saved(&again)), 1);
}
