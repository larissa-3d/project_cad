//! A user and a model at work, in random orders, on a part whose names a hole had
//! moved or lost before they were kept on their things.
//!
//! Beyond the *Done when* of #1435, which
//! `a_name_stays_on_its_thing_when_an_earlier_step_changes.rs` transcribes. Such a
//! part cannot be made anew from what each name was meant for, as
//! `two_at_work_in_any_order.rs` does: the file does not say it. After each step
//! of an order, two things hold instead:
//! - the part built again, and the part opened again, are the live one;
//! - with every step since the part was whole taken back, the hole that did the
//!   damage among them, each name is on its own thing.
//!
//! The orders are those the other campaign draws, played from the damaged part,
//! the hole being the user's, then a model's.
//!
//! - `random_orders_on_a_part_the_user_damaged_agree`,
//!   `random_orders_on_a_part_a_model_damaged_agree`, in the gate
//! - `many_random_orders_on_a_damaged_part_agree`, run by hand:
//!
//! ```text
//! CAO_FIRST_ORDER=0 CAO_ORDERS=20000 cargo test --release -p larissa_part \
//!     --test two_at_work_on_a_damaged_part -- --ignored --nocapture
//! ```

mod a_change_beneath;
mod a_damaged_part;
mod blocks;
mod in_any_order;
mod two_at_work;

use std::collections::BTreeSet;
use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};

use a_change_beneath::{built_again, moved, put_away_and_opened};
use a_damaged_part::{Damaged, Hand, a_damaged_part};
use in_any_order::acting::{Acting, What};
use in_any_order::campaign::{asked_for, drawn, keep_every_thing};
use in_any_order::{Asked, Tally, Who, apart, as_done_by, is_out_of_order, said_by};
use larissa_part::{Operation, PartDocument};
use larissa_solid::soundness::Random;
use two_at_work::{THE_MODEL, reopened};

/// How many the gate plays, by each hand that did the damage.
const IN_THE_GATE: u64 = 12;

struct AtWork {
    damaged: Damaged,
    /// The part was whole there.
    floor: usize,
    tally: Tally,
}

impl AtWork {
    fn on(damaged: &Damaged) -> Self {
        let damaged = damaged.clone();
        let floor = damaged.whole.history.operations().len();
        let tally = Tally::default();
        Self {
            damaged,
            floor,
            tally,
        }
    }

    fn does(&mut self, rank: usize, (who, what, from): Asked) -> bool {
        let mut random = Random::seeded(u64::from(from) + 1);
        let part = &mut self.damaged.part;
        match what {
            What::Undo => as_done_by(part, who, |part| {
                let next = part.history.left_to_undo().next();
                next.is_some_and(|place| place >= self.floor) && part.undo()
            }),
            What::Redo => as_done_by(part, who, PartDocument::redo),
            What::Click => {
                let above = part.history.operations().len() - self.floor;
                part.rewind_to(self.floor + random.below(above + 1));
                true
            }
            What::TakeTaskBack | What::PutTaskBack | What::KeepSome | What::TakeBackAllTheSame => {
                let tasks = part.history.tasks();
                if tasks.is_empty() {
                    return false;
                }
                let task = &tasks[random.below(tasks.len())].operations;
                let some = task.iter().copied();
                let task: BTreeSet<u32> = match what {
                    What::KeepSome => some.filter(|_| random.chance(0.6)).collect(),
                    _ => some.collect(),
                };
                match what {
                    What::PutTaskBack => part.put_back(&task).is_ok(),
                    What::TakeTaskBack => part.take_back(&task).is_ok(),
                    _ => part.take_back_all_the_same(&task).is_ok(),
                }
            }
            What::SaveAndOpen => {
                *part = reopened(part);
                true
            }
            What::PutAwayAndOpen => {
                *part = put_away_and_opened(part);
                true
            }
            // Each needs what the other campaign noted of every step.
            What::RaiseAgain | What::AroundAgain => false,
            _ => {
                let theirs = match who {
                    Who::U => part.clone(),
                    Who::M => part.copy_to_work_on_as(THE_MODEL),
                };
                let on = theirs.as_recorded_on().unwrap_or(theirs);
                let mut acting = Acting {
                    part: &on,
                    random,
                    rank,
                };
                let next = part.history.next_number();
                let asked = acting.operation(what);
                let among = asked.as_ref().filter(|_| what == What::PutIn);
                let among = among.map(|raised| acting.among(raised));
                if let Some(operation) = asked {
                    as_done_by(part, who, |part| match operation {
                        raised if let Some(among) = among => {
                            among.is_some_and(|after| part.insert_after(after, raised).is_some())
                        }
                        Operation::Variable(change) => part.change_variable(change).is_ok(),
                        other => part.apply(other).is_some(),
                    });
                }
                part.history.next_number() != next
            }
        }
    }

