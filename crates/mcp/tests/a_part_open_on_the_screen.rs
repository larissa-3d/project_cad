//! Slice 2 of #1369, the server's side: a part is worked on where it is open,
//! on the screen of a running application or in its file, and the model has
//! nothing to say or do for it.
//!
//! ```text
//! Session::with_application(self, application: impl RunningApplication + Send + 'static,
//!                           version: &str) -> Self       // the build of this side
//!
//! pub trait RunningApplication {
//!     fn ask(&mut self, question: &Question, called_off: &dyn Fn() -> bool)
//!         -> Result<Answer, NoAnswer>;
//! }
//! pub enum NoAnswer { NotRunning, Gone, Unreadable }
//! ```
//!
//! The port carries one question and its answer, and decides nothing: the
//! adapter of slice 3 writes a line and reads one. The messages are in
//! `what_the_two_sides_say.rs`; what happens when the application goes away,
//! is busy or stops the model, in `the_application_goes_or_refuses.rs`.
//!
//! Before each command the session asks `Question::Open`, which says what the
//! screen shows, and compares the paths by `Files::is_same_file`. The part of
//! the session is there: `Question::Do` with the path as the application said
//! it, the names read on that side. It is not: the file, as in #1367, and
//! `Question::Open` again before anything is written. A session given no
//! application works as one where none runs.
//!
//! - open on the screen: the command is done there, and the file keeps its
//!   bytes — `a_command_goes_to_the_part_on_the_screen_and_leaves_the_file_alone`
//! - what looks tells what the screen shows, saved or not, pictures included —
//!   `what_looks_tells_what_the_screen_shows`
//! - closed between two commands, the part or the application, then opened
//!   again: the work goes on, and nothing is said but what the user did, once —
//!   `the_work_goes_on_in_the_file_and_back_on_the_screen`
//! - closed as the command arrives — `a_part_closed_as_the_command_arrives_is_worked_on_in_its_file`
//! - opened while a command computes on the file: nothing is written, and the
//!   command is done once, on the screen —
//!   `a_part_opened_while_a_command_computes_is_changed_on_the_screen`
//! - whatever is written, the application is asked last, with nothing left to
//!   read or to build between its answer and the write —
//!   `the_application_is_asked_last_before_anything_is_written`
//! - `open_part` with no path — `open_part_with_no_path_opens_the_one_on_the_screen`,
//!   `open_part_with_no_path_says_when_there_is_none`,
//!   `an_stl_opened_from_the_screen_keeps_its_unit`
//! - another path than the screen's, and the user going to another part —
//!   `the_screen_is_left_alone_when_another_part_is_worked_on`,
//!   `the_work_stays_on_its_part_when_the_user_goes_to_another`
//! - one file by two paths — `one_file_named_two_ways_is_one_part`
//! - an export is of the part on the screen, written by the server —
//!   `an_export_is_of_what_the_screen_shows`
//! - what is about files is never given to the application —
//!   `a_command_about_files_is_never_given_to_the_application`
//! - a thumbnail is a write like another —
//!   `no_picture_is_put_in_the_file_of_a_part_on_the_screen`
//! - no application — `with_no_application_the_report_says_in_the_file`
//! - nothing opened in the session yet: a command that needs a part takes the
//!   one on the screen, as `open_part {}` would —
//!   `a_command_with_nothing_opened_takes_the_part_on_the_screen`,
//!   `read_selection_as_the_first_call_reads_the_screen`
//! - a part the session opened or created stays its own, and so does one whose
//!   screen has moved on — `a_part_the_session_made_its_own_stays_so`
//! - nothing on the screen, or no application — `with_nothing_on_the_screen_the_refusal_says_so`
//! - `list_parts` says which part is on the screen, a part of another folder
//!   included — `list_parts_says_which_part_is_on_the_screen`

mod a_model_at_work;
mod an_application_running;

use std::path::Path;

