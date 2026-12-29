//! Slice 2 of #1370, its criterion "Every change, an undo included, raises the
//! part's version number, and a command made on an old version is refused", as
//! a model reads it. The number itself is `larissa_part`'s, in
//! `a_part_has_a_version.rs`.
//!
//! ```text
//! Report::version: Option<u64>     // of the part, once the command is done; and in the text
//!                                  // of `read_part`, "version 12"
//! Refusal::ChangedSince { version: u64, changed: String }
//! Note::ChangedFurtherOn { changed: Vec<String> }    // `changed_further_on`
//! ```
//!
//! What changed is told by the lines of the history as `read_part` writes them,
//! "step 9: circle, sketch 3", one taken back as "undone: step 8: extrude, …".
//! The model has seen the part once a command is answered, whatever it looked
//! at, or refused by `ChangedSince`: what it was told of is not said again. On
//! the screen the part it saw is given back by the application, `Beside::seen`;
//! in a file the session has it, and the sentence still says "changed outside".
//! A part that goes from its file to the screen is met with the version it has
//! there; what the user changed as it went is told all the same, which wants the
//! real file and is held in `crates/app/tests/a_model_waits_for_the_hand.rs`.
//!
//! - in every report, and up at every change alone —
//!   `every_report_says_the_version`
//! - `a_change_after_the_user_s_is_refused_once_with_what_changed`
//! - what was undone — `what_the_user_undid_is_said_undone`
//! - a hold is asked on names that may be old, and is refused so too; a release
//!   never is, and tells nothing —
//!   `a_hold_is_refused_as_a_change_is_and_a_release_is_not`
//! - what only looks is never refused, and counts as having seen: on the screen
//!   by a note whose `changed` is the lines of it, once, and in a file by
//!   `read_again`; nothing is noted of an eye opened —
//!   `what_only_looks_is_answered_and_counts_as_having_seen`,
//!   `what_only_looks_says_what_the_user_changed`
//! - a step taken back, then the part changed, is one refusal that says both —
//!   `taken_back_then_changed_is_told_by_one_refusal`
//! - `the_model_s_own_changes_are_never_refused`
//! - with a step held, a change further down is a note and no refusal —
//!   `under_a_hold_a_change_further_down_goes_through_with_a_note`; one before
//!   what is held, which may move what the names are of, is refused —
//!   `under_a_hold_a_change_before_it_is_refused_once`
//! - an eye of a section opened by hand raises the version, and is no change of
//!   what the model works on — `an_eye_opened_by_hand_refuses_nothing`

mod a_model_at_work;
mod an_application_running;

use a_model_at_work::sections::a_block_with_a_section;
use a_model_at_work::{at, notes_of};
use an_application_running::by_hand::{
    a_circle_at, a_circle_in, a_variable, an_extrusion_raised_to, an_undo,
};
use an_application_running::either_place::{
    Placed, a_plate_a_square_and_a_slab, answer_of, everywhere,
};
use an_application_running::{on_the_screen, says, sentence};
use larissa_mcp::Report;
use serde_json::{Value, json};

fn a_circle(sketch: u32) -> Value {
    json!({"sketch": sketch, "center": at(100.0, 100.0), "radius": 5.0})
}

fn version_of(report: &Report) -> u64 {
    let told = serde_json::to_value(report).expect("a report is written")["version"].clone();
    told.as_u64()
        .unwrap_or_else(|| panic!("no version is told: {report:?}"))
}

/// How many notes say that something changed further down.
fn told_further_on(report: &Report) -> usize {
    let notes = notes_of(report);
    let told = notes.iter();
    told.filter(|note| note["note"] == "changed_further_on")
        .count()
}

/// The lines of the history from that step on, as the model reads them.
fn lines_from(placed: &mut Placed, step: usize) -> Vec<String> {
    let report = placed.done("read_part", json!({}));
    let text = answer_of(&report).as_str().expect("a text").to_string();
    let numbered = |line: &&str| {
        let number = line
            .strip_prefix("step ")?
            .split_once(':')?
            .0
            .parse()
            .ok()?;
        (step <= number).then(|| line.to_string())
    };
    text.lines().filter_map(|line| numbered(&line)).collect()
}

