//! A model refused three times in a row is blocked: here in the file of a part,
//! no application running. The Done when of #1371 is transcribed in
//! `what_the_user_undid_is_not_done_again.rs`, and the same on the screen is in
//! `crates/app/tests/a_model_blocked_by_its_refusals.rs`.
//!
//! - `three_refusals_in_a_row_block_the_session`: of one reason or of several,
//!   reads in between; the second says that "one more" blocks it, the third
//!   that it is blocked, after its reason, and what is asked once blocked is refused, saying to "ask the user", who may open the
//!   part in the "application". What it did stays, what it held is let go, and
//!   what only looks is answered
//! - `what_is_done_in_between_starts_the_count_again`
//! - `a_change_of_the_user_s_and_arguments_not_read_count_for_nothing`
//! - `what_counts_for_nothing_leaves_the_count_as_it_was`: neither those nor a
//!   hold taken, given back or refused clears it; nor does a command called off,
//!   `a_command_called_off_leaves_the_count_as_it_was`
//! - `a_hold_refused_over_and_over_blocks_nothing`
//! - `a_disk_that_refuses_to_write_blocks_nothing`, nor a file that is gone for a
//!   while — `a_file_gone_for_a_while_blocks_nothing`; nor whatever else is not the
//!   model's doing — `what_is_not_the_model_s_doing_does_not_count`
//! - `another_session_is_not_blocked_with_it`

mod a_model_at_work;
mod an_application_running;

use a_model_at_work::steps::by_the_user;
use a_model_at_work::{Model, at};
use an_application_running::by_hand::a_circle_at;
use an_application_running::either_place::{Placed, a_plate_a_square_and_a_slab, everywhere};
use an_application_running::{says, sentence};
use larissa_mcp::{Command, FileWhy, Refusal, RefusedInARow};
use larissa_part::{FileError, Folders};
use serde_json::{Value, json};

const ONE_MORE: &str = "one more";
const ASK: &str = "ask the user";

