//! Slice 2 of #1370, its criteria "A model holds a step" and "The lock covers
//! the step and what it depends on, is widened to the whole part on request",
//! "The user can always take it back", as a model reads them. What the part
//! keeps of a hold is in `larissa_part`'s
//! `what_is_held_is_not_changed_by_hand.rs`; where the work of the model then
//! goes, in `work_goes_in_where_a_step_is_held.rs`.
//!
//! ```text
//! hold {step: "sketch 2"}      // or "step 14", "section 1"; or {whole_part: true}
//!     answers {"held": ["sketch 2"], "rests_on": ["sketch 1", "step 3", "variable depth"]}
//! release {}                   // answers {"released": ["sketch 2"]}
//! Report::working_at: Option<String>   // "sketch 2": the names and the measures of the
//!                                      // report are of the part as it stands just after it
//! ```
//!
//! What is held is named as `read_part` names it: a sketch or a section by its
//! number, any other step as `step 14`; what it rests on in the order of the
//! part, the variables last; the whole part is `whole part`. A step that is a
//! stroke, "step 6", names the sketch it is in. `working_at` is in every report
//! while a step is held, the last one when the model put others in after it;
//! nothing with the whole part held, whose work goes on at the end.
//!
//! A hold is no change: no step, nothing written, and what can be redone stays.
//! One taken in the file goes to the screen as the part is opened, by the
//! messages (`what_the_two_sides_say.rs`). One that was on a screen lives with the
//! part on that screen: the part closed, opened again, its application gone or
//! started again, it is over, and goes neither to the file nor to another screen.
//! The model is refused once with the cause and what changed, and may hold again.
//!
//! What the application gives and gets, on its side of the conversation:
//! ```text
//! pub fn carry_out_on_the_screen(part: &PartDocument, beside: &Beside<'_>, command: Command,
//!     pictures: &mut dyn Pictures, called_off: ..) -> Result<Done, Refusal>
//! pub struct Beside<'a> {
//!     pub selected: &'a Selected,
//!     pub by: Holder,                      // which model this one is on `part`
//!     pub told: Option<&'a PartTold>,      // see `a_model_is_told_what_changed.rs`
//!     pub taken_back: Option<&'a Held>,    // by the user, the model not told yet
//! }
//! Done::held: Option<Held>                 // what it holds from now on, for the application to lay
//! Done::told: PartTold                     // the part as the model is told it by this answer
//! impl Held {
//!     pub fn of(part: &PartDocument, by: Holder) -> Option<Held>;
//!     pub fn laid_on(&self, part: &mut PartDocument, by: Holder) -> Result<(), NotHeld>;
//! }
//! ```
//!
//! - named, with what it rests on, one at a time, everywhere —
//!   `what_is_held_is_said_with_what_it_rests_on`
//! - the user finds that step held, and no other —
//!   `one_step_is_held_at_a_time_and_the_rest_is_the_user_s`
//! - the whole part — `the_whole_part_is_held_on_request`
//! - refused by a name that opens no step, the hold there was kept —
//!   `what_is_no_step_is_not_held`
//! - `a_step_another_model_holds_is_not_held`
//! - `a_step_the_user_is_changing_is_not_held`: the application says
//!   `Refusal::UserBusy`
//! - the step going away — `a_hold_ends_with_its_step`
//! - « Reprendre »: the next change is refused once, what only looks notes
//!   `taken_back {held}` — `what_the_user_took_back_is_told_once`
//! - `a_hold_laid_on_a_screen_ends_with_the_part_on_it`: closed or its
//!   application gone, whether the work goes on in the file or on a screen again;
//!   each way with what the user did last is in `a_model_is_told_what_changed.rs`
//! - `a_hold_taken_in_the_file_is_laid_once_on_the_screen`: refused as the next
//!   command may be
//! - laid as soon as the window had it, though the part leaves the screen before
//!   the answer: `a_hold_the_window_had_is_not_laid_again`; and not before:
//!   `a_hold_no_window_had_is_still_to_lay`
//! - `a_hold_is_written_in_no_file`
//! - « Arrêter » — `a_model_stopped_holds_nothing`; the first command after it,
//!   a look included, is refused once with the cause and what changed, and what
//!   the stop itself refuses tells nothing of it —
//!   `a_hold_ended_by_a_stop_is_told_once_whatever_comes_first`
//! - gone to another part while the window heard nothing, the session gives the
//!   release again with each command until it is heard —
//!   `a_release_the_window_did_not_hear_is_given_again`
//! - the same part opened again while the window heard nothing: a command there
//!   is refused with the reason of the window, and done once the release is
//!   heard — `a_command_waits_for_the_release_the_window_did_not_hear`; or once
//!   the part is off the screen —
//!   `a_release_unheard_refuses_nothing_once_the_part_is_closed`

