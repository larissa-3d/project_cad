//! What a session does with the file under it.
//!
//! - a file changed on disk since it was last read is refused, the part is read
//!   again, and the next command works on it —
//!   `a_file_changed_outside_is_refused_then_read_again`
//! - one changed while the command computes is not written over either: the
//!   sentence and what follows are the same —
//!   `a_file_changed_while_a_command_computes_is_not_written_over`
//! - what the window wrote meanwhile and is no step, the eye of a section, is
//!   kept: the command is done again on the part read afresh, and refused, once,
//!   when a step differs too —
//!   `what_is_no_step_is_kept_when_it_is_written_as_a_command_computes`
//! - one that changes again at each try is given up, the file as the other wrote
//!   it, and the next command works —
//!   `a_file_that_changes_at_each_try_is_left_as_the_other_wrote_it`
//! - a write the disk refuses leaves the part as it was —
//!   `a_write_the_disk_refuses_leaves_the_part_as_it_was`
//! - a refusal leaves history, redo tail and bytes alone —
//!   `a_refusal_leaves_the_history_the_redo_tail_and_the_bytes_alone`
//! - a part name already taken is noted —
//!   `a_part_name_already_taken_is_noted_and_numbered`

mod a_model_at_work;

use a_model_at_work::sections::{
    BESIDE_THE_STEPS, a_block_with_two_sections, eyes, is_written_by_the_window,
};
use a_model_at_work::{Model, line};
use larissa_mcp::{Note, Refusal};
use larissa_part::{Files, PartDocument};
use serde_json::json;

#[test]
fn a_file_changed_outside_is_refused_then_read_again() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 0.0), (30.0, 0.0)));
    let mut the_application = model.beside();
    the_application.done("open_part", json!({"path": model.path()}));
    the_application.done("draw_line", line((0.0, 0.0), (0.0, 20.0)));
    let as_the_application_left_it = model.disk_bytes();

    let said = model
        .ask("draw_line", line((0.0, 0.0), (5.0, 5.0)))
        .expect_err("a file changed outside was written over")
        .to_string();

    assert!(
        said.contains("changed outside"),
        "the refusal does not say the file changed: {said}"
    );
    assert_eq!(
        as_the_application_left_it,
        model.disk_bytes(),
        "the refused command wrote the file"
    );
    assert_eq!(
        model.standing().expect("a part is open").operations.len(),
        3,
        "the part was not read again: the application's line is missing"
    );

    let report = model.done("draw_line", line((0.0, 0.0), (5.0, 5.0)));

    assert!(
        report.made.contains(&"line 3".to_string()),
        "the next line is the third of the part that was read again: {report:?}"
    );
    let steps = model.steps_in_the_file();
    assert_eq!(
        steps.len(),
        4,
        "a sketch and three lines were asked for: {steps:?}"
    );
}

#[test]
fn a_file_changed_while_a_command_computes_is_not_written_over() {
    let mut model = Model::with_a_sketch();
    let as_it_was = model.disk_bytes();
    let mut the_application = model.beside();
    the_application.done("open_part", json!({"path": model.path()}));
    the_application.done("draw_line", line((0.0, 0.0), (0.0, 20.0)));
    let as_the_application_left_it = model.disk_bytes();
    let path = model.path().to_path_buf();
    model.disk.write(&path, &as_it_was).expect("written");
    model
        .disk
        .change_once_read(&path, as_the_application_left_it.clone());

    let answered = model.ask("draw_line", line((3.0, 3.0), (5.0, 5.0)));

    assert!(
        model.disk_bytes() == as_the_application_left_it,
        "what the application saved meanwhile was written over"
    );
    let said = answered
        .expect_err("the command says it was carried out")
        .to_string();
    assert!(said.contains("changed outside"), "{said}");
    let report = model.done("draw_line", line((3.0, 3.0), (5.0, 5.0)));
    assert!(
        report.made.contains(&"line 2".to_string()),
        "the part was not read again: {report:?}"
    );
}

/// A model with the block and its two sections open, holding sketch 1 or not,
/// and what the window writes as the next command computes.
fn written_as_it_computes(is_held: bool, does: impl FnOnce(&mut PartDocument)) -> Model {
    let made = a_block_with_two_sections();
    let mut model = made.beside();
    model.done("open_part", json!({"path": made.path()}));
    if is_held {
        model.done("hold", json!({"step": "sketch 1"}));
    }
    let as_it_was = model.disk_bytes();
    is_written_by_the_window(&made, does);
    let as_the_window_left_it = model.disk_bytes();
    let path = model.path().to_path_buf();
    model.disk.write(&path, &as_it_was).expect("written");
    model.disk.change_once_read(&path, as_the_window_left_it);
    model
}

