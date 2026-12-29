//! A step made by a command of a model says so in the history, for as long as
//! it is there.
//!
//! The names asserted, all on `larissa_part::History`:
//! - `sign_as_a_model(&mut self, since: usize)`: everything recorded from that
//!   place of the list on is a model's. `since` is what `History::mark` gave,
//!   or `History::applied` before a command that drops what was undone. What
//!   stands before it is left as it was, and so is a list that ends before it;
//! - `is_by_a_model(&self, position: usize) -> bool`: whether the operation at
//!   that place of the list, a `Line::position`, is a model's. A place past the
//!   end is nobody's: `false`.
//!
//! In the file, `design/history.json` holds `by_a_model`, the numbers of the
//! operations a model made, in the order they were made, beside `variables`;
//! the field is absent when there are none. The version of the part does not
//! change: an application before the field opens the part without its marks.
//!
//! Compacting lays a sketch again from what it is, not line for line. What it
//! says of the author is therefore said of the step: every line laid for a
//! sketch is a model's as soon as a model made one of the operations in effect
//! under that sketch; the line of a volume or a blend, as soon as a model
//! raised it or changed it; the line of a variable, as soon as a model added it
//! or changed it. What was undone is dropped, and counts for nothing.
//!
//! Closes #1369
//! - A command of the model acts on the part open on the screen and shows as it
//!   lands — no test: here, a later slice of the issue
//! - A command may name the user's selection: "this face" is the face selected
//!   — no test: here, a later slice of the issue
//! - A step made by the model is marked in the history — recorded,
//!   `a_line_recorded_as_a_model_s_says_so_and_one_by_hand_does_not`; undone
//!   and redone, `undoing_and_redoing_leave_each_line_to_its_author`; dropped,
//!   `what_is_recorded_after_a_model_s_line_was_dropped_is_not_a_model_s`;
//!   folded, `a_gesture_folded_from_what_a_model_made_is_a_model_s`; compacted,
//!   `compacting_marks_a_step_as_soon_as_a_model_made_any_of_it`,
//!   `compacting_drops_the_mark_of_what_was_undone`,
//!   `compacting_marks_a_variable_as_soon_as_a_model_wrote_it`; edited,
//!   `a_model_s_step_changed_by_hand_stays_a_model_s_and_the_change_does_not`;
//!   moved, `a_model_s_step_put_in_among_the_others_keeps_its_mark`; saved,
//!   `the_marks_are_there_when_the_part_is_opened_again`. That every command of
//!   a model marks what it makes is held in
//!   `crates/mcp/tests/a_command_marks_what_it_makes.rs`, and the word the
//!   panel shows in `crates/app/tests/a_model_s_step_in_the_history.rs`
//! - The application shows that a model is working, and a button stops it. The
//!   steps it already made stay — no test: here, a later slice of the issue
//! - Ctrl+Z takes back the last thing done, whoever did it — no test: here, a
//!   later slice of the issue
//! - With no model connected, working by hand is unchanged — the file's half,
//!   `a_part_made_by_hand_is_written_as_it_was_before_the_marks`; the rest is a
//!   later slice of the issue

use std::cell::RefCell;
use std::io::{Cursor, Read};
use std::path::Path;

use glam::DVec2;
use larissa_part::{
    ExtrusionMode, FileError, Files, History, Operation, PartDocument, PointRef, VariableChange,
    VariableId,
};
use larissa_sketch::WorkPlane;
use serde_json::{Value, json};

const PART: &str = "/parts/Bracket.lpart";

const INDEX_ENTRY: &str = "design/history.json";

/// The one file these tests write, never on a disk.
#[derive(Default)]
struct OneFile(RefCell<Vec<u8>>);

impl Files for OneFile {
    fn read(&self, _: &Path) -> Result<Vec<u8>, FileError> {
        Ok(self.0.borrow().clone())
    }

    fn write(&self, _: &Path, bytes: &[u8]) -> Result<(), FileError> {
        self.0.replace(bytes.to_vec());
        Ok(())
    }

    fn exists(&self, _: &Path) -> bool {
        !self.0.borrow().is_empty()
    }
}

fn long_ago() -> chrono::DateTime<chrono::Utc> {
    "2026-12-29T09:00:00Z".parse().expect("a date")
}

fn an_empty_part() -> PartDocument {
    PartDocument::new("Bracket", long_ago())
}

fn a_sketch_on(plane: WorkPlane) -> Operation {
    Operation::CreateSketch { plane, on: None }
}

