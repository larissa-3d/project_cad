//! What a model is refused when it changes the variables, each with a sentence
//! that says what is wrong and what to do, as the panel's message does by
//! hand. A refusal leaves the history, what can be redone and the file as they
//! were.
//!
//! The words asserted, for `set_variable`, `rename_variable` and
//! `delete_variable`:
//! - a name that does not do says `name`, and `letter` for what a name is made
//!   of; an empty one says `empty`, one that opens on a digit says `digit`;
//!   one another variable has says it is `taken` and says to pick `another`;
//! - a formula that leans on itself, directly or round others, says `loop` and
//!   names each variable of the loop;
//! - a variable still written from something is not deleted: the sentence says
//!   `still used` and names each use as `describe_variables` does, and says to
//!   change those first;
//! - a value that would leave a size not holding says `would break` and names
//!   each as `describe_variables` does (`dimension 1 of sketch 1`, `step 7`),
//!   or the variable that would come to no number;
//! - a variable the formula names that the part does not have says its name and
//!   says `set_variable`, which makes it;
//! - a formula that does not read says what is wrong with it, as a size does;
//! - one nested past 100 parentheses or signs says `at most 100 `, one of more than 1000
//!   numbers and variables `at most 1000 `, in a size as in a variable;
//! - a variable that the part does not have, to rename or delete, is named, and
//!   the sentence says `describe_variables`;
//! - what changes nothing says `already`.
//!
//! - the names —
//!   `a_name_that_does_not_do_is_refused`,
//!   `a_name_another_variable_has_is_refused`
//! - the formulas —
//!   `a_formula_that_leans_on_itself_is_a_loop`,
//!   `a_formula_over_a_variable_the_part_lacks_says_how_to_make_it`,
//!   `a_formula_that_does_not_read_is_refused`,
//!   `a_formula_too_deep_or_too_long_is_refused_with_the_most_it_holds`
//! - what depends on it —
//!   `a_variable_in_use_is_not_deleted`,
//!   `a_value_that_breaks_a_dimension_is_refused`,
//!   `a_value_that_breaks_a_pattern_is_refused`,
//!   `a_value_that_leaves_a_variable_with_no_number_is_refused`
//! - what is not there, what is no change —
//!   `a_variable_the_part_lacks_is_refused_by_name`,
//!   `what_changes_nothing_is_refused`

mod a_model_at_work;

use a_model_at_work::Model;
use a_model_at_work::copies::a_short_line;
use a_model_at_work::variables::a_line_as_long_as_half_a_width;
use serde_json::json;

fn with_a_width() -> Model {
    let mut model = Model::with_a_part();
    model.done("set_variable", json!({"name": "width", "value": 120.0}));
    model
}

#[test]
fn a_name_that_does_not_do_is_refused() {
    let mut model = with_a_width();

    for (name, word) in [
        ("", "empty"),
        ("2d", "digit"),
        ("wi dth", "letter"),
        ("a-b", "letter"),
    ] {
        let said = model.refused("set_variable", json!({"name": name, "value": 1.0}));
        assert!(
            said.contains("name") && said.contains(word),
            "{name:?}: {said}"
        );
        let said = model.refused(
            "rename_variable",
            json!({"name": "width", "new_name": name}),
        );
        assert!(
            said.contains("name") && said.contains(word),
            "{name:?}: {said}"
        );
    }
}

#[test]
fn a_name_another_variable_has_is_refused() {
    let mut model = with_a_width();
    model.done("set_variable", json!({"name": "depth", "value": 8.0}));

    let said = model.refused(
        "rename_variable",
        json!({"name": "depth", "new_name": "width"}),
    );

    assert!(
        said.contains("width") && said.contains("taken") && said.contains("another"),
        "{said}"
    );
}

#[test]
fn a_formula_that_leans_on_itself_is_a_loop() {
    let mut model = with_a_width();
    model.done(
        "set_variable",
        json!({"name": "half", "value": "width / 2"}),
    );

    let said = model.refused(
        "set_variable",
        json!({"name": "width", "value": "width + 1"}),
    );
    assert!(said.contains("loop") && said.contains("width"), "{said}");

    let said = model.refused(
        "set_variable",
        json!({"name": "width", "value": "half * 2"}),
    );
    assert!(
        said.contains("loop") && said.contains("width") && said.contains("half"),
        "{said}"
    );
}

