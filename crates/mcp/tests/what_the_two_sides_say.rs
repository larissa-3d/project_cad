//! Slice 2 of #1369: the messages between the server and the application, one
//! line of JSON each, read back as they were written.
//!
//! ```text
//! pub enum Question {                           // from the server
//!     Open { version: String, stopped: bool },  // the first, before each command
//!     Do {                                      // the path as `Open` answered it
//!         path: PathBuf, command: Command,
//!         held: Option<Held>,                   // what the session holds, #1370
//!         laid: bool,                           // whether that was on a screen already
//!         told: Option<PartTold>,               // the part as it was last told it, #1370
//!     },
//!     CallOff,                                  // the command under way is no longer wanted
//! }
//! pub enum Answer {                             // from the application
//!     Open { version: String, part: Option<PartOnScreen>, stopped: bool },
//!     Done { report: Report, file: Option<Vec<u8>>, held: Option<Held>, told: PartTold },
//!     Refused(String),                          // the sentence the model reads
//!     RefusedOnce { said: String, held: Option<Held>, told: PartTold },
//!     NotOpen { laid: bool },                   // that part is not on the screen: nothing done
//! }
//! pub struct PartOnScreen {
//!     pub path: PathBuf, pub name: String, pub reference: bool, pub mm_per_unit: Option<f64>,
//! }
//! ```
//!
//! All `Serialize` and `DeserializeOwned`, tagged from outside in snake_case;
//! `Answer` and `PartOnScreen` are `Clone` and `PartialEq`. `CallOff` has no
//! answer of its own: the adapter sends it once its `called_off` turns true and
//! goes on waiting for the answer to `Do`, which tells whether it came in time.
//! `Open` says whether the user stopped that session, for an application started
//! since; a build that did not say it is read as one that was not stopped.
//! A report travels with its pictures, which its own JSON, the one a model
//! reads, still leaves out.
//!
//! - `what_opens_the_conversation_is_read_by_any_build`: the one form that never
//!   changes, a field more or less included
//! - `a_command_is_given_whole` — any command, its name and its arguments
//!   — and `a_command_heard_does_what_the_one_given_does`
//! - `an_answer_comes_back_as_it_was_given` — every kind, every part of a
//!   report, to the last digit
//! - `the_pictures_travel_and_stay_out_of_the_report_a_model_reads`
//!
//! Slice 2 of #1370: what is held goes with the work, from the screen of one
//! application to a file and to the screen of another, so each side says it.
//! `hold` and `release` are commands like the others, and the version is in the
//! report, `Report::version`.
//!
//! ```text
//! pub enum Held { Steps(Vec<u32>), WholePart }  // Clone, Debug, PartialEq, Serialize,
//!     // Deserialize: the steps by the number of the operation that opened each,
//!     // the one asked first, then those the model put in after it, in order
//! ```
//!
//! ## What a session knows of the part
//!
//! The session keeps what the model was last told of the part, a light list, and
//! says it with every command, `told`; nothing before the first answer. Whoever
//! carries the command out, the window or the file, holds it against the part as
//! it is: a difference refuses a change once, and is a note on what only looks.
//! `Done` and `RefusedOnce` bring the new list, with what is held from then on.
//! The session takes both as it hears the answer and at no other moment, so an
//! answer lost leaves it as it was. `Refused` changes nothing of what it knows,
//! nor does a release, which tells nothing: its `Done` brings the list it came
//! with.
//!
//! ```text
//! pub struct PartTold { pub steps: Vec<StepTold>, pub here: u64 }
//! pub struct StepTold(pub u32, pub String, pub u64, pub bool);
//! impl PartTold { pub fn of(part: &PartDocument, held: Option<&Held>) -> Self }
//! impl Answer {
//!     /// `RefusedOnce` for `Refusal::{ChangedSince, TakenBack, UnheldAndChanged,
//!     /// HoldLost}`, of `part` as it was tried on; `Refused` for any other.
//!     pub fn refused(refusal: Refusal, part: &PartDocument, by: Holder) -> Self;
//! }
//! ```
//! `StepTold` is one thing done to the part, in the order of its list: the number
//! the part gave it, its line in the words of `read_part`, a digest of all it
//! holds, and whether it is undone. The digest is what tells a point dragged
//! elsewhere, whose line is the same; the line is kept to name what is gone.
//! `here` is a digest of the part through where the model works, the variables
//! and the scale included: the same on both sides, what changed is further on
//! than the step held. On the wire a step is an array, as a tuple is:
//! `{"steps": [[8, "step 8: extrude, sketch 3, add, distance 4", 7034, false]], "here": 911}`.
//! An eye opened, a picture and the hour of the file are not of it.
//!
//! ## What a hold is of
//!
//! `laid` turns true once a window that shows the part had the hold, whatever it
//! answered: `NotOpen` says so by its own `laid`, the part having left the screen
//! while the command computed; false again with a hold taken in the file. Laid,
//! a hold lives with the part on that screen: a session that finds the part there
//! no more, or finds nothing of its hold there, holds nothing any more.
//!
//! - `what_is_held_goes_across_both_ways`, a question that says nothing of it
//!   read as one that holds nothing, and one laid before as such
//! - `what_the_model_did_not_know_is_told_apart_from_another_refusal`
//! - `what_is_told_of_a_part_is_light_and_misses_nothing`
//! - `nothing_large_is_said_of_a_large_part`: neither its geometry nor its file,
//!   from the file to the screen included

