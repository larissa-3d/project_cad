//! What a model does from its hold to its release is a task, and one block of
//! the history, which the list shows right after the step held.
//!
//! #1436, slice 2; its Done when is transcribed in `each_undoes_their_own.rs`.
//! Taking a task back is in `a_model_s_task_is_taken_back.rs`; the hold of a real
//! session, in `crates/mcp/tests/a_task_follows_its_hold.rs`; the block on the
//! screen, in `crates/app/tests/a_model_s_block_in_the_history.rs`.
//!
//! - what is a task, and where its block stands —
//!   `what_a_model_does_is_one_block_where_it_held`: with a hold, from the hold to
//!   its release; laid again without a release, the same hold goes on with its
//!   task, whatever joined it. With none, what is done until the user's next
//!   change, where it was done. The whole part held, one task at the end
//! - two holds on one step, two blocks, in the order they were begun; the block
//!   of a step that stands in a block comes after that whole one: none is cut
//! - two models, each its own — `two_models_have_each_their_block`
//! - what a model undid and replaced stays the same task —
//!   `a_task_keeps_its_number_whatever_leaves_it`
//! - `opened_again_the_blocks_are_the_same_and_go_on`: `tasks` says them in
//!   `design/history.json`, absent with none; it changes no version by itself
//! - a part from before the tasks, a history signed whole: a run of the model's is
//!   a task with no hold —
//!   `without_tasks_in_the_file_each_run_of_the_model_s_is_one`
//! - under a hold a model undoes and redoes what is of its task alone —
//!   `under_a_hold_undo_stays_in_the_task`
//! - a click on a line leaves in effect what the list shows down to it —
//!   `a_click_on_a_line_goes_by_what_the_list_shows`
//!
//! The names asserted, in `larissa_part::history`:
//! ```text
//! pub struct Task {
//!     pub number: u32,         // of its first operation, even once that one left
//!     pub after: Option<u32>,  // the step held; none without one
//!     pub operations: Vec<u32>,
//! }
//! History::tasks(&self) -> &[Task]        // in the order they were begun
//! pub enum Listed { Line(Line), Block(Block) }
//! pub struct Block {
//!     pub task: u32,
//!     pub lines: Vec<Line>,        // may be empty: a section has no line
//!     pub can_be_put_back: bool,   // something of it is out by `take_back`
//! }
//! History::listed(&self) -> Vec<Listed>   // the list as it is shown
//! PartDocument::stand_after(&mut self, place: usize)
//! ```
//! `lines()` stays in the order things were done, by which a model names a step,
//! and so does `rewind_to`, which its `go_back_to_step` uses. In `listed()` a
//! line keeps its number; `current` is the last line shown that is in effect, and
//! `back_to` is what `stand_after` takes: all that is shown down to the operation
//! before that place is in effect, but what was taken back; all after it is out,
//! undone by the user.
//!
//! The task goes with the hold: the copy a model works in, `copy_to_work_on_as`,
//! is of its task from the start, and `take_holds_of` keeps it for what comes
//! next. The application calls that one twice on a part that lands. `Held`, of `larissa_mcp`, keeps the two cases it has: its task goes
//! beside it.

mod blocks;
mod two_at_work;

use std::io::{Cursor, Read, Write};
use std::path::Path;

use blocks::{
    a_circle, a_plate, a_plate_drilled_beside_the_user, a_section, back_to, holds, listed,
};
use larissa_part::{Files, Hold, Holder, PartDocument};
use serde_json::Value;
use two_at_work::{
    OneFile, THE_MODEL, a_line_at, a_sketch, an_empty_part, as_that_model, as_the_model,
    by_a_model, by_hand, entry, in_effect, opened, reopened, saved, the_model_redoes,
    the_model_undoes, version_in,
};

const ANOTHER: Holder = Holder(2);

/// What is done after the plate, one letter each: `M` the model draws in sketch
/// 1, `U` the user in a sketch of their own, `S` the model keeps a section; `h`
/// the model holds sketch 1, `e` the extrusion, `w` the whole part, `r` it
/// releases; `m` it undoes.
fn after_the_plate(done: &str) -> PartDocument {
    let mut part = a_plate();
    goes_on(&mut part, done);
    part
}

