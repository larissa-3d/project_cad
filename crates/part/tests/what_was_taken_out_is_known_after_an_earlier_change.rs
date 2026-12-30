//! What a model did and the user took out is known when it is done again, though
//! an earlier step was changed since and what it names has other numbers.
//!
//! The Done when of #1371 is transcribed in
//! `crates/mcp/tests/what_the_user_undid_is_not_done_again.rs`. Here, of a part
//! live, saved and opened from its history, or put away and opened from what it
//! showed, before the change as after it:
//! - `what_was_taken_out_is_known_whatever_changed_beneath_it`, and what is like
//!   it on another thing is not taken for it
//! - `a_size_taken_out_is_known_once_a_line_laid_before_its_own_is_too`: what
//!   moves the numbers is then that something else went out
//! - `what_has_its_numbers_now_is_another_thing`: sent as it was recorded
//! - `a_part_with_nothing_to_say_of_it_is_written_as_before`: the entries of the
//!   index are those of the application before #1371, unless what was taken out
//!   names otherwise since
//!
//! The orders nobody thought of are in `two_at_work_in_any_order.rs`.

mod a_change_beneath;
mod blocks;
mod two_at_work;

use std::collections::BTreeSet;

use a_change_beneath::{
    Block, Side, a_blend, a_block, a_circle_goes, a_sketch_at, a_sketch_below, edge_between,
    put_away_and_opened,
};
use blocks::a_circle;
use glam::{DVec2, DVec3};
use larissa_part::history::BlendShape;
use larissa_part::{Operation, PartDocument};
use larissa_sketch::DimensionTarget;
use serde_json::Value;
use two_at_work::{
    a_line_at, a_sketch, an_empty_part, as_the_model, by_a_model, by_hand, entry, reopened, saved,
    segment_at, the_model_undoes,
};

/// Done by whoever, on what stands at a place: the numbers are read there.
type Does = fn(&mut PartDocument);

type Opens = fn(&PartDocument) -> PartDocument;
type TakesOut = fn(&mut PartDocument, &BTreeSet<u32>);

struct Case {
    what: &'static str,
    made: fn() -> PartDocument,
    does: Does,
    /// The user changes an earlier step.
    changes: Does,
    /// Like what was done, on another thing.
    another: Does,
}

fn first() -> Block {
    Block::new((0.0, 0.0, 0.0), (40.0, 30.0, 10.0))
}

fn second() -> Block {
    Block::new((100.0, 0.0, 0.0), (40.0, 30.0, 10.0))
}

fn two_blocks() -> PartDocument {
    let mut part = an_empty_part();
    for block in [first(), second()] {
        let sketch = a_sketch_below(&mut part);
        a_block(&mut part, sketch, &block);
    }
    part
}

fn drills_the_first(part: &mut PartDocument) {
    by_hand(part, a_circle(0, (20.0, 15.0), 3.0));
}

fn two_blocks_the_first_drilled() -> PartDocument {
    let mut part = two_blocks();
    drills_the_first(&mut part);
    part
}

fn chamfers(part: &mut PartDocument, block: &Block, sides: [Side; 2]) {
    let edge = edge_between(part.body(), block, sides);
    by_hand(part, a_blend(vec![edge], BlendShape::Chamfer, 1.0));
}

fn a_circle_on_the_top_of(part: &mut PartDocument, block: &Block) {
    let middle = block.low + block.size * DVec3::new(0.4, 0.4, 1.0);
    let sketch = a_sketch_at(part, middle, Side::Top);
    by_hand(part, a_circle(sketch, (4.0, 6.0), 2.0));
}

/// The heights of the two lines the user draws after one of the model's.
const SIZED: f64 = 100.0;
const BESIDE: f64 = 120.0;

/// The model's line is the second thing done.
fn a_line_of_the_model_s_and_two_lines() -> PartDocument {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch());
    by_a_model(&mut part, a_line_at(0, 0.0));
    for height in [SIZED, BESIDE] {
        by_hand(&mut part, a_line_at(0, height));
    }
    part
}