mod a_model_at_work;
mod an_application_running;

use std::path::Path;

use a_model_at_work::matter::{circle, the_top};
use a_model_at_work::{Disk, Model, at, notes_of};
use an_application_running::by_hand::a_circle_in;
use an_application_running::either_place::{
    a_plate_a_square_and_a_slab, a_plate_and_a_square, answer_of, everywhere, order_of, working_at,
};
use an_application_running::{
    ANOTHER_MODEL, AnApplication, Next, THE_MODEL, in_a_file, on_the_screen, says, sentence,
};
use chrono::DateTime;
use larissa_mcp::{Busy, Refusal};
use larissa_part::{Files, Hold, PartDocument};
use serde_json::{Value, json};

/// Sketch 1 raised by step 4 to `depth`, made by step 3; sketch 2 on its top,
/// step 5, a circle in it, step 6, cut by step 7; and section 1, on the xy plane.
fn a_pocket_in_a_plate() -> Model {
    let mut model = a_model_at_work::matter::a_rectangle();
    model.done("set_variable", json!({"name": "depth", "value": 10.0}));
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": "depth", "mode": "add"}),
    );
    let top = the_top(&mut model);
    model.done("start_sketch", json!({"face": top}));
    circle(&mut model, 2, (20.0, 15.0), 5.0);
    model.done(
        "extrude",
        json!({"sketch": 2, "distance": -4.0, "mode": "cut"}),
    );
    model.done("save_section", json!({"plane": "xy", "distance": 5.0}));
    model
}

fn a_circle(sketch: u32) -> Value {
    json!({"sketch": sketch, "center": at(100.0, 100.0), "radius": 5.0})
}

/// The number the part gave the operation of that step.
fn number_of(part: &PartDocument, step: usize) -> u32 {
    part.history.number_at(step - 1).expect("a step")
}

#[test]
fn what_is_held_is_said_with_what_it_rests_on() {
    for mut placed in everywhere(a_pocket_in_a_plate) {
        let as_it_was = placed.left();
        for (asked, held, rests_on) in [
            ("sketch 1", "sketch 1", json!([])),
            ("step 4", "step 4", json!(["sketch 1", "variable depth"])),
            (
                "sketch 2",
                "sketch 2",
                json!(["sketch 1", "step 4", "variable depth"]),
            ),
            (
                "step 6",
                "sketch 2",
                json!(["sketch 1", "step 4", "variable depth"]),
            ),
            (
                "step 7",
                "step 7",
                json!(["sketch 1", "step 4", "sketch 2", "variable depth"]),
            ),
            ("section 1", "section 1", json!([])),
        ] {
            let report = placed.holds(asked);

            let expected = json!({"held": [held], "rests_on": rests_on});
            assert_eq!(*answer_of(&report), expected, "{}", placed.place());
            assert_eq!(working_at(&report), held);
            let read = placed.done("describe_part", json!({}));
            assert_eq!(working_at(&read), held, "{}", placed.place());
        }

        let released = placed.done("release", json!({}));

        assert_eq!(*answer_of(&released), json!({"released": ["section 1"]}));
        assert_eq!(working_at(&released), Value::Null);
        let read = placed.done("describe_part", json!({}));
        assert_eq!(working_at(&read), Value::Null, "{}", placed.place());
        assert_eq!(placed.left(), as_it_was, "{}", placed.place());
        let said = placed.refused("release", json!({}));
        says(&said, &["nothing", "held"]);
    }
}

