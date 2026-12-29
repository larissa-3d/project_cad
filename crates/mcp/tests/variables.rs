//! A model makes, changes, renames and deletes the part's variables, and reads
//! them back, as the application's Variables panel does.
//!
//! Arguments of `set_variable`: `name`, the variable's name (a letter or `_`,
//! then letters, digits and `_`); `value`, a number or a formula text over the
//! variables the part has (`"width / 2"`). A name the part does not have makes
//! a variable, and the report makes `["width"]`; a name it has changes it, and
//! makes nothing. Both answer `{variable, value}`: the name, and what it comes
//! to in millimetres or in whatever the variable stands for, as a number. Of
//! `rename_variable`: `name`, the variable; `new_name`. What was written from
//! it reads with the new name afterwards. It answers `{variable}`, the new
//! name, and makes nothing. Of `delete_variable`: `name`. It answers
//! `{variable}`, the name gone, and makes nothing. Of `describe_variables`,
//! which changes nothing and answers `{variables: [...]}` in the order they
//! were made: each has `name`, `formula` as it is written (`"120"` for a plain
//! number), `value`, and `used_by`, the list of what is written from it as
//! text: `"variable half"`, `"dimension 1 of sketch 1"`, `"step 7"` (the number
//! the history shows, as `circular_pattern` answers it).
//!
//! The choice of a small `describe_variables` over a part of `describe_part`:
//! a model that only wants the variables reads them at once, with what uses
//! each, without the whole part.
//!
//! A variable belongs to no step of the part, since a size follows it
//! whichever step it sits in, but its change is one entry of the history, as
//! by hand: the panel's change is one undo and the command is too, so that
//! `steps_in_effect` goes one up and `undo` takes the change back, a variable
//! made going away, a variable changed or renamed reading as it did, a variable
//! deleted standing again. `redo` does it again.
//!
//! The sizes written from a variable, and what is refused, are in
//! `variables_in_sizes.rs` and `variables_refused.rs`.
//!
//! - made, changed, renamed, deleted; the file after reload —
//!   `a_variable_is_made_from_a_number`,
//!   `a_variable_is_made_from_a_formula_over_another`,
//!   `setting_a_variable_again_changes_it_and_what_leans_on_it`,
//!   `renaming_a_variable_rewrites_what_is_written_from_it`,
//!   `a_variable_nothing_uses_is_deleted`
//! - read back —
//!   `the_variables_are_read_with_what_uses_each`
//! - one command is one step and one undo —
//!   `each_command_is_one_step_and_one_undo`

mod a_model_at_work;

use a_model_at_work::corners::steps_in_effect;
use a_model_at_work::variables::{
    a_line_as_long_as_half_a_width, described, entry_of, variables_in_the_file,
};
use a_model_at_work::{Model, is_near};
use serde_json::json;

fn the_file_holds(model: &Model, wanted: &[(&str, &str, f64)]) {
    let found = variables_in_the_file(model);
    assert_eq!(found.len(), wanted.len(), "{found:?} against {wanted:?}");
    for ((name, formula, value), (wanted_name, wanted_formula, wanted_value)) in
        found.iter().zip(wanted)
    {
        assert_eq!(name, wanted_name, "{found:?}");
        assert_eq!(formula, wanted_formula, "{found:?}");
        assert!(is_near(*value, *wanted_value), "{name}: {value}");
    }
}

#[test]
fn a_variable_is_made_from_a_number() {
    let mut model = Model::with_a_part();

    let report = model.done("set_variable", json!({"name": "width", "value": 120.0}));

    assert_eq!(report.made, ["width"], "{report:?}");
    assert_eq!(
        report.answer,
        Some(json!({"variable": "width", "value": 120.0}))
    );
    assert!(report.notes.is_empty(), "{:?}", report.notes);
    the_file_holds(&model, &[("width", "120", 120.0)]);
}

#[test]
fn a_variable_is_made_from_a_formula_over_another() {
    let mut model = Model::with_a_part();
    model.done("set_variable", json!({"name": "width", "value": 120.0}));

    let report = model.done(
        "set_variable",
        json!({"name": "half", "value": "width / 2"}),
    );

    assert_eq!(report.made, ["half"], "{report:?}");
    assert_eq!(
        report.answer,
        Some(json!({"variable": "half", "value": 60.0}))
    );
    the_file_holds(
        &model,
        &[("width", "120", 120.0), ("half", "width / 2", 60.0)],
    );
}