#[test]
fn what_is_no_step_is_kept_when_it_is_written_as_a_command_computes() {
    let mut wrong = Vec::new();
    for (what, does) in BESIDE_THE_STEPS {
        for is_held in [false, true] {
            let what = format!("{what}, a step held: {is_held}");
            let mut model = written_as_it_computes(is_held, does);
            let mut expected = a_block_with_two_sections().in_the_file();
            let steps = expected.history.in_effect().count();
            does(&mut expected);

            let report = model.done("start_sketch", json!({"plane": "xz"}));

            assert_eq!(report.made, ["sketch 2"], "{what}");
            assert!(report.notes.is_empty(), "{what}: {report:?}");
            let left = model.in_the_file();
            assert_eq!(left.history.in_effect().count(), steps + 1, "{what}");
            if eyes(&left) != eyes(&expected) {
                let (left, expected) = (eyes(&left), eyes(&expected));
                wrong.push(format!("{what}: {left:?}, not {expected:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "written over:\n  {}", wrong.join("\n  "));

    let mut model = written_as_it_computes(false, |part| {
        part.open_section_by_hand(1);
        let steps = part.history.in_effect().count();
        part.rewind_to(steps - 1);
        assert_eq!(part.history.in_effect().count(), steps - 1, "a click");
    });
    let said = model.ask("start_sketch", json!({"plane": "xz"}));
    let said = said.expect_err("a step differs").to_string();
    assert!(said.contains("changed outside"), "{said}");
    model.done("start_sketch", json!({"plane": "xz"}));
}

#[test]
fn a_file_that_changes_at_each_try_is_left_as_the_other_wrote_it() {
    for is_held in [false, true] {
        let made = a_block_with_two_sections();
        let mut model = made.beside();
        model.done("open_part", json!({"path": made.path()}));
        if is_held {
            model.done("hold", json!({"step": "sketch 1"}));
        }
        let steps = model.in_the_file().history.in_effect().count();
        let written = [Some(false), None].map(|eye| {
            is_written_by_the_window(&made, |part| {
                part.set_section_choice(0, eye);
            });
            made.disk_bytes()
        });
        assert!(written[0] != written[1], "the fixture changes nothing");
        let writes = model.disk.writes();
        model.disk.change_at_each_read(made.path(), written.clone());

        let answered = model.ask("start_sketch", json!({"plane": "xz"}));

        model.disk.is_left_alone();
        let refusal = answered.expect_err("the command says it was carried out");
        assert!(matches!(refusal, Refusal::ChangedMeanwhile), "{refusal}");
        assert_eq!(model.disk.writes(), writes, "held: {is_held}, written over");
        let left = model.disk_bytes();
        assert!(written.contains(&left), "held: {is_held}, of nobody");
        let as_the_other_left_it = eyes(&model.in_the_file());

        let report = model.done("start_sketch", json!({"plane": "xz"}));

        assert_eq!(report.made, ["sketch 2"], "held: {is_held}");
        assert!(report.notes.is_empty(), "held: {is_held}: {report:?}");
        let told = serde_json::to_value(&report).expect("a report is written");
        assert_eq!(!told["working_at"].is_null(), is_held, "{told}");
        let after = model.in_the_file();
        assert_eq!(
            after.history.in_effect().count(),
            steps + 1,
            "held: {is_held}"
        );
        assert_eq!(eyes(&after), as_the_other_left_it, "held: {is_held}");
    }
}

#[test]
fn a_write_the_disk_refuses_leaves_the_part_as_it_was() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 0.0), (30.0, 0.0)));
    model.disk.refuse_writes(true);

    let said = model.refused("draw_line", line((0.0, 0.0), (0.0, 20.0)));

    assert!(!said.trim().is_empty(), "the refusal says nothing");
    model.disk.refuse_writes(false);
    let report = model.done("draw_line", line((0.0, 0.0), (0.0, 20.0)));
    assert!(
        report.made.contains(&"line 2".to_string()),
        "the refused line left a trace, so the next is not the second: {report:?}"
    );
    assert_eq!(
        model.steps_in_the_file().len(),
        3,
        "a sketch and two lines were kept, and nothing else"
    );
}

#[test]
fn a_refusal_leaves_the_history_the_redo_tail_and_the_bytes_alone() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 0.0), (30.0, 0.0)));
    model.done("draw_line", line((0.0, 0.0), (0.0, 20.0)));
    model.done("undo", json!({}));
    let before = model.standing().expect("a part is open");
    assert!(
        before.can_redo,
        "there was a step to redo before the refusal"
    );

    model.refused(
        "draw_line",
        json!({"sketch": 9, "from": {"x": 0, "y": 0}, "to": {"x": 1, "y": 1}}),
    );
    model.refused("undo", json!({"times": 40}));

    let after = model.standing().expect("a part is open");
    assert_eq!(before, after);
    model.done("redo", json!({}));
    assert_eq!(
        model.steps_in_the_file().len(),
        3,
        "the step to redo did not come back after the refusals"
    );
}

#[test]
fn a_part_name_already_taken_is_noted_and_numbered() {
    let model = Model::with_a_part();
    let mut another = model.beside();

    let report = another.done("create_part", json!({"name": "Bracket"}));

    assert!(
        report.notes.contains(&Note::NameTaken {
            asked: "Bracket".to_string()
        }),
        "the name taken is not noted: {report:?}"
    );
    let named = report.answer.expect("the part is answered")["name"]
        .as_str()
        .expect("a name")
        .to_string();
    assert_ne!(named, "Bracket", "the part took the name of another");
    assert_ne!(
        model.path(),
        another.path(),
        "the second part is written over the first"
    );
    assert!(
        another.in_the_file().history.operations().is_empty(),
        "a new part holds nothing yet"
    );
}