fn takes_the_first_line_back(part: &mut PartDocument) {
    assert_eq!(part.take_back(&BTreeSet::from([2])), Ok(()));
}

fn sizes_the_line_at(part: &mut PartDocument, height: f64) {
    let size = Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Length(segment_at(part, 0, 15.0, height)),
        value: 44.0.into(),
        placement: Some(DVec2::new(15.0, 130.0)),
    };
    by_hand(part, size);
}

const EACH: [Case; 3] = [
    Case {
        what: "a chamfer, a block before it drilled",
        made: two_blocks,
        does: |part| chamfers(part, &second(), [Side::Top, Side::Front]),
        changes: drills_the_first,
        another: |part| chamfers(part, &second(), [Side::Top, Side::Right]),
    },
    Case {
        what: "a chamfer, a block before it no longer drilled",
        made: two_blocks_the_first_drilled,
        does: |part| chamfers(part, &second(), [Side::Top, Side::Front]),
        changes: |part| a_circle_goes(part, 0, (20.0, 15.0)),
        another: |part| chamfers(part, &first(), [Side::Top, Side::Front]),
    },
    Case {
        what: "a circle on a face, a block before it drilled",
        made: two_blocks,
        does: |part| a_circle_on_the_top_of(part, &second()),
        changes: drills_the_first,
        another: |part| a_circle_on_the_top_of(part, &first()),
    },
];

const A_SIZE: Case = Case {
    what: "a size, a line laid before its own taken back",
    made: a_line_of_the_model_s_and_two_lines,
    does: |part| sizes_the_line_at(part, SIZED),
    changes: takes_the_first_line_back,
    another: |part| sizes_the_line_at(part, BESIDE),
};

/// How the part is gone on with.
const OPENED: [(&str, Opens); 3] = [
    ("live", PartDocument::clone),
    ("saved and opened", reopened),
    ("put away and opened", put_away_and_opened),
];

/// The user takes out all the model did, by its lines or by a click before it,
/// which what they do next leaves for good.
const TAKES_OUT: [(&str, TakesOut); 2] = [
    ("taken back", |part, done| {
        assert_eq!(part.take_back(done), Ok(()));
    }),
    ("clicked away", |part, done| {
        let first = done.first().expect("something was done");
        let place = part.history.position_of(*first).expect("in the list");
        part.rewind_to(place);
    }),
];

/// The model does that, and says by which numbers.
fn done_by_the_model(part: &mut PartDocument, does: Does) -> BTreeSet<u32> {
    let since = part.history.mark();
    as_the_model(part, does);
    (since..part.history.next_number()).collect()
}

/// What of the user's undoing the model would do again by that.
fn again(part: &PartDocument, does: Does) -> Option<u32> {
    let mut tried = part.clone();
    let done = done_by_the_model(&mut tried, does);
    tried.does_again(*done.first().expect("something was done"))
}

fn done_then_taken_out(case: &Case, takes_out: TakesOut) -> (PartDocument, BTreeSet<u32>) {
    let mut part = (case.made)();
    let done = done_by_the_model(&mut part, case.does);
    assert!(part.broken_steps().is_empty(), "{}: the fixture", case.what);
    takes_out(&mut part, &done);
    (part, done)
}

