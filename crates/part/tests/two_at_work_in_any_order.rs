//! A user and a model at work on one part in random orders, with undo, redo and
//! clicks in the history in between: whatever the order, a name stays on its
//! thing.
//!
//! Slice 1 of #1436, second design. After each step of an order, three things
//! hold:
//! - every operation in effect acts on the very things it was recorded on, or is
//!   said broken;
//! - the part opened again is the live one;
//! - an undo then a redo, of either, gives the same part back.
//!
//! What a thing is, is said by the operation that laid it and the how-manieth it
//! laid, noted as the operation that names it is recorded. The part is then made
//! anew with what is in effect alone, step by step, each name said by the rank
//! its thing has there: nothing is ever out in it, and no rank moves. The two
//! have to be the same.
//!
//! **What is not of this slice.** With no model at work and nothing undone, a
//! rank may move already: a corner rounded in the drawing a block was raised
//! from gives the block one more face, and what stands on the next block moves
//! on. So the part is also made anew by one hand doing the same in the order it
//! was done, and never undoing. Where the part under test is that one, it does
//! what is done today: the order is left there, and counted as `older`. Where it
//! is neither, and the two differ, nothing says which was meant, and the order is
//! counted as `undecided`. A fault is a part that is neither where the two agree.
//! The same hand tells whether a part opened again differs from the live one with
//! no undo at all.
//!
//! That none of what is of today is called a fault is held by the same orders
//! done by the user alone, undo and redo among them:
//! `one_hand_at_work_is_never_at_fault`, which holds with no slice of #1436.
//!
//! - `random_orders_keep_every_thing`, in the gate
//! - `many_random_orders_keep_every_thing`, run by hand:
//!
//! ```text
//! CAO_FIRST_ORDER=0 CAO_ORDERS=20000 cargo test --release -p larissa_part \
//!     --test two_at_work_in_any_order -- --ignored --nocapture
//! ```
//!
//! Slice 2 adds the user taking a task of the model's back, and putting one back:
//! refused, what rests on it is there and is not of it; done, what is left is no
//! more broken than it was, and put back at once it is the part before.
//!
//! Slice 3 adds a task taken back but for some of it, kept with what that needs
//! and what the rest of the part rests on, which nothing refuses then; and one
//! taken back all the same. What is said to rest on something, or to be needed,
//! is held against the things noted as each operation was recorded, whatever
//! their kind; what breaks is of what was said.
//!
//! An order that fails is made as small as it can be and printed as the Rust that
//! plays it again: it goes in `found`, a test of its own. An order told there by its
//! number is the one drawn when it was found: a kind of step put in `ODDS`, or taken
//! out of it, has each number play another.
//! - `an_order_prints_as_the_rust_that_plays_it`
//! - `every_kind_of_step_is_drawn`: the gate would tell nothing of one that never
//!   comes

mod in_any_order;
mod two_at_work;

use std::cell::Cell;
use std::ops::Range;
use std::sync::Once;

use in_any_order::acting::{ODDS, What};
use in_any_order::{Asked, Replayable, Tally, Who, order, plays, smallest};

/// How many the gate plays.
const IN_THE_GATE: u64 = 150;

fn from_the_environment(name: &str) -> Option<u64> {
    std::env::var(name).ok()?.parse().ok()
}

fn asked_for() -> Range<u64> {
    let first = from_the_environment("CAO_FIRST_ORDER").unwrap_or(0);
    let count = from_the_environment("CAO_ORDERS").unwrap_or(2000);
    first..first + count
}

/// How many orders that fail are made small and printed.
const PRINTED: usize = 5;

thread_local! {
    static PLAYING: Cell<bool> = const { Cell::new(false) };
}

/// Keeps what panics as orders are played from being printed: it is told with
/// the order. The other tests run beside these, and say theirs.
fn in_silence<T>(work: impl FnOnce() -> T) -> T {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let told = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            if !PLAYING.get() {
                told(panic);
            }
        }));
    });
    PLAYING.set(true);
    let done = work();
    PLAYING.set(false);
    done
}

fn keep_every_thing(orders: impl Iterator<Item = (u64, Vec<Asked>)>) -> Tally {
    let (mut tally, mut failing) = (Tally::default(), Vec::new());
    let told: Vec<String> = in_silence(|| {
        let mut told = Vec::new();
        for (seed, order) in orders {
            if let Ok(played) = plays(&order) {
                tally.add(played);
                continue;
            }
            failing.push(seed);
            if told.len() < PRINTED {
                let (order, wrong) = smallest(&order);
                told.push(format!("seed {seed}, {wrong}\n{}\n", Replayable(&order)));
            }
        }
        told
    });
    println!("{tally:?}");
    assert!(
        failing.is_empty(),
        "{} orders go wrong: {failing:?}\n\n{}",
        failing.len(),
        told.join("\n"),
    );
    tally
}

fn drawn(seeds: Range<u64>) -> impl Iterator<Item = (u64, Vec<Asked>)> {
    seeds.map(|seed| (seed, order(seed)))
}

/// The same orders by the user alone.
fn by_one_hand(seeds: Range<u64>) -> impl Iterator<Item = (u64, Vec<Asked>)> {
    drawn(seeds).map(|(seed, mut order)| {
        order.iter_mut().for_each(|(who, ..)| *who = Who::U);
        (seed, order)
    })
}

#[test]
fn one_hand_at_work_is_never_at_fault() {
    let tally = keep_every_thing(by_one_hand(0..IN_THE_GATE));
    assert_eq!(tally.out_of_order, 0, "{tally:?}");
}

#[test]
#[ignore = "a campaign, run by hand: see the head of this file"]
fn one_hand_at_work_is_never_at_fault_in_many_orders() {
    keep_every_thing(by_one_hand(asked_for()));
}