#[test]
fn every_report_says_the_version() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        let place = placed.place();
        let mut last = version_of(&placed.done("describe_part", json!({})));
        for (name, arguments, changes) in [
            ("read_part", json!({}), false),
            ("draw_circle", a_circle(2), true),
            ("describe_sketch", json!({"sketch": 2}), false),
            ("undo", json!({}), true),
            ("redo", json!({}), true),
            ("hold", json!({"step": "sketch 2"}), false),
            ("start_sketch", json!({"plane": "xz"}), true),
            ("release", json!({}), false),
            ("export_step", json!({"path": "/exports/b.step"}), false),
        ] {
            let report = placed.done(name, arguments);

            let now = version_of(&report);
            assert!(last <= now, "{place}, {name}: from {last} to {now}");
            assert_eq!(last < now, changes, "{place}, {name}: {last}, {now}");
            if let Some(application) = &placed.application {
                assert_eq!(now, application.part().version(), "{name}");
            }
            if name == "read_part" {
                let text = answer_of(&report).as_str().expect("a text");
                assert!(text.contains(&format!("version {now}")), "{text}");
            }
            last = now;
        }
    }
}

#[test]
fn a_change_after_the_user_s_is_refused_once_with_what_changed() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        let place = placed.place();
        let before = version_of(&placed.done("describe_part", json!({})));
        placed.by_hand(a_circle_in(2));
        placed.by_hand(an_extrusion_raised_to(2, 20.0));
        placed.by_hand(a_variable("width"));

        let said = placed.refused("draw_circle", a_circle(2));

        let drawn = placed.done("draw_circle", a_circle(2));
        assert!(drawn.notes.is_empty(), "{place}: {drawn:?}");
        let lines = lines_from(&mut placed, 9);
        assert_eq!(lines.len(), 4, "{place}: {lines:?}");
        assert!(lines[0].starts_with("step 9: circle, sketch 3"));
        for line in &lines[..3] {
            says(&said, &[line]);
        }
        assert!(!said.contains("step 8"), "{place}: {said}");
        let (_, told) = said.split_once("version ").expect("the version is told");
        let digits: String = told.chars().take_while(char::is_ascii_digit).collect();
        let told: u64 = digits.parse().expect("a version");
        assert!(before < told, "{place}: from {before} to {told}");
        assert!(told < version_of(&drawn), "{place}: {told}");
        if placed.application.is_none() {
            says(&said, &["changed outside"]);
        }
    }
}

#[test]
fn what_the_user_undid_is_said_undone() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.done("describe_part", json!({}));
        placed.by_hand(an_undo);

        let said = placed.refused("draw_circle", a_circle(2));

        says(&said, &["undone: step 8: extrude, sketch 3"]);
        placed.done("draw_circle", a_circle(2));
    }
}

#[test]
fn a_hold_is_refused_as_a_change_is_and_a_release_is_not() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.done("describe_part", json!({}));
        placed.by_hand(a_circle_at(2, 200.0));
        let said = placed.refused("hold", json!({"step": "sketch 2"}));
        says(&said, &["step 9: circle, sketch 3"]);
        placed.holds("sketch 2");

        placed.by_hand(a_circle_at(2, 300.0));
        placed.done("release", json!({}));

        let said = placed.refused("draw_circle", a_circle(2));
        says(&said, &["step 10: circle, sketch 3"]);
        assert!(!said.contains("step 9"), "{}: {said}", placed.place());
        placed.done("draw_circle", a_circle(2));
    }
}

#[test]
fn what_only_looks_is_answered_and_counts_as_having_seen() {
    for (name, arguments) in [
        ("read_part", json!({})),
        ("describe_sketch", json!({"sketch": 1})),
        ("look_at_part", json!({"views": ["top"]})),
    ] {
        for mut placed in everywhere(a_plate_a_square_and_a_slab) {
            let before = version_of(&placed.done("describe_part", json!({})));
            placed.by_hand(a_circle_in(2));

            let looked = placed.done(name, arguments.clone());

            let now = version_of(&looked);
            assert!(before < now, "{}, {name}: {before}, {now}", placed.place());
            placed.done("draw_circle", a_circle(2));
        }
    }
}

/// The lines a note tells of what the user changed, whatever it is called.
fn told_to_have_changed(report: &Report) -> Vec<Value> {
    let notes = notes_of(report);
    notes
        .iter()
        .filter_map(|note| note["changed"].as_array().cloned())
        .flatten()
        .collect()
}