fn a_line_in(sketch: usize, height: f64) -> Operation {
    Operation::AddSegment {
        sketch,
        start: PointRef::New(DVec2::new(100.0, height)),
        end: PointRef::New(DVec2::new(130.0, height)),
        construction: false,
    }
}

fn a_square_in(sketch: usize) -> Operation {
    Operation::AddRectangle {
        sketch,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::splat(20.0)),
        construction: false,
    }
}

fn the_square_raised(part: &PartDocument, sketch: usize, distance: f64) -> Operation {
    Operation::Extrude {
        sketch,
        areas: part.areas_at(sketch, &[DVec2::splat(10.0)]),
        distance: distance.into(),
        mode: ExtrusionMode::Add,
    }
}

fn variable(name: &str) -> Operation {
    Operation::Variable(VariableChange::Added {
        name: name.to_string(),
        formula: 5.0.into(),
    })
}

fn by_hand(part: &mut PartDocument, operation: Operation) {
    let before = part.history.operations().len();
    part.apply(operation);
    assert_eq!(
        part.history.operations().len(),
        before + 1,
        "the fixture wants its operation recorded",
    );
}

fn by_a_model(part: &mut PartDocument, operation: Operation) {
    let since = part.history.mark();
    by_hand(part, operation);
    part.history.sign_as_a_model(since);
}

/// Of each operation of the list, whether it is a model's.
fn marks(history: &History) -> Vec<bool> {
    (0..history.operations().len())
        .map(|position| history.is_by_a_model(position))
        .collect()
}

/// The same, step by step in the order of the part.
fn marks_by_step(history: &History) -> Vec<Vec<bool>> {
    history
        .steps()
        .iter()
        .map(|step| {
            step.operations()
                .iter()
                .map(|number| {
                    let position = history.position_of(*number).expect("it is in the list");
                    history.is_by_a_model(position)
                })
                .collect()
        })
        .collect()
}

/// By hand a sketch and a line, by a model a second line, by hand a third.
fn a_line_of_a_model_between_two_by_hand() -> PartDocument {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch_on(WorkPlane::XY));
    by_hand(&mut part, a_line_in(0, 0.0));
    by_a_model(&mut part, a_line_in(0, 10.0));
    by_hand(&mut part, a_line_in(0, 20.0));
    part
}

fn saved(part: &PartDocument) -> OneFile {
    let files = OneFile::default();
    part.save(&files, Path::new(PART), long_ago())
        .expect("the part is saved");
    files
}

fn opened(files: &OneFile) -> PartDocument {
    PartDocument::load(files, Path::new(PART)).expect("the part opens")
}

/// Every entry of the saved part, in the order of the archive.
fn entries(files: &OneFile) -> Vec<(String, String)> {
    let bytes = files.read(Path::new(PART)).expect("the part is there");
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("a part is a zip");
    (0..archive.len())
        .map(|rank| {
            let mut entry = archive.by_index(rank).expect("an entry");
            let mut text = String::new();
            entry.read_to_string(&mut text).expect("a text");
            (entry.name().expect("a name").to_string(), text)
        })
        .collect()
}

fn the_index(files: &OneFile) -> Value {
    let (_, text) = entries(files)
        .into_iter()
        .find(|(name, _)| name == INDEX_ENTRY)
        .expect("a part holds its history");
    serde_json::from_str(&text).expect("the history is JSON")
}

#[test]
fn a_line_recorded_as_a_model_s_says_so_and_one_by_hand_does_not() {
    let part = a_line_of_a_model_between_two_by_hand();

    assert_eq!(marks(&part.history), [false, false, true, false]);
    assert!(
        !part.history.is_by_a_model(4),
        "a place past the end is said to be a model's",
    );
}

#[test]
fn undoing_and_redoing_leave_each_line_to_its_author() {
    let mut part = a_line_of_a_model_between_two_by_hand();

    part.undo();
    part.undo();
    assert_eq!(
        marks(&part.history),
        [false, false, true, false],
        "undone, and still there to be redone",
    );

    part.redo();
    part.redo();
    assert_eq!(marks(&part.history), [false, false, true, false], "redone");
}

#[test]
fn what_is_recorded_after_a_model_s_line_was_dropped_is_not_a_model_s() {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch_on(WorkPlane::XY));
    by_a_model(&mut part, a_line_in(0, 10.0));
    let marked_first = marks(&part.history);

    part.undo();
    part.apply(a_line_in(0, 20.0));

    assert_eq!(
        (marked_first, marks(&part.history)),
        (vec![false, true], vec![false, false]),
        "a line drawn by hand where a model's was",
    );
    assert_eq!(
        the_index(&saved(&part)).get("by_a_model"),
        None,
        "the file names a line that is no longer there",
    );
}