#[test]
fn one_step_is_held_at_a_time_and_the_rest_is_the_user_s() {
    let (mut model, application) = on_the_screen(&a_plate_a_square_and_a_slab());
    let holders = |application: &AnApplication| {
        let part = application.part();
        [1, 3, 4, 6, 8].map(|step| part.who_holds(number_of(&part, step)).map(|held| held.by))
    };
    let held = Some(THE_MODEL);

    model.done("hold", json!({"step": "step 3"}));
    assert_eq!(
        holders(&application),
        [held, held, None, None, None],
        "sketch 1, step 3, sketch 2, sketch 3 and step 8"
    );
    model.done("hold", json!({"step": "sketch 2"}));
    assert_eq!(holders(&application), [None, None, held, None, None]);
    model.done("release", json!({}));
    assert_eq!(holders(&application), [None; 5]);
}

#[test]
fn the_whole_part_is_held_on_request() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        let report = placed.done("hold", json!({"whole_part": true}));

        let expected = json!({"held": ["whole part"], "rests_on": []});
        assert_eq!(*answer_of(&report), expected);
        assert_eq!(working_at(&report), Value::Null);
        if let Some(application) = &placed.application {
            let part = application.part();
            for step in [1, 3, 4, 6, 8] {
                let held = part.who_holds(number_of(&part, step));
                assert!(held.is_some(), "step {step} is the user's");
            }
        }
        placed.done("start_sketch", json!({"plane": "xz"}));
        assert_eq!(placed.order(), [0, 2, 3, 5, 7, 8], "{}", placed.place());
        let released = placed.done("release", json!({}));
        assert_eq!(*answer_of(&released), json!({"released": ["whole part"]}));
    }
}

#[test]
fn what_is_no_step_is_not_held() {
    let made = || {
        let mut model = a_plate_a_square_and_a_slab();
        model.done("set_variable", json!({"name": "width", "value": 5.0}));
        model.done("start_sketch", json!({"plane": "xz"}));
        model.done("undo", json!({}));
        model
    };
    // Of a model each, one refused three times in a row being blocked.
    for (asked, words) in [
        (json!({"step": "sketch 9"}), &["no sketch 9"][..]),
        (json!({"step": "step 40"}), &["no step 40"][..]),
        (json!({"step": "section 1"}), &["no section 1"][..]),
        (json!({"step": "step 9"}), &["step 9"][..]),
        (json!({"step": "step 10"}), &["step 10", "undone"][..]),
        (json!({"step": "line 1"}), &["line 1", "sketch", "step"][..]),
        (
            json!({"step": "the plate"}),
            &["the plate", "sketch", "step"][..],
        ),
        (json!({}), &["step", "whole_part"][..]),
        (
            json!({"step": "sketch 2", "whole_part": true}),
            &["step", "whole_part"][..],
        ),
    ] {
        for mut placed in everywhere(made) {
            placed.holds("sketch 2");
            let said = placed.refused("hold", asked.clone());
            says(&said, words);
            let read = placed.done("describe_part", json!({}));
            assert_eq!(working_at(&read), "sketch 2", "{}", placed.place());
        }
    }
}

#[test]
fn a_step_another_model_holds_is_not_held() {
    let (mut model, application) = on_the_screen(&a_plate_a_square_and_a_slab());
    application.by_hand(|part| {
        let square = number_of(part, 4);
        let held = part.hold(ANOTHER_MODEL, Hold::Step(square));
        held.expect("nobody holds it");
    });

    for asked in [json!({"step": "sketch 2"}), json!({"whole_part": true})] {
        let said = sentence(&mut model, "hold", asked);
        says(&said, &["another model"]);
    }

    let report = model.done("hold", json!({"step": "step 3"}));
    assert_eq!(working_at(&report), "step 3");
    let part = application.part();
    let square = part.who_holds(number_of(&part, 4)).expect("still held");
    assert_eq!(square.by, ANOTHER_MODEL);
}

#[test]
fn a_step_the_user_is_changing_is_not_held() {
    let (mut model, application) = on_the_screen(&a_plate_a_square_and_a_slab());
    let busy = Refusal::UserBusy(Busy::ReopeningAStep);
    let expected = busy.to_string();
    application.window().next = Some(Next::Refused(busy));

    let said = sentence(&mut model, "hold", json!({"step": "sketch 2"}));

    assert_eq!(said, expected);
    let read = model.done("describe_part", json!({}));
    assert_eq!(working_at(&read), Value::Null);
    model.done("hold", json!({"step": "sketch 2"}));
}

