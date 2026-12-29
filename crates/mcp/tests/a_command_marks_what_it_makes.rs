//! Every line of the history a command makes is marked as a model's, and the
//! lines the user made before stay the user's, in the part and in its file.
//!
//! Slice 1 of #1369; the whole transcription is in
//! `crates/app/tests/a_model_works_in_the_open_application.rs`. The name asserted here is
//! `History::is_by_a_model(position)`, read off the file; what signs is the
//! session, for every command at once, once the command is one step.
//!
//! - one command of each family —
//!   `a_command_of_each_family_marks_its_line_and_leaves_those_of_the_user`
//! - a part made of an import: its first line, laid by `make_import_editable`,
//!   is a model's — `the_import_a_model_makes_editable_is_marked`
//! - a change of a circular pattern takes no line, and the line it belongs to
//!   stays the user's —
//!   `a_pattern_of_the_user_changed_by_a_model_stays_the_user_s`
//! - a command that records nothing signs nothing: undo, redo, going back to a
//!   step, compacting —
//!   `going_back_over_the_user_s_lines_or_compacting_them_marks_none`
//! - what the user had undone is dropped by a command, and its line is the
//!   model's — `a_command_given_after_an_undo_marks_its_line_alone`

mod a_model_at_work;

use std::path::{Path, PathBuf};

use a_model_at_work::a_drawing::a_rich_sketch;
use a_model_at_work::copies::a_line_and_a_wall;
use a_model_at_work::corners::two_lines_at_a_corner;
use a_model_at_work::imports::an_import_made_editable;
use a_model_at_work::matter::{a_block, a_rectangle, the_long_top_edges};
use a_model_at_work::steps::a_pattern_changed;
use a_model_at_work::{Disk, FOLDER, Model, at, line};
use larissa_part::PartDocument;
use serde_json::{Value, json};

/// The same part made by hand: each operation of `made` recorded as a tool
/// records it, then the file opened by a model that has done nothing yet.
fn by_the_user(made: Model) -> Model {
    let mut part = PartDocument::new("Bracket", chrono::Utc::now());
    for operation in made.in_the_file().history.operations() {
        part.apply(operation.clone());
    }
    let disk = Disk::empty();
    let path = PathBuf::from(FOLDER).join("Bracket.lpart");
    laid(&part, &disk, &path);
    let mut model = Model::on(disk);
    model.done("open_part", json!({"path": path}));
    model
}

fn laid(part: &PartDocument, disk: &Disk, path: &Path) {
    part.save(disk, path, chrono::Utc::now())
        .expect("the part is laid");
}

/// Of each line of the file's history, whether it is a model's.
fn marks(model: &Model) -> Vec<bool> {
    let history = model.in_the_file().history;
    history
        .lines()
        .map(|line| history.is_by_a_model(line.position))
        .collect()
}