    fn holds(&self) -> Result<(), String> {
        let Damaged { part, whole, laid } = &self.damaged;
        let mut wrong = apart(part, &built_again(part), "built again");
        wrong.extend(apart(part, &reopened(part), "opened again"));
        let mut back = part.clone();
        back.rewind_to(self.floor);
        let meant = laid.places(whole);
        wrong.extend(moved(&meant, &laid.places(&back), "all taken back"));
        let back = laid.places(&reopened(&back));
        wrong.extend(moved(&meant, &back, "all taken back, then opened again"));
        match wrong.is_empty() {
            true => Ok(()),
            false => Err(wrong.join("\n  ")),
        }
    }

    fn goes(&mut self, rank: usize, asked: Asked) -> Result<(), String> {
        if !self.does(rank, asked) {
            return Ok(());
        }
        self.tally.steps += 1;
        *self.tally.did.entry(asked.1).or_default() += 1;
        self.tally.out_of_order += usize::from(is_out_of_order(&self.damaged.part));
        self.holds()
    }
}

fn plays_on(damaged: &Damaged, order: &[Asked]) -> Result<Tally, String> {
    let mut at_work = AtWork::on(damaged);
    for (rank, asked) in order.iter().enumerate() {
        let step = format!("after step {} ({:?} {:?})", rank + 1, asked.0, asked.1);
        let goes = AssertUnwindSafe(|| at_work.goes(rank + 1, *asked));
        match catch_unwind(goes) {
            Err(why) => return Err(format!("{step}: it panics: {}", said_by(&*why))),
            Ok(Err(wrong)) => return Err(format!("{step}: {wrong}")),
            Ok(Ok(())) => {}
        }
    }
    Ok(at_work.tally)
}

fn agree(seeds: Range<u64>, damaged_by: Hand) -> Tally {
    let damaged = a_damaged_part(damaged_by);
    keep_every_thing(drawn(seeds), |order| plays_on(&damaged, order))
}

#[test]
fn random_orders_on_a_part_the_user_damaged_agree() {
    let tally = agree(0..IN_THE_GATE, Hand::User);
    assert!(tally.out_of_order > 20, "it tries little: {tally:?}");
}

#[test]
fn random_orders_on_a_part_a_model_damaged_agree() {
    let tally = agree(0..IN_THE_GATE, Hand::Model);
    assert!(tally.out_of_order > 20, "it tries little: {tally:?}");
}

#[test]
#[ignore = "a campaign, run by hand: see the head of this file"]
fn many_random_orders_on_a_damaged_part_agree() {
    agree(asked_for(), Hand::User);
    agree(asked_for(), Hand::Model);
}

/// Orders the campaign found going wrong, one of a sort.
mod found {
    use super::Who::{M, U};
    use super::{Asked, Hand, a_damaged_part, plays_on};
    use crate::in_any_order::Replayable;
    use crate::in_any_order::acting::What::*;

    fn keeps_every_thing(damaged_by: Hand, order: &[Asked]) {
        if let Err(wrong) = plays_on(&a_damaged_part(damaged_by), order) {
            panic!("{wrong}\n{}", Replayable(order));
        }
    }

    #[test]
    fn a_trim_in_the_drawing_of_the_hole() {
        keeps_every_thing(Hand::User, &[(M, Trim, 439)]);
    }

    #[test]
    fn a_drawing_on_a_face_then_a_point_of_a_model_s() {
        for damaged_by in [Hand::User, Hand::Model] {
            keeps_every_thing(damaged_by, &[(U, SketchOnFace, 761), (M, PointOn, 533)]);
        }
    }

    #[test]
    fn a_corner_rounded_beside_a_new_drawing() {
        for damaged_by in [Hand::User, Hand::Model] {
            keeps_every_thing(damaged_by, &[(U, Sketch, 582), (U, Round, 72)]);
        }
    }

    #[test]
    fn a_move_then_the_model_s_hole_taken_back() {
        keeps_every_thing(Hand::Model, &[(U, Move, 284), (U, TakeTaskBack, 459)]);
    }
}
