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
//! The session keeps what the model was last told of the part, and says it with
//! every command: `PartTold`, in `what_the_two_sides_say.rs`. Whoever carries the
//! command out holds it against the part as it is, so that nothing depends on
//! where the part went meanwhile, nor on which application shows it. The model
//! was told of the part once its session heard a command answered, whatever it
//! looked at, or refused once with what changed: that is not said again. An
//! answer that never came told nothing. In a file the sentence says "changed
//! outside" too. The same over the real file and the real socket is in
//! `crates/app/tests/a_model_waits_for_the_hand.rs`.
//!
//! - what the user does, a point dragged elsewhere included, by where the part
//!   goes then and by whether a step was held, taken back or not: one refusal
//!   says all of it, or one note, and nothing after —
//!   `whatever_the_user_does_is_told_once_wherever_the_part_goes`,
//!   `what_only_looks_tells_it_too_wherever_the_part_goes`
//! - what was told is kept by part for as long as the session lasts: `open_part`
//!   on one it knew, the same again, by another path, or once back from another
//!   part, notes `changed_since`, in a file too, which counts as told —
//!   `a_part_opened_again_says_what_changed_since_it_was_told`; of one nobody
//!   else changed it says nothing —
//!   `a_part_only_the_model_changed_says_nothing_as_it_is_opened_again`
//! - `open_part` on the same part, by any path, once the hold on it ended: it
//!   opens, and its note `hold_ended` says the cause and what changed, once —
//!   `a_part_opened_again_says_why_its_hold_ended`; by « Arrêter », while it
//!   lasts or after — `a_part_opened_again_says_that_a_stop_ended_its_hold`
//! - the step taken back by the user while the release the session gave is
//!   unheard: what changed is told once, and neither side holds anything —
//!   `a_step_taken_back_while_its_release_is_unheard_is_held_by_nobody`
//! - `what_no_answer_told_is_told_by_the_next`: lost, given up or called off
//! - what the user did since the model undid something is told before it redoes
//!   it, and leaves it to be redone —
//!   `a_redo_waits_for_what_the_user_did_to_be_told`, which was
//!   `what_can_be_redone_is_of_what_the_model_knows` before #1436, when what the
//!   user did took the place of it
//! - `a_file_written_again_as_it_was_refuses_nothing`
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
//! - `the_model_s_own_changes_are_never_refused`, on a part all of its own: it
//!   goes back over nothing of the user's (#1436)
//! - with a step held, a change further down is a note and no refusal —
//!   `under_a_hold_a_change_further_down_goes_through_with_a_note`; one before
//!   what is held, which may move what the names are of, is refused —
//!   `under_a_hold_a_change_before_it_is_refused_once`
//! - an eye of a section opened by hand raises the version, and is no change of
//!   what the model works on — `an_eye_opened_by_hand_refuses_nothing`

mod a_model_at_work;
mod an_application_running;

use std::path::Path;

