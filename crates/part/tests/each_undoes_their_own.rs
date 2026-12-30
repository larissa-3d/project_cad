//! With a user and a model at work on one part, undo and redo go through the
//! work of the one who asks, wherever it stands in the history.
//!
//! Slice 1 is the second line and what "What must not break" says of it, slice 2
//! the block, and slice 3 what is ticked.
//!
//! Closes #1436.
//! - A model holds a step in the middle and works while the user works further
//!   on: its work shows as one block right after that step, and the user's after
//!   it. — no test: here, held by `what_a_model_does_is_one_block_where_it_held` in
//!   `a_model_s_task_is_one_block.rs`; its hold, on the screen and in the file, in
//!   `crates/mcp/tests/a_task_follows_its_hold.rs`; the panel, by
//!   `a_model_s_work_shows_as_one_block_after_the_step_held` in
//!   `crates/app/tests/a_model_s_block_in_the_history.rs`
//! - Ctrl+Z, pressed after both worked, takes back the user's last change and
//!   leaves the model's. — `each_goes_back_and_forward_over_their_own_work`; on
//!   the screen, `undoing_takes_back_the_user_s_own_whatever_the_model_did_since`
//!   in `crates/app/tests/a_model_works_in_the_open_application.rs`; a size of the
//!   user's in a sketch of the model's,
//!   `a_size_typed_in_a_sketch_of_the_model_s_is_what_ctrl_z_takes_back` and
//!   `a_size_from_a_point_the_model_hung_on_a_cut_is_the_user_s` in
//!   `crates/app/tests/a_model_s_block_in_the_history.rs`; a model's
//!   `undo`, `redo` and `go_back_to_step`, in
//!   `crates/mcp/tests/a_model_undoes_its_own.rs`
//! - One click takes back the whole task, and the part is what it would be
//!   without it. It can be put back. — no test: here; of one operation, in
//!   `what_a_model_did_is_taken_out_of_the_middle.rs`; of a task, held by
//!   `a_task_taken_back_was_never_done_and_put_back_is_as_it_was` in
//!   `a_model_s_task_is_taken_back.rs`; the click, by
//!   `the_whole_task_goes_and_comes_back_with_a_click` in
//!   `crates/app/tests/a_model_s_block_in_the_history.rs`; as a command of the
//!   model computes, by `a_task_taken_back_while_a_command_computes_stays_out` in
//!   `crates/app/tests/a_model_waits_for_the_hand.rs`; an import is never undone
//!   nor taken back, by
//!   `an_import_a_model_made_is_not_taken_back_with_its_block` in
//!   `an_import_is_made_a_part_of_its_own.rs`
//! - Lines ticked are kept, the others are taken back. — no test: here, held by
//!   `the_part_is_then_as_if_the_rest_had_never_been_done` in
//!   `a_part_of_a_model_s_task_is_kept.rs`; the boxes, by
//!   `the_lines_ticked_are_kept_and_the_others_go` in
//!   `crates/app/tests/keeping_a_part_of_a_model_s_task.rs`; what the model is told
//!   of it, in `crates/mcp/tests/a_part_of_a_task_is_taken_back.rs`
//! - With something of the user's resting on it, the application says what, and
//!   asks before undoing. — no test: here, held by
//!   `with_something_resting_on_it_three_ways_are_offered` in
//!   `crates/app/tests/keeping_a_part_of_a_model_s_task.rs`; what each does to the
//!   part, by `the_user_s_work_is_broken_all_the_same_or_kept_with_what_it_rests_on`
//!   in `a_part_of_a_model_s_task_is_kept.rs`
//! - The file keeps the blocks: closed and opened again, the part offers the
//!   same. — of what is out and who may redo it, `opened_again_it_goes_on_the_same`,
//!   `the_file_says_so_while_something_is_out_and_no_longer`; of the blocks,
//!   `opened_again_the_blocks_are_the_same_and_go_on` in
//!   `a_model_s_task_is_one_block.rs` and `the_file_keeps_a_task_taken_back` in
//!   `a_model_s_task_is_taken_back.rs`
//!
//! And of slice 1 besides:
//! - what one records leaves the redo of the other —
//!   `what_one_records_leaves_what_the_other_can_redo`,
//!   `what_one_can_no_longer_redo_has_no_line`
//! - what the user undid of the model's —
//!   `what_the_user_undid_of_the_model_s_is_not_redone_by_the_model`
//! - a click in the history — `going_back_crosses_both_and_brings_both_forward`,
//!   `what_was_dropped_does_not_come_back_with_a_click`,
//!   `a_line_out_of_the_middle_reads_undone_and_the_last_one_current`
//! - the version — `an_undo_of_either_raises_the_version_and_one_of_nothing_does_not`
//! - what is held — `the_user_undoes_their_own_beside_what_is_held`
//! - whoever took something out, and however — `what_is_out_leaves_the_rest_whoever_took_it_out`
//! - what the user did on something the model's undo takes away, or that it
//!   renames — no test: here; the end of the transcription in
//!   `what_a_model_did_is_taken_out_of_the_middle.rs`; a redo refused for a name
//!   taken since, said on the button, in
//!   `crates/app/tests/a_model_s_step_in_the_history.rs`
//! - the eyes of the sections, and what the user laid on a block taken back when a
//!   like one is drawn — no test: here; in `while_a_model_s_work_is_out.rs`
//! - with no model, the file byte for byte, what can be redone included — no test:
//!   here, held by `a_part_made_by_hand_is_written_as_it_was_before_the_marks` in
//!   `a_model_s_step_is_marked.rs`
//!
//! The names asserted, on `History`:
//! ```text
//! in_effect(&self) -> impl Iterator<Item = (usize, &Operation)>
//!     What is in effect, by its place in the list. It takes the place of
//!     applied() and of applied_operations(), which are gone: what is in effect
//!     is not always the first so many.
//! undo, redo, can_undo, can_redo
//!     As they were: of the author of this history, who is the user, but in the
//!     copy a model works in. Two histories that differ by that alone are equal,
//!     and no file says it.
//! mark(&self) -> u32
//!     Which sign_as_a_model and fold_into_one_gesture take: the number the next
//!     operation gets, and not a place of the list, which what is dropped moves.
//! ```
//! On `PartDocument`:
//! ```text
//! copy_to_work_on_as(by)
//!     Its author is the model. take_holds_of hands the part that lands back to
//!     the user.
//! rewind_to(place)
//!     From that place of the list on, all is out, whoever did it, undone by the
//!     author of this copy; before it, all that was undone is in effect again,
//!     and not what can no longer be redone.
//! ```
//!
//! In `design/history.json`, `out` says what is out but for what the user undid
//! at the end of the list, which `applied` leaves out as before. It is absent
//! with nothing to say. While it is there the part is of version 3.