mod a_model_at_work;
mod an_application_running;

use std::path::{Path, PathBuf};

use a_model_at_work::imports::an_import_made_editable;
use a_model_at_work::{Model, line};
use an_application_running::by_hand::{a_circle_at, a_move_of_a_corner, an_undo};
use an_application_running::either_place::a_plate_a_square_and_a_slab;
use an_application_running::{THE_MODEL, in_a_file, over_the_wire};
use larissa_mcp::{
    Answer, Command, Held, Note, PartOnScreen, PartTold, Question, Refusal, Report, Shown, View,
    Where,
};
use larissa_part::PartDocument;
use serde_json::{Value, json};

fn written(question: &Question) -> Value {
    serde_json::to_value(question).expect("it is written")
}

fn asking_for(path: &Path, command: &Command, held: Option<Held>) -> Question {
    let said = json!({"do": {"path": path, "command": command, "held": held}});
    serde_json::from_value(said).expect("it is read")
}

#[test]
fn what_opens_the_conversation_is_read_by_any_build() {
    let asked = Question::Open {
        version: "9.8.7".to_string(),
        stopped: true,
    };
    assert_eq!(
        written(&asked),
        json!({"open": {"version": "9.8.7", "stopped": true}})
    );
    for (said, was_stopped) in [
        (json!({"open": {"version": "10.0.0"}}), false),
        (
            json!({"open": {"version": "10.0.0", "stopped": true, "since": 3}}),
            true,
        ),
    ] {
        let read: Question = serde_json::from_value(said).expect("the question of another build");
        let Question::Open { version, stopped } = read else {
            panic!("it is read as something else");
        };
        assert_eq!((version.as_str(), stopped), ("10.0.0", was_stopped));
    }

    for (said, expected) in [
        (json!({"open": {"version": "10.0.0"}}), "10.0.0"),
        (
            json!({"open": {"version": "10.1.0", "part": null, "stopped": false, "mood": 1}}),
            "10.1.0",
        ),
    ] {
        let read: Answer = serde_json::from_value(said).expect("the answer of another build");
        assert_eq!(
            read,
            Answer::Open {
                version: expected.to_string(),
                part: None,
                stopped: false
            }
        );
    }
}

