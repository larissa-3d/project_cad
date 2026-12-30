//! What a model did and the user undid is refused when the model sends it again,
//! with the words that name it, until the user allows it.
//!
//! Closes #1371.
//! - A refusal gives its reason, such as "the user undid your hole" or "the user
//!   holds sketch 2". — the first,
//!   `whatever_the_user_undid_is_refused_by_its_name_when_sent_again`; the
//!   second, a sketch the user is in, by
//!   `a_fillet_that_would_rest_on_the_sketch_the_user_is_in_names_it` in
//!   `crates/app/tests/a_model_holds_a_step_on_the_screen.rs`
//! - A command the user undid is refused until the user allows it again. They
//!   allow it in the application, by a button beside a message saying what the
//!   model wanted to do again; the model cannot allow it itself. —
//!   `whatever_the_user_undid_is_refused_by_its_name_when_sent_again`,
//!   `nothing_the_model_does_allows_it`; the message and the button, by
//!   `allowed_in_the_window_it_is_done_once_and_refused_again_once_undone` in
//!   `crates/app/tests/a_model_asks_to_do_again_what_was_undone.rs`
//! - After three refusals in a row the model is blocked, and the application says
//!   why. — no test: here, held in the file by
//!   `three_refusals_in_a_row_block_the_session` in
//!   `a_model_refused_three_times.rs`, and on the screen by
//!   `three_refusals_in_a_row_block_the_model_and_the_window_says_why` in
//!   `crates/app/tests/a_model_blocked_by_its_refusals.rs`
//!
//! And of the second besides, on the screen and in the file with no application:
//! - "the user undid your circle in sketch 1", the words held one by one, and
//!   that it is allowed in the application; undone with the whole task, with some
//!   of its lines or by a click back —
//!   `whatever_the_user_undid_is_refused_by_its_name_when_sent_again`
//! - a click back the user went on from — `undone_and_gone_on_from_it_is_refused_too`
//! - `once_the_numbers_have_shifted_it_is_known_still`
//! - `in_a_new_sketch_at_the_same_place_it_is_the_same_thing`, and on another
//!   plane it is not
//! - `after_a_save_another_session_is_refused_too`
//! - let through: `what_is_not_a_redo_is_done`
//! - a command that does several things at once is one:
//!   `a_command_that_does_several_things_is_refused_whole`, whatever was drawn since
//!
//! A redo is told by what would be recorded, no tolerance: a millimetre aside is
//! let through, which the issue accepts.

mod a_model_at_work;
mod an_application_running;

use std::collections::BTreeSet;

use a_model_at_work::matter::{a_block, body, edge_between, name_of, the_top};
use a_model_at_work::steps::by_the_user;
use a_model_at_work::{Model, at};
use an_application_running::by_hand::a_circle_at;
use an_application_running::either_place::{Placed, a_plate_a_square_and_a_slab, everywhere};
use an_application_running::says;
use larissa_mcp::{Command, Report};
use larissa_part::{Operation, PartDocument, PointRef};
use serde_json::{Value, json};