mod two_at_work;

use std::collections::BTreeSet;

use larissa_part::{Hold, PartDocument};
use serde_json::{Value, json};
use two_at_work::{
    THE_MODEL, a_line_at, a_sketch, an_empty_part, as_the_model, by_a_model, by_hand, entry,
    in_effect, reopened, saved, the_model_redoes, the_model_undoes, version_in,
};

/// A sketch of the user's, then a line for each letter: `U` by hand, `M` by the
/// model. The line of rank `n` has the number `n + 2`.
fn drawn_by(authors: &str) -> PartDocument {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch());
    for author in authors.chars() {
        draws(&mut part, author);
    }
    part
}

fn draws(part: &mut PartDocument, author: char) -> u32 {
    let line = a_line_at(0, 10.0 * f64::from(part.history.next_number()));
    match author {
        'U' => by_hand(part, line),
        'M' => by_a_model(part, line),
        other => panic!("nobody is called {other}"),
    }
}

/// `u` and `r`: the user undoes, redoes. `m` and `n`: the model does. Whether
/// each did something.
fn goes_over(part: &mut PartDocument, asked: &str) -> Vec<bool> {
    let each = asked.chars().map(|one| match one {
        'u' => part.undo(),
        'r' => part.redo(),
        'm' => the_model_undoes(part),
        'n' => the_model_redoes(part),
        other => panic!("nothing is called {other}"),
    });
    each.collect()
}

/// The ranks of the lines in effect, and the same read off the drawing.
fn lines_left(part: &PartDocument) -> Vec<u32> {
    let numbers = in_effect(part).into_iter().filter(|number| *number > 1);
    let lines: Vec<u32> = numbers.map(|number| number - 2).collect();
    let drawing = &part.sketches()[0];
    let drawn = drawing.live_segments().map(|(_, side)| {
        let height = drawing.points()[side.start.0].y / 10.0;
        height.round() as u32 - 2
    });
    assert_eq!(drawn.collect::<Vec<_>>(), lines, "the drawing");
    lines
}