use a_model_at_work::copies::a_short_line;
use a_model_at_work::imports::{
    THE_STEP_FILE, THE_STL_FILE, a_step_file_open, an_stl_file_open, read, the_block_in_step,
};
use a_model_at_work::matter::{a_block, a_rectangle};
use a_model_at_work::{Model, line};
use an_application_running::picked::{face_looking, of_the_part};
use an_application_running::{
    AnApplication, Next, Screen, done_where, in_a_file, on_the_screen, says, sentence,
};
use glam::DVec3;
use larissa_part::{Files, PartDocument};
use larissa_solid::step;
use serde_json::{Value, json};

fn how_many_lines(report: &larissa_mcp::Report) -> usize {
    let answer = report.answer.as_ref().expect("the sketch is told");
    answer["lines"].as_array().expect("a list of lines").len()
}

fn raise() -> Value {
    json!({"sketch": 1, "distance": 10.0, "mode": "add"})
}

#[test]
fn a_command_goes_to_the_part_on_the_screen_and_leaves_the_file_alone() {
    let made = a_short_line();
    let (mut model, application) = on_the_screen(&made);
    let (bytes, writes) = (made.disk_bytes(), made.disk.writes());

    let report = model.done("draw_line", line((0.0, 50.0), (30.0, 50.0)));

    assert!(report.made.contains(&"line 2".to_string()), "{report:?}");
    assert_eq!(done_where(&report), "on the screen");
    assert_eq!(application.given(), ["draw_line"]);
    assert_eq!(application.steps().len(), 3, "a sketch and two lines");
    assert_eq!(made.disk.writes(), writes, "a file was written");
    assert_eq!(made.disk_bytes(), bytes);
}

#[test]
fn what_looks_tells_what_the_screen_shows() {
    let made = a_short_line();
    let (mut model, application) = on_the_screen(&made);
    application.is_worked_by_hand("draw_line", line((0.0, 50.0), (30.0, 50.0)));

    let told = model.done("describe_sketch", json!({"sketch": 1}));
    let seen = model.done("look_at_part", json!({"views": ["top"]}));

    assert_eq!(
        how_many_lines(&told),
        2,
        "the line not yet saved is missing"
    );
    assert_eq!(done_where(&told), "on the screen");
    assert_eq!(seen.pictures.len(), 1, "no picture came: {seen:?}");
    assert_eq!(seen.pictures[0].png, b"the application at 3");
    assert_eq!(application.steps().len(), 3, "looking changed the part");
}

#[test]
fn the_work_goes_on_in_the_file_and_back_on_the_screen() {
    for leaves in [AnApplication::closes_the_part, AnApplication::quits] {
        let made = a_short_line();
        let (mut model, application) = on_the_screen(&made);
        model.done("draw_line", line((0.0, 40.0), (30.0, 40.0)));
        application.is_worked_by_hand("draw_line", line((0.0, 50.0), (30.0, 50.0)));

        leaves(&application, &made.disk);
        let said = sentence(&mut model, "draw_line", line((0.0, 60.0), (30.0, 60.0)));
        says(&said, &["step 4: line, sketch 1"]);
        let mut drawn = |y: f64| model.done("draw_line", line((0.0, y), (30.0, y)));
        let in_the_file = drawn(60.0);
        let again = drawn(70.0);

        for (report, name) in [(&in_the_file, "line 4"), (&again, "line 5")] {
            assert!(report.made.contains(&name.to_string()), "{report:?}");
            assert!(report.notes.is_empty(), "{report:?}");
            assert_eq!(done_where(report), "in the file");
        }
        assert_eq!(made.steps_in_the_file().len(), 6);

        application.window().is_running = true;
        application.opens(made.path(), &made.disk);
        let bytes = made.disk_bytes();
        let on_the_screen = drawn(80.0);

        assert_eq!(done_where(&on_the_screen), "on the screen");
        assert!(on_the_screen.notes.is_empty(), "{on_the_screen:?}");
        assert_eq!(application.steps().len(), 7);
        assert_eq!(made.disk_bytes(), bytes);
        leaves(&application, &made.disk);
        assert_eq!(done_where(&drawn(90.0)), "in the file");
        assert_eq!(made.steps_in_the_file().len(), 8);
        assert_eq!(application.given(), ["draw_line", "draw_line"]);
    }
}

