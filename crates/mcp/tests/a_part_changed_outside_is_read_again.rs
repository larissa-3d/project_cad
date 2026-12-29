//! What only looks at the part answers from the file as it stands: changed
//! outside since it was last read, the part is read again first, and a note
//! `read_again` says so, once. A command that changes the part is refused
//! instead, as `the_disk_and_the_session.rs` holds.
//!
//! - every command that looks —
//!   `whatever_looks_at_the_part_reads_the_file_again_and_says_so`
//! - the two exports —
//!   `an_export_writes_the_part_as_the_file_holds_it_and_says_so`
//! - a STEP and an STL file, which are read as they were opened —
//!   `a_reference_written_again_is_read_again_as_what_it_is`

mod a_model_at_work;

use std::path::Path;

use a_model_at_work::imports::{
    THE_STEP_FILE, THE_STL_FILE, a_step_file_open, an_stl_file_open, read,
};
use a_model_at_work::matter::{a_block, a_block_with_a_pocket, body, number};
use a_model_at_work::{Model, line, notes_of};
use larissa_part::Files;
use larissa_solid::{step, stl};
use serde_json::{Value, json};

/// The block, open twice: the model's own, and the application's, which raised
/// it from 10 to 20, drew "line 5" and named a size since.
fn a_block_changed_outside() -> (Model, Model) {
    let model = a_block();
    let mut the_application = model.beside();
    the_application.done("open_part", json!({"path": model.path()}));
    the_application.done("change_extrusion", json!({"step": 3, "distance": 20.0}));
    the_application.done("draw_line", line((100.0, 5.0), (107.0, 5.0)));
    the_application.done("set_variable", json!({"name": "width", "value": 7}));
    (model, the_application)
}

fn says_read_again(notes: &[Value]) {
    assert_eq!(notes, [json!({"note": "read_again"})]);
}

#[test]
fn whatever_looks_at_the_part_reads_the_file_again_and_says_so() {
    for (tool, arguments) in [
        ("describe_part", json!({})),
        ("describe_body", json!({})),
        ("describe_sketch", json!({"sketch": 1})),
        ("describe_variables", json!({})),
        ("measure", json!({"sketch": 1, "of": ["line 5"]})),
    ] {
        let (mut model, mut the_application) = a_block_changed_outside();
        let expected = the_application.done(tool, arguments.clone()).answer;

        let report = model.done(tool, arguments.clone());

        assert_eq!(report.answer, expected, "{tool} answers from a stale part");
        says_read_again(&notes_of(&report));
        let again = model.done(tool, arguments);
        assert!(again.notes.is_empty(), "{tool} says it twice: {again:?}");
    }
}

#[test]
fn an_export_writes_the_part_as_the_file_holds_it_and_says_so() {
    let (mut model, _) = a_block_changed_outside();
    let report = model.done("export_step", json!({"path": "/exports/b.step"}));
    let text = String::from_utf8(read(&model, "/exports/b.step")).expect("text");
    let written = step::read(&text, 1.0).expect("the STEP is read")[0].volume();
    assert!((written - 24000.0).abs() < 1e-3, "{written} mm3, not 24000");
    says_read_again(&notes_of(&report));

    let (mut model, _) = a_block_changed_outside();
    let report = model.done("export_stl", json!({"path": "/exports/b.stl"}));
    let written = stl::read(&read(&model, "/exports/b.stl"), 1.0).expect("the STL is read");
    assert!((written.volume() - 24000.0).abs() < 1.0);
    says_read_again(&notes_of(&report));
}

#[test]
fn a_reference_written_again_is_read_again_as_what_it_is() {
    let pocketed = a_block_with_a_pocket().in_the_file();
    let expected = pocketed.body().volume();
    let in_step = step::of(pocketed.body(), 1.0).expect("a STEP").into_bytes();
    let in_stl = stl::of(pocketed.body(), 0.001, 1.0).expect("an STL");
    for (mut model, path, bytes) in [
        (a_step_file_open(), THE_STEP_FILE, in_step),
        (an_stl_file_open(), THE_STL_FILE, in_stl),
    ] {
        model
            .disk
            .write(Path::new(path), &bytes)
            .expect("the other program writes");

        let report = model.done("describe_body", json!({}));

        let answer = report.answer.as_ref().expect("the body");
        let read = number(&answer["volume"]);
        assert!((read - expected).abs() < 1.0, "{path}: {read} mm3");
        says_read_again(&notes_of(&report));
        assert_eq!(body(&mut model)["volume"], answer["volume"]);
    }
}