#[test]
fn a_gesture_folded_from_what_a_model_made_is_a_model_s() {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch_on(WorkPlane::XY));
    by_hand(&mut part, a_line_in(0, 0.0));

    let first = part.history.mark();
    by_a_model(&mut part, a_line_in(0, 10.0));
    by_a_model(&mut part, a_line_in(0, 20.0));
    part.history.fold_into_one_gesture(first);
    assert_eq!(
        marks(&part.history),
        [false, false, true],
        "two operations of a model folded",
    );

    let second = part.history.mark();
    by_hand(&mut part, a_line_in(0, 30.0));
    by_a_model(&mut part, a_line_in(0, 40.0));
    part.history.fold_into_one_gesture(second);
    assert_eq!(
        marks(&part.history),
        [false, false, true, true],
        "one by hand and one of a model folded",
    );

    let third = part.history.mark();
    by_hand(&mut part, a_line_in(0, 50.0));
    by_hand(&mut part, a_line_in(0, 60.0));
    part.history.fold_into_one_gesture(third);
    assert_eq!(
        marks(&part.history),
        [false, false, true, true, false],
        "two by hand folded",
    );
}

/// Sketch 1 by hand but for one line, sketch 2 by hand alone, sketch 3 of a
/// model alone, then sketch 2's square raised by hand and raised again by a
/// model.
fn four_steps_of_two_authors() -> PartDocument {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch_on(WorkPlane::XY));
    by_hand(&mut part, a_line_in(0, 0.0));
    by_a_model(&mut part, a_line_in(0, 10.0));
    by_hand(&mut part, a_sketch_on(WorkPlane::XY));
    by_hand(&mut part, a_square_in(1));
    by_a_model(&mut part, a_sketch_on(WorkPlane::XZ));
    by_a_model(&mut part, a_line_in(2, 0.0));
    let raised = the_square_raised(&part, 1, 10.0);
    by_hand(&mut part, raised);
    let change = Operation::EditMatter {
        raised_by: part.history.number_at(7).expect("the extrusion"),
        to: Box::new(the_square_raised(&part, 1, 15.0)),
    };
    by_a_model(&mut part, change);
    part
}

#[test]
fn compacting_marks_a_step_as_soon_as_a_model_made_any_of_it() {
    let mut part = four_steps_of_two_authors();

    part.compact_history();

    let steps = marks_by_step(&part.history);
    let of_a_model: Vec<(bool, bool)> = steps
        .iter()
        .map(|lines| {
            (
                lines.iter().any(|marked| *marked),
                lines.iter().all(|marked| *marked),
            )
        })
        .collect();
    assert_eq!(
        of_a_model,
        [(true, true), (false, false), (true, true), (true, true)],
        "of the sketch of both, the one by hand, the one of a model and the extrusion a model \
         changed, whether a line and whether every line is a model's: {steps:?}",
    );
}

#[test]
fn compacting_drops_the_mark_of_what_was_undone() {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch_on(WorkPlane::XY));
    by_hand(&mut part, a_line_in(0, 0.0));
    by_a_model(&mut part, a_sketch_on(WorkPlane::XZ));
    by_a_model(&mut part, a_line_in(0, 10.0));
    part.undo();

    part.compact_history();

    assert_eq!(
        marks_by_step(&part.history),
        [vec![false, false], vec![true]],
        "the line undone in the sketch by hand, and the sketch of a model left in effect",
    );
}

#[test]
fn compacting_marks_a_variable_as_soon_as_a_model_wrote_it() {
    let mut part = an_empty_part();
    by_hand(&mut part, variable("by_hand"));
    by_hand(&mut part, variable("changed"));
    by_a_model(&mut part, variable("added"));
    by_a_model(
        &mut part,
        Operation::Variable(VariableChange::Edited {
            variable: VariableId(1),
            name: "changed".to_string(),
            formula: 8.0.into(),
        }),
    );

    part.compact_history();

    let named: Vec<(String, bool)> = part
        .history
        .operations()
        .iter()
        .enumerate()
        .map(|(position, operation)| match operation {
            Operation::Variable(VariableChange::Added { name, .. }) => {
                (name.clone(), part.history.is_by_a_model(position))
            }
            other => panic!("only variables are laid again: {other:?}"),
        })
        .collect();
    assert_eq!(
        named,
        [("by_hand", false), ("changed", true), ("added", true)]
            .map(|(name, marked)| (name.to_string(), marked)),
    );
}