/// Whichever way it was taken out, and the part opened before the change and after.
fn is_known_and_nothing_else_is(case: &Case) {
    let mut wrong = Vec::new();
    for (way, takes_out) in TAKES_OUT {
        let (part, done) = done_then_taken_out(case, takes_out);
        for (before, opens) in OPENED {
            let mut part = opens(&part);
            (case.changes)(&mut part);
            for (after, opens) in OPENED {
                let part = opens(&part);
                let when = format!("{way}: {before}, changed, {after}");
                if again(&part, case.does).is_none_or(|out| !done.contains(&out)) {
                    wrong.push(format!("not known, {when}"));
                }
                if again(&part, case.another).is_some() {
                    wrong.push(format!("another taken for it, {when}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", case.what, wrong.join("\n"));
}

#[test]
fn what_was_taken_out_is_known_whatever_changed_beneath_it() {
    EACH.iter().for_each(is_known_and_nothing_else_is);
}

#[test]
fn a_size_taken_out_is_known_once_a_line_laid_before_its_own_is_too() {
    is_known_and_nothing_else_is(&A_SIZE);
}

/// What the model recorded, as the list holds it.
fn recorded(part: &PartDocument, done: &BTreeSet<u32>) -> Vec<Operation> {
    let listed = done.iter().map(|number| {
        let place = part.history.position_of(*number).expect("in the list");
        part.history.operations()[place].clone()
    });
    listed.collect()
}

#[test]
fn what_has_its_numbers_now_is_another_thing() {
    for case in EACH.iter().chain([&A_SIZE]) {
        let (mut part, done) = done_then_taken_out(case, TAKES_OUT[0].1);
        let was = recorded(&part, &done);
        (case.changes)(&mut part);

        let mut tried = part.clone();
        let now = done_by_the_model(&mut tried, case.does);
        assert_ne!(recorded(&tried, &now), was, "{}: the fixture", case.what);

        let since = part.history.mark();
        as_the_model(&mut part, |part| {
            was.into_iter().for_each(|operation| {
                part.apply(operation);
            });
        });
        assert_eq!(part.does_again(since), None, "{}", case.what);
    }
}

/// The entries of the index, but for those nothing is written of.
fn entries(part: &PartDocument) -> BTreeSet<String> {
    let index = entry(&saved(part), "design/history.json");
    let index: Value = serde_json::from_str(&index).expect("JSON");
    let entries = index.as_object().expect("the entries of the index");
    entries.keys().cloned().collect()
}

fn written(which: &[&str]) -> BTreeSet<String> {
    let always = [
        "applied",
        "last_operation_number",
        "last_sketch_number",
        "steps",
    ];
    let all = always.iter().chain(which);
    all.map(|name| name.to_string()).collect()
}

#[test]
fn a_part_with_nothing_to_say_of_it_is_written_as_before() {
    for case in EACH.iter().chain([&A_SIZE]) {
        let what = case.what;
        let mut by_the_user = (case.made)();
        let made = entries(&by_the_user);
        let is_known = made.is_subset(&written(&["by_a_model", "tasks"]));
        assert!(is_known, "{what}: {made:?}");
        (case.does)(&mut by_the_user);
        assert!(by_the_user.undo());
        assert_eq!(entries(&by_the_user), made, "{what}: undone");

        let mut left_in = (case.made)();
        done_by_the_model(&mut left_in, case.does);
        let marked = written(&["by_a_model", "tasks"]);
        assert_eq!(entries(&left_in), marked, "{what}");
        (case.changes)(&mut left_in);
        let changed = entries(&left_in);
        assert!(!changed.contains("taken_out"), "{what}: in effect");

        let mut undone_by_it = (case.made)();
        done_by_the_model(&mut undone_by_it, case.does);
        assert!(the_model_undoes(&mut undone_by_it));
        (case.changes)(&mut undone_by_it);
        let changed = entries(&undone_by_it);
        assert!(!changed.contains("taken_out"), "{what}: by the model");

        let (mut taken_out, done) = done_then_taken_out(case, TAKES_OUT[0].1);
        let unmoved = entries(&taken_out);
        assert!(!unmoved.contains("taken_out"), "{what}: nothing moved");
        (case.changes)(&mut taken_out);
        assert_eq!(taken_out.put_back(&done), Ok(()));
        let back = entries(&taken_out);
        assert!(!back.contains("taken_out"), "{what}: put back");
    }

    let (mut moved, _) = done_then_taken_out(&EACH[0], TAKES_OUT[0].1);
    (EACH[0].changes)(&mut moved);
    assert!(entries(&moved).contains("taken_out"), "it is told then");
}