fn goes_on(part: &mut PartDocument, done: &str) {
    for one in done.chars() {
        let next = f64::from(part.history.next_number());
        match one {
            'M' => {
                by_a_model(part, a_circle(0, (4.0 * next, 100.0), 1.0));
            }
            'S' => {
                by_a_model(part, a_section(next));
            }
            'U' => {
                by_hand(part, a_sketch());
            }
            'h' => holds(part, 1),
            'e' => holds(part, 3),
            'w' => assert_eq!(part.hold(THE_MODEL, Hold::WholePart), Ok(())),
            'r' => part.release(THE_MODEL),
            'm' => assert!(the_model_undoes(part), "{done}"),
            other => panic!("nothing is called {other}"),
        }
    }
}

type Found = (u32, Option<u32>, Vec<u32>);

fn tasks(part: &PartDocument) -> Vec<Found> {
    let each = part.history.tasks().iter();
    each.map(|task| (task.number, task.after, task.operations.clone()))
        .collect()
}

/// What is done, the list then, and the tasks.
type Case = (
    &'static str,
    &'static str,
    &'static [(u32, Option<u32>, &'static [u32])],
);

const ON_1: Option<u32> = Some(1);

const CASES: [Case; 15] = [
    ("", "1 2 3*", &[]),
    ("U", "1 2 3 4*", &[]),
    ("hMUMUr", "1 2 [4 6] 3 5 7*", &[(4, ON_1, &[4, 6])]),
    ("hMMr", "1 2 [4 5] 3*", &[(4, ON_1, &[4, 5])]),
    ("MM", "1 2 3 [4 5*]", &[(4, None, &[4, 5])]),
    (
        "MUM",
        "1 2 3 [4] 5 [6*]",
        &[(4, None, &[4]), (6, None, &[6])],
    ),
    ("wMMr", "1 2 3 [4 5*]", &[(4, None, &[4, 5])]),
    (
        "wMrwM",
        "1 2 3 [4] [5*]",
        &[(4, None, &[4]), (5, None, &[5])],
    ),
    (
        "hMrhMr",
        "1 2 [4] [5] 3*",
        &[(4, ON_1, &[4]), (5, ON_1, &[5])],
    ),
    ("hMUhMr", "1 2 [4 6] 3 5*", &[(4, ON_1, &[4, 6])]),
    (
        "hMeMU",
        "1 2 [4] 3 [5] 6*",
        &[(4, ON_1, &[4]), (5, Some(3), &[5])],
    ),
    ("hrU", "1 2 3 4*", &[]),
    ("hSrU", "1 2 [] 3 5*", &[(4, ON_1, &[4])]),
    ("hSMr", "1 2 [5] 3*", &[(4, ON_1, &[4, 5])]),
    (
        "hMrMU",
        "1 2 [4] 3 [5] 6*",
        &[(4, ON_1, &[4]), (5, None, &[5])],
    ),
];

fn expected(tasks: &[(u32, Option<u32>, &[u32])]) -> Vec<Found> {
    let each = tasks.iter();
    each.map(|(number, after, all)| (*number, *after, all.to_vec()))
        .collect()
}

#[test]
fn what_a_model_does_is_one_block_where_it_held() {
    for (done, shown, of_a_task) in CASES {
        let part = after_the_plate(done);
        assert_eq!(listed(&part), shown, "after {done}");
        assert_eq!(tasks(&part), expected(of_a_task), "after {done}");
        let lines = part.history.lines().map(|line| line.number);
        let lines: Vec<usize> = lines.collect();
        let in_order: Vec<usize> = (1..=lines.len()).collect();
        assert_eq!(lines, in_order, "after {done}, as a model counts them");
    }

    let mut part = after_the_plate("hMUr");
    by_hand(&mut part, a_circle(0, (100.0, 100.0), 3.0));
    assert_eq!(listed(&part), "1 2 [4] 3 5 6*", "the user's stay in order");

    let mut part = an_empty_part();
    by_a_model(&mut part, a_sketch());
    by_a_model(&mut part, a_line_at(0, 10.0));
    by_a_model(&mut part, a_sketch());
    by_hand(&mut part, a_sketch());
    holds(&mut part, 1);
    by_a_model(&mut part, a_line_at(0, 20.0));
    assert_eq!(listed(&part), "[1 2 3] [5] 4*", "no block is cut");
}

