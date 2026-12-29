//! Slice 2 of #1369, the application's side: a command done on a part lent to
//! it, the one on the screen, which it neither owns nor saves.
//!
//! ```text
//! pub fn carry_out_on_the_screen(
//!     part: &PartDocument,
//!     beside: &Beside<'_>,                 // `selected`: see `what_the_user_selected.rs`
//!     command: Command,
//!     pictures: &mut dyn Pictures,
//!     called_off: impl Fn() -> bool + Send + 'static,
//! ) -> Result<Done, Refusal>
//!
//! pub struct Done {
//!     pub report: Report,                  // `done` says "on the screen"
//!     pub part: Option<PartDocument>,      // the new part; nothing when it only looked
//!     pub file: Option<Vec<u8>>,           // what an export makes, for the server to write
//!     pub held: Option<Held>,              // see `a_step_is_held.rs`, and the rest of `Beside`
//!     pub told: PartTold,                  // see `a_model_is_told_what_changed.rs`
//! }
//! Report::done: Option<Where>              // enum Where { OnTheScreen, InTheFile }
//! ```
//!
//! It is given no `Files`: that it touches none is held by its signature, as
//! the part lent is by its `&`. What the application adds, on its own: swapping
//! the part in, trying again when the user changed it meanwhile, and undoing.
//!
//! - the part, the report and the pictures are those of the same command in a
//!   file, one command of each family —
//!   `a_command_makes_the_part_it_would_make_in_a_file`
//! - `a_command_that_looks_hands_back_no_part`
//! - signed as a model's, and one undo —
//!   `its_line_is_a_model_s_and_one_undo_takes_it_back`
//! - `it_is_refused_with_the_sentence_a_file_would_get`
//! - called off before it starts or while it computes —
//!   `a_command_called_off_is_refused`
//! - `it_is_done_off_the_main_thread`
//! - `the_pictures_are_drawn_by_whoever_it_is_given`
//! - `an_export_hands_back_the_bytes_of_the_part_on_the_screen`
//! - the commands about files are the server's own, and are refused here —
//!   `a_command_about_files_is_refused_there`
//! - `compact_history` cannot be undone, and would take the user's own steps
//!   away under their eyes: refused on the screen, carried out in the file —
//!   `the_history_on_the_screen_is_compacted_by_the_user_alone`

mod a_model_at_work;
mod an_application_running;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use a_model_at_work::corners::two_lines_at_a_corner;
use a_model_at_work::imports::a_step_file_open;
use a_model_at_work::matter::{a_block, a_block_with_a_pocket, a_rectangle, the_long_top_edges};
use a_model_at_work::{Model, line};
use an_application_running::{
    Drawer, done_where, holding, on_the_screen, says, sentence, with_only,
};
use larissa_mcp::{Command, Done, Refusal, Report, Selected, View, carry_out_on_the_screen};
use larissa_part::PartDocument;
use larissa_solid::{step, stl};
use serde_json::{Value, json};

fn asked(part: &PartDocument, name: &str, arguments: Value) -> Result<Done, Refusal> {
    let command = Command::read(name, arguments).expect("the command is read");
    let mut drawer = Drawer("the application");
    let selected = Selected::default();
    carry_out_on_the_screen(part, &with_only(&selected), command, &mut drawer, || false)
}

fn done(part: &PartDocument, name: &str, arguments: Value) -> Done {
    asked(part, name, arguments).unwrap_or_else(|refusal| panic!("{name}: {refusal}"))
}

fn refusal_of(part: &PartDocument, name: &str, arguments: Value) -> String {
    match asked(part, name, arguments) {
        Err(refusal) => refusal.to_string(),
        Ok(done) => panic!("{name} was carried out: {:?}", done.report),
    }
}

fn one_undone() -> Model {
    let mut model = two_lines_at_a_corner();
    model.done("undo", json!({}));
    model
}