#[test]
fn a_hold_ends_with_its_step() {
    for mut placed in everywhere(a_plate_and_a_square) {
        placed.holds("sketch 2");

        // An undo stays in the task of the hold, where nothing was done yet.
        let gone_back = placed.done("go_back_to_step", json!({"step": 3}));

        assert_eq!(working_at(&gone_back), Value::Null, "{}", placed.place());
        placed.done("start_sketch", json!({"plane": "xz"}));
        assert_eq!(placed.order(), [0, 2, 3], "{}", placed.place());
        let said = placed.refused("release", json!({}));
        says(&said, &["nothing", "held"]);
    }
}

#[test]
fn what_the_user_took_back_is_told_once() {
    let (mut model, application) = on_the_screen(&a_plate_a_square_and_a_slab());
    model.done("hold", json!({"step": "sketch 2"}));
    application.takes_back();

    let said = sentence(&mut model, "start_sketch", json!({"plane": "xz"}));

    says(&said, &["the user", "sketch 2", "back"]);
    assert_eq!(application.steps().len(), 8);
    let report = model.done("start_sketch", json!({"plane": "xz"}));
    assert_eq!(working_at(&report), Value::Null);
    assert_eq!(order_of(&application.part()), [0, 2, 3, 5, 7, 8]);

    model.done("hold", json!({"step": "sketch 2"}));
    application.takes_back();
    let looked = model.done("describe_part", json!({}));
    let expected = json!({"note": "taken_back", "held": "sketch 2"});
    assert_eq!(notes_of(&looked), [expected]);
    assert_eq!(working_at(&looked), Value::Null);
    let again = model.done("describe_part", json!({}));
    assert!(again.notes.is_empty(), "{again:?}");
    model.done("draw_circle", a_circle(2));
}

#[test]
fn a_hold_laid_on_a_screen_ends_with_the_part_on_it() {
    for leaves in [AnApplication::closes_the_part, AnApplication::quits] {
        for comes_back in [false, true] {
            let made = a_plate_a_square_and_a_slab();
            let (mut model, application) = on_the_screen(&made);
            model.done("hold", json!({"step": "sketch 2"}));

            leaves(&application, &made.disk);
            if comes_back {
                application.starts_again_on(made.path(), &made.disk);
            }
            let said = sentence(&mut model, "start_sketch", json!({"plane": "xz"}));

            says(&said, &["closed", "you hold nothing any more"]);
            assert!(!said.contains("took"), "{said}");
            let part = || match comes_back {
                true => application.part(),
                false => made.in_the_file(),
            };
            assert_eq!(part().history.in_effect().count(), 8, "refused, and done");
            assert!(part().holders().is_empty(), "laid again");
            let after = model.done("start_sketch", json!({"plane": "xz"}));
            assert_eq!(working_at(&after), Value::Null);
            assert_eq!(order_of(&part()), [0, 2, 3, 5, 7, 8]);

            let again = model.done("hold", json!({"step": "sketch 2"}));
            assert_eq!(working_at(&again), "sketch 2", "it may hold again");
            let drawn = model.done("draw_circle", a_circle(2));
            assert_eq!(working_at(&drawn), "sketch 2");
        }
    }
}

#[test]
fn a_hold_the_window_had_is_not_laid_again() {
    let made = a_plate_a_square_and_a_slab();
    let (mut model, application) = in_a_file(&made);
    model.done("hold", json!({"step": "sketch 2"}));
    application.opens(made.path(), &made.disk);
    application.window().next = Some(Next::LeftOnceTaken);

    let said = sentence(&mut model, "describe_part", json!({}));

    says(&said, &["closed", "you hold nothing any more"]);
    application.opens(made.path(), &made.disk);
    let drawn = model.done("draw_circle", a_circle(2));
    assert_eq!(working_at(&drawn), Value::Null);
    assert!(application.part().holders().is_empty(), "laid again");
}