/// A command of each family that makes a line, on a part it can be given on.
fn one_command_of_each_family() -> Vec<(Model, &'static str, Value)> {
    let mut blended = a_block();
    let [edge, other] = the_long_top_edges(&mut blended);
    blended.done(
        "blend_edges",
        json!({"edges": [edge], "shape": "fillet", "size": 2.0}),
    );
    let mut dimensioned = two_lines_at_a_corner();
    dimensioned.done("set_variable", json!({"name": "width", "value": 40.0}));
    vec![
        (a_block(), "start_sketch", json!({"plane": "xz"})),
        (
            two_lines_at_a_corner(),
            "draw_line",
            line((0.0, 60.0), (30.0, 60.0)),
        ),
        (
            two_lines_at_a_corner(),
            "draw_rectangle",
            json!({"sketch": 1, "corner": at(0.0, 60.0), "opposite": at(30.0, 80.0)}),
        ),
        (
            two_lines_at_a_corner(),
            "draw_circle",
            json!({"sketch": 1, "center": at(100.0, 60.0), "radius": 5.0}),
        ),
        (
            two_lines_at_a_corner(),
            "draw_arc",
            json!({
                "sketch": 1, "center": at(100.0, 60.0),
                "start": at(110.0, 60.0), "end": at(100.0, 70.0),
            }),
        ),
        (
            two_lines_at_a_corner(),
            "draw_ellipse",
            json!({
                "sketch": 1, "center": at(100.0, 60.0),
                "first_end": at(120.0, 60.0), "reach": at(100.0, 70.0),
            }),
        ),
        (
            two_lines_at_a_corner(),
            "set_dimension",
            json!({"sketch": 1, "of": ["line 1"], "value": 40.0}),
        ),
        (
            two_lines_at_a_corner(),
            "add_rule",
            json!({"sketch": 1, "rule": "perpendicular", "of": ["line 1", "line 2"]}),
        ),
        (
            a_rich_sketch().model,
            "split",
            json!({"sketch": 1, "at": at(20.0, 17.5)}),
        ),
        (
            two_lines_at_a_corner(),
            "fillet_corners",
            json!({"sketch": 1, "corners": ["point 2"], "radius": 5.0}),
        ),
        (
            a_line_and_a_wall(),
            "mirror",
            json!({"sketch": 1, "elements": ["line 1"], "axis": "line 2"}),
        ),
        (
            a_line_and_a_wall(),
            "circular_pattern",
            json!({
                "sketch": 1, "elements": ["line 1"], "centre": "origin",
                "count": 3, "angle_between": 90.0,
            }),
        ),
        (
            two_lines_at_a_corner(),
            "move_point",
            json!({"sketch": 1, "point": "point 3", "to": at(60.0, 70.0)}),
        ),
        (
            two_lines_at_a_corner(),
            "move_elements",
            json!({"sketch": 1, "elements": ["line 1"], "by": at(0.0, -5.0)}),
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
            a_rectangle(),
            "revolve",
            json!({"sketch": 1, "axis": "y axis", "angle": 90.0, "mode": "add"}),
        ),
        (
            a_block(),
            "blend_edges",
            json!({"edges": [other], "shape": "chamfer", "size": 2.0}),
        ),
        (
            a_block(),
            "change_extrusion",
            json!({"step": 3, "distance": 25.0}),
        ),
        (
            blended,
            "change_edge_blend",
            json!({"step": 4, "size": 3.0}),
        ),
        (
            two_lines_at_a_corner(),
            "set_variable",
            json!({"name": "width", "value": 5.0}),
        ),
        (
            dimensioned,
            "rename_variable",
            json!({"name": "width", "new_name": "span"}),
        ),
    ]
}

#[test]
fn a_command_of_each_family_marks_its_line_and_leaves_those_of_the_user() {
    let mut wrong = Vec::new();
    for (made, command, arguments) in one_command_of_each_family() {
        let mut model = by_the_user(made);
        let before = marks(&model);
        assert!(
            !before.is_empty() && !before.contains(&true),
            "{command}: the fixture wants lines of the user alone, {before:?}",
        );

        model.done(command, arguments);

        let mut expected = before;
        expected.push(true);
        let after = marks(&model);
        if after != expected {
            wrong.push(format!("{command}: {after:?}, not {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_import_a_model_makes_editable_is_marked() {
    let model = an_import_made_editable();
    assert_eq!(marks(&model), [true]);
}

#[test]
fn a_pattern_of_the_user_changed_by_a_model_stays_the_user_s() {
    let mut model = by_the_user(a_pattern_changed());

    model.done("change_circular_pattern", json!({"step": 3, "count": 2}));
    model.done("draw_line", line((0.0, 200.0), (30.0, 200.0)));

    assert_eq!(marks(&model), [false, false, false, true]);
}

#[test]
fn going_back_over_the_user_s_lines_or_compacting_them_marks_none() {
    let mut model = by_the_user(two_lines_at_a_corner());

    model.done("undo", json!({}));
    model.done("redo", json!({}));
    model.done("go_back_to_step", json!({"step": 1}));
    model.done("go_back_to_step", json!({"step": 3}));
    assert_eq!(marks(&model), [false; 3], "gone back over");

    model.done("compact_history", json!({}));
    assert_eq!(marks(&model), [false; 3], "compacted");

    model.done("draw_line", line((0.0, 60.0), (30.0, 60.0)));
    assert_eq!(marks(&model), [false, false, false, true]);
}

#[test]
fn a_command_given_after_an_undo_marks_its_line_alone() {
    let mut model = by_the_user(two_lines_at_a_corner());
    model.done("undo", json!({}));

    model.done("draw_line", line((0.0, 60.0), (30.0, 60.0)));

    assert_eq!(marks(&model), [false, false, true]);
}