fn one_command_of_each_family() -> Vec<(Model, &'static str, Value)> {
    let mut block = a_block();
    let edges = the_long_top_edges(&mut block);
    vec![
        (a_block(), "start_sketch", json!({"plane": "xz"})),
        (
            two_lines_at_a_corner(),
            "draw_line",
            line((0.0, 60.0), (30.0, 60.0)),
        ),
        (
            two_lines_at_a_corner(),
            "set_dimension",
            json!({"sketch": 1, "of": ["line 1"], "value": 80.0}),
        ),
        (
            two_lines_at_a_corner(),
            "fillet_corners",
            json!({"sketch": 1, "corners": ["point 2"], "radius": 5.0}),
        ),
        (
            two_lines_at_a_corner(),
            "erase",
            json!({"sketch": 1, "of": ["line 2"]}),
        ),
        (
            a_rectangle(),
            "extrude",
            json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
        ),
        (
            block,
            "blend_edges",
            json!({"edges": edges, "shape": "fillet", "size": 2.0}),
        ),
        (
            a_block(),
            "change_extrusion",
            json!({"step": 3, "distance": 25.0}),
        ),
        (a_block(), "save_section", json!({"plane": "xy"})),
        (
            a_block(),
            "set_variable",
            json!({"name": "width", "value": 5.0}),
        ),
        (two_lines_at_a_corner(), "undo", json!({})),
        (one_undone(), "redo", json!({})),
        (a_block(), "go_back_to_step", json!({"step": 1})),
    ]
}

#[test]
fn a_command_makes_the_part_it_would_make_in_a_file() {
    for (made, name, arguments) in one_command_of_each_family() {
        let part = made.in_the_file();
        let mut in_a_file = holding(&part);
        let mut expected = in_a_file.done(name, arguments.clone());

        let Done {
            report, part, file, ..
        } = done(&part, name, arguments);

        let part = part.unwrap_or_else(|| panic!("{name} hands back no part"));
        let wanted = in_a_file.in_the_file();
        assert_eq!(
            part.history.operations(),
            wanted.history.operations(),
            "{name}"
        );
        assert_eq!(part.history.applied(), wanted.history.applied(), "{name}");
        assert!(
            (part.body().volume() - wanted.body().volume()).abs() < 1e-6,
            "{name}: the matter is not that of the file"
        );
        assert_eq!(done_where(&expected), "in the file", "{name}");
        assert_eq!(done_where(&report), "on the screen", "{name}");
        expected.done = report.done;
        expected.version = report.version;
        assert_eq!(report, expected, "{name}");
        assert_eq!(file, None, "{name} is no export");
    }
}

/// The answer without the version `read_part` tells: a part goes through as many
/// changes as were made to it there, and not to a copy of it.
fn unversioned(report: &Report) -> Option<Value> {
    let answer = report.answer.clone()?;
    let Some(text) = answer.as_str() else {
        return Some(answer);
    };
    let version = format!("version {}", report.version.expect("a version"));
    assert!(text.contains(&version), "{version} is not told: {text}");
    Some(json!(text.replacen(&version, "", 1)))
}

#[test]
fn a_command_that_looks_hands_back_no_part() {
    let mut made = a_block_with_a_pocket();
    let part = made.in_the_file();
    for (name, arguments) in [
        ("read_part", json!({})),
        ("describe_part", json!({})),
        ("describe_body", json!({})),
        ("describe_sketch", json!({"sketch": 2})),
        ("describe_variables", json!({})),
        ("measure", json!({"of": ["edge 1"]})),
    ] {
        let expected = made.done(name, arguments.clone());

        let told = done(&part, name, arguments);

        assert_eq!(unversioned(&told.report), unversioned(&expected), "{name}");
        assert_eq!(done_where(&told.report), "on the screen", "{name}");
        assert!(told.part.is_none(), "{name} hands back a part");
    }
}

#[test]
fn its_line_is_a_model_s_and_one_undo_takes_it_back() {
    let mut part = PartDocument::new("Bracket", chrono::Utc::now());
    for operation in a_rectangle().in_the_file().history.operations() {
        part.apply(operation.clone());
    }
    let drawn_by_hand = part.history.operations().to_vec();

    let made = done(
        &part,
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
    );

    let mut part = made.part.expect("a part");
    let marks: Vec<bool> = part
        .history
        .lines()
        .map(|line| part.history.is_by_a_model(line.position))
        .collect();
    assert_eq!(marks, [false, false, true]);
    assert!((part.body().volume() - 12000.0).abs() < 1e-6);
    assert!(part.undo(), "there is something to undo");
    assert_eq!(part.history.applied_operations(), drawn_by_hand);
}