#[test]
fn a_hold_no_window_had_is_still_to_lay() {
    let made = a_plate_a_square_and_a_slab();
    let (mut model, application) = in_a_file(&made);
    model.done("hold", json!({"step": "sketch 2"}));
    application.opens(made.path(), &made.disk);
    application.window().next = Some(Next::NoLongerOpen);

    let drawn = model.done("draw_circle", a_circle(2));

    assert_eq!(working_at(&drawn), "sketch 2", "in the file");
    application.opens(made.path(), &made.disk);
    let drawn = model.done("draw_circle", a_circle(2));
    assert_eq!(working_at(&drawn), "sketch 2", "on the screen");
    assert_eq!(application.part().holders(), [THE_MODEL]);
}

#[test]
fn a_hold_taken_in_the_file_is_laid_once_on_the_screen() {
    let made = a_plate_a_square_and_a_slab();
    let (mut model, application) = in_a_file(&made);
    model.done("hold", json!({"step": "sketch 2"}));
    application.opens(made.path(), &made.disk);
    let busy = Refusal::UserBusy(Busy::Dragging);
    application.window().next = Some(Next::Refused(busy));
    sentence(&mut model, "draw_circle", a_circle(2));
    let part = application.part();
    assert!(part.who_holds(number_of(&part, 4)).is_some(), "not laid");

    application.quits(&made.disk);
    application.starts_again_on(made.path(), &made.disk);
    let said = sentence(&mut model, "draw_circle", a_circle(2));
    says(&said, &["you hold nothing any more"]);

    application.closes_the_part(&made.disk);
    model.done("hold", json!({"step": "sketch 2"}));
    application.opens(made.path(), &made.disk);
    let drawn = model.done("draw_circle", a_circle(2));
    assert_eq!(working_at(&drawn), "sketch 2", "taken anew in the file");
    let drawn = model.done("draw_circle", a_circle(2));
    assert_eq!(working_at(&drawn), "sketch 2", "lost on the same screen");
}

/// What the file of that part holds, saved at an hour that is always the same.
fn file_of(part: &PartDocument) -> Vec<u8> {
    let (disk, path) = (Disk::empty(), Path::new("/parts/Saved.lpart"));
    let saved = part.save(&disk, path, DateTime::UNIX_EPOCH);
    saved.expect("the part is saved");
    disk.read(path).expect("the file")
}

#[test]
fn a_hold_is_written_in_no_file() {
    for held in [json!({"step": "sketch 2"}), json!({"whole_part": true})] {
        for mut placed in everywhere(a_plate_a_square_and_a_slab) {
            let as_it_was = placed.left();
            placed.done("hold", held.clone());
            assert_eq!(placed.left(), as_it_was, "written by the hold itself");

            placed.done("draw_circle", a_circle(2));

            if let Some(application) = &placed.application {
                let part = application.part();
                assert_eq!(part.holders(), [THE_MODEL]);
                let mut free = part.clone();
                free.release(THE_MODEL);
                assert!(file_of(&part) == file_of(&free), "{held} is in the file");
                application.closes_the_part(&placed.model.disk);
            }
            let read = placed.model.in_the_file();
            assert_eq!(read.history.in_effect().count(), 9, "{}", placed.place());
            assert!(read.holders().is_empty(), "{held} is read back");
        }
    }
}

#[test]
fn a_model_stopped_holds_nothing() {
    let made = a_plate_a_square_and_a_slab();
    for (mut model, application) in [on_the_screen(&made), in_a_file(&made)] {
        let held = model.done("hold", json!({"step": "sketch 2"}));
        assert_eq!(working_at(&held), "sketch 2");

        application.stops_the_model();
        let told = sentence(&mut model, "describe_part", json!({}));
        let looked = model.done("describe_part", json!({}));

        says(&told, &["the user", "you hold nothing any more"]);
        assert_eq!(working_at(&looked), Value::Null);
        let said = sentence(&mut model, "hold", json!({"step": "sketch 2"}));
        says(&said, &["the user stopped you"]);
        application.window().is_stopped = false;
        let looked = model.done("describe_part", json!({}));
        assert_eq!(working_at(&looked), Value::Null, "held again on its own");
    }
}