/// Who drew what, what is asked, and the lines left.
const ORDERS: [(&str, &str, &[u32]); 17] = [
    ("UM", "u", &[1]),
    ("UM", "m", &[0]),
    ("MU", "u", &[0]),
    ("MU", "m", &[1]),
    ("UMU", "u", &[0, 1]),
    ("UMU", "uu", &[1]),
    ("UMU", "uur", &[0, 1]),
    ("UMU", "uurr", &[0, 1, 2]),
    ("UMUM", "mm", &[0, 2]),
    ("UMUM", "mmn", &[0, 1, 2]),
    ("UMUM", "um", &[0, 1]),
    ("UMUM", "umr", &[0, 1, 2]),
    ("UMUM", "umn", &[0, 1, 3]),
    ("UMUM", "umnr", &[0, 1, 2, 3]),
    ("UUMM", "uum", &[2]),
    ("MMUU", "mmu", &[2]),
    ("MMUU", "mmunrn", &[0, 1, 2, 3]),
];

#[test]
fn each_goes_back_and_forward_over_their_own_work() {
    for (authors, asked, left) in ORDERS {
        let mut part = drawn_by(authors);

        let did = goes_over(&mut part, asked);

        let what = format!("{authors}, then {asked}");
        assert!(did.iter().all(|did| *did), "{what}: {did:?}");
        assert_eq!(lines_left(&part), left, "{what}");
    }
    // With nothing of theirs left, nothing of the other's goes instead.
    for (authors, asked, left) in [
        ("UM", "mm", &[0][..]),
        ("UMU", "uun", &[1]),
        ("UM", "mr", &[0]),
        ("U", "m", &[0]),
    ] {
        let mut part = drawn_by(authors);
        let did = goes_over(&mut part, asked);
        assert_eq!(did.last(), Some(&false), "{authors}, then {asked}");
        assert_eq!(lines_left(&part), left, "{authors}, then {asked}");
    }

    let mut part = an_empty_part();
    by_a_model(&mut part, a_sketch());
    let can = |part: &PartDocument| [part.history.can_undo(), part.history.can_redo()];
    assert_eq!(can(&part), [false, false], "the user did nothing");
    let the_model_can = |part: &PartDocument| can(&part.copy_to_work_on_as(THE_MODEL));
    assert_eq!(the_model_can(&part), [true, false]);
    the_model_undoes(&mut part);
    assert_eq!(can(&part), [false, false], "the user undid nothing");
    assert_eq!(the_model_can(&part), [false, true]);
}

#[test]
fn what_one_records_leaves_what_the_other_can_redo() {
    for (authors, asked, author, back, whole) in [
        ("UM", "u", 'M', "r", &[0, 1, 2][..]),
        ("MU", "u", 'M', "r", &[0, 1, 2]),
        ("UM", "m", 'U', "n", &[0, 1, 2]),
        ("MU", "m", 'U', "n", &[0, 1, 2]),
        ("MUU", "uu", 'M', "rr", &[0, 1, 2, 3]),
    ] {
        let mut part = drawn_by(authors);
        goes_over(&mut part, asked);

        draws(&mut part, author);

        let what = format!("{authors}, {asked}, {author}, then {back}");
        let mut again = reopened(&part);
        assert!(goes_over(&mut part, back).iter().all(|did| *did), "{what}");
        assert_eq!(lines_left(&part), whole, "{what}");
        goes_over(&mut again, back);
        assert_eq!(lines_left(&again), whole, "{what}, opened again");
    }

    let mut part = drawn_by("U");
    part.undo();
    as_the_model(&mut part, |copy| {
        let since = copy.history.mark();
        by_hand(copy, a_line_at(0, 50.0));
        by_hand(copy, a_line_at(0, 60.0));
        copy.history.fold_into_one_gesture(since);
    });
    assert_eq!(part.history.operations().len(), 3, "folded into one");
    assert!(part.redo(), "a gesture of the model's dropped the redo");
    assert_eq!(part.sketches()[0].live_segments().count(), 3);
    assert!(the_model_undoes(&mut part), "the gesture is the model's");
    assert_eq!(lines_left(&part), [0]);
}