#[test]
fn a_model_s_step_changed_by_hand_stays_a_model_s_and_the_change_does_not() {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch_on(WorkPlane::XY));
    by_hand(&mut part, a_square_in(0));
    let raised = the_square_raised(&part, 0, 10.0);
    by_a_model(&mut part, raised);

    let change = Operation::EditMatter {
        raised_by: part.history.number_at(2).expect("the extrusion"),
        to: Box::new(the_square_raised(&part, 0, 25.0)),
    };
    by_hand(&mut part, change);
    by_hand(&mut part, a_line_in(0, 0.0));

    assert!(
        (part.body().volume() - 10_000.0).abs() < 1e-6,
        "the fixture wants the change in effect: {}",
        part.body().volume(),
    );
    assert_eq!(marks(&part.history), [false, false, true, false, false]);
}

#[test]
fn a_model_s_step_put_in_among_the_others_keeps_its_mark() {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch_on(WorkPlane::XY));
    by_hand(&mut part, a_sketch_on(WorkPlane::XZ));
    let since = part.history.mark();
    part.insert_after(0, a_sketch_on(WorkPlane::YZ));
    part.history.sign_as_a_model(since);
    let in_the_middle = [vec![false], vec![true], vec![false]];

    assert_eq!(marks_by_step(&part.history), in_the_middle, "put in");
    let again = opened(&saved(&part));
    assert_eq!(marks_by_step(&again.history), in_the_middle, "opened again");
    part.compact_history();
    assert_eq!(marks_by_step(&part.history), in_the_middle, "compacted");
}

#[test]
fn the_marks_are_there_when_the_part_is_opened_again() {
    let mut part = a_line_of_a_model_between_two_by_hand();
    by_a_model(&mut part, variable("width"));
    part.undo();
    part.undo();
    part.undo();
    let files = saved(&part);

    let mut again = opened(&files);

    assert_eq!(
        marks(&again.history),
        [false, false, true, false, true],
        "the lines undone before the part was saved among them",
    );
    assert_eq!(again.history, part.history);
    again.redo();
    assert_eq!(marks(&again.history), [false, false, true, false, true]);
    assert_eq!(the_index(&files)["by_a_model"], json!([3, 5]));
    assert_eq!(
        again.metadata.schema_version, 1,
        "a part with marks is still read by an application before them",
    );
}

/// The files of that part, as the application wrote them before the marks.
const INDEX_BY_HAND: &str = r#"{
  "steps": [
    {
      "kind": "sketch",
      "plane": {
        "origin": [
          0.0,
          0.0,
          0.0
        ],
        "u": [
          1.0,
          0.0,
          0.0
        ],
        "v": [
          0.0,
          1.0,
          0.0
        ]
      },
      "on": null,
      "operations": [
        2,
        3
      ],
      "number": 1
    }
  ],
  "variables": [
    1
  ],
  "applied": 2,
  "last_operation_number": 3,
  "last_sketch_number": 1
}"#;

const SKETCH_BY_HAND: &str = r#"{
  "operations": [
    {
      "AddSegment": {
        "sketch": 0,
        "start": {
          "New": [
            100.0,
            0.0
          ]
        },
        "end": {
          "New": [
            130.0,
            0.0
          ]
        },
        "construction": false
      }
    }
  ]
}"#;

const VARIABLES_BY_HAND: &str = r#"{
  "changes": [
    {
      "Added": {
        "name": "width",
        "formula": 5.0
      }
    }
  ]
}"#;

#[test]
fn a_part_made_by_hand_is_written_as_it_was_before_the_marks() {
    let mut part = an_empty_part();
    by_hand(&mut part, variable("width"));
    by_hand(&mut part, a_sketch_on(WorkPlane::XY));
    by_hand(&mut part, a_line_in(0, 0.0));
    part.undo();

    let files = saved(&part);

    let mut written = entries(&files);
    let (first, _) = written.remove(0);
    assert_eq!(first, "part.json");
    assert_eq!(
        written,
        [
            (INDEX_ENTRY, INDEX_BY_HAND),
            ("design/sketch-0/steps.json", SKETCH_BY_HAND),
            ("design/variables.json", VARIABLES_BY_HAND),
        ]
        .map(|(name, text)| (name.to_string(), text.to_string())),
    );
    assert_eq!(opened(&files).history, part.history);
}