#[test]
fn a_command_is_given_whole() {
    let path = PathBuf::from("/parts/The \"big\" one\n \u{e9}.lpart");
    for (name, arguments) in [
        ("draw_line", line((0.1, 1.0 / 3.0), (30.0, -0.0))),
        ("describe_part", json!({})),
        (
            "extrude",
            json!({
                "sketch": 1, "distance": "width / 2", "mode": "cut",
                "areas": [{"x": 1.0, "y": 2.5}],
            }),
        ),
        (
            "fillet_corners",
            json!({
                "sketch": 1, "corners": ["point 2", {"between": ["line 1", "selected"]}],
                "radius": 5.0, "construction": true,
            }),
        ),
        (
            "look_at_part",
            json!({"views": ["three_quarter"], "names": ["faces"]}),
        ),
        ("hold", json!({"step": "sketch 2"})),
        ("hold", json!({"whole_part": true})),
        ("release", json!({})),
    ] {
        let command = Command::read(name, arguments.clone()).expect("it is read");
        let debugged = format!("{command:?}");
        let question = asking_for(&path, &command, None);

        let said = written(&question);
        let heard = over_the_wire(&question);

        assert_eq!(said["do"]["command"]["name"], name);
        assert_eq!(written(&heard), said, "{name}");
        let Question::Do {
            path: to, command, ..
        } = heard
        else {
            panic!("{name} is heard as something else");
        };
        assert_eq!(to, path);
        assert_eq!(format!("{command:?}"), debugged, "{name}");
    }
    let off = over_the_wire(&Question::CallOff);
    assert!(matches!(off, Question::CallOff));
}

#[test]
fn a_command_heard_does_what_the_one_given_does() {
    let (mut given, mut heard) = (Model::with_a_sketch(), Model::with_a_sketch());
    let arguments = json!({
        "sketch": 1, "from": {"x": 0.1, "y": 0.7},
        "to": {"x": 1.0 / 3.0, "y": 20.0}, "construction": true,
    });
    given.done("draw_line", arguments.clone());
    let command = Command::read("draw_line", arguments).expect("it is read");
    let question = asking_for(heard.path(), &command, None);

    let said = written(&over_the_wire(&question));

    let again = said["do"]["command"]["arguments"].clone();
    heard.done("draw_line", again);
    assert_eq!(heard.steps_in_the_file(), given.steps_in_the_file());
}

/// A report with something under every heading, and a note of each shape: a
/// name, a list, a number, a flag, none.
fn a_full_report() -> Report {
    Report {
        made: vec!["line 1".to_string(), "point 2".to_string()],
        held: vec![json!({"name": "rule 1", "rule": "parallel", "of": ["line 1", "x axis"]})],
        joined: vec!["point 3".to_string()],
        notes: vec![
            Note::ScaleDefined {
                millimeters_per_unit: 1.0 / 3.0,
            },
            Note::AlsoErased {
                names: vec!["a\nb".to_string()],
            },
            Note::Capped {
                step: 3,
                asked: 9,
                laid: 4,
                degrees: 90.0,
            },
            Note::BuiltOnAHair {
                step: 5,
                degrees: 0.1 + 0.2,
                harmless: false,
            },
            Note::NotSaved {
                why: "the system refused \"it\"".to_string(),
            },
            Note::ReadAgain,
            Note::ChangedFurtherOn {
                changed: vec!["undone: step 8: line, sketch 3".to_string()],
            },
            Note::TakenBack {
                held: "sketch 2".to_string(),
            },
        ],
        answer: Some(json!({"step": 3, "volume": 12000.000000000002, "none": null})),
        pictures: vec![
            Shown {
                view: View::ThreeQuarter,
                png: (0..=255).collect(),
            },
            Shown {
                view: View::Top,
                png: vec![7; 30_001],
            },
        ],
        done: Some(Where::OnTheScreen),
        version: Some(u64::MAX),
        working_at: Some("sketch 2".to_string()),
    }
}

fn what_is_told() -> PartTold {
    let part = a_plate_a_square_and_a_slab().in_the_file();
    let square = part.history.number_at(3).expect("sketch 2");
    PartTold::of(&part, Some(&Held::Steps(vec![square])))
}

