//! Slice 2 of #1369: the messages between the server and the application, one
//! line of JSON each, read back as they were written.
//!
//! ```text
//! pub enum Question {                           // from the server
//!     Open { version: String, stopped: bool },  // the first, before each command
//!     Do { path: PathBuf, command: Command },   // the path as `Open` answered it
//!     CallOff,                                  // the command under way is no longer wanted
//! }
//! pub enum Answer {                             // from the application
//!     Open { version: String, part: Option<PartOnScreen>, stopped: bool },
//!     Done { report: Report, file: Option<Vec<u8>> },
//!     Refused(String),                          // the sentence the model reads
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

mod a_model_at_work;
mod an_application_running;

use std::path::PathBuf;

use a_model_at_work::{Model, line};
use an_application_running::over_the_wire;
use larissa_mcp::{
    Answer, Command, Note, PartOnScreen, Question, Refusal, Report, Shown, View, Where,
};
use serde_json::{Value, json};

fn written(question: &Question) -> Value {
    serde_json::to_value(question).expect("it is written")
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
    ] {
        let command = Command::read(name, arguments.clone()).expect("it is read");
        let debugged = format!("{command:?}");
        let question = Question::Do {
            path: path.clone(),
            command,
        };

        let said = written(&question);
        let heard = over_the_wire(&question);

        assert_eq!(said["do"]["command"]["name"], name);
        assert_eq!(written(&heard), said, "{name}");
        let Question::Do { path: to, command } = heard else {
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
    let question = Question::Do {
        path: heard.path().to_path_buf(),
        command: Command::read("draw_line", arguments).expect("it is read"),
    };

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
        },
        Answer::Done {
            report: Report::default(),
            file: Some((0..=255).rev().collect()),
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
    let answer = Answer::Done { report, file: None };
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