#[test]
fn what_one_can_no_longer_redo_has_no_line() {
    let mut part = drawn_by("UM");
    part.undo();

    let drawn = draws(&mut part, 'U');

    assert!(!part.redo(), "a new line leaves nothing to redo");
    assert_eq!(in_effect(&part), [1, 3, drawn]);
    for (when, part) in [("live", &part), ("opened again", &reopened(&part))] {
        let shown = part.history.lines().map(|line| {
            let number = part.history.number_at(line.position);
            (line.number, number.expect("a line is of an operation"))
        });
        assert_eq!(
            shown.collect::<Vec<_>>(),
            [(1, 1), (2, 3), (3, drawn)],
            "{when}",
        );
    }
}

#[test]
fn what_the_user_undid_of_the_model_s_is_not_redone_by_the_model() {
    let mut part = drawn_by("UMM");
    part.rewind_to(2);
    assert_eq!(lines_left(&part), [0], "the click goes over the model's");

    assert!(!the_model_redoes(&mut part), "redone by the model");
    assert!(!the_model_redoes(&mut reopened(&part)), "opened again");

    let mut redone = part.clone();
    assert_eq!(goes_over(&mut redone, "rr"), [true, true]);
    assert_eq!(lines_left(&redone), [0, 1, 2], "the user redoes it");

    let drawn = draws(&mut part, 'U');
    assert_eq!(goes_over(&mut part, "nr"), [false, false]);
    assert_eq!(in_effect(&part), [1, 2, drawn], "once the user went on");
}

#[test]
fn going_back_crosses_both_and_brings_both_forward() {
    let mut part = drawn_by("UMUM");
    let whole = part.clone();

    part.rewind_to(3);
    assert_eq!(lines_left(&part), [0, 1]);
    part.rewind_to(1);
    assert_eq!(lines_left(&part), [0; 0]);
    part.rewind_to(4);
    assert_eq!(lines_left(&part), [0, 1, 2]);
    part.rewind_to(5);

    assert_eq!(lines_left(&part), [0, 1, 2, 3]);
    assert_eq!(part.history, whole.history);
}

#[test]
fn what_was_dropped_does_not_come_back_with_a_click() {
    let mut part = drawn_by("UM");
    part.rewind_to(2);
    let drawn = draws(&mut part, 'U');
    let end = part.history.operations().len();

    part.rewind_to(1);
    assert_eq!(in_effect(&part), [1]);
    part.rewind_to(end);

    assert_eq!(in_effect(&part), [1, 2, drawn], "the model's is still out");
}

#[test]
fn a_line_out_of_the_middle_reads_undone_and_the_last_one_current() {
    let mut part = drawn_by("UMU");
    the_model_undoes(&mut part);

    let lines: Vec<(usize, bool, bool)> = part
        .history
        .lines()
        .map(|line| (line.number, line.undone, line.current))
        .collect();

    let expected = [
        (1, false, false),
        (2, false, false),
        (3, true, false),
        (4, false, true),
    ];
    assert_eq!(lines, expected, "as (number, undone, current)");
}

#[test]
fn an_undo_of_either_raises_the_version_and_one_of_nothing_does_not() {
    let mut part = drawn_by("UMU");
    for asked in ["u", "m", "r", "n"] {
        let before = part.version();
        assert_eq!(goes_over(&mut part, asked), [true], "{asked}");
        assert!(part.version() > before, "{asked} leaves it at {before}");
    }
    for asked in ["r", "n"] {
        let before = part.version();
        assert_eq!(goes_over(&mut part, asked), [false], "{asked}");
        assert_eq!(part.version(), before, "{asked}, which did nothing");
    }
}

#[test]
fn the_user_undoes_their_own_beside_what_is_held() {
    let mut part = drawn_by("U");
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_line_at(1, 5.0));
    part.hold(THE_MODEL, Hold::Step(1)).expect("it is free");
    let drawn = by_a_model(&mut part, a_line_at(0, 70.0));

    assert!(part.undo(), "a line of another sketch, under the model's");
    assert_eq!(in_effect(&part), [1, 2, 3, drawn]);
    assert_eq!(part.held_by(THE_MODEL), Some(Hold::Step(1)));
    assert!(part.redo(), "and back");
    assert_eq!(part.take_held_off(), None);

    let before = part.clone();
    part.rewind_to(4);
    let held_off = part.take_held_off().expect("the model's line is crossed");
    assert_eq!(held_off.hold, Hold::Step(1));
    assert_eq!(part.history, before.history);

    // Both of the other sketch, then the user's own line in the held one.
    assert_eq!(goes_over(&mut part, "uu"), [true, true]);
    let before = part.clone();
    assert!(!part.undo(), "the line is in the sketch held");
    let held_off = part.take_held_off().expect("why it was refused");
    assert_eq!(held_off.hold, Hold::Step(1));
    assert_eq!(part.history, before.history);
    assert_eq!(part.version(), before.version());
}