#[test]
fn an_answer_comes_back_as_it_was_given() {
    let part = |mm_per_unit| PartOnScreen {
        path: PathBuf::from("/parts/Cl\u{e9} \"4\".lpart"),
        name: "Cl\u{e9} \"4\"".to_string(),
        reference: true,
        mm_per_unit,
    };
    let open = |part, stopped| Answer::Open {
        version: "2.4.0".to_string(),
        part,
        stopped,
    };
    for answer in [
        open(None, true),
        open(Some(part(None)), false),
        open(Some(part(Some(25.4))), false),
        Answer::Done {
            report: a_full_report(),
            file: None,
            held: Some(Held::Steps(vec![4, 9])),
            told: what_is_told(),
        },
        Answer::Done {
            report: Report::default(),
            file: Some((0..=255).rev().collect()),
            held: None,
            told: PartTold::of(&Model::with_a_part().in_the_file(), None),
        },
        Answer::from(Refusal::NoSuchFace("face 9".to_string())),
        Answer::RefusedOnce {
            said: "the user drew \"it\"\nsince".to_string(),
            held: Some(Held::WholePart),
            told: what_is_told(),
        },
        Answer::NotOpen { laid: true },
        Answer::NotOpen { laid: false },
    ] {
        assert_eq!(over_the_wire(&answer), answer);
    }
    let sentence = Refusal::NoSuchFace("face 9".to_string()).to_string();
    let refused = Answer::from(Refusal::NoSuchFace("face 9".to_string()));
    assert_eq!(refused, Answer::Refused(sentence));
}

#[test]
fn the_pictures_travel_and_stay_out_of_the_report_a_model_reads() {
    let report = a_full_report();
    let read_by_a_model = serde_json::to_value(&report).expect("a report is written");
    let bytes: usize = report.pictures.iter().map(|shown| shown.png.len()).sum();
    let answer = Answer::Done {
        report,
        file: None,
        held: None,
        told: PartTold::of(&Model::with_a_part().in_the_file(), None),
    };
    let line = serde_json::to_string(&answer).expect("it is written");

    assert_eq!(read_by_a_model["pictures"], Value::Null);
    assert_eq!(read_by_a_model["done"], "on the screen");
    assert!(line.len() > bytes, "the pictures are not in it");
    assert!(
        line.len() < bytes * 3 / 2 + 2_000,
        "{} characters for {bytes} bytes of pictures",
        line.len()
    );
}

#[test]
fn what_is_held_goes_across_both_ways() {
    let command = Command::read("release", json!({})).expect("it is read");
    let path = PathBuf::from("/parts/Bracket.lpart");
    for held in [
        None,
        Some(Held::WholePart),
        Some(Held::Steps(vec![4])),
        Some(Held::Steps(vec![4, 9, 11])),
    ] {
        let asked = over_the_wire(&asking_for(&path, &command, held.clone()));
        let Question::Do { held: heard, .. } = asked else {
            panic!("it is heard as something else");
        };
        assert_eq!(heard, held);
        let answer = Answer::Done {
            report: Report::default(),
            file: None,
            held,
            told: what_is_told(),
        };
        assert_eq!(over_the_wire(&answer), answer);
    }

    let silent = json!({"do": {
        "path": "/parts/Bracket.lpart", "command": {"name": "release", "arguments": {}},
    }});
    let read: Question = serde_json::from_value(silent.clone()).expect("it is read");
    assert!(matches!(
        read,
        Question::Do {
            held: None,
            laid: false,
            told: None,
            ..
        }
    ));

    for laid in [true, false] {
        let mut said = silent.clone();
        said["do"]["laid"] = json!(laid);
        let read: Question = serde_json::from_value(said).expect("it is read");
        let heard = written(&over_the_wire(&read));
        assert_eq!(heard["do"]["laid"], laid, "whether it was on a screen");
    }
}