/// What the model reads besides what it asked: the sentence of a refusal, or the
/// notes.
fn heard(model: &mut Model, name: &str) -> Result<Vec<String>, String> {
    let arguments = match name {
        "start_sketch" => json!({"plane": "xz"}),
        _ => json!({}),
    };
    match model.ask(name, arguments) {
        Err(refusal) => Err(refusal.to_string()),
        Ok(report) => Ok(notes_of(&report).iter().map(Value::to_string).collect()),
    }
}

#[test]
fn a_hold_ended_by_a_stop_is_told_once_whatever_comes_first() {
    const OVER: &str = "you hold nothing any more";
    let (look, change) = ("describe_part", "start_sketch");
    let mut wrong = Vec::new();
    for is_on_the_screen in [true, false] {
        for while_stopped in [
            &[look][..],
            &[look, look],
            &[change, look],
            &[change],
            &[change, change],
        ] {
            let made = a_plate_a_square_and_a_slab();
            let (mut model, application) = match is_on_the_screen {
                true => on_the_screen(&made),
                false => in_a_file(&made),
            };
            model.done("hold", json!({"step": "sketch 2"}));
            match is_on_the_screen {
                true => application.by_hand(a_circle_in(2)),
                false => {
                    let mut part = made.in_the_file();
                    a_circle_in(2)(&mut part);
                    let saved = part.save(&made.disk, made.path(), DateTime::UNIX_EPOCH);
                    saved.expect("the part is saved");
                }
            }

            application.stops_the_model();
            let mut answers: Vec<_> = while_stopped
                .iter()
                .map(|name| heard(&mut model, name))
                .collect();
            application.window().is_stopped = false;
            answers.extend([change, change, look].map(|name| heard(&mut model, name)));

            // What the stop refuses counts only if it says that the hold is over.
            answers.retain(|answer| {
                let stopped = |said: &String| said.contains("the user stopped you");
                !answer
                    .as_ref()
                    .is_err_and(|said| stopped(said) && !said.contains(OVER))
            });
            let (first, others) = answers.split_first().expect("an answer");
            let words = ["the user", OVER, "step 9: circle, sketch 3"];
            let is_told = first
                .as_ref()
                .is_err_and(|said| words.iter().all(|word| said.contains(word)));
            let is_told_once = others.iter().all(|answer| *answer == Ok(Vec::new()));
            if !is_told || !is_told_once {
                let place = if is_on_the_screen { "screen" } else { "file" };
                wrong.push(format!("{place}, {while_stopped:?}: {answers:?}"));
            }
            let looked = model.done(look, json!({}));
            assert_eq!(working_at(&looked), Value::Null, "{while_stopped:?}");
        }
    }
    assert!(wrong.is_empty(), "\n  {}", wrong.join("\n  "));
}

#[test]
fn a_release_the_window_did_not_hear_is_given_again() {
    let in_a_dialog = || Some(Next::Refused(Refusal::UserBusy(Busy::InADialog)));
    let made = a_plate_a_square_and_a_slab();
    let the_part = json!({"path": made.path()});
    let mut kept = Vec::new();
    for (name, arguments) in [
        ("describe_part", json!({})),
        ("start_sketch", json!({"plane": "xz"})),
        ("list_parts", json!({})),
        ("create_part", json!({"name": "Third"})),
        ("open_part", the_part.clone()),
    ] {
        for times_unheard in [1, 2] {
            let made = a_plate_a_square_and_a_slab();
            let (mut model, application) = on_the_screen(&made);
            model.done("hold", json!({"step": "sketch 2"}));
            application.window().next = in_a_dialog();
            model.done("create_part", json!({"name": "Beside"}));
            for _ in 1..times_unheard {
                application.window().next = in_a_dialog();
                model.done("describe_part", json!({}));
            }
            application.window().next = None;
            let holders = application.part().holders();
            assert_eq!(holders, [THE_MODEL], "the fixture leaves it held");

            model.done(name, arguments.clone());

            if !application.part().holders().is_empty() {
                kept.push(format!("{name}, unheard {times_unheard} times"));
                continue;
            }
            model.done("open_part", the_part.clone());
            model.done("hold", json!({"step": "sketch 2"}));
            let drawn = model.done("draw_circle", a_circle(2));
            assert_eq!(working_at(&drawn), "sketch 2", "{name}: held anew");
        }
    }
    assert!(kept.is_empty(), "still held after {kept:?}");

    let (mut model, application) = on_the_screen(&made);
    model.done("hold", json!({"step": "sketch 2"}));
    application.window().next = in_a_dialog();
    model.done("create_part", json!({"name": "Beside"}));
    application.closes_the_part(&made.disk);
    model.done("start_sketch", json!({"plane": "xz"}));
    application.opens(made.path(), &made.disk);
    model.done("start_sketch", json!({"plane": "xz"}));
    assert!(application.part().holders().is_empty());
}

