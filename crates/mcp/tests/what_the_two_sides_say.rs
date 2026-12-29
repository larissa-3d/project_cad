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
//!     },
//!     CallOff,                                  // the command under way is no longer wanted
//! }
//! pub enum Answer {                             // from the application
//!     Open { version: String, part: Option<PartOnScreen>, stopped: bool },
//!     Done { report: Report, file: Option<Vec<u8>>, held: Option<Held> },   // held once done
//!     Refused(String),                          // the sentence the model reads
//!     TakenBack(String),                        // refused too: the session holds nothing more
//!     NotOpen,                                  // that part is not on the screen: nothing done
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
//! `laid` turns true once a question that says `held` was given to an application
//! that shows the part, whatever it answered, or once the application answered
//! that the session holds something; false again with a hold taken in the file.
//! An application that finds nothing of a hold laid before does not lay it
//! again: the part it was on went away, and the session is told that it is lost.
//!
//! - `what_is_held_goes_across_both_ways`, a question that says nothing of it
//!   read as one that holds nothing, and one laid before as such
//! - `a_step_taken_back_is_told_apart_from_another_refusal`

mod a_model_at_work;
mod an_application_running;

use std::path::{Path, PathBuf};

use a_model_at_work::{Model, line};
use an_application_running::over_the_wire;
use larissa_mcp::{
    Answer, Command, Held, Note, PartOnScreen, Question, Refusal, Report, Shown, View, Where,
};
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
        },
        Answer::Done {
            report: Report::default(),
            file: Some((0..=255).rev().collect()),
            held: None,
        },
        Answer::from(Refusal::NoSuchFace("face 9".to_string())),
        Answer::NotOpen,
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
        };
        assert_eq!(over_the_wire(&answer), answer);
    }

    let silent = json!({"do": {
        "path": "/parts/Bracket.lpart", "command": {"name": "release", "arguments": {}},
    }});
    let read: Question = serde_json::from_value(silent.clone()).expect("it is read");
    assert!(matches!(read, Question::Do { held: None, .. }));

    for laid in [true, false] {
        let mut said = silent.clone();
        said["do"]["laid"] = json!(laid);
        let read: Question = serde_json::from_value(said).expect("it is read");
        let heard = written(&over_the_wire(&read));
        assert_eq!(heard["do"]["laid"], laid, "whether it was on a screen");
    }
}

#[test]
fn a_step_taken_back_is_told_apart_from_another_refusal() {
    let refusal = || Refusal::TakenBack("sketch 2".to_string());
    let answer = Answer::from(refusal());

    assert_eq!(answer, Answer::TakenBack(refusal().to_string()));
    assert_eq!(over_the_wire(&answer), answer);
    let changed = Refusal::ChangedSince {
        version: 12,
        changed: "step 9: circle, sketch 3".to_string(),
    };
    let said = changed.to_string();
    assert_eq!(Answer::from(changed), Answer::Refused(said));
}
