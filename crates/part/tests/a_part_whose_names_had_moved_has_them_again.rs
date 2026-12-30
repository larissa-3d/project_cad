//! A part written before names were kept on their things, where a hole in the plate
//! had moved or lost those of all that was on the block: what is told of it, and
//! that it is right again once nothing stands under a name.
//!
//! Found in review of #1435, whose *Done when* is transcribed in
//! `a_name_stays_on_its_thing_when_an_earlier_step_changes.rs`, beside the hole alone
//! undone, redone, or another made then:
//! - a second hole made first, saved in between or not, and both undone in every
//!   order the history allows, whoever made each: the part is the same live, built
//!   again and opened again at every point, and right once both are out, whatever
//!   is done then — `two_holes_of_the_user_s`,
//!   `the_user_s_hole_then_one_of_a_model_s`,
//!   `a_model_s_hole_then_one_of_the_user_s`, `two_holes_of_a_model_s`

mod a_change_beneath;
mod a_damaged_part;
mod blocks;
mod two_at_work;

use std::collections::BTreeSet;

use a_change_beneath::{Laid, in_every_way, moved, none_moved};
use a_damaged_part::{Damaged, Hand, a_damaged_part};
use blocks::a_circle;
use larissa_part::PartDocument;
use two_at_work::{reopened, the_model_redoes, the_model_undoes};

/// A hole, by who made it and its number.
type Hole = (Hand, u32);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// Each undoes their own.
    Undone,
    /// The user takes the model's back, by its number.
    TakenBack,
}

impl Way {
    fn out(self, part: &mut PartDocument, (by, number): Hole) -> bool {
        match (by, self) {
            (Hand::User, _) => part.undo(),
            (Hand::Model, Way::Undone) => the_model_undoes(part),
            (Hand::Model, Way::TakenBack) => part.take_back(&BTreeSet::from([number])).is_ok(),
        }
    }

    fn back(self, part: &mut PartDocument, (by, number): Hole) -> bool {
        match (by, self) {
            (Hand::User, _) => part.redo(),
            (Hand::Model, Way::Undone) => the_model_redoes(part),
            (Hand::Model, Way::TakenBack) => part.put_back(&BTreeSet::from([number])).is_ok(),
        }
    }
}

struct Told {
    laid: Laid,
    whole: PartDocument,
    wrong: Vec<String>,
}

impl Told {
    /// The part is the same however it is read.
    fn alike(&mut self, part: &PartDocument, when: &str) {
        let live = self.laid.places(part);
        for (way, read) in in_every_way(part) {
            let when = format!("{when}, {way}, which the live part has elsewhere");
            self.wrong
                .extend(moved(&live, &self.laid.places(&read), &when));
            assert_eq!(read.history, part.history, "{when}");
            let [read, live] = [&read, part].map(PartDocument::broken_steps);
            if read != live {
                let told = format!("[{when}] {read:?} said broken, not {live:?}");
                self.wrong.push(told);
            }
        }
    }

    /// The same, and every name is on its own thing.
    fn right(&mut self, part: &PartDocument, when: &str) {
        let meant = self.laid.places(&self.whole);
        self.wrong
            .extend(moved(&meant, &self.laid.places(part), when));
        self.alike(part, when);
    }
}

fn two_holes(first: Hand, second: Hand) {
    let Damaged { part, whole, laid } = a_damaged_part(first);
    let floor = whole.history.operations().len();
    let wrong = Vec::new();
    let mut told = Told { laid, whole, wrong };
    let mut both = part.clone();
    let moved_them = both.history.number_at(floor).expect("the hole");
    let since = second.does(&mut both, a_circle(0, (60.0, 65.0), 3.0));
    told.alike(&both, "a second hole");
    let (one, other) = ((first, moved_them), (second, since));
    let ways = match first == Hand::Model || second == Hand::Model {
        true => vec![Way::Undone, Way::TakenBack],
        false => vec![Way::Undone],
    };
    for (saved, both) in [("", both.clone()), (", saved", reopened(&both))] {
        for way in &ways {
            for order in [[other, one], [one, other]] {
                let last_first = order[0] == other;
                if !last_first && first == second && *way == Way::Undone {
                    continue;
                }
                let which = if last_first { "last" } else { "first" };
                let case = format!("a second hole{saved}, {way:?} the {which} before the other");
                both_out_then_on(&mut told, both.clone(), *way, order, &case);
            }
        }
        let mut clicked = both.clone();
        clicked.rewind_to(floor);
        told.right(
            &clicked,
            &format!("a second hole{saved}, a click before both"),
        );
        clicked.rewind_to(floor + 2);
        told.right(&clicked, &format!("a second hole{saved}, a click and back"));
    }
    none_moved(told.wrong);
}

fn both_out_then_on(told: &mut Told, mut part: PartDocument, way: Way, out: [Hole; 2], case: &str) {
    assert!(way.out(&mut part, out[0]), "{case}");
    told.alike(&part, &format!("{case}, one of them out"));
    assert!(way.out(&mut part, out[1]), "{case}");
    told.right(&part, &format!("{case}, both out"));

    for by in [Hand::User, Hand::Model] {
        let mut on = part.clone();
        by.does(&mut on, a_circle(0, (60.0, 60.0), 4.0));
        told.right(&on, &format!("{case}, then a hole by the {by:?}"));
    }
    for hole in [out[1], out[0]] {
        assert!(way.back(&mut part, hole), "{case}, back");
        told.right(&part, &format!("{case}, both out, then {hole:?} back"));
    }
}

#[test]
fn two_holes_of_the_user_s() {
    two_holes(Hand::User, Hand::User);
}

#[test]
fn the_user_s_hole_then_one_of_a_model_s() {
    two_holes(Hand::User, Hand::Model);
}

#[test]
fn a_model_s_hole_then_one_of_the_user_s() {
    two_holes(Hand::Model, Hand::User);
}

#[test]
fn two_holes_of_a_model_s() {
    two_holes(Hand::Model, Hand::Model);
}
