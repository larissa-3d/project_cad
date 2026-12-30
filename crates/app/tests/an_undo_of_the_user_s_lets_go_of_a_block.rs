//! A block selected with nothing of it left to take back: Ctrl+Z is the user's
//! own, and lets go of the block, as recording something does. « Rétablir » after
//! it brings back what that undo took.
//!
//! #1436, slice 2, from its last review; its Done when is transcribed in
//! `crates/part/tests/each_undoes_their_own.rs`, and what else a block selected
//! does in `a_model_s_block_in_the_history.rs`.
//!
//! - `redo_brings_back_what_the_user_s_undo_took`: the block taken back by its
//!   button or by Ctrl+Z
//! - `the_user_s_own_goes_back_and_forth_with_the_task_out`: as far as it goes,
//!   the task staying out all along; « Remettre » still puts it back
//! - a redo of the user's own lets go of the block too, nothing of the task
//!   having been taken back: Ctrl+Z after it is that change, and not the task —
//!   `a_redo_of_the_user_s_lets_go_of_the_block`

mod a_model_beside;
mod driver;
mod meeting;

use a_model_beside::blocks::{PUT_BACK, TAKE_BACK, a_block_drilled, stands, undo};
use a_model_beside::open_on;
use driver::App;

const REDO: &str = "Rétablir";

/// The steps of `a_block_drilled` that are the user's: the block, a sketch, 5,
/// and a line in it, 7.
const THE_USER_S: [u32; 5] = [1, 2, 3, 5, 7];
const WHOLE: [u32; 7] = [1, 2, 3, 4, 5, 6, 7];

type TakesBack = fn(&mut App);

const WAYS: [(&str, TakesBack); 2] = [
    ("the_button", |app| {
        driver::click_in_the_history(app, TAKE_BACK)
    }),
    ("ctrl_z", undo),
];

/// The part with the model's task taken back that way, its block selected.
fn taken_back(test: &str, takes_back: TakesBack) -> App {
    let mut app = open_on(test, a_block_drilled());
    driver::click_the_block(&mut app, 0);
    takes_back(&mut app);
    assert_eq!(stands(test), THE_USER_S, "the fixture");
    app
}

#[test]
fn redo_brings_back_what_the_user_s_undo_took() {
    for (way, takes_back) in WAYS {
        let test = format!("redo_after_the_user_s_undo_{way}");
        let mut app = taken_back(&test, takes_back);
        undo(&mut app);
        assert_eq!(stands(&test), THE_USER_S[..4], "{way}: the user's line");

        driver::click(&mut app, REDO);

        assert_eq!(stands(&test), THE_USER_S, "{way}: the line comes back");
    }
}

#[test]
fn the_user_s_own_goes_back_and_forth_with_the_task_out() {
    for (way, takes_back) in WAYS {
        let test = format!("back_and_forth_{way}");
        let mut app = taken_back(&test, takes_back);
        for round in 1..=2 {
            for left in (0..THE_USER_S.len()).rev() {
                undo(&mut app);
                let stands = stands(&test);
                assert_eq!(stands, THE_USER_S[..left], "{way}, {round}: undone");
            }
            for back in 1..=THE_USER_S.len() {
                driver::click(&mut app, REDO);
                let stands = stands(&test);
                assert_eq!(stands, THE_USER_S[..back], "{way}, {round}: redone");
            }
            assert!(!driver::is_enabled(&app, REDO), "{way}: nothing is left");
        }

        driver::click_in_the_history(&mut app, PUT_BACK);

        assert_eq!(stands(&test), WHOLE, "{way}: the task is put back");
    }
}

#[test]
fn a_redo_of_the_user_s_lets_go_of_the_block() {
    let test = "a_redo_of_the_user_s_lets_go";
    let mut app = open_on(test, a_block_drilled());
    undo(&mut app);
    assert_eq!(stands(test), WHOLE[..6], "the fixture");
    driver::click_the_block(&mut app, 0);
    driver::click(&mut app, REDO);
    assert_eq!(stands(test), WHOLE, "the user's line comes back");

    undo(&mut app);

    assert_eq!(stands(test), WHOLE[..6], "the user's last change");
}
