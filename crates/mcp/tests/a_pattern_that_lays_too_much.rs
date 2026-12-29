//! A pattern lays so many copies and no more: past that a command, a changed
//! pattern or a variable a count is written from is refused, rather than left
//! to fill the memory.
//!
//! The ceiling is 2000 standing in one pattern, the original among them, and
//! the two counts of a rectangular one multiplied: 2000 is taken, 2001 is not.
//! The sentence says `count` and `2000`; for a variable it says `would break`
//! and names the step, as it does of any size it breaks. A count brought down
//! by the full turn is judged once brought down.
//!
//! - `a_row_past_the_ceiling_is_refused_and_one_at_it_is_laid`
//! - `the_two_counts_are_judged_multiplied`
//! - `two_counts_whose_product_overflows_are_refused`
//! - `a_circular_pattern_past_the_ceiling_is_refused`
//! - `a_circular_pattern_changed_past_the_ceiling_is_refused`
//! - `a_variable_that_takes_a_count_past_the_ceiling_is_refused`

mod a_model_at_work;

use a_model_at_work::Model;
use a_model_at_work::copies::{a_short_line, how_many_lines};
use serde_json::{Value, json};

const CEILING: usize = 2000;

fn refused_as_too_many(model: &mut Model, tool: &str, arguments: Value) {
    let said = model.refused(tool, arguments.clone());
    assert!(
        said.contains("count") && said.contains("2000"),
        "{tool} {arguments} is not refused for its count: {said}"
    );
}

fn rows(along: Value, across: Value) -> Value {
    json!({
        "sketch": 1, "elements": ["line 1"], "direction": "x axis",
        "along": {"count": along, "step": 15},
        "across": {"count": across, "step": 5},
    })
}

/// 7.3 degrees never comes back on the original within a turn.
fn round(count: Value) -> Value {
    json!({
        "sketch": 1, "elements": ["line 1"], "centre": "origin",
        "count": count, "angle_between": 7.3,
    })
}

#[test]
fn a_row_past_the_ceiling_is_refused_and_one_at_it_is_laid() {
    let mut model = a_short_line();
    refused_as_too_many(
        &mut model,
        "rectangular_pattern",
        rows(json!(CEILING + 1), json!(1)),
    );

    model.done("rectangular_pattern", rows(json!(CEILING), json!(1)));
    let part = model.in_the_file();
    assert_eq!(part.sketches()[0].live_segments().count(), CEILING);
}

#[test]
fn the_two_counts_are_judged_multiplied() {
    refused_as_too_many(
        &mut a_short_line(),
        "rectangular_pattern",
        rows(json!(41), json!(50)),
    );
}

#[test]
fn two_counts_whose_product_overflows_are_refused() {
    refused_as_too_many(
        &mut a_short_line(),
        "rectangular_pattern",
        rows(json!(1e10), json!(1e10)),
    );
}

#[test]
fn a_circular_pattern_past_the_ceiling_is_refused() {
    refused_as_too_many(
        &mut a_short_line(),
        "circular_pattern",
        round(json!(CEILING + 1)),
    );
}

#[test]
fn a_circular_pattern_changed_past_the_ceiling_is_refused() {
    let mut model = a_short_line();
    model.done("circular_pattern", round(json!(3)));
    refused_as_too_many(
        &mut model,
        "change_circular_pattern",
        json!({"step": 3, "count": CEILING + 1}),
    );
}

#[test]
fn a_variable_that_takes_a_count_past_the_ceiling_is_refused() {
    for (tool, arguments) in [
        ("circular_pattern", round(json!("n"))),
        ("rectangular_pattern", rows(json!("n"), json!(2))),
    ] {
        let mut model = a_short_line();
        model.done("set_variable", json!({"name": "n", "value": 3}));
        let step = model
            .done(tool, arguments)
            .answer
            .expect("the step is answered")["step"]
            .clone();
        let drawn = how_many_lines(&model.describe(1));

        let said = model.refused("set_variable", json!({"name": "n", "value": CEILING + 1}));

        assert!(
            said.contains("would break") && said.contains(&format!("step {step}")),
            "{tool}: {said}"
        );
        assert_eq!(how_many_lines(&model.describe(1)), drawn);
    }
}