use a_model_at_work::sections::a_block_with_a_section;
use a_model_at_work::{Disk, Model, at, notes_of};
use an_application_running::by_hand::{
    a_circle_at, a_circle_in, a_move_of_a_corner, a_variable, an_extrusion_raised_to, an_undo,
};
use an_application_running::either_place::{
    Placed, a_plate_a_square_and_a_slab, a_plate_and_a_square, answer_of, everywhere, working_at,
};
use an_application_running::{AnApplication, Next, in_a_file, on_the_screen, says, sentence};
use larissa_mcp::{Busy, Refusal, Report};
use larissa_part::PartDocument;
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
    for mut placed in everywhere(a_plate_and_a_square) {
        for (name, arguments) in [
            ("draw_circle", a_circle(2)),
            ("undo", json!({"times": 2})),
            ("redo", json!({})),
            ("go_back_to_step", json!({"step": 4})),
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

/// The eight steps, and a corner of sketch 3 dragged by the user since, step 9.
fn a_corner_dragged() -> Model {
    let made = a_plate_a_square_and_a_slab();
    let mut part = made.in_the_file();
    a_move_of_a_corner(-50.0)(&mut part);
    let saved = part.save(&made.disk, made.path(), chrono::Utc::now());
    saved.expect("the part is saved");
    made
}

/// What the user does in sketch 3, and the lines that tell it.
type ByHand = (&'static str, fn(&mut PartDocument), &'static [&'static str]);

const BY_HAND: [ByHand; 4] = [
    ("nothing", |_| {}, &[]),
    (
        "a circle",
        |part| a_circle_in(2)(part),
        &["step 10: circle, sketch 3"],
    ),
    ("an undo", an_undo, &["undone: step 9: move, sketch 3"]),
    (
        "a corner dragged elsewhere",
        |part| {
            an_undo(part);
            a_move_of_a_corner(-70.0)(part);
        },
        &["undone: step 9: move, sketch 3", "step 9: move, sketch 3"],
    ),
];

/// Where the part goes once the user did that, before the next command.
struct Way {
    called: &'static str,
    /// Whether the model knew the part in its file, before the user opened it.
    from_its_file: bool,
    leaves: Option<fn(&AnApplication, &Disk)>,
    comes_back: bool,
}

const WAYS: [Way; 6] = [
    Way {
        called: "still on the screen",
        from_its_file: false,
        leaves: None,
        comes_back: false,
    },
    Way {
        called: "opened from its file",
        from_its_file: true,
        leaves: None,
        comes_back: false,
    },
    Way {
        called: "closed",
        from_its_file: false,
        leaves: Some(AnApplication::closes_the_part),
        comes_back: false,
    },
    Way {
        called: "closed and opened again",
        from_its_file: false,
        leaves: Some(AnApplication::closes_the_part),
        comes_back: true,
    },
    Way {
        called: "left by an application that quit",
        from_its_file: false,
        leaves: Some(AnApplication::quits),
        comes_back: false,
    },
    Way {
        called: "on an application started since",
        from_its_file: false,
        leaves: Some(AnApplication::quits),
        comes_back: true,
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    Nothing,
    Sketch2,
    TakenBack,
}

const HOLDS: [Hold; 3] = [Hold::Nothing, Hold::Sketch2, Hold::TakenBack];

/// One order of what happens, and the model that comes back to it.
struct Order {
    called: String,
    made: Model,
    model: Model,
    application: AnApplication,
    lines: &'static [&'static str],
    is_on_the_screen: bool,
    /// Whether the model still holds the step, or held it and holds it no more.
    keeps: bool,
    lost: bool,
    /// Words of why it was lost, when one thing alone ended it.
    cause: &'static str,
}

fn every_order(holds: &[Hold]) -> Vec<Order> {
    let mut orders = Vec::new();
    for way in &WAYS {
        for hold in holds {
            for by_hand in &BY_HAND {
                orders.push(an_order(way, *hold, by_hand));
            }
        }
    }
    orders
}

fn an_order(way: &Way, hold: Hold, (what, does, lines): &ByHand) -> Order {
    let made = a_corner_dragged();
    let (mut model, application) = match way.from_its_file {
        true => in_a_file(&made),
        false => on_the_screen(&made),
    };
    model.done("describe_part", json!({}));
    if hold != Hold::Nothing {
        model.done("hold", json!({"step": "sketch 2"}));
    }
    if way.from_its_file {
        application.opens(made.path(), &made.disk);
        if hold == Hold::TakenBack {
            model.done("describe_part", json!({}));
        }
    }
    application.by_hand(does);
    if hold == Hold::TakenBack {
        application.takes_back();
    }
    if let Some(leaves) = way.leaves {
        leaves(&application, &made.disk);
    }
    if way.comes_back {
        application.starts_again_on(made.path(), &made.disk);
    }
    let keeps = hold == Hold::Sketch2 && way.leaves.is_none();
    Order {
        called: format!("{what}, the part {}, {hold:?} held", way.called),
        made,
        model,
        application,
        lines,
        is_on_the_screen: way.leaves.is_none() || way.comes_back,
        keeps,
        lost: hold != Hold::Nothing && !keeps,
        cause: match (hold, way.leaves) {
            (Hold::TakenBack, None) => "the user took sketch 2 back",
            (Hold::Sketch2, Some(_)) => "the part was closed",
            _ => "",
        },
    }
}

/// What the model reads of an answer besides what was asked: the sentence of a
/// refusal, or the notes, each by its JSON.
fn read_of(answered: &Result<Report, Refusal>) -> (bool, Vec<String>) {
    match answered {
        Err(refusal) => (true, vec![refusal.to_string()]),
        Ok(report) => {
            let notes = notes_of(report);
            (false, notes.iter().map(Value::to_string).collect())
        }
    }
}

impl Order {
    fn steps(&self) -> usize {
        let part = match self.is_on_the_screen {
            true => self.application.part(),
            false => self.made.in_the_file(),
        };
        part.history.in_effect().count()
    }

    fn sketches(&mut self) -> Result<Report, Refusal> {
        self.model.ask("start_sketch", json!({"plane": "xz"}))
    }

    /// What is wrong in what a first change is answered.
    fn is_wrong_as_it_changes(&mut self) -> Option<String> {
        let steps = self.steps();
        let answered = self.sketches();

        let (is_refused, read) = read_of(&answered);
        let is_told = !self.lines.is_empty();
        let whole = read.join(" ");
        if is_refused != (!self.keeps && (self.lost || is_told)) {
            return Some(format!("refused: {is_refused}, {whole}"));
        }
        if is_refused && self.steps() != steps {
            return Some("refused, and done".to_string());
        }
        if read.len() != usize::from(is_refused || is_told) {
            return Some(format!("{} things told: {whole}", read.len()));
        }
        if let Some(missing) = self.lines.iter().find(|line| !whole.contains(**line)) {
            return Some(format!("{missing:?} is not told: {whole}"));
        }
        if !is_told && whole.contains("version") {
            return Some(format!("told of a change nobody made: {whole}"));
        }
        if whole.contains("you hold nothing any more") != self.lost {
            return Some(format!("what is held is told wrong: {whole}"));
        }
        self.is_wrong_after()
    }

    /// The same of a first look, which is refused only when a hold is lost.
    fn is_wrong_as_it_looks(&mut self) -> Option<String> {
        let answered = self.model.ask("describe_part", json!({}));

        let (is_refused, read) = read_of(&answered);
        let is_told = !self.lines.is_empty();
        let whole = read.join(" ");
        if is_refused && !self.lost {
            return Some(format!("a look is refused: {whole}"));
        }
        let says_it_is_lost = ["you hold nothing any more", "taken_back"];
        if says_it_is_lost.iter().any(|said| whole.contains(said)) != self.lost {
            return Some(format!("what is held is told wrong: {whole}"));
        }
        let expected: &[&str] = match self.is_on_the_screen || is_refused {
            true => self.lines,
            false if is_told => &["read_again"],
            false => &[],
        };
        if let Some(missing) = expected.iter().find(|line| !whole.contains(**line)) {
            return Some(format!("{missing:?} is not told: {whole}"));
        }
        if !is_told && !self.lost && !read.is_empty() {
            return Some(format!("told of a change nobody made: {whole}"));
        }
        self.is_wrong_after()
    }

    /// The same of the part opened again, which lets go of what is held: a note
    /// of `open_part` tells it, wherever the part is.
    fn is_wrong_as_it_is_opened_again(&mut self, opens: Opens) -> Option<String> {
        self.keeps = false;
        let (path, disk) = (self.made.path(), &self.made.disk);
        let answered = opens(&mut self.model, path, disk);

        let (is_refused, read) = read_of(&answered);
        let whole = read.join(" ");
        if is_refused {
            return Some(format!("refused: {whole}"));
        }
        if read.len() != usize::from(self.lost || !self.lines.is_empty()) {
            return Some(format!("{} things told: {whole}", read.len()));
        }
        for said in [r#""note":"hold_ended""#, "you hold nothing any more"] {
            if whole.contains(said) != self.lost {
                return Some(format!("what is held is told wrong: {whole}"));
            }
        }
        if !whole.contains(self.cause) {
            return Some(format!("{:?} is not told: {whole}", self.cause));
        }
        if let Some(missing) = self.lines.iter().find(|line| !whole.contains(**line)) {
            return Some(format!("{missing:?} is not told: {whole}"));
        }
        self.is_wrong_after()
    }

    /// All was told: the next change is done, and says nothing more.
    fn is_wrong_after(&mut self) -> Option<String> {
        let (is_refused, read) = read_of(&self.model.ask("describe_part", json!({})));
        if is_refused || !read.is_empty() {
            return Some(format!("told twice, to a look: {}", read.join(" ")));
        }
        let answered = self.sketches();
        let (_, read) = read_of(&answered);
        let Ok(report) = answered else {
            return Some(format!("refused twice: {}", read.join(" ")));
        };
        if !read.is_empty() {
            return Some(format!("told twice: {}", read.join(" ")));
        }
        let held = !working_at(&report).is_null();
        (held != self.keeps).then(|| format!("held: {held}"))
    }
}

/// How the model comes back to the part.
type Opens = fn(&mut Model, &Path, &Disk) -> Result<Report, Refusal>;

const OPENED_AGAIN: [(&str, Opens); 3] = [
    ("the same again", |model, path, _| {
        model.ask("open_part", json!({ "path": path }))
    }),
    ("another and back", |model, path, _| {
        model.done("create_part", json!({"name": "Beside"}));
        model.done("start_sketch", json!({"plane": "xy"}));
        model.ask("open_part", json!({ "path": path }))
    }),
    ("by another path", |model, path, disk| {
        disk.link("/links/Again.lpart", path);
        model.ask("open_part", json!({"path": "/links/Again.lpart"}))
    }),
];

fn nothing_is_wrong(mut orders: Vec<Order>, is_wrong: impl Fn(&mut Order) -> Option<String>) {
    let wrong: Vec<String> = orders
        .iter_mut()
        .filter_map(|order| Some(format!("{}: {}", order.called.clone(), is_wrong(order)?)))
        .collect();
    assert!(
        wrong.is_empty(),
        "{} orders of {}:\n  {}",
        wrong.len(),
        orders.len(),
        wrong.join("\n  ")
    );
}

#[test]
fn whatever_the_user_does_is_told_once_wherever_the_part_goes() {
    nothing_is_wrong(every_order(&HOLDS), Order::is_wrong_as_it_changes);
}

#[test]
fn what_only_looks_tells_it_too_wherever_the_part_goes() {
    nothing_is_wrong(every_order(&HOLDS), Order::is_wrong_as_it_looks);
}

#[test]
fn a_part_opened_again_says_what_changed_since_it_was_told() {
    let mut wrong = Vec::new();
    for (way, opens) in OPENED_AGAIN {
        for mut order in every_order(&[Hold::Nothing]) {
            if let Some(why) = order.is_wrong_as_it_is_opened_again(opens) {
                wrong.push(format!("{way}, {}: {why}", order.called));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} orders:\n  {}",
        wrong.len(),
        wrong.join("\n  ")
    );
}

#[test]
fn a_part_opened_again_says_why_its_hold_ended() {
    let [the_same, _, by_another_path] = OPENED_AGAIN;
    let mut wrong = Vec::new();
    for (way, opens) in [the_same, by_another_path] {
        for mut order in every_order(&[Hold::Sketch2, Hold::TakenBack]) {
            if let Some(why) = order.is_wrong_as_it_is_opened_again(opens) {
                wrong.push(format!("{way}, {}: {why}", order.called));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} orders:\n  {}",
        wrong.len(),
        wrong.join("\n  ")
    );
}

#[test]
fn a_part_opened_again_says_that_a_stop_ended_its_hold() {
    for is_on_the_screen in [true, false] {
        for is_over in [false, true] {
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
                    let saved = part.save(&made.disk, made.path(), chrono::Utc::now());
                    saved.expect("the part is saved");
                }
            }
            application.stops_the_model();
            if is_over {
                sentence(&mut model, "start_sketch", json!({"plane": "xz"}));
                application.window().is_stopped = false;
            }
            let what = format!("on the screen: {is_on_the_screen}, over: {is_over}");

            let opened = model.done("open_part", json!({"path": made.path()}));

            let notes = notes_of(&opened);
            assert_eq!(notes.len(), 1, "{what}: {notes:?}");
            assert_eq!(notes[0]["note"], "hold_ended", "{what}");
            let why = notes[0]["why"].as_str().expect("a sentence");
            says(
                why,
                &[
                    "the user took sketch 2 back",
                    "you hold nothing any more",
                    "step 9: circle, sketch 3",
                ],
            );
            application.window().is_stopped = false;
            let looked = model.done("describe_part", json!({}));
            assert!(looked.notes.is_empty(), "{what}, twice: {looked:?}");
            let drawn = model.done("draw_circle", a_circle(2));
            assert!(drawn.notes.is_empty(), "{what}, twice: {drawn:?}");
            assert_eq!(working_at(&drawn), Value::Null, "{what}");
        }
    }
}

#[test]
fn a_step_taken_back_while_its_release_is_unheard_is_held_by_nobody() {
    let in_a_dialog = || Some(Next::Refused(Refusal::UserBusy(Busy::InADialog)));
    for is_taken_back_first in [true, false] {
        for goes_elsewhere in [false, true] {
            for looks_first in [false, true] {
                let what = format!(
                    "taken back first: {is_taken_back_first}, \
                     by another part: {goes_elsewhere}, a look first: {looks_first}"
                );
                let made = a_plate_a_square_and_a_slab();
                let (mut model, application) = on_the_screen(&made);
                model.done("hold", json!({"step": "sketch 2"}));
                if is_taken_back_first {
                    application.takes_back();
                }
                if goes_elsewhere {
                    application.window().next = in_a_dialog();
                    model.done("create_part", json!({"name": "Beside"}));
                }
                application.window().next = in_a_dialog();
                model.done("open_part", json!({"path": made.path()}));
                assert!(application.window().next.is_none(), "{what}: heard");
                if !is_taken_back_first {
                    application.takes_back();
                }
                application.by_hand(a_circle_in(2));

                let line = "step 9: circle, sketch 3";
                if looks_first {
                    let looked = model.done("describe_part", json!({}));
                    let told = told_to_have_changed(&looked);
                    assert_eq!(told.len(), 1, "{what}: {looked:?}");
                    says(told[0].as_str().expect("a line"), &[line]);
                } else {
                    let said = sentence(&mut model, "draw_circle", a_circle(2));
                    says(&said, &[line]);
                    assert_eq!(application.steps().len(), 9, "{what}: done");
                }

                let drawn = model.done("draw_circle", a_circle(2));
                assert!(drawn.notes.is_empty(), "{what}, twice: {drawn:?}");
                assert_eq!(working_at(&drawn), Value::Null, "{what}");
                assert!(application.part().holders().is_empty(), "{what}");
                model.done("hold", json!({"step": "sketch 2"}));
                let drawn = model.done("draw_circle", a_circle(2));
                assert_eq!(working_at(&drawn), "sketch 2", "{what}: held anew");
            }
        }
    }
}

#[test]
fn a_part_only_the_model_changed_says_nothing_as_it_is_opened_again() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        let place = placed.place();
        let path = placed.model.path().to_path_buf();
        placed.done("draw_circle", a_circle(2));
        for (way, opens) in OPENED_AGAIN {
            let disk = placed.model.disk.clone();

            let opened = opens(&mut placed.model, &path, &disk);

            let opened = opened.unwrap_or_else(|refusal| panic!("{place}, {way}: {refusal}"));
            assert!(opened.notes.is_empty(), "{place}, {way}: {opened:?}");
            let drawn = placed.done("draw_circle", a_circle(2));
            assert!(drawn.notes.is_empty(), "{place}, {way}: {drawn:?}");
        }
    }
}

/// What a way is called, and what the session does next by it.
type Named = (&'static str, fn() -> Next);

#[test]
fn what_no_answer_told_is_told_by_the_next() {
    let ways: [Named; 4] = [
        ("lost", || Next::SilentOnceDone),
        ("called off", || Next::Refused(Refusal::CalledOff)),
        ("given up", || {
            Next::Refused(Refusal::UserBusy(Busy::InADialog))
        }),
        ("done again too often", || {
            Next::Refused(Refusal::ChangedMeanwhile)
        }),
    ];
    for (way, next) in ways {
        for (name, arguments) in [("describe_part", json!({})), ("draw_circle", a_circle(2))] {
            let (mut model, application) = on_the_screen(&a_plate_a_square_and_a_slab());
            model.done("describe_part", json!({}));
            application.by_hand(a_circle_in(2));
            application.window().next = Some(next());
            sentence(&mut model, name, arguments);

            let said = sentence(&mut model, "draw_circle", a_circle(2));

            says(&said, &["step 9: circle, sketch 3"]);
            assert_eq!(application.steps().len(), 9, "{way}, {name}");
            let drawn = model.done("draw_circle", a_circle(2));
            assert!(drawn.notes.is_empty(), "{way}, {name}: {drawn:?}");
        }
    }

    let (mut model, application) = on_the_screen(&a_plate_a_square_and_a_slab());
    model.done("describe_part", json!({}));
    application.window().next = Some(Next::SilentOnceDone);
    sentence(&mut model, "start_sketch", json!({"plane": "xz"}));
    let said = sentence(&mut model, "draw_circle", a_circle(2));
    says(&said, &["step 9: sketch 4"]);
}

#[test]
fn a_redo_waits_for_what_the_user_did_to_be_told() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.done("draw_circle", a_circle(2));
        placed.done("undo", json!({}));
        placed.by_hand(a_circle_in(2));
        placed.by_hand(an_undo);

        let said = placed.refused("redo", json!({}));

        says(&said, &["circle, sketch 3"]);
        let redone = placed.done("redo", json!({}));
        let expected = json!([{"kind": "circle", "step": 9}]);
        assert_eq!(answer_of(&redone)["redone"], expected, "{}", placed.place());
        let circles = placed.part().sketches()[1].live_circles().count();
        assert_eq!(circles, 1, "{}: the model's own", placed.place());
    }
}

#[test]
fn a_file_written_again_as_it_was_refuses_nothing() {
    let [_, mut in_its_file] = everywhere(a_plate_a_square_and_a_slab);
    in_its_file.done("describe_part", json!({}));
    let before = in_its_file.model.disk_bytes();
    in_its_file.by_hand(|_| {});
    let after = in_its_file.model.disk_bytes();
    assert_ne!(before, after, "the fixture writes another hour");

    in_its_file.done("draw_circle", a_circle(2));
}