#[test]
fn what_the_model_did_not_know_is_told_apart_from_another_refusal() {
    let mut part = a_plate_a_square_and_a_slab().in_the_file();
    let square = part.history.number_at(3).expect("sketch 2");
    let held = Held::Steps(vec![square]);
    held.laid_on(&mut part, THE_MODEL).expect("it is held");
    let changed = || Refusal::ChangedSince {
        version: 12,
        changed: "step 9: circle, sketch 3".to_string(),
    };
    let taken = || Refusal::TakenBack("sketch 2".to_string());
    let both = || Refusal::UnheldAndChanged {
        unheld: Box::new(taken()),
        version: 12,
        changed: "step 9: circle, sketch 3".to_string(),
    };
    for (refusal, said, is_kept) in [
        (changed(), changed().to_string(), true),
        (taken(), taken().to_string(), false),
        (both(), both().to_string(), false),
        (
            larissa_mcp::HoldLost::PartClosed.into(),
            Refusal::from(larissa_mcp::HoldLost::PartClosed).to_string(),
            false,
        ),
    ] {
        let answer = Answer::refused(refusal, &part, THE_MODEL);

        let held = is_kept.then(|| held.clone());
        let told = PartTold::of(&part, held.as_ref());
        assert_eq!(answer, Answer::RefusedOnce { said, held, told });
        assert_eq!(over_the_wire(&answer), answer);
    }

    let other = Refusal::NotTaken.to_string();
    let answer = Answer::refused(Refusal::NotTaken, &part, THE_MODEL);
    assert_eq!(answer, Answer::Refused(other));
}

#[test]
fn what_is_told_of_a_part_is_light_and_misses_nothing() {
    let mut part = a_plate_a_square_and_a_slab().in_the_file();
    a_move_of_a_corner(-50.0)(&mut part);
    let told = |part: &PartDocument| PartTold::of(part, None);
    let as_it_was = told(&part);
    let written = serde_json::to_value(&as_it_was).expect("it is written");
    assert_eq!(written["steps"].as_array().map(Vec::len), Some(9));
    assert_eq!(written["steps"][8][1], "step 9: move, sketch 3");
    assert_eq!(written["steps"][8][3], false);
    assert_eq!(over_the_wire(&as_it_was), as_it_was);

    let mut undone = part.clone();
    an_undo(&mut undone);
    let mut dragged_elsewhere = undone.clone();
    a_move_of_a_corner(-70.0)(&mut dragged_elsewhere);
    let line = |part: &PartDocument| told(part).steps[8].1.clone();
    assert_eq!(line(&part), line(&dragged_elsewhere), "the fixture");
    let mut one_more = part.clone();
    a_circle_at(2, 200.0)(&mut one_more);
    for (what, other) in [
        ("undone", &undone),
        ("a point dragged elsewhere", &dragged_elsewhere),
        ("a circle more", &one_more),
    ] {
        assert_ne!(told(other), as_it_was, "{what}");
    }

    let mut again = undone.clone();
    assert!(again.redo(), "it is redone");
    assert_eq!(told(&again), as_it_was, "undone then redone");
}

#[test]
fn nothing_large_is_said_of_a_large_part() {
    let made = an_import_made_editable();
    let on_the_disk = made.disk_bytes().len();
    let (mut model, application) = in_a_file(&made);
    model.done("describe_part", json!({}));
    application.opens(made.path(), &made.disk);
    for name in ["describe_part", "read_part"] {
        model.done(name, json!({}));
    }
    model.done("start_sketch", json!({"plane": "xy"}));
    let longest = application.window().longest_question;
    assert!(on_the_disk > 3_000, "the fixture is of {on_the_disk} bytes");
    assert!(longest < 600, "{longest} bytes are said of two steps");

    let circles = 400;
    application.by_hand(|part| {
        for rank in 0..circles {
            a_circle_at(0, 100.0 + 20.0 * f64::from(rank))(part);
        }
    });
    model.done("describe_part", json!({}));
    model.done("describe_part", json!({}));
    let longest = application.window().longest_question;
    let at_most = 600 + 100 * usize::try_from(circles).expect("a count");
    assert!(longest < at_most, "{longest} bytes for {circles} steps");
    assert!(longest > 10_000, "the list is not said: {longest} bytes");
}