#[test]
fn what_only_looks_says_what_the_user_changed() {
    for (name, arguments) in [
        ("read_part", json!({})),
        ("describe_part", json!({})),
        ("look_at_part", json!({"views": ["top"]})),
        (
            "export_step",
            json!({"path": "/exports/b.step", "overwrite": true}),
        ),
    ] {
        for held in [false, true] {
            let (mut model, application) = on_the_screen(&a_plate_a_square_and_a_slab());
            model.done("describe_part", json!({}));
            if held {
                model.done("hold", json!({"step": "sketch 2"}));
            }
            application.by_hand(an_undo);
            application.by_hand(a_circle_in(0));

            let told = told_to_have_changed(&model.done(name, arguments.clone()));

            let what = format!("{name}, held: {held}: {told:?}");
            assert_eq!(told.len(), 2, "{what}");
            let undone = told[0].as_str().expect("a line");
            says(undone, &["undone: step 8: extrude, sketch 3"]);
            says(told[1].as_str().expect("a line"), &["circle, sketch 1"]);
            let again = model.done(name, arguments.clone());
            assert!(told_to_have_changed(&again).is_empty(), "{what}, twice");
            model.done("draw_circle", a_circle(2));
        }
    }

    let (mut model, application) = on_the_screen(&a_block_with_a_section());
    model.done("describe_part", json!({}));
    application.by_hand(|part| part.open_section_by_hand(0));
    let looked = model.done("describe_part", json!({}));
    assert!(looked.notes.is_empty(), "an eye alone: {looked:?}");
}

#[test]
fn taken_back_then_changed_is_told_by_one_refusal() {
    for step in ["sketch 2", "step 8"] {
        let (mut model, application) = on_the_screen(&a_plate_a_square_and_a_slab());
        model.done("hold", json!({ "step": step }));
        application.takes_back();
        application.by_hand(an_undo);
        let steps = application.steps();

        let said = sentence(&mut model, "draw_circle", a_circle(2));

        says(&said, &["the user", "back", "undone: step 8: extrude"]);
        assert_eq!(application.steps(), steps, "refused, and done");
        let drawn = model.done("draw_circle", a_circle(2));
        assert!(drawn.notes.is_empty(), "{step}: {drawn:?}");
    }
}

#[test]
fn the_model_s_own_changes_are_never_refused() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        for (name, arguments) in [
            ("draw_circle", a_circle(2)),
            ("undo", json!({"times": 2})),
            ("redo", json!({})),
            ("go_back_to_step", json!({"step": 5})),
            ("hold", json!({"step": "sketch 2"})),
            ("draw_circle", a_circle(2)),
            ("save_section", json!({"plane": "xy", "distance": 5.0})),
            ("release", json!({})),
            ("set_variable", json!({"name": "width", "value": 7.0})),
        ] {
            let report = placed.done(name, arguments);
            assert!(report.notes.is_empty(), "{name}: {report:?}");
        }
    }
}

#[test]
fn under_a_hold_a_change_further_down_goes_through_with_a_note() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.holds("sketch 2");
        placed.by_hand(a_circle_in(2));
        placed.by_hand(an_extrusion_raised_to(7, 6.0));

        let first = placed.done("draw_circle", a_circle(2));
        let second = placed.done("start_sketch", json!({"plane": "xz"}));

        let place = placed.place();
        assert_eq!(told_further_on(&first), 1, "{place}: {first:?}");
        let lines = lines_from(&mut placed, 9);
        let expected = json!({"note": "changed_further_on", "changed": lines[..2]});
        assert!(notes_of(&first).contains(&expected), "{place}: {first:?}");
        assert_eq!(told_further_on(&second), 0, "{place}, said again");
        assert_eq!(placed.order(), [0, 2, 3, 11, 5, 7], "{place}");
    }
}

#[test]
fn under_a_hold_a_change_before_it_is_refused_once() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.holds("sketch 2");
        placed.by_hand(an_extrusion_raised_to(2, 20.0));

        let said = placed.refused("draw_circle", a_circle(2));

        says(&said, &["step 9: ", "changes step 3"]);
        placed.done("draw_circle", a_circle(2));
    }
}

#[test]
fn an_eye_opened_by_hand_refuses_nothing() {
    let (mut model, application) = on_the_screen(&a_block_with_a_section());
    let before = version_of(&model.done("describe_part", json!({})));
    application.by_hand(|part| part.open_section_by_hand(0));

    let drawn = model.done("draw_circle", a_circle(1));

    assert!(application.part().version() > before + 1);
    assert_eq!(application.part().section_choice(0), Some(true));
    assert_eq!(told_further_on(&drawn), 0, "{drawn:?}");
}
