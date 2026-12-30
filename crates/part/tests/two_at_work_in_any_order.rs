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
//! It was not asked of one hand before #1435: a corner rounded in the drawing a
//! block was raised from gives the block one more face, and what stood on the next
//! block moved on. An order that came to that was left there. Now it is a fault, of
//! one hand as of two, and no order is left aside. What is not asked is that the
//! third thing an operation lays stays the same one when it lays another number:
//! that is #1443, and the third is the third it lays now, or is said lost.
//!
//! The same orders done by the user alone, undo and redo among them, are held to it
//! too: `one_hand_at_work_is_never_at_fault`.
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
//! #1435 adds a part saved, or put away, then opened and gone on with, and an
//! extrusion put in among the steps. Just opened from what it showed, the part is
//! the same once one undid and redid while the other's last was out.
//!
//! #1371 adds, in orders of its own, what the user took out of the model's work sent
//! again by the model: known after each step, in the part live or opened, and
//! nothing the model never did taken for it.
//! - `what_the_user_took_out_is_known_in_any_order`, in the gate
//! - `what_the_user_took_out_is_known_in_many_orders`, run by hand
//!
//! An order that fails is made as small as it can be and printed as the Rust that
//! plays it again: it goes in `found`, a test of its own. An order told there by its
//! number is the one drawn when it was found: a kind of step put in `ODDS`, or taken
//! out of it, has each number play another.
//! - `an_order_prints_as_the_rust_that_plays_it`
//! - `every_kind_of_step_is_drawn`: the gate would tell nothing of one that never
//!   comes

mod a_change_beneath;
mod in_any_order;
mod two_at_work;

use std::ops::Range;

use in_any_order::acting::{ODDS, What};
use in_any_order::again::plays_again;
use in_any_order::campaign::{asked_for, drawn, keep_every_thing};
use in_any_order::{Asked, Replayable, Who, order, plays};

/// How many the gate plays.
const IN_THE_GATE: u64 = 150;

/// The same orders by the user alone.
fn by_one_hand(seeds: Range<u64>) -> impl Iterator<Item = (u64, Vec<Asked>)> {
    drawn(seeds).map(|(seed, mut order)| {
        order.iter_mut().for_each(|(who, ..)| *who = Who::U);
        (seed, order)
    })
}

#[test]
fn one_hand_at_work_is_never_at_fault() {
    let tally = keep_every_thing(by_one_hand(0..IN_THE_GATE), plays);
    assert_eq!(tally.out_of_order, 0, "{tally:?}");
}

#[test]
#[ignore = "a campaign, run by hand: see the head of this file"]
fn one_hand_at_work_is_never_at_fault_in_many_orders() {
    keep_every_thing(by_one_hand(asked_for()), plays);
}

#[test]
fn random_orders_keep_every_thing() {
    let tally = keep_every_thing(drawn(0..IN_THE_GATE), plays);
    assert!(tally.out_of_order > 100, "it tries little: {tally:?}");
}

#[test]
#[ignore = "a campaign, run by hand: see the head of this file"]
fn many_random_orders_keep_every_thing() {
    keep_every_thing(drawn(asked_for()), plays);
}

/// How many of the orders where what was taken out is sent again the gate plays,
/// from past those of the others on.
const SENT_AGAIN_IN_THE_GATE: Range<u64> = 1_000_000..1_000_050;

#[test]
fn what_the_user_took_out_is_known_in_any_order() {
    let tally = keep_every_thing(drawn(SENT_AGAIN_IN_THE_GATE), plays_again);
    let tried = [tally.sent_again, tally.never_done];
    assert!(tried.iter().all(|times| *times > 100), "{tally:?}");
}

#[test]
#[ignore = "a campaign, run by hand: see the head of this file"]
fn what_the_user_took_out_is_known_in_many_orders() {
    keep_every_thing(drawn(asked_for()), plays_again);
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

/// Found by that campaign: something laid before what was taken out went out or
/// came back once the part had been opened again.
#[test]
fn what_was_taken_out_is_known_once_opened_and_what_is_before_it_crossed() {
    use What::*;
    use Who::{M, U};
    let orders: [&[Asked]; 2] = [
        &[
            (M, Ellipse, 516),
            (M, Around, 419),
            (U, Click, 941),
            (M, PutAwayAndOpen, 266),
            (U, Redo, 653),
        ],
        &[
            (M, Line, 52),
            (U, Click, 480),
            (M, LineFrom, 397),
            (M, Size, 42),
            (M, Ellipse, 833),
            (U, Click, 149),
        ],
    ];
    let wrong = orders.map(|order| plays_again(order).err());
    assert!(wrong.iter().all(Option::is_none), "{wrong:#?}");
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

    /// Order 15086 of #1436: the side erased leaves the first block one less.
    #[test]
    fn a_drawing_stays_on_the_second_block_when_a_side_of_the_first_goes() {
        for who in [U, M] {
            keeps_every_thing(&[
                (U, Rectangle, 162),
                (U, Raise, 526),
                (U, Sketch, 600),
                (U, Rectangle, 585),
                (U, Raise, 497),
                (U, SketchOnFace, 414),
                (who, Erase, 6),
            ]);
        }
    }

    /// Order 15748 of slice 2 of #1436, as it was drawn then.
    #[test]
    fn a_drawing_stays_on_its_face_when_one_after_it_is_undone_and_a_side_goes() {
        keeps_every_thing(&[
            (U, Rectangle, 17),
            (U, Raise, 283),
            (U, Sketch, 448),
            (U, Rectangle, 776),
            (U, Raise, 343),
            (U, SketchOnFace, 895),
            (U, Rectangle, 548),
            (M, SketchOnFace, 692),
            (U, Undo, 833),
            (U, Erase, 735),
        ]);
    }

    /// Order 20526 of slice 1 of #1436, as it was drawn then.
    #[test]
    fn a_blend_stays_on_its_edge_once_the_part_is_built_again() {
        keeps_every_thing(&[
            (U, Rectangle, 364),
            (U, Raise, 314),
            (U, Sketch, 53),
            (U, Rectangle, 795),
            (U, Raise, 684),
            (U, Blend, 572),
            (U, Blend, 45),
            (U, Undo, 994),
            (U, Raise, 765),
            (M, Round, 298),
            (U, Blend, 486),
            (U, PointOn, 224),
        ]);
    }

    /// The model's names are counted while the drawing they are in is out, on a
    /// part opened from what it showed.
    #[test]
    fn what_a_model_drew_comes_back_with_the_sketch_once_put_away_and_opened() {
        keeps_every_thing(&[
            (U, Sketch, 834),
            (U, PutAwayAndOpen, 746),
            (M, Rectangle, 304),
            (M, MoveMany, 25),
            (U, Undo, 45),
        ]);
    }

    #[test]
    fn a_held_copy_comes_back_with_the_sketch_once_put_away_and_opened() {
        keeps_every_thing(&[
            (U, Sketch, 817),
            (U, PutAwayAndOpen, 618),
            (M, Circle, 503),
            (M, HeldMirror, 743),
            (U, Undo, 944),
        ]);
    }

    #[test]
    fn a_rectangle_comes_back_with_the_sketch_whoever_put_the_part_away() {
        keeps_every_thing(&[
            (U, Sketch, 106),
            (M, Rectangle, 912),
            (M, PointOn, 572),
            (M, PutAwayAndOpen, 628),
        ]);
        keeps_every_thing(&[
            (M, Sketch, 973),
            (U, Rectangle, 569),
            (U, MoveSide, 868),
            (M, PutAwayAndOpen, 215),
        ]);
    }
}
