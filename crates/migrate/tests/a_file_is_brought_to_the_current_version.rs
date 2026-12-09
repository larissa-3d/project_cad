//! A file written at an earlier version of the format, brought to the current
//! one through the chain, one step at a time.
//!
//! Closes #1148 — the whole transcription is in
//! `crates/part/tests/a_part_is_saved_as_lpart.rs`; this is the migration
//! crate's criterion.
//! - The migration crate exists with its chain and a test that migrates a
//!   hand-written file through a stub step —
//!   `a_hand_written_version_1_file_is_brought_to_version_2_through_a_stub_step`;
//!   its chain, empty at version 1, hands back a file already at the current
//!   version as it came —
//!   `a_file_at_the_current_version_comes_back_unchanged_through_the_empty_chain`
//! - decided before the red step: a chain of two steps runs them from n to
//!   n + 2 in turn, each step found by the version it leaves rather than by
//!   where it is listed —
//!   `a_chain_of_two_steps_runs_them_in_turn_whatever_order_they_are_listed_in`
//! - decided before the red step: a file from a version above the current one
//!   is refused with a named error, naming both versions —
//!   `a_file_from_a_later_version_is_refused_naming_its_version_and_the_current_one`
//! - decided before the red step: a version no step leaves, a gap in the
//!   chain, is refused with a named error, naming that version —
//!   `a_version_no_step_leaves_is_refused_naming_it`
//! - found in review: a step that hands back something other than a JSON
//!   object, nothing or a number, is refused with a named error naming the
//!   version it leaves, rather than panicking or becoming a bare version stamp —
//!   `a_step_that_hands_back_no_object_is_refused_naming_the_version_it_leaves`
//!
//! The issue's « What must not break » — no interface crate, no I/O without a
//! trait — is held by `crates/app/tests/architecture.rs`, which lists
//! `migrate` among the crates it reads, with no `larissa_*` crate to reach.

use larissa_migrate::{Chain, MigrationError, Step};
use serde_json::{Value, json};

fn renamed(mut document: Value, from: &str, to: &str) -> Value {
    if let Some(value) = document
        .as_object_mut()
        .and_then(|fields| fields.remove(from))
    {
        document[to] = value;
    }
    document
}

fn name_becomes_title(document: Value) -> Value {
    renamed(document, "name", "title")
}

fn title_becomes_heading(document: Value) -> Value {
    renamed(document, "title", "heading")
}

const NAME_BECOMES_TITLE: Step = Step {
    from: 1,
    apply: name_becomes_title,
};

const TITLE_BECOMES_HEADING: Step = Step {
    from: 2,
    apply: title_becomes_heading,
};

fn written_by_hand(text: &str) -> Value {
    serde_json::from_str(text).expect("the file written by hand is JSON")
}

#[test]
fn a_file_at_the_current_version_comes_back_unchanged_through_the_empty_chain() {
    let written = written_by_hand(r#"{ "schema_version": 1, "name": "Support" }"#);

    let migrated = larissa_migrate::chain().migrate(written.clone());

    assert_eq!(migrated, Ok(written));
}

#[test]
fn a_hand_written_version_1_file_is_brought_to_version_2_through_a_stub_step() {
    let written = written_by_hand(r#"{ "schema_version": 1, "name": "Support" }"#);
    let steps = [NAME_BECOMES_TITLE];

    let migrated = Chain::new(2, &steps).migrate(written);

    assert_eq!(
        migrated,
        Ok(json!({ "schema_version": 2, "title": "Support" })),
    );
}

#[test]
fn a_chain_of_two_steps_runs_them_in_turn_whatever_order_they_are_listed_in() {
    let written = written_by_hand(r#"{ "schema_version": 1, "name": "Support" }"#);
    let steps = [TITLE_BECOMES_HEADING, NAME_BECOMES_TITLE];

    let migrated = Chain::new(3, &steps).migrate(written);

    assert_eq!(
        migrated,
        Ok(json!({ "schema_version": 3, "heading": "Support" })),
    );
}

#[test]
fn a_file_from_a_later_version_is_refused_naming_its_version_and_the_current_one() {
    let written = written_by_hand(r#"{ "schema_version": 2, "name": "Support" }"#);

    let migrated = larissa_migrate::chain().migrate(written);

    assert_eq!(
        migrated,
        Err(MigrationError::NewerThanCurrent {
            version: 2,
            current: 1,
        }),
    );
}

#[test]
fn a_version_no_step_leaves_is_refused_naming_it() {
    let written = written_by_hand(r#"{ "schema_version": 1, "name": "Support" }"#);
    let steps = [
        NAME_BECOMES_TITLE,
        Step {
            from: 3,
            apply: title_becomes_heading,
        },
    ];

    let migrated = Chain::new(4, &steps).migrate(written);

    assert_eq!(migrated, Err(MigrationError::NoStepFrom { version: 2 }));
}

fn nothing(_: Value) -> Value {
    Value::Null
}

fn a_number(_: Value) -> Value {
    json!(42)
}

#[test]
fn a_step_that_hands_back_no_object_is_refused_naming_the_version_it_leaves() {
    for (handed_back, apply) in [
        ("nothing", nothing as fn(Value) -> Value),
        ("a number", a_number),
    ] {
        let written = written_by_hand(r#"{ "schema_version": 1, "name": "Support" }"#);
        let steps = [Step { from: 1, apply }];

        let migrated = Chain::new(2, &steps).migrate(written);

        assert_eq!(
            migrated,
            Err(MigrationError::StepReturnedNoObject { from: 1 }),
            "a step handing back {handed_back}",
        );
    }
}
