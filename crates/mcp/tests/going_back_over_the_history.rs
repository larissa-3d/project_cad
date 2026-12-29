//! A model goes back over the history as the panel does: a click on a line,
//! and « Compacter l'historique ».
//!
//! `go_back_to_step {step}` puts the part as it stood just after that step, the
//! sections and the changes of a pattern that follow it kept, as the panel's
//! line does; a later step, undone, is gone forward to the same way. Answers
//! `steps_in_effect` and `steps_to_redo`, as `undo`. The words asserted: a step
//! that is not there, 0 among them as the panel has no line for it, `no step 9`;
//! the step the part already stands at, `already`.
//!
//! `compact_history {}` rewrites the history as the steps that still describe
//! the part, more of them at times: a rectangle comes back side by side. The panel warns first: a model reads the warning in the
//! description, that it `cannot be undone`, that what could be redone goes
//! (`redo`), that steps are numbered again (`numbered again`) and that the
//! names in a sketch may change (`describe_sketch`). Answers `steps_before` and
//! `steps_in_effect`, the number of steps in effect on each side of it. An
//! empty part is refused, `nothing to compact`.
//!
//! - going back, and forward —
//!   `a_part_goes_back_to_a_step_and_redo_brings_the_later_ones_back`,
//!   `a_section_kept_right_after_the_step_stays`,
//!   `a_step_undone_is_gone_forward_to`,
//!   `a_step_that_is_not_there_or_already_stood_at_is_refused`
//! - compacting —
//!   `compacting_keeps_the_part_and_drops_what_no_longer_describes_it`,
//!   `what_compacting_costs_is_told_beforehand`,
//!   `an_empty_part_has_nothing_to_compact`

mod a_model_at_work;

use a_model_at_work::corners::steps_in_effect;
use a_model_at_work::matter::{a_block, a_block_with_a_pocket, holds_a_volume_of, the_top};
use a_model_at_work::sections::{a_block_with_a_section, sections_in_the_file};
use a_model_at_work::steps::steps_told;
use a_model_at_work::{Model, line};
use larissa_mcp::Command;
use serde_json::json;

#[test]
fn a_part_goes_back_to_a_step_and_redo_brings_the_later_ones_back() {
    let mut model = a_block_with_a_pocket();

    let report = model.done("go_back_to_step", json!({"step": 3}));

    assert_eq!(
        report.answer,
        Some(json!({"steps_in_effect": 3, "steps_to_redo": 3}))
    );
    holds_a_volume_of(&mut model, 12000.0);
    for _ in 0..3 {
        model.done("redo", json!({}));
    }
    holds_a_volume_of(&mut model, 12000.0 - std::f64::consts::PI * 25.0 * 4.0);
}

#[test]
fn a_section_kept_right_after_the_step_stays() {
    let mut model = a_block_with_a_section();
    let top = the_top(&mut model);
    model.done("start_sketch", json!({"face": top}));

    let report = model.done("go_back_to_step", json!({"step": 3}));

    assert_eq!(
        report.answer,
        Some(json!({"steps_in_effect": 3, "steps_to_redo": 1}))
    );
    assert_eq!(sections_in_the_file(&model).len(), 1);
    assert_eq!(model.in_the_file().sketches().len(), 1);
}

#[test]
fn a_step_undone_is_gone_forward_to() {
    let mut model = a_block_with_a_pocket();
    model.done("go_back_to_step", json!({"step": 1}));

    model.done("go_back_to_step", json!({"step": 3}));

    holds_a_volume_of(&mut model, 12000.0);
}

#[test]
fn a_step_that_is_not_there_or_already_stood_at_is_refused() {
    let mut model = a_block_with_a_section();
    for (step, words) in [(9, "no step 9"), (0, "no step 0"), (3, "already")] {
        let said = model.refused("go_back_to_step", json!({"step": step}));
        assert!(said.contains(words), "step {step}: {said}");
    }
}

#[test]
fn compacting_keeps_the_part_and_drops_what_no_longer_describes_it() {
    let mut model = a_block();
    model.done("draw_line", line((100.0, 0.0), (130.0, 0.0)));
    model.done("erase", json!({"sketch": 1, "of": ["line 5"]}));
    model.done("draw_line", line((200.0, 0.0), (230.0, 0.0)));
    model.done("undo", json!({}));

    let report = model.done("compact_history", json!({}));

    let left = steps_told(&mut model);
    assert!(
        left.iter().all(|(_, kind)| kind != "erase"),
        "the erasing is still told: {left:?}"
    );
    assert_eq!(
        report.answer,
        Some(json!({"steps_before": 5, "steps_in_effect": left.len()}))
    );
    assert!(!model.standing().expect("a part").can_redo);
    assert_eq!(steps_in_effect(&model), model.steps_in_the_file().len());
    holds_a_volume_of(&mut model, 12000.0);
}

#[test]
fn what_compacting_costs_is_told_beforehand() {
    let tools = Command::tools();
    let compact = tools
        .iter()
        .find(|tool| tool.name == "compact_history")
        .expect("compact_history is a command");
    for words in [
        "cannot be undone",
        "redo",
        "numbered again",
        "describe_sketch",
    ] {
        assert!(
            compact.description.contains(words),
            "{words} is not in: {}",
            compact.description
        );
    }
}

#[test]
fn an_empty_part_has_nothing_to_compact() {
    let mut model = Model::with_a_part();
    let said = model.refused("compact_history", json!({}));
    assert!(said.contains("nothing to compact"), "{said}");
}