fn the_index(part: &PartDocument) -> Value {
    serde_json::from_str(&entry(&saved(part), "design/history.json")).expect("JSON")
}

#[test]
fn opened_again_it_goes_on_the_same() {
    for (authors, asked, left) in ORDERS {
        for cut in 0..=asked.len() {
            let mut part = drawn_by(authors);
            goes_over(&mut part, &asked[..cut]);

            let mut again = reopened(&part);

            let what = format!("{authors}, saved after {:?} of {asked}", &asked[..cut]);
            assert_eq!(again.history, part.history, "{what}");
            goes_over(&mut again, &asked[cut..]);
            assert_eq!(lines_left(&again), left, "{what}");
        }
    }
}

#[test]
fn the_file_says_so_while_something_is_out_and_no_longer() {
    let mut part = drawn_by("UMU");
    let whole = the_index(&part);
    assert_eq!(whole.get("out"), None, "nothing is out");
    assert_eq!(version_in(&saved(&part)), json!(1));

    part.undo();
    let index = the_index(&part);
    assert_eq!(index["applied"], json!(3), "what the user undid at the end");
    assert_eq!(index.get("out"), None, "which the file says as before");
    assert_eq!(version_in(&saved(&part)), json!(1));
    part.redo();

    the_model_undoes(&mut part);
    assert!(the_index(&part).get("out").is_some(), "the line is out");
    assert_eq!(
        version_in(&saved(&part)),
        json!(3),
        "an older application would show the line",
    );
    assert_eq!(version_in(&saved(&reopened(&part))), json!(3));

    the_model_redoes(&mut part);
    assert_eq!(the_index(&part), whole, "all is back");
    assert_eq!(version_in(&saved(&part)), json!(1));

    let mut at_the_end = drawn_by("UM");
    the_model_undoes(&mut at_the_end);
    assert_eq!(version_in(&saved(&at_the_end)), json!(3));
    assert!(!reopened(&at_the_end).redo(), "taken for the user's");
}

#[test]
fn what_is_out_leaves_the_rest_whoever_took_it_out() {
    type TakesOut = fn(&mut PartDocument);
    // Each on lines of the user's and the model's in turn, and the lines left.
    let ways: [(&str, TakesOut, &[u32]); 6] = [
        (
            "undone by the user",
            |part| {
                part.undo();
                draws(part, 'M');
            },
            &[0, 1, 3],
        ),
        (
            "undone by the model",
            |part| {
                the_model_undoes(part);
            },
            &[0, 2],
        ),
        (
            "undone for good",
            |part| {
                part.undo();
                draws(part, 'M');
                draws(part, 'U');
            },
            &[0, 1, 3, 4],
        ),
        (
            "taken back",
            |part| {
                let task = BTreeSet::from([3]);
                assert_eq!(part.take_back(&task), Ok(()));
            },
            &[0, 2],
        ),
        (
            "by each",
            |part| {
                the_model_undoes(part);
                part.undo();
                draws(part, 'M');
            },
            &[0, 3],
        ),
        (
            "undone at the end",
            |part| {
                part.undo();
            },
            &[0, 1],
        ),
    ];
    let heights = |part: &PartDocument| -> Vec<u32> {
        let drawing = &part.sketches()[0];
        let lines = drawing.live_segments();
        let height = |at: larissa_sketch::PointId| drawing.points()[at.0].y / 10.0;
        lines
            .map(|(_, side)| height(side.start).round() as u32 - 2)
            .collect()
    };
    for (way, takes_out, left) in ways {
        let mut part = drawn_by("UMU");
        takes_out(&mut part);
        for (when, part) in [("live", &part), ("opened again", &reopened(&part))] {
            assert_eq!(lines_left(part), left, "{way}, {when}");
            assert_eq!(heights(part), left, "{way}, {when}");
        }
    }
}