#[test]
fn a_formula_over_a_variable_the_part_lacks_says_how_to_make_it() {
    let mut model = with_a_width();

    let said = model.refused(
        "set_variable",
        json!({"name": "half", "value": "depth / 2"}),
    );

    assert!(
        said.contains("depth") && said.contains("set_variable"),
        "{said}"
    );
}

#[test]
fn a_formula_that_does_not_read_is_refused() {
    let mut model = with_a_width();

    for (text, word) in [
        ("width *", "missing"),
        ("", "empty"),
        ("(width", "parenthesis"),
        ("width / 0", "number"),
    ] {
        let said = model.refused("set_variable", json!({"name": "half", "value": text}));
        assert!(said.contains(word), "{text:?}: {said}");
    }
}

#[test]
fn a_variable_in_use_is_not_deleted() {
    let mut model = a_line_as_long_as_half_a_width();
    model.done(
        "set_variable",
        json!({"name": "half", "value": "width / 2"}),
    );

    let said = model.refused("delete_variable", json!({"name": "width"}));

    assert!(
        said.contains("still used")
            && said.contains("dimension 1 of sketch 1")
            && said.contains("variable half")
            && said.contains("first"),
        "{said}"
    );
}

#[test]
fn a_value_that_breaks_a_dimension_is_refused() {
    let mut model = a_line_as_long_as_half_a_width();

    let said = model.refused("set_variable", json!({"name": "width", "value": 0.0}));

    assert!(
        said.contains("would break") && said.contains("dimension 1 of sketch 1"),
        "{said}"
    );
}

#[test]
fn a_value_that_breaks_a_pattern_is_refused() {
    let mut model = a_short_line();
    model.done("set_variable", json!({"name": "n", "value": 3.0}));
    let report = model.done(
        "circular_pattern",
        json!({
            "sketch": 1,
            "elements": ["line 1"],
            "centre": "origin",
            "angle_between": 60.0,
            "count": "n",
        }),
    );
    let step = report.answer.expect("the step is answered")["step"].clone();

    let said = model.refused("set_variable", json!({"name": "n", "value": 2.5}));

    assert!(
        said.contains("would break") && said.contains(&format!("step {step}")),
        "{said}"
    );
}

#[test]
fn a_value_that_leaves_a_variable_with_no_number_is_refused() {
    let mut model = with_a_width();
    model.done(
        "set_variable",
        json!({"name": "ratio", "value": "10 / width"}),
    );

    let said = model.refused("set_variable", json!({"name": "width", "value": 0.0}));

    assert!(
        said.contains("would break") && said.contains("ratio"),
        "{said}"
    );
}

#[test]
fn a_variable_the_part_lacks_is_refused_by_name() {
    let mut model = with_a_width();

    for (name, arguments) in [
        ("rename_variable", json!({"name": "depth", "new_name": "d"})),
        ("delete_variable", json!({"name": "depth"})),
    ] {
        let said = model.refused(name, arguments);
        assert!(
            said.contains("depth") && said.contains("describe_variables"),
            "{name}: {said}"
        );
    }
}

#[test]
fn what_changes_nothing_is_refused() {
    let mut model = with_a_width();

    let said = model.refused("set_variable", json!({"name": "width", "value": 120.0}));
    assert!(said.contains("already"), "{said}");
    let said = model.refused(
        "rename_variable",
        json!({"name": "width", "new_name": "width"}),
    );
    assert!(said.contains("already"), "{said}");
}

#[test]
fn a_formula_too_deep_or_too_long_is_refused_with_the_most_it_holds() {
    let mut model = a_short_line();
    let deep = format!("{}1{}", "(".repeat(101), ")".repeat(101));
    let signs = format!("{}1", "-".repeat(101));
    let long = vec!["1"; 1001].join(" + ");
    for (text, most) in [
        (deep, "at most 100 "),
        (signs, "at most 100 "),
        (long, "at most 1000 "),
    ] {
        for (tool, arguments) in [
            ("set_variable", json!({"name": "width", "value": text})),
            (
                "set_dimension",
                json!({"sketch": 1, "of": ["line 1"], "value": text}),
            ),
        ] {
            let said = model.refused(tool, arguments);
            assert!(
                said.contains(most),
                "{tool}: {}",
                &said[said.len().saturating_sub(160)..]
            );
        }
    }
}