#[test]
fn several_things_folded_into_one_are_one_of_the_task() {
    let mut part = after_the_plate("hM");
    as_the_model(&mut part, |copy| {
        let since = copy.history.mark();
        by_hand(copy, a_line_at(0, 50.0));
        by_hand(copy, a_line_at(0, 60.0));
        copy.history.fold_into_one_gesture(since);
    });
    goes_on(&mut part, "M");
    assert_eq!(tasks(&part), [(4, ON_1, vec![4, 5, 7])]);
    assert_eq!(listed(&part), "1 2 [4 5 7] 3*");
}

#[test]
fn two_models_have_each_their_block() {
    let mut part = after_the_plate("UU");
    holds(&mut part, 1);
    assert_eq!(part.hold(ANOTHER, Hold::Step(4)), Ok(()));
    for (model, sketch) in [(THE_MODEL, 0), (ANOTHER, 1), (THE_MODEL, 0), (ANOTHER, 1)] {
        let height = 10.0 * f64::from(part.history.next_number());
        as_that_model(&mut part, model, |copy| {
            by_hand(copy, a_line_at(sketch, height))
        });
    }

    assert_eq!(listed(&part), "1 2 [6 8] 3 4 [7 9] 5*");
    let of_each = [(6, ON_1, vec![6, 8]), (7, Some(4), vec![7, 9])];
    assert_eq!(tasks(&part), of_each);
    assert!(as_that_model(&mut part, ANOTHER, PartDocument::undo));
    assert_eq!(listed(&part), "1 2 [6 8] 3 4 [7 -9] 5*");
    assert!(as_that_model(&mut part, THE_MODEL, PartDocument::undo));
    assert!(as_that_model(&mut part, THE_MODEL, PartDocument::undo));
    assert!(!as_that_model(&mut part, THE_MODEL, PartDocument::undo));
    assert_eq!(listed(&part), "1 2 [-6 -8] 3 4 [7 -9] 5*");
}

#[test]
fn a_task_keeps_its_number_whatever_leaves_it() {
    let mut part = after_the_plate("hMmM");
    assert_eq!(tasks(&part), [(4, ON_1, vec![5])]);
    assert_eq!(listed(&part), "1 2 [5] 3*");
    goes_on(&mut part, "rU");
    goes_on(&mut part, "hMmU");
    assert_eq!(listed(&part), "1 2 [5] [-7] 3 6 8*");
    assert_eq!(tasks(&part), [(4, ON_1, vec![5]), (7, ON_1, vec![7])]);
}

#[test]
fn opened_again_the_blocks_are_the_same_and_go_on() {
    for (done, shown, of_a_task) in CASES {
        let part = after_the_plate(done);
        let files = saved(&part);
        assert_eq!(version_in(&files), 1, "after {done}");
        let index: Value =
            serde_json::from_str(&entry(&files, "design/history.json")).expect("JSON");
        let has_some = index.get("tasks").is_some();
        assert_eq!(has_some, !of_a_task.is_empty(), "after {done}: {index}");

        let again = opened(&files).expect("the part opens again");

        assert_eq!(listed(&again), shown, "after {done}");
        assert_eq!(tasks(&again), expected(of_a_task), "after {done}");
        assert_eq!(again.history, part.history, "after {done}");
    }

    for (before, after, shown) in [
        ("hM", "hM", "1 2 [4] [5] 3*"),
        ("M", "M", "1 2 3 [4 5*]"),
        ("MU", "M", "1 2 3 [4] 5 [6*]"),
        ("hMr", "M", "1 2 [4] 3 [5*]"),
    ] {
        let mut part = reopened(&after_the_plate(before));
        goes_on(&mut part, after);
        assert_eq!(listed(&part), shown, "{before}, opened again, {after}");
    }
}

/// The same file, its history without its tasks, as it was before them.
fn without_its_tasks(files: &OneFile) -> OneFile {
    let path = Path::new("/parts/Bracket.lpart");
    let bytes = files.read(path).expect("the part is there");
    let mut from = zip::ZipArchive::new(Cursor::new(bytes)).expect("a part is a zip");
    let mut to = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for at in 0..from.len() {
        let mut held = from.by_index(at).expect("an entry");
        let name = held.name().expect("its name").to_string();
        let mut bytes = Vec::new();
        held.read_to_end(&mut bytes).expect("its bytes");
        if name == "design/history.json" {
            let mut index: Value = serde_json::from_slice(&bytes).expect("JSON");
            let index = index.as_object_mut().expect("an object");
            assert!(index.remove("tasks").is_some(), "no task was written");
            bytes = serde_json::to_vec(index).expect("JSON");
        }
        let options = zip::write::SimpleFileOptions::default();
        to.start_file(name, options).expect("an entry");
        to.write_all(&bytes).expect("its bytes");
    }
    let old = OneFile::default();
    let bytes = to.finish().expect("a zip").into_inner();
    old.write(path, &bytes).expect("it is written");
    old
}