type Asked = (&'static str, Value);
type Asks = fn(&mut Model) -> Asked;

/// The eight steps, all by hand.
fn the_user_s_part() -> Model {
    by_the_user(a_plate_a_square_and_a_slab())
}

fn a_circle(sketch: u64, along: f64) -> Asked {
    let circle = json!({"sketch": sketch, "center": at(along, 100.0), "radius": 5.0});
    ("draw_circle", circle)
}

fn a_cut(_: &mut Model) -> Asked {
    let areas = [at(15.0, 15.0)];
    let cut = json!({"sketch": 2, "areas": areas, "distance": 10.0, "mode": "cut"});
    ("extrude", cut)
}

/// The far edge of the slab at its top, by the name it has now.
fn a_chamfer(model: &mut Model) -> Asked {
    let edge = edge_between(&body(model), [60.0, 0.0, 4.0], [60.0, 30.0, 4.0]);
    let chamfer = json!({"edges": [name_of(&edge)], "shape": "chamfer", "size": 1.0});
    ("blend_edges", chamfer)
}

/// What each command is, asked of the part as it stands, and the words that name
/// it.
const EACH: [(Asks, &[&str]); 6] = [
    (|_| a_circle(2, 100.0), &["circle", "sketch 2"]),
    (a_cut, &["extrusion", "sketch 2"]),
    (a_chamfer, &["chamfer"]),
    (
        |_| {
            let size = json!({"sketch": 2, "of": ["line 1"], "value": 12.0});
            ("set_dimension", size)
        },
        &["dimension", "sketch 2"],
    ),
    (
        |_| ("change_extrusion", json!({"step": 3, "distance": 12.0})),
        &["step 3"],
    ),
    (
        |_| ("set_variable", json!({"name": "width", "value": 60.0})),
        &["variable", "width"],
    ),
];

fn does(placed: &mut Placed, (name, arguments): Asked) -> Report {
    placed.done(name, arguments)
}

/// Starts a sketch there and answers its number.
fn starts(placed: &mut Placed, lies: &Value) -> u64 {
    let started = placed.done("start_sketch", lies.clone());
    let named = started.made.iter();
    let mut numbers = named.filter_map(|name| name.strip_prefix("sketch ")?.parse().ok());
    numbers.next().expect("the sketch it made")
}

/// What the user undoes with, of what is after the eight steps.
#[derive(Clone, Copy, Debug)]
enum Way {
    /// « Tout annuler ».
    TheWholeTask,
    /// « Annuler le reste », the first of the task being kept.
    ItsLineAlone,
    /// A click on the line before it.
    AClickBack,
}

/// The user undoes the last thing done.
fn the_user_undoes(placed: &Placed, way: Way) {
    placed.by_hand(|part| {
        let last = part.history.operations().len() - 1;
        let number = part.history.number_at(last).expect("in the list");
        match way {
            Way::AClickBack => part.rewind_to(last),
            Way::ItsLineAlone => assert_eq!(part.take_back(&BTreeSet::from([number])), Ok(())),
            Way::TheWholeTask => takes_back_the_last_task(part),
        }
        assert!(part.history.is_undone(last), "{way:?}: the fixture");
    });
}

fn takes_back_the_last_task(part: &mut PartDocument) {
    let task = part.history.tasks().last().expect("a task").number;
    let going = part.rest_of(task, &BTreeSet::new());
    assert_eq!(part.take_back(&going), Ok(()));
}

/// The command is refused as one the user undid; the model knows it is undone.
fn is_refused_as_undone(placed: &mut Placed, (name, arguments): Asked, words: &[&str]) {
    placed.done("describe_part", json!({}));
    let said = placed.refused(name, arguments);
    is_said_undone(&said, words);
}

fn is_said_undone(said: &str, words: &[&str]) {
    says(said, &["the user undid your", "application"]);
    says(said, words);
}

#[test]
fn whatever_the_user_undid_is_refused_by_its_name_when_sent_again() {
    for (asks, words) in EACH {
        for way in [Way::TheWholeTask, Way::ItsLineAlone, Way::AClickBack] {
            for mut placed in everywhere(the_user_s_part) {
                if matches!(way, Way::ItsLineAlone) {
                    does(&mut placed, a_circle(2, 300.0));
                }
                let asked = asks(&mut placed.model);
                does(&mut placed, asked);
                the_user_undoes(&placed, way);

                let again = asks(&mut placed.model);
                is_refused_as_undone(&mut placed, again, words);
            }
        }
    }
}

#[test]
fn undone_and_gone_on_from_it_is_refused_too() {
    for mut placed in everywhere(the_user_s_part) {
        does(&mut placed, a_circle(2, 100.0));
        the_user_undoes(&placed, Way::AClickBack);
        placed.by_hand(a_circle_at(2, 300.0));

        is_refused_as_undone(&mut placed, a_circle(2, 100.0), &["circle", "sketch 2"]);
    }
}

#[test]
fn once_the_numbers_have_shifted_it_is_known_still() {
    for (asks, words) in &EACH[..3] {
        for mut placed in everywhere(the_user_s_part) {
            let asked = asks(&mut placed.model);
            does(&mut placed, asked);
            the_user_undoes(&placed, Way::TheWholeTask);
            placed.done("describe_part", json!({}));

            // A box apart, put in between the plate and all that comes after it.
            placed.holds("step 3");
            let sketch = starts(&mut placed, &json!({"plane": "xy"}));
            let corners =
                json!({"sketch": sketch, "corner": at(200.0, 0.0), "opposite": at(220.0, 20.0)});
            placed.done("draw_rectangle", corners);
            let raise = json!({"sketch": sketch, "distance": 10.0, "mode": "add"});
            placed.done("extrude", raise);
            placed.done("release", json!({}));

            let again = asks(&mut placed.model);
            is_refused_as_undone(&mut placed, again, words);
        }
    }
}

#[test]
fn in_a_new_sketch_at_the_same_place_it_is_the_same_thing() {
    for on_the_top in [false, true] {
        for mut placed in everywhere(|| by_the_user(a_block())) {
            let lies = match on_the_top {
                true => json!({"face": the_top(&mut placed.model)}),
                false => json!({"plane": "yz"}),
            };
            let sketch = starts(&mut placed, &lies);
            does(&mut placed, a_circle(sketch, 100.0));
            the_user_undoes(&placed, Way::TheWholeTask);
            placed.done("describe_part", json!({}));

            let another = starts(&mut placed, &lies);
            let named = format!("sketch {sketch}");
            let same = a_circle(another, 100.0);
            is_refused_as_undone(&mut placed, same, &["circle", &named]);

            does(&mut placed, a_circle(another, 300.0));
            let elsewhere = starts(&mut placed, &json!({"plane": "xz"}));
            does(&mut placed, a_circle(elsewhere, 100.0));
        }
    }
}

/// The rectangle, and the rules that keep it one.
fn a_rectangle(high: f64) -> Asked {
    let corners = json!({
        "sketch": 2,
        "corner": at(200.0, 0.0),
        "opposite": at(230.0, high),
    });
    ("draw_rectangle", corners)
}

#[test]
fn a_command_that_does_several_things_is_refused_whole() {
    for drawn_since in [false, true] {
        for mut placed in everywhere(the_user_s_part) {
            does(&mut placed, a_rectangle(20.0));
            let last = placed.part().history.operations().last().cloned();
            let several = matches!(&last, Some(Operation::Gesture(done)) if done.len() > 1);
            assert!(several, "the fixture: {last:?}");
            the_user_undoes(&placed, Way::TheWholeTask);
            if drawn_since {
                placed.by_hand(|part| {
                    part.apply(Operation::AddSegment {
                        sketch: 1,
                        start: PointRef::New((0.0, 300.0).into()),
                        end: PointRef::New((30.0, 300.0).into()),
                        construction: false,
                    });
                });
            }

            is_refused_as_undone(&mut placed, a_rectangle(20.0), &["sketch 2"]);

            does(&mut placed, a_rectangle(25.0));
        }
    }
}

#[test]
fn after_a_save_another_session_is_refused_too() {
    for way in [Way::TheWholeTask, Way::AClickBack] {
        for mut placed in everywhere(the_user_s_part) {
            does(&mut placed, a_circle(2, 100.0));
            the_user_undoes(&placed, way);
            let disk = placed.model.disk.clone();
            let path = placed.model.path().to_path_buf();
            if let Some(application) = &placed.application {
                application.closes_the_part(&disk);
            }

            let mut another = placed.model.beside();
            another.done("open_part", json!({"path": path}));
            let (name, arguments) = a_circle(2, 100.0);
            let said = another.refused(name, arguments);
            is_said_undone(&said, &["circle", "sketch 2"]);
            if let Some(application) = &placed.application {
                application.opens(&path, &disk);
                is_refused_as_undone(&mut placed, a_circle(2, 100.0), &["circle", "sketch 2"]);
            }
        }
    }
}

#[test]
fn nothing_the_model_does_allows_it() {
    let tools = Command::tools().into_iter().map(|tool| tool.name);
    let allows = |name: &&str| {
        let words = ["allow", "authori", "permit", "unblock", "let_go_on"];
        words.iter().any(|word| name.contains(word))
    };
    let allowing: Vec<&str> = tools.filter(allows).collect();
    assert!(allowing.is_empty(), "a model allows itself: {allowing:?}");

    for mut placed in everywhere(the_user_s_part) {
        does(&mut placed, a_circle(2, 100.0));
        the_user_undoes(&placed, Way::TheWholeTask);
        placed.done("describe_part", json!({}));
        let said = placed.refused("redo", json!({}));
        says(&said, &["the user", "circle, sketch 2"]);
        let path = placed.model.path().to_path_buf();
        for (name, arguments) in [
            ("open_part", json!({"path": path})),
            ("hold", json!({"step": "sketch 2"})),
            ("set_variable", json!({"name": "width", "value": 60.0})),
            ("undo", json!({})),
            ("release", json!({})),
        ] {
            placed.done(name, arguments);
            // Something else done, which keeps the refusals from being in a row.
            does(&mut placed, a_circle(2, 300.0));
            placed.done("undo", json!({}));
            is_refused_as_undone(&mut placed, a_circle(2, 100.0), &["circle", "sketch 2"]);
        }
    }
}

#[test]
fn what_is_not_a_redo_is_done() {
    for mut placed in everywhere(the_user_s_part) {
        let place = placed.place();
        starts(&mut placed, &json!({"plane": "yz"}));
        does(&mut placed, a_circle(2, 100.0));
        the_user_undoes(&placed, Way::TheWholeTask);
        placed.done("describe_part", json!({}));

        starts(&mut placed, &json!({"plane": "yz"}));
        does(&mut placed, a_circle(2, 101.0));
        let wider = json!({"sketch": 2, "center": at(100.0, 100.0), "radius": 6.0});
        placed.done("draw_circle", wider);

        // What the model undid itself.
        does(&mut placed, a_circle(2, 400.0));
        placed.done("undo", json!({}));
        does(&mut placed, a_circle(2, 400.0));

        // What the user put back, and it undoes itself since.
        does(&mut placed, a_circle(2, 500.0));
        placed.by_hand(|part| {
            let last = part.history.operations().len() - 1;
            let last = BTreeSet::from([part.history.number_at(last).expect("in the list")]);
            assert_eq!(part.take_back(&last), Ok(()));
            assert_eq!(part.put_back(&last), Ok(()));
        });
        placed.done("describe_part", json!({}));
        placed.done("undo", json!({}));
        does(&mut placed, a_circle(2, 500.0));

        // The hand of the user is never refused.
        does(&mut placed, a_circle(2, 200.0));
        the_user_undoes(&placed, Way::ItsLineAlone);
        let circles = |placed: &Placed| placed.part().sketches()[1].live_circles().count();
        let before = circles(&placed);
        placed.by_hand(|part| {
            let history = &part.history;
            let undone = history.operations().last().expect("the circle").clone();
            part.apply(undone);
        });
        assert_eq!(circles(&placed), before + 1, "{place}");
    }
}