#[test]
fn a_part_closed_as_the_command_arrives_is_worked_on_in_its_file() {
    let made = a_short_line();
    let (mut model, application) = on_the_screen(&made);
    application.window().next = Some(Next::NoLongerOpen);

    let report = model.done("draw_line", line((0.0, 50.0), (30.0, 50.0)));

    assert_eq!(done_where(&report), "in the file");
    assert_eq!(made.steps_in_the_file().len(), 3);
}

#[test]
fn a_part_opened_while_a_command_computes_is_changed_on_the_screen() {
    let made = a_rectangle();
    let (mut model, application) = in_a_file(&made);
    let (bytes, writes) = (made.disk_bytes(), made.disk.writes());
    let (path, part) = (made.path().to_path_buf(), made.in_the_file());
    application.before_question(2, move |window| {
        window.screen = Some(Screen {
            path,
            part,
            mm_per_unit: None,
        });
    });

    let report = model.done("extrude", raise());

    assert_eq!(done_where(&report), "on the screen");
    assert_eq!(made.disk.writes(), writes, "the file was written over");
    assert_eq!(made.disk_bytes(), bytes);
    assert_eq!(application.given(), ["extrude"], "given once");
    assert_eq!(application.steps().len(), 3, "raised once");
    let step = &report.answer.as_ref().expect("the step")["step"];
    assert_eq!(*step, 3);
}

#[test]
fn open_part_with_no_path_opens_the_one_on_the_screen() {
    let made = a_short_line();
    let application = AnApplication::with_nothing_open();
    application.shows(made.path(), made.in_the_file());
    let mut model = application.a_server_on(&made.disk);

    let report = model.done("open_part", json!({}));

    let answer = report.answer.as_ref().expect("the part is answered");
    assert_eq!(
        *answer,
        json!({"name": "Bracket", "path": made.path(), "reference": false})
    );
    assert_eq!(done_where(&report), "on the screen");
    let drawn = model.done("draw_line", line((0.0, 50.0), (30.0, 50.0)));
    assert_eq!(done_where(&drawn), "on the screen");
    application.closes_the_part(&made.disk);
    let drawn = model.done("draw_line", line((0.0, 60.0), (30.0, 60.0)));
    assert_eq!(done_where(&drawn), "in the file");
    assert_eq!(made.steps_in_the_file().len(), 4);
}

#[test]
fn open_part_with_no_path_says_when_there_is_none() {
    let made = a_short_line();
    let application = AnApplication::with_nothing_open();
    let mut model = application.a_server_on(&made.disk);

    let none_there = sentence(&mut model, "open_part", json!({}));
    application.window().is_running = false;
    let not_running = sentence(&mut model, "open_part", json!({}));
    let mut alone = Model::on(made.disk.clone());
    let never_given = sentence(&mut alone, "open_part", json!({}));

    says(&none_there, &["no part", "screen", "path"]);
    says(&not_running, &["not running", "path"]);
    assert_eq!(never_given, not_running);
}

#[test]
fn an_stl_opened_from_the_screen_keeps_its_unit() {
    let made = an_stl_file_open();
    let part =
        PartDocument::imported_stl(&made.disk, Path::new(THE_STL_FILE), 2.0, chrono::Utc::now());
    let application = AnApplication::with_nothing_open();
    application.shows(Path::new(THE_STL_FILE), part.expect("it opens"));
    let mut window = application.window();
    window.screen.as_mut().expect("the part").mm_per_unit = Some(2.0);
    drop(window);
    let mut model = application.a_server_on(&made.disk);

    let opened = model.done("open_part", json!({}));
    let on_the_screen = model.done("describe_body", json!({}));
    application.window().screen = None;
    let in_the_file = model.done("describe_body", json!({}));

    assert_eq!(opened.answer.expect("the part")["reference"], true);
    assert_eq!(done_where(&on_the_screen), "on the screen");
    assert_eq!(done_where(&in_the_file), "in the file");
    assert_eq!(on_the_screen.answer, in_the_file.answer);
    let volume = in_the_file.answer.expect("the body")["volume"].as_f64();
    assert!((volume.expect("a volume") - 96000.0).abs() < 1.0);
}