type Asked = (&'static str, Value);

/// The eight steps by hand, in their file with no application.
fn in_the_file() -> Placed {
    let [_, in_the_file] = everywhere(|| by_the_user(a_plate_a_square_and_a_slab()));
    in_the_file
}

fn a_circle(sketch: usize, along: f64) -> Asked {
    let circle = json!({"sketch": sketch, "center": at(along, 100.0), "radius": 5.0});
    ("draw_circle", circle)
}

/// One the part refuses, with the word its reason holds.
fn refused_one() -> (Asked, &'static str) {
    (a_circle(99, 0.0), "sketch 99")
}

fn is_refused(model: &mut Model, ((name, arguments), word): (Asked, &str)) -> String {
    let said = sentence(model, name, arguments);
    says(&said, &[word]);
    said
}

fn does(placed: &mut Placed, (name, arguments): Asked) {
    placed.done(name, arguments);
}

fn is_blocked(placed: &mut Placed) {
    let (name, arguments) = a_circle(2, 700.0);
    let said = placed.refused(name, arguments);
    says(&said, &["three", ASK, "application"]);
}

#[test]
fn three_refusals_in_a_row_block_the_session() {
    let alike = [refused_one(), refused_one(), refused_one()];
    let raise = json!({"sketch": 98, "distance": 10.0, "mode": "add"});
    let size = json!({"sketch": 2, "of": ["line 99"], "value": 5.0});
    let unlike = [
        (("extrude", raise), "sketch 98"),
        (("set_dimension", size), "line 99"),
        refused_one(),
    ];
    for refused in [alike, unlike] {
        for looks in [false, true] {
            let mut placed = in_the_file();
            placed.holds("sketch 2");
            does(&mut placed, a_circle(2, 100.0));
            let mut said = Vec::new();
            for one in refused.clone() {
                said.push(is_refused(&mut placed.model, one));
                if looks && said.len() < 3 {
                    placed.done("describe_part", json!({}));
                }
            }

            assert!(!said[0].contains(ONE_MORE), "at the first: {}", said[0]);
            says(&said[1], &[ONE_MORE]);
            assert!(!said[2].contains(ONE_MORE), "at the third: {}", said[2]);
            says(&said[2], &["you are blocked", ASK, "application"]);
            is_blocked(&mut placed);
            is_blocked(&mut placed);
            // That the hold is over may be told once, whatever comes first.
            let looked = placed.model.ask("describe_part", json!({}));
            let read = looked.unwrap_or_else(|_| placed.done("describe_part", json!({})));
            let read = serde_json::to_value(read).expect("a report is written");
            assert_eq!(read["working_at"], Value::Null, "the hold is let go");
            let circles = placed.part().sketches()[1].live_circles().count();
            assert_eq!(circles, 1, "what it did stays");
        }
    }
}

#[test]
fn what_is_done_in_between_starts_the_count_again() {
    let mut placed = in_the_file();
    for along in [100.0, 200.0, 300.0] {
        let first = is_refused(&mut placed.model, refused_one());
        assert!(!first.contains(ONE_MORE), "at {along}: {first}");
        let second = is_refused(&mut placed.model, refused_one());
        says(&second, &[ONE_MORE]);
        does(&mut placed, a_circle(2, along));
    }
}

#[test]
fn a_change_of_the_user_s_and_arguments_not_read_count_for_nothing() {
    let mut placed = in_the_file();
    is_refused(&mut placed.model, refused_one());
    is_refused(&mut placed.model, refused_one());
    for along in [100.0, 200.0, 300.0] {
        placed.by_hand(a_circle_at(2, along));
        let (name, arguments) = refused_one().0;
        let said = placed.refused(name, arguments);
        says(&said, &["the part changed outside"]);
        assert!(!said.contains(ONE_MORE), "it is to be sent again: {said}");
        let said = sentence(&mut placed.model, "draw_circle", json!({"sketch": "two"}));
        says(&said, &["the arguments of draw_circle"]);
    }

    does(&mut placed, a_circle(2, 100.0));

    for _ in 0..3 {
        is_refused(&mut placed.model, refused_one());
    }
    is_blocked(&mut placed);
}

type CountsForNothing = fn(&mut Placed);

const COUNT_FOR_NOTHING: [(&str, CountsForNothing); 5] = [
    ("the user changed the part", |placed| {
        placed.by_hand(a_circle_at(2, 100.0));
        let (name, arguments) = a_circle(2, 200.0);
        let said = placed.refused(name, arguments);
        says(&said, &["the part changed outside"]);
    }),
    ("arguments not read", |placed| {
        let asked = json!({"sketch": "two"});
        let said = sentence(&mut placed.model, "draw_circle", asked);
        says(&said, &["the arguments of draw_circle"]);
    }),
    ("a hold refused", |placed| {
        let said = placed.refused("hold", json!({"step": "sketch 99"}));
        assert!(!said.contains(ONE_MORE), "{said}");
    }),
    ("a hold taken, then given back", |placed| {
        placed.holds("sketch 2");
        placed.done("release", json!({}));
    }),
    ("given back with nothing held", |placed| {
        let _ = placed.model.ask("release", json!({}));
    }),
];

#[test]
fn what_counts_for_nothing_leaves_the_count_as_it_was() {
    for (what, happens) in COUNT_FOR_NOTHING {
        let mut placed = in_the_file();
        is_refused(&mut placed.model, refused_one());
        is_refused(&mut placed.model, refused_one());

        happens(&mut placed);

        let third = is_refused(&mut placed.model, refused_one());
        assert!(!third.contains(ONE_MORE), "after {what}: {third}");
        is_blocked(&mut placed);
    }
}

#[test]
fn a_hold_refused_over_and_over_blocks_nothing() {
    let mut placed = in_the_file();
    for _ in 0..4 {
        let said = placed.refused("hold", json!({"step": "sketch 99"}));
        assert!(!said.contains(ONE_MORE), "{said}");
    }
    does(&mut placed, a_circle(2, 100.0));
}

#[test]
fn a_command_called_off_leaves_the_count_as_it_was() {
    let made = in_the_file().model;
    let mut session = Model::session_on(&made.disk);
    let mut gives = |is_called_off: bool, (name, arguments): Asked| {
        let command = Command::read(name, arguments).expect("it is read");
        let answered = session.carry_out_unless(move || is_called_off, command);
        answered.map(drop).map_err(|refusal| refusal.to_string())
    };
    let open = ("open_part", json!({"path": made.path()}));
    assert_eq!(gives(false, open), Ok(()));
    for _ in 0..2 {
        let said = gives(false, refused_one().0).expect_err("there is no such sketch");
        says(&said, &["sketch 99"]);
    }

    let said = gives(true, a_circle(2, 100.0)).expect_err("it is called off");
    says(&said, &["cancelled"]);

    let said = gives(false, refused_one().0).expect_err("there is no such sketch");
    says(&said, &["sketch 99"]);
    let said = gives(false, a_circle(2, 100.0)).expect_err("it is blocked");
    says(&said, &["three", ASK]);
}

type Refuses = fn(FileError) -> Refusal;

/// Three times over, none of which is the model's doing; then it is done.
fn is_no_affair_of_its_own(placed: &mut Placed, goes_wrong: fn(&Placed, bool)) {
    goes_wrong(placed, true);
    for _ in 0..3 {
        let (name, arguments) = a_circle(2, 100.0);
        let said = sentence(&mut placed.model, name, arguments);
        for word in [ONE_MORE, "blocked"] {
            assert!(!said.contains(word), "it is counted: {said}");
        }
    }
    goes_wrong(placed, false);
    does(placed, a_circle(2, 100.0));
}

#[test]
fn a_disk_that_refuses_to_write_blocks_nothing() {
    is_no_affair_of_its_own(&mut in_the_file(), |placed, is_refusing| {
        placed.model.disk.refuse_writes(is_refusing);
    });
}

#[test]
fn a_file_gone_for_a_while_blocks_nothing() {
    is_no_affair_of_its_own(&mut in_the_file(), |placed, is_gone| {
        let aside = placed.model.path().with_extension("aside");
        let moved = match is_gone {
            true => placed.model.disk.rename(placed.model.path(), &aside),
            false => placed.model.disk.rename(&aside, placed.model.path()),
        };
        moved.expect("the file is moved");
    });
}

#[test]
fn what_is_not_the_model_s_doing_does_not_count() {
    let (name, arguments) = a_circle(2, 100.0);
    let command = Command::read(name, arguments).expect("it is read");
    let refused = || FileError::Refused("/parts/Bracket.lpart".into());
    let not_its_own: [(&str, Refuses); 3] = [
        ("a bug", |_| Refusal::Crashed),
        ("the disk", |why| Refusal::File(FileWhy::Disk(why))),
        ("the file gone", |why| {
            Refusal::LostOnDisk(FileWhy::Disk(why))
        }),
    ];
    let mut counted = Vec::new();
    for (what, refusal) in not_its_own {
        let mut in_a_row = RefusedInARow::default();
        for _ in 0..3 {
            in_a_row.counts(&command, refusal(refused()));
        }
        counted.extend(in_a_row.is_blocked().then_some(what));
    }
    assert!(counted.is_empty(), "{counted:?} blocks a model");

    let mut in_a_row = RefusedInARow::default();
    for _ in 0..3 {
        in_a_row.counts(&command, Refusal::NothingDrawn);
    }
    assert!(in_a_row.is_blocked(), "what it asked for does");
}

#[test]
fn another_session_is_not_blocked_with_it() {
    let mut placed = in_the_file();
    for _ in 0..3 {
        is_refused(&mut placed.model, refused_one());
    }
    let mut another = placed.model.beside();
    another.done("open_part", json!({"path": placed.model.path()}));

    let (name, arguments) = a_circle(2, 100.0);
    another.done(name, arguments);

    placed.done("describe_part", json!({}));
    is_blocked(&mut placed);
}