#[test]
fn random_orders_keep_every_thing() {
    let tally = keep_every_thing(drawn(0..IN_THE_GATE));
    assert!(tally.out_of_order > 100, "it tries little: {tally:?}");
    let left = tally.older + tally.undecided;
    assert!(left * 50 < tally.same, "too much is left aside: {tally:?}");
}

#[test]
#[ignore = "a campaign, run by hand: see the head of this file"]
fn many_random_orders_keep_every_thing() {
    keep_every_thing(drawn(asked_for()));
}

#[test]
fn an_order_prints_as_the_rust_that_plays_it() {
    let asked: [Asked; 2] = [(Who::U, What::Line, 7), (Who::M, What::Undo, 12)];
    let printed = Replayable(&asked).to_string();
    assert_eq!(
        printed,
        "keeps_every_thing(&[\n    (U, Line, 7),\n    (M, Undo, 12),\n])",
    );
}

#[test]
fn every_kind_of_step_is_drawn() {
    let drawn = (0..IN_THE_GATE).flat_map(order);
    let drawn: Vec<What> = drawn.map(|(_, what, _)| what).collect();
    for (what, _) in ODDS {
        assert!(drawn.contains(&what), "{what:?} never comes");
    }
}

/// Holds one order to it, as a failing one prints.
fn keeps_every_thing(order: &[Asked]) {
    if let Err(wrong) = plays(order) {
        panic!("{wrong}\n{}", Replayable(order));
    }
}

/// Orders the campaign found going wrong, one of a sort.
mod found {
    use super::Who::{M, U};
    use super::keeps_every_thing;
    use crate::in_any_order::acting::What::*;

    #[test]
    fn an_erase_takes_the_size_with_the_line_that_is_gone() {
        keeps_every_thing(&[(U, Arc, 439), (M, Erase, 907), (U, Undo, 990)]);
    }

    #[test]
    fn a_drawing_on_a_section_that_is_gone_is_adrift() {
        keeps_every_thing(&[(U, Section, 966), (M, SketchOnSection, 294), (U, Undo, 462)]);
    }

    #[test]
    fn a_blend_stays_on_its_block_when_a_block_before_it_comes_back() {
        keeps_every_thing(&[
            (U, Rectangle, 848),
            (U, Raise, 143),
            (M, Rectangle, 448),
            (U, Erase, 806),
            (M, Raise, 590),
            (M, Blend, 168),
            (U, Undo, 644),
        ]);
    }

    #[test]
    fn a_drawing_stays_on_its_face_when_a_side_of_the_block_before_comes_back() {
        keeps_every_thing(&[
            (U, Rectangle, 89),
            (U, Raise, 311),
            (U, Rectangle, 548),
            (U, Raise, 330),
            (U, Lines, 683),
            (U, SketchOnSection, 227),
            (M, Erase, 7),
            (U, SketchOnFace, 47),
            (M, Undo, 567),
        ]);
    }

    #[test]
    fn a_name_in_a_drawing_undone_and_redone_is_as_broken_as_it_was() {
        keeps_every_thing(&[
            (U, Sketch, 730),
            (U, Arc, 159),
            (M, LineFrom, 499),
            (M, HeldMirror, 622),
            (U, Undo, 828),
        ]);
    }

    /// Order 23743 of slice 1: the size is on nothing drawn, and the line is
    /// erased with it once more.
    #[test]
    fn a_size_left_on_an_erased_side_is_erased_with_it() {
        keeps_every_thing(&[
            (U, Rectangle, 198),
            (U, Erase, 183),
            (U, Click, 776),
            (M, Size, 762),
            (U, Redo, 994),
            (U, Redo, 994),
            (U, Erase, 682),
        ]);
    }

    /// Order 32598 of slice 1, whole: it no longer goes wrong, and cannot be made
    /// smaller.
    #[test]
    fn a_mirror_and_an_erase_stay_on_their_things_as_all_is_undone_around() {
        keeps_every_thing(&[
            (U, Rectangle, 563),
            (U, Raise, 721),
            (U, Sketch, 675),
            (U, Rectangle, 174),
            (U, Raise, 834),
            (M, SketchOnSection, 654),
            (U, PointOn, 747),
            (M, Rectangle, 12),
            (U, LineFrom, 577),
            (M, Mirror, 91),
            (U, Undo, 571),
            (U, Trim, 131),
            (M, Rule, 478),
            (M, Erase, 128),
            (U, Undo, 326),
            (U, Undo, 109),
            (U, Undo, 109),
            (U, Undo, 109),
            (U, Click, 499),
            (U, Sketch, 705),
            (M, AroundAgain, 542),
            (U, Undo, 833),
            (U, Undo, 833),
        ]);
    }

    /// The part a model goes on in without a hold, its last task taken back.
    #[test]
    fn a_task_taken_back_is_not_the_one_the_model_goes_on_with() {
        keeps_every_thing(&[
            (M, Erase, 967),
            (U, TakeTaskBack, 919),
            (M, Split, 60),
            (U, TakeTaskBack, 563),
        ]);
    }

    /// The corner is of the user's line, and there is one only with the model's.
    #[test]
    fn a_corner_cut_by_the_user_keeps_the_line_that_makes_it() {
        keeps_every_thing(&[(M, LineFrom, 364), (U, CutCorner, 388), (U, KeepSome, 989)]);
    }

    #[test]
    fn what_breaks_without_a_move_it_does_not_name_keeps_it() {
        keeps_every_thing(&[
            (M, Circle, 844),
            (M, MoveSide, 889),
            (U, Raise, 509),
            (M, Blend, 162),
            (U, Trim, 787),
            (M, Split, 890),
            (M, Mirror, 490),
            (U, KeepSome, 663),
        ]);
    }
}
