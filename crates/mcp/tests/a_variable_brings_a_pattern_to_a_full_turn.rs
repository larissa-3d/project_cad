//! A variable that takes a circular pattern past what a full turn holds is
//! taken, as by hand, and a note `capped {step, asked, laid, degrees}` says
//! which pattern was brought down, once.
//!
//! - `a_pattern_a_variable_brings_to_a_full_turn_is_noted_once`

mod a_model_at_work;

use a_model_at_work::copies::{a_short_line, how_many_lines};
use a_model_at_work::{line, notes_of};
use serde_json::json;

#[test]
fn a_pattern_a_variable_brings_to_a_full_turn_is_noted_once() {
    let mut model = a_short_line();
    model.done("set_variable", json!({"name": "n", "value": 3}));
    let laid = model.done(
        "circular_pattern",
        json!({
            "sketch": 1, "elements": ["line 1"], "centre": "origin",
            "count": "n", "angle_between": 90,
        }),
    );
    let step = laid.answer.expect("the step")["step"].clone();

    let report = model.done("set_variable", json!({"name": "n", "value": 6}));

    assert_eq!(how_many_lines(&model.describe(1)), 4);
    assert_eq!(
        notes_of(&report),
        [json!({"note": "capped", "step": step, "asked": 6, "laid": 4, "degrees": 90.0})]
    );
    let after = model.done("draw_line", line((50.0, 50.0), (60.0, 50.0)));
    assert!(after.notes.is_empty(), "noted again: {:?}", after.notes);
}