#[test]
fn setting_a_variable_again_changes_it_and_what_leans_on_it() {
    let mut model = Model::with_a_part();
    model.done("set_variable", json!({"name": "width", "value": 120.0}));
    model.done(
        "set_variable",
        json!({"name": "half", "value": "width / 2"}),
    );

    let report = model.done("set_variable", json!({"name": "width", "value": 150.0}));

    assert!(report.made.is_empty(), "{report:?}");
    assert_eq!(
        report.answer,
        Some(json!({"variable": "width", "value": 150.0}))
    );
    the_file_holds(
        &model,
        &[("width", "150", 150.0), ("half", "width / 2", 75.0)],
    );
}

#[test]
fn renaming_a_variable_rewrites_what_is_written_from_it() {
    let mut model = a_line_as_long_as_half_a_width();
    model.done(
        "set_variable",
        json!({"name": "half", "value": "width / 2"}),
    );

    let report = model.done(
        "rename_variable",
        json!({"name": "width", "new_name": "span"}),
    );

    assert!(report.made.is_empty(), "{report:?}");
    assert_eq!(report.answer, Some(json!({"variable": "span"})));
    the_file_holds(&model, &[("span", "60", 60.0), ("half", "span / 2", 30.0)]);
    let sketch = model.describe(1);
    let laid = a_model_at_work::entry(&sketch, "dimensions", "dimension 1");
    assert_eq!(laid["formula"], "span / 2", "{sketch}");
    assert!(is_near(laid["value"].as_f64().unwrap_or(0.0), 30.0));
}

#[test]
fn a_variable_nothing_uses_is_deleted() {
    let mut model = Model::with_a_part();
    model.done("set_variable", json!({"name": "width", "value": 120.0}));
    model.done("set_variable", json!({"name": "depth", "value": 8.0}));

    let report = model.done("delete_variable", json!({"name": "width"}));

    assert!(report.made.is_empty(), "{report:?}");
    assert_eq!(report.answer, Some(json!({"variable": "width"})));
    the_file_holds(&model, &[("depth", "8", 8.0)]);
    let names: Vec<_> = described(&mut model)
        .iter()
        .map(|variable| variable["name"].clone())
        .collect();
    assert_eq!(names, [json!("depth")]);
}

#[test]
fn the_variables_are_read_with_what_uses_each() {
    let mut model = a_line_as_long_as_half_a_width();
    model.done(
        "set_variable",
        json!({"name": "half", "value": "width / 2"}),
    );
    model.done("set_variable", json!({"name": "spare", "value": 3.0}));

    let all = described(&mut model);

    let names: Vec<_> = all
        .iter()
        .map(|variable| variable["name"].clone())
        .collect();
    assert_eq!(names, [json!("width"), json!("half"), json!("spare")]);
    let width = entry_of(&mut model, "width");
    assert_eq!(width["formula"], "60");
    assert!(is_near(width["value"].as_f64().unwrap_or(0.0), 60.0));
    let mut uses: Vec<_> = width["used_by"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|used| used.as_str().expect("a text"))
        .collect();
    uses.sort_unstable();
    assert_eq!(
        uses,
        ["dimension 1 of sketch 1", "variable half"],
        "{width}"
    );
    let half = entry_of(&mut model, "half");
    assert_eq!(half["formula"], "width / 2");
    assert!(is_near(half["value"].as_f64().unwrap_or(0.0), 30.0));
    assert_eq!(half["used_by"], json!([]), "{half}");
    assert_eq!(entry_of(&mut model, "spare")["used_by"], json!([]));
}

#[test]
fn each_command_is_one_step_and_one_undo() {
    let mut model = Model::with_a_part();
    let commands = [
        ("set_variable", json!({"name": "width", "value": 120.0})),
        ("set_variable", json!({"name": "width", "value": 150.0})),
        (
            "rename_variable",
            json!({"name": "width", "new_name": "span"}),
        ),
        ("delete_variable", json!({"name": "span"})),
    ];

    for (name, arguments) in commands {
        let before = steps_in_effect(&model);
        let read_before = described(&mut model);
        let file_before = variables_in_the_file(&model);

        model.done(name, arguments);
        let read_after = described(&mut model);
        let file_after = variables_in_the_file(&model);
        assert_eq!(steps_in_effect(&model), before + 1, "{name}");
        assert_ne!(read_before, read_after, "{name} changed nothing");

        model.done("undo", json!({}));
        assert_eq!(steps_in_effect(&model), before, "{name}");
        assert_eq!(described(&mut model), read_before, "{name} is not undone");
        assert_eq!(variables_in_the_file(&model), file_before, "{name}");

        model.done("redo", json!({}));
        assert_eq!(described(&mut model), read_after, "{name} is not redone");
        assert_eq!(variables_in_the_file(&model), file_after, "{name}");
    }
}