#[test]
fn it_is_refused_with_the_sentence_a_file_would_get() {
    for (mut made, name, arguments) in [
        (a_block(), "start_sketch", json!({"face": "face 40"})),
        (
            a_block(),
            "extrude",
            json!({"sketch": 1, "distance": 0, "mode": "add"}),
        ),
        (a_block(), "redo", json!({})),
        (a_step_file_open(), "start_sketch", json!({"plane": "xy"})),
    ] {
        let part = match name {
            "start_sketch" if arguments["plane"] == "xy" => {
                let path = made.path().to_path_buf();
                PartDocument::imported(&made.disk, &path, chrono::Utc::now()).expect("it opens")
            }
            _ => made.in_the_file(),
        };
        let expected = made.refused(name, arguments.clone());

        let said = refusal_of(&part, name, arguments);

        assert_eq!(said, expected);
    }
}

#[test]
fn a_command_called_off_is_refused() {
    let part = a_rectangle().in_the_file();
    let raise = json!({"sketch": 1, "distance": 10.0, "mode": "add"});
    for wanted_for in [0, 1] {
        let asked = Arc::new(AtomicUsize::new(0));
        let command = Command::read("extrude", raise.clone()).expect("read");
        let selected = Selected::default();
        let mut drawer = Drawer("the application");

        let answered = carry_out_on_the_screen(
            &part,
            &with_only(&selected),
            command,
            &mut drawer,
            move || asked.fetch_add(1, Ordering::SeqCst) >= wanted_for,
        );

        let Err(refusal) = answered else {
            panic!("a command called off after {wanted_for} looks was carried out");
        };
        says(&refusal.to_string(), &["cancelled", "nothing was done"]);
    }
}

#[test]
fn it_is_done_off_the_main_thread() {
    let part = a_rectangle().in_the_file();
    let on_the_screen = part.clone();
    let made = std::thread::spawn(move || {
        done(
            &part,
            "extrude",
            json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
        )
    })
    .join()
    .expect("the thread ends");

    assert!((made.part.expect("a part").body().volume() - 12000.0).abs() < 1e-6);
    assert_eq!(on_the_screen.history.operations().len(), 2);
}

#[test]
fn the_pictures_are_drawn_by_whoever_it_is_given() {
    let part = a_block().in_the_file();

    let looked = done(&part, "look_at_part", json!({"views": ["top", "front"]}));

    let views: Vec<View> = looked.report.pictures.iter().map(|one| one.view).collect();
    assert_eq!(views, [View::Top, View::Front]);
    for shown in &looked.report.pictures {
        assert_eq!(shown.png, b"the application at 3");
    }
    assert!(looked.part.is_none());
}

#[test]
fn an_export_hands_back_the_bytes_of_the_part_on_the_screen() {
    let part = a_block().in_the_file();
    let bytes = |name: &str, path: &str| {
        let made = done(&part, name, json!({"path": path}));
        assert!(made.part.is_none(), "{name} hands back a part");
        assert_eq!(made.report.answer, Some(json!({"path": path})));
        made.file
            .unwrap_or_else(|| panic!("{name} hands back no bytes"))
    };

    let in_step = String::from_utf8(bytes("export_step", "/exports/b.step")).expect("text");
    let in_stl = bytes("export_stl", "/exports/b.stl");

    let read = step::read(&in_step, 1.0).expect("the STEP is read");
    assert!((read[0].volume() - 12000.0).abs() < 1e-3);
    let read = stl::read(&in_stl, 1.0).expect("the STL is read");
    assert!((read.volume() - 12000.0).abs() < 1.0);
}

#[test]
fn a_command_about_files_is_refused_there() {
    let part = a_block().in_the_file();
    for (name, arguments) in [
        ("create_part", json!({"name": "Other"})),
        ("open_part", json!({"path": "/parts/Other.lpart"})),
        ("make_import_editable", json!({})),
        ("list_parts", json!({})),
    ] {
        assert!(asked(&part, name, arguments).is_err(), "{name} was done");
    }
}

#[test]
fn the_history_on_the_screen_is_compacted_by_the_user_alone() {
    let made = a_block();
    let said = refusal_of(&made.in_the_file(), "compact_history", json!({}));
    says(&said, &["the user", "compact", "in the application"]);

    let (mut model, application) = on_the_screen(&made);
    let steps = application.steps();
    let through_the_server = sentence(&mut model, "compact_history", json!({}));
    assert_eq!(through_the_server, said);
    assert_eq!(application.steps(), steps);

    application.closes_the_part(&made.disk);
    let compacted = model.done("compact_history", json!({}));
    assert_eq!(done_where(&compacted), "in the file");
}