#[test]
fn the_screen_is_left_alone_when_another_part_is_worked_on() {
    let made = a_short_line();
    let (mut model, application) = on_the_screen(&made);
    model.done("create_part", json!({"name": "Other"}));
    model.done("start_sketch", json!({"plane": "xy"}));
    let other = model.path().to_path_buf();
    model.done("open_part", json!({"path": made.path()}));

    let opened = model.done("open_part", json!({"path": other}));
    let drawn = model.done("draw_line", line((0.0, 50.0), (30.0, 50.0)));

    assert_eq!(done_where(&opened), "in the file");
    assert_eq!(done_where(&drawn), "in the file");
    assert_eq!(model.steps_in_the_file().len(), 2);
    assert_eq!(application.given(), [""; 0]);
    assert_eq!(application.steps().len(), 2, "the screen changed");
}

#[test]
fn the_work_stays_on_its_part_when_the_user_goes_to_another() {
    let (made, other) = (a_short_line(), a_block());
    let (mut model, application) = on_the_screen(&made);
    application.shows(Path::new("/elsewhere/Block.lpart"), other.in_the_file());

    let report = model.done("draw_line", line((0.0, 50.0), (30.0, 50.0)));

    assert_eq!(done_where(&report), "in the file");
    assert_eq!(made.steps_in_the_file().len(), 3);
    assert_eq!(application.steps(), other.steps_in_the_file());
}

#[test]
fn one_file_named_two_ways_is_one_part() {
    for spelt in ["Bracket.lpart", "/links/Bracket.lpart"] {
        let made = a_short_line();
        made.disk.link(spelt, made.path());
        let application = AnApplication::with_nothing_open();
        application.shows(made.path(), made.in_the_file());
        let mut model = application.a_server_on(&made.disk);
        let bytes = made.disk_bytes();

        let opened = model.done("open_part", json!({"path": spelt}));
        let drawn = model.done("draw_line", line((0.0, 50.0), (30.0, 50.0)));

        assert_eq!(done_where(&opened), "on the screen", "{spelt}");
        assert_eq!(done_where(&drawn), "on the screen", "{spelt}");
        assert_eq!(application.steps().len(), 3, "{spelt}");
        assert_eq!(made.disk_bytes(), bytes, "{spelt}");
    }
}

#[test]
fn an_export_is_of_what_the_screen_shows() {
    let made = a_rectangle();
    let (mut model, application) = on_the_screen(&made);
    application.is_worked_by_hand("extrude", raise());

    let report = model.done("export_step", json!({"path": "/exports/b.step"}));

    assert_eq!(done_where(&report), "on the screen");
    assert_eq!(report.answer, Some(json!({"path": "/exports/b.step"})));
    let text = String::from_utf8(read(&made, "/exports/b.step")).expect("text");
    let volume = step::read(&text, 1.0).expect("the STEP is read")[0].volume();
    assert!((volume - 12000.0).abs() < 1e-3, "{volume} mm3");
    assert_eq!(made.steps_in_the_file().len(), 2, "the part was saved");

    application.is_worked_by_hand("change_extrusion", json!({"step": 3, "distance": 20.0}));
    let there = sentence(
        &mut model,
        "export_step",
        json!({"path": "/exports/b.step"}),
    );
    let over_itself = sentence(
        &mut model,
        "export_step",
        json!({"path": made.path(), "overwrite": true}),
    );

    says(&there, &["overwrite"]);
    assert!(!over_itself.is_empty());
    assert_eq!(read(&made, "/exports/b.step"), text.as_bytes());
    assert_eq!(
        made.steps_in_the_file().len(),
        2,
        "the part was written over"
    );
}