#[test]
fn without_tasks_in_the_file_each_run_of_the_model_s_is_one() {
    for (done, shown) in [
        ("hMUMUr", "1 2 3 [4] 5 [6] 7*"),
        ("hMMrUM", "1 2 3 [4 5] 6 [7*]"),
    ] {
        let files = saved(&after_the_plate(done));
        let old = opened(&without_its_tasks(&files)).expect("the part opens");
        assert_eq!(listed(&old), shown, "after {done}");
        assert!(tasks(&old).iter().all(|(_, after, _)| after.is_none()));
    }

    let mut part = a_plate();
    let since = part.history.mark();
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_line_at(1, 10.0));
    part.history.sign_as_a_model(since);
    assert_eq!(listed(&part), "1 2 3 [4 5*]", "signed where it was done");
    assert_eq!(part.history.tasks().len(), 1);
}

#[test]
fn under_a_hold_undo_stays_in_the_task() {
    let mut part = after_the_plate("MUhMUM");
    let undoes =
        |part: &mut PartDocument, times| as_the_model(part, |copy| copy.undo_the_last(times));
    assert!(!undoes(&mut part, 3), "past its task");
    assert!(undoes(&mut part, 2));
    assert_eq!(in_effect(&part), [1, 2, 3, 4, 5, 7]);
    assert!(!the_model_undoes(&mut part), "past its task");
    assert!(the_model_redoes(&mut part));
    assert_eq!(in_effect(&part), [1, 2, 3, 4, 5, 6, 7]);

    part.release(THE_MODEL);
    holds(&mut part, 1);
    assert!(!the_model_redoes(&mut part), "of the task before");
    assert!(!the_model_undoes(&mut part), "nothing was done yet");
    part.release(THE_MODEL);
    assert!(undoes(&mut part, 2), "with no hold, all it did");
    assert_eq!(in_effect(&part), [1, 2, 3, 5, 7]);
}

#[test]
fn a_click_on_a_line_goes_by_what_the_list_shows() {
    for (line, shown) in [
        (7, "1 2 [4 6] 3 5 7*"),
        (5, "1 2 [4 6] 3 5* -7"),
        (3, "1 2 [4 6] 3* -5 -7"),
        (6, "1 2 [4 6*] -3 -5 -7"),
        (4, "1 2 [4* -6] -3 -5 -7"),
        (2, "1 2* [-4 -6] -3 -5 -7"),
    ] {
        let mut part = a_plate_drilled_beside_the_user();
        let whole = in_effect(&part);
        let place = back_to(&part, line);
        part.stand_after(place);
        assert_eq!(listed(&part), shown, "a click on {line}");
        let forward = back_to(&part, 7);
        part.stand_after(forward);
        assert_eq!(in_effect(&part), whole, "forward again from {line}");
    }

    let mut part = a_plate_drilled_beside_the_user();
    part.stand_after(0);
    assert_eq!(listed(&part), "-1 -2 [-4 -6] -3 -5 -7");
    for shown in ["1*", "1 2*", "1 2 [4* -6]", "1 2 [4 6*]", "1 2 [4 6] 3*"] {
        assert!(part.redo(), "{shown}");
        assert!(listed(&part).starts_with(shown), "{}", listed(&part));
    }

    // Kept with the line shown before it, as with no block.
    let mut part = after_the_plate("hMSr");
    let place = back_to(&part, 4);
    part.stand_after(place);
    assert_eq!(in_effect(&part), [1, 2, 4, 5]);

    let mut part = a_plate_drilled_beside_the_user();
    holds(&mut part, 1);
    let (version, place) = (part.version(), back_to(&part, 2));
    part.stand_after(place);
    assert!(part.take_held_off().is_some(), "over what is held");
    assert_eq!(in_effect(&part), [1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(part.version(), version);
}