/// Sketch 2 held on the screen, then the part opened again, by another part or
/// not, with a dialog open: it is still held there, and the session let it go.
fn a_release_unheard(goes_elsewhere: bool) -> (Model, Model, AnApplication) {
    let in_a_dialog = || Some(Next::Refused(Refusal::UserBusy(Busy::InADialog)));
    let made = a_plate_a_square_and_a_slab();
    let (mut model, application) = on_the_screen(&made);
    model.done("hold", json!({"step": "sketch 2"}));
    if goes_elsewhere {
        application.window().next = in_a_dialog();
        model.done("create_part", json!({"name": "Beside"}));
    }
    application.window().next = in_a_dialog();
    model.done("open_part", json!({"path": made.path()}));
    let holders = application.part().holders();
    assert_eq!(holders, [THE_MODEL], "the fixture leaves it held");
    (made, model, application)
}

#[test]
fn a_command_waits_for_the_release_the_window_did_not_hear() {
    for goes_elsewhere in [false, true] {
        for (name, arguments) in [
            ("describe_part", json!({})),
            ("start_sketch", json!({"plane": "xz"})),
            ("hold", json!({"step": "step 3"})),
        ] {
            let (_, mut model, application) = a_release_unheard(goes_elsewhere);
            for busy in [Busy::InADialog, Busy::Dragging] {
                let expected = Refusal::UserBusy(busy).to_string();
                application.window().next = Some(Next::Refused(Refusal::UserBusy(busy)));
                application.window().given.clear();

                let said = sentence(&mut model, name, arguments.clone());

                assert_eq!(said, expected, "{name}");
                assert_eq!(application.given(), ["release"], "{name}");
                assert_eq!(application.steps().len(), 8, "{name}: done");
                assert_eq!(application.part().holders(), [THE_MODEL], "{name}");
            }
            application.window().given.clear();

            let report = model.done(name, arguments);

            assert!(report.notes.is_empty(), "{name}: {report:?}");
            assert_eq!(application.given(), ["release", name]);
            let (held, steps) = match name {
                "hold" => (json!("step 3"), 8),
                "start_sketch" => (Value::Null, 9),
                _ => (Value::Null, 8),
            };
            assert_eq!(working_at(&report), held, "{name}");
            assert_eq!(application.steps().len(), steps, "{name}");
            let is_held = !application.part().holders().is_empty();
            assert_eq!(is_held, !held.is_null(), "{name}");
            application.window().given.clear();
            model.done("describe_part", json!({}));
            assert_eq!(application.given(), ["describe_part"], "given twice");
        }
    }
}

#[test]
fn a_release_unheard_refuses_nothing_once_the_part_is_closed() {
    for goes_elsewhere in [false, true] {
        for comes_back in [false, true] {
            let (made, mut model, application) = a_release_unheard(goes_elsewhere);
            application.closes_the_part(&made.disk);
            if comes_back {
                application.opens(made.path(), &made.disk);
            }

            let report = model.done("start_sketch", json!({"plane": "xz"}));

            assert!(report.notes.is_empty(), "{report:?}");
            assert_eq!(working_at(&report), Value::Null);
            let part = match comes_back {
                true => application.part(),
                false => made.in_the_file(),
            };
            assert_eq!(part.history.in_effect().count(), 9, "back: {comes_back}");
            assert!(part.holders().is_empty(), "back: {comes_back}");
        }
    }
}