#[test]
fn a_command_about_files_is_never_given_to_the_application() {
    let made = a_short_line();
    let source = the_block_in_step();
    let path = Path::new(THE_STEP_FILE);
    made.disk.write(path, source.as_bytes()).expect("laid");
    let application = AnApplication::with_nothing_open();
    let shown = PartDocument::imported(&made.disk, path, chrono::Utc::now());
    application.shows(path, shown.expect("it opens"));
    let mut model = application.a_server_on(&made.disk);

    model.done("open_part", json!({}));
    let changed = sentence(&mut model, "start_sketch", json!({"plane": "xy"}));
    let editable = model.done("make_import_editable", json!({}));
    let sketched = model.done("start_sketch", json!({"plane": "xy"}));
    model.done("list_parts", json!({}));
    model.done("create_part", json!({"name": "Other"}));

    says(&changed, &["reference", "make_import_editable"]);
    assert_eq!(done_where(&editable), "in the file");
    assert_eq!(done_where(&sketched), "in the file");
    for name in application.given() {
        assert_eq!(name, "start_sketch", "{name} was given to the application");
    }
    let window = application.window();
    let screen = window.screen.as_ref().expect("the STEP is still there");
    assert!(screen.part.is_reference());
}

#[test]
fn no_picture_is_put_in_the_file_of_a_part_on_the_screen() {
    let made = a_short_line();
    let (mut model, application) = in_a_file(&made);
    model.done("draw_line", line((0.0, 50.0), (30.0, 50.0)));
    application.opens(made.path(), &made.disk);
    let bytes = made.disk_bytes();

    model.done("create_part", json!({"name": "Other"}));

    assert_eq!(
        made.disk_bytes(),
        bytes,
        "the file changed under the screen"
    );
}

#[test]
fn with_no_application_the_report_says_in_the_file() {
    let made = a_short_line();
    let application = AnApplication::with_nothing_open();
    application.window().is_running = false;
    let mut beside_none = application.a_server_on(&made.disk);
    beside_none.done("open_part", json!({"path": made.path()}));
    for model in [&mut beside_none, &mut made.beside()] {
        model.done("open_part", json!({"path": made.path()}));
        let told = model.done("describe_part", json!({}));
        assert_eq!(done_where(&told), "in the file");
    }
    let drawn = beside_none.done("draw_line", line((0.0, 50.0), (30.0, 50.0)));
    assert_eq!(done_where(&drawn), "in the file");
    assert_eq!(made.steps_in_the_file().len(), 3);
}

#[test]
fn the_application_is_asked_last_before_anything_is_written() {
    for (made, name, arguments, files) in [
        (a_rectangle(), "extrude", raise(), 1),
        (a_block(), "undo", json!({}), 1),
        (
            a_block(),
            "export_step",
            json!({"path": "/exports/b.step"}),
            1,
        ),
        (a_step_file_open(), "make_import_editable", json!({}), 1),
        (a_short_line(), "create_part", json!({"name": "Other"}), 2),
    ] {
        let (mut model, _application) = in_a_file(&made);
        if name == "create_part" {
            // The part left is then written once more, with its picture.
            model.done("draw_line", line((0.0, 50.0), (30.0, 50.0)));
        }
        let journal = made.disk.journal();
        journal.lock().expect("the journal").clear();

        model.done(name, arguments);

        let told = journal.lock().expect("the journal").clone();
        let written = told.iter().filter(|what| **what == "written").count();
        assert_eq!(written, files, "{name}: {told:?}");
        for two in told.windows(2) {
            assert!(
                two[1] != "written" || two[0] == "asked",
                "{name}: something is done between the answer and the write: {told:?}"
            );
        }
    }
}

#[test]
fn a_command_with_nothing_opened_takes_the_part_on_the_screen() {
    let made = a_short_line();
    let application = AnApplication::with_nothing_open();
    application.shows(made.path(), made.in_the_file());
    let mut model = application.a_server_on(&made.disk);
    let (bytes, writes) = (made.disk_bytes(), made.disk.writes());

    let read = model.done("read_part", json!({}));
    let drawn = model.done("draw_line", line((0.0, 50.0), (30.0, 50.0)));

    assert_eq!(done_where(&read), "on the screen");
    assert_eq!(done_where(&drawn), "on the screen");
    assert_eq!(application.steps().len(), 3, "a sketch and two lines");
    assert_eq!(made.disk.writes(), writes, "a file was written");
    assert_eq!(made.disk_bytes(), bytes);
}

#[test]
fn read_selection_as_the_first_call_reads_the_screen() {
    let made = a_block();
    let application = AnApplication::with_nothing_open();
    application.shows(made.path(), made.in_the_file());
    application.window().selected = of_the_part(vec![face_looking(&made.in_the_file(), DVec3::Y)]);
    let mut model = application.a_server_on(&made.disk);

    let report = model.done("read_selection", json!({}));

    assert_eq!(done_where(&report), "on the screen");
    let answer = report.answer.expect("the selection is told");
    assert_eq!(answer["selected"].as_array().map(Vec::len), Some(1));
}

#[test]
fn a_part_the_session_made_its_own_stays_so() {
    let (made, other) = (a_short_line(), a_block());
    let application = AnApplication::with_nothing_open();
    let mut model = application.a_server_on(&made.disk);
    model.done("create_part", json!({"name": "Mine"}));
    model.done("start_sketch", json!({"plane": "xy"}));
    let mine = model.path().to_path_buf();
    application.shows(made.path(), made.in_the_file());

    let drawn = model.done("draw_line", line((0.0, 50.0), (30.0, 50.0)));

    assert_eq!(done_where(&drawn), "in the file");
    assert_eq!(application.steps().len(), 2, "the screen changed");
    assert_eq!(application.given(), [""; 0]);
    assert_eq!(made.steps_in_the_file().len(), 2);
    application.shows(Path::new("/elsewhere/Block.lpart"), other.in_the_file());
    let again = model.done("draw_line", line((0.0, 60.0), (30.0, 60.0)));
    assert_eq!(done_where(&again), "in the file");
    assert_eq!(model.path(), mine);
}

#[test]
fn with_nothing_on_the_screen_the_refusal_says_so() {
    let made = a_short_line();
    let application = AnApplication::with_nothing_open();
    let mut model = application.a_server_on(&made.disk);

    let nothing_shown = sentence(&mut model, "read_part", json!({}));
    application.window().is_running = false;
    let not_running = sentence(&mut model, "read_part", json!({}));
    let alone = sentence(&mut Model::on(made.disk.clone()), "read_part", json!({}));

    says(&nothing_shown, &["application", "no part", "screen"]);
    assert!(!nothing_shown.contains("create_part"), "{nothing_shown}");
    says(&not_running, &["no part is open", "create_part"]);
    assert_eq!(alone, not_running);
}

#[test]
fn list_parts_says_which_part_is_on_the_screen() {
    let (made, other) = (a_short_line(), a_block());
    let application = AnApplication::with_nothing_open();
    let mut model = application.a_server_on(&made.disk);
    let listed = |model: &mut Model| model.done("list_parts", json!({})).answer.expect("parts");
    let on_screen = |parts: &Value, path: &Path| {
        let parts = parts["parts"].as_array().expect("parts");
        let found = parts.iter().find(|part| part["path"] == json!(path));
        found.map(|part| part["on_screen"].clone())
    };

    application.shows(made.path(), made.in_the_file());
    let here = listed(&mut model);
    application.shows(Path::new("/elsewhere/Block.lpart"), other.in_the_file());
    let away = listed(&mut model);
    application.window().screen = None;
    let none = listed(&mut model);

    assert_eq!(on_screen(&here, made.path()), Some(json!(true)), "{here}");
    assert_eq!(on_screen(&away, made.path()), Some(Value::Null), "{away}");
    let elsewhere = Path::new("/elsewhere/Block.lpart");
    assert_eq!(on_screen(&away, elsewhere), Some(json!(true)), "{away}");
    assert_eq!(on_screen(&none, made.path()), Some(Value::Null), "{none}");
    assert_eq!(on_screen(&none, elsewhere), None, "{none}");
}
