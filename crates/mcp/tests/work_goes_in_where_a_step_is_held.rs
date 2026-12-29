//! Slice 2 of #1370, its criterion "what it does goes into that step, or right
//! after it for a new one, while the user carries on further down", and "When
//! the model's change breaks a later step of the user's, … the model is told".
//!
//! `hold` and `working_at` are in `a_step_is_held.rs`. While a step is held:
//!
//! - a stroke goes into the held sketch — `strokes_go_into_the_held_sketch`
//! - a new sketch, extrusion, revolution, fillet, chamfer or section goes right
//!   after it, before the later steps, and the part is the one drawn in that
//!   order from the start; the names given are those of the part there —
//!   `a_new_step_goes_right_after_what_is_held`
//! - what a step of matter answers, its `volume`, is of the part there —
//!   `a_step_of_matter_answers_the_volume_there`
//! - a step put in joins what is held, and the next goes after it —
//!   `what_is_put_in_is_held_too_and_the_next_goes_after_it`
//! - what is not held is changed neither before nor after: refused, naming what
//!   is held — `what_is_not_held_is_left_alone`
//! - what would join it and rests on what another model holds is refused with
//!   nothing done, naming that, and the hold is kept —
//!   `a_step_that_cannot_join_what_is_held_is_refused_and_the_hold_is_kept`
//! - released, the work goes on at the end — `released_the_work_goes_on_at_the_end`
//! - a later step broken by it is named by the notes there are, `step_broken` or
//!   `step_not_built`, once — `a_later_step_broken_is_named_once`,
//!   `a_later_step_no_longer_built_is_named_once`

mod a_model_at_work;
mod an_application_running;

use a_model_at_work::matter::{body, edge_between, holds_a_volume_of, name_of, number};
use a_model_at_work::{Model, at, notes_of};
use an_application_running::either_place::{
    FILLED, HOLE, PLATE, Placed, SLAB, a_plate_a_square_and_a_slab, a_plate_and_a_square,
    a_slab_across, answer_of, cut_the_square, everywhere, is_worth, order_of, working_at,
};
use an_application_running::{ANOTHER_MODEL, THE_MODEL, on_the_screen, says, sentence};
use larissa_part::Hold;
use larissa_part::history::StepKind;
use serde_json::{Value, json};

/// The lower edge of the plate along x: blended before the slab, the slab fills
/// it again; blended after it, it stays so.
fn the_lower_edge(model: &mut Model) -> String {
    name_of(&edge_between(
        &body(model),
        [0.0, 0.0, 0.0],
        [40.0, 0.0, 0.0],
    ))
}

fn blended(shape: &str, edge: &str) -> Value {
    json!({"edges": [edge], "shape": shape, "size": 2.0})
}

type Asked = fn(&mut Model) -> Value;

/// A command of each kind that opens a step, its arguments read off the part as
/// it stands, and the kind of step it opens.
const EACH_NEW_STEP: [(&str, Asked, StepKind); 6] = [
    ("start_sketch", |_| json!({"plane": "xz"}), StepKind::Sketch),
    ("extrude", |_| cut_the_square(), StepKind::Extrusion),
    (
        "revolve",
        |_| json!({"sketch": 2, "axis": "x axis", "angle": 90.0, "mode": "cut"}),
        StepKind::Revolution,
    ),
    (
        "blend_edges",
        |model| blended("fillet", &the_lower_edge(model)),
        StepKind::Blend,
    ),
    (
        "blend_edges",
        |model| blended("chamfer", &the_lower_edge(model)),
        StepKind::Blend,
    ),
    (
        "save_section",
        |_| json!({"plane": "xy", "distance": 5.0}),
        StepKind::Section,
    ),
];

/// The volume of the part where that command came before the slab.
fn drawn_in_that_order(name: &str, asked: Asked) -> f64 {
    let mut model = a_plate_and_a_square();
    let arguments = asked(&mut model);
    model.done(name, arguments);
    let slab = model.in_the_file().sketches().len() as u32 + 1;
    a_slab_across(&mut model, slab);
    model.in_the_file().body().volume()
}

#[test]
fn a_new_step_goes_right_after_what_is_held() {
    for (name, asked, kind) in EACH_NEW_STEP {
        let expected = drawn_in_that_order(name, asked);
        for mut placed in everywhere(a_plate_a_square_and_a_slab) {
            placed.holds("sketch 2");
            let arguments = asked(&mut placed.model);

            let report = placed.done(name, arguments);

            let what = format!("{name}, {kind:?}, {}", placed.place());
            assert_eq!(placed.order(), [0, 2, 3, 8, 5, 7], "{what}");
            let part = placed.part();
            assert_eq!(part.history.steps()[3].kind(), kind, "{what}");
            assert!(part.history.is_by_a_model(8), "{what}: not signed");
            assert!(
                is_worth(placed.volume(), expected),
                "{what}: {} mm3, and {expected} drawn in that order",
                placed.volume()
            );
            assert!(report.notes.is_empty(), "{what}: {report:?}");
        }
    }
}

#[test]
fn strokes_go_into_the_held_sketch() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.holds("sketch 2");

        let report = placed.done(
            "draw_circle",
            json!({"sketch": 2, "center": at(100.0, 100.0), "radius": 5.0}),
        );

        assert_eq!(working_at(&report), "sketch 2", "{}", placed.place());
        assert!(report.made.contains(&"circle 1".to_string()), "{report:?}");
        assert_eq!(placed.order(), [0, 2, 3, 5, 7]);
        let part = placed.part();
        let drawn = part.history.number_at(8).expect("the circle");
        let square = &part.history.steps()[2];
        assert!(square.operations().contains(&drawn), "in another step");
        assert!(is_worth(placed.volume(), PLATE + SLAB));
    }
}

#[test]
fn a_step_of_matter_answers_the_volume_there() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.holds("sketch 2");

        let report = placed.done("extrude", cut_the_square());

        let told = number(&answer_of(&report)["volume"]);
        assert!(is_worth(told, PLATE - HOLE), "{}: {told}", placed.place());
        assert_eq!(answer_of(&report)["step"], 9);
        let whole = placed.volume();
        assert!(is_worth(whole, PLATE - HOLE + SLAB + FILLED), "{whole}");
    }
}

#[test]
fn what_is_put_in_is_held_too_and_the_next_goes_after_it() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.holds("sketch 2");
        let mut told = Vec::new();
        for (name, arguments) in [
            ("start_sketch", json!({"plane": "xz"})),
            ("extrude", cut_the_square()),
            ("save_section", json!({"plane": "xy", "distance": 5.0})),
        ] {
            told.push(working_at(&placed.done(name, arguments)));
        }

        assert_eq!(told, ["sketch 4", "step 10", "section 1"]);
        assert_eq!(placed.order(), [0, 2, 3, 8, 9, 10, 5, 7]);
        if placed.application.is_some() {
            is_held_through(&placed, &[3, 8, 9, 10]);
        }
        let drawn = json!({"sketch": 4, "center": at(100.0, 100.0), "radius": 5.0});
        placed.done("draw_circle", drawn);
        let released = placed.done("release", json!({}));
        assert_eq!(
            *answer_of(&released),
            json!({"released": ["sketch 2", "sketch 4", "step 10", "section 1"]})
        );
        if placed.application.is_some() {
            is_held_through(&placed, &[]);
        }
    }
}

/// The steps the user finds held, by the place in the list of what opened each.
fn is_held_through(placed: &Placed, expected: &[usize]) {
    let part = placed.part();
    let mut held = order_of(&part);
    held.retain(|place| {
        let number = part.history.number_at(*place).expect("a step");
        part.who_holds(number)
            .is_some_and(|held| held.by == THE_MODEL)
    });
    assert_eq!(held, expected);
}

#[test]
fn a_step_that_cannot_join_what_is_held_is_refused_and_the_hold_is_kept() {
    let (mut model, application) = on_the_screen(&a_plate_a_square_and_a_slab());
    let edge = the_lower_edge(&mut model);
    application.by_hand(|part| {
        let plate = part.history.number_at(2).expect("the plate");
        let held = part.hold(ANOTHER_MODEL, Hold::Step(plate));
        held.expect("nobody holds it");
    });
    model.done("hold", json!({"step": "sketch 2"}));
    let steps = application.steps();

    let said = sentence(&mut model, "blend_edges", blended("fillet", &edge));

    says(&said, &["another model", "step 3"]);
    assert_eq!(application.steps(), steps, "refused, and done");
    let holders = application.part().holders();
    assert_eq!(holders, [THE_MODEL, ANOTHER_MODEL]);
    let report = model.done("start_sketch", json!({"plane": "xz"}));
    assert_eq!(working_at(&report), "sketch 4");
}

#[test]
fn what_is_not_held_is_left_alone() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.holds("sketch 2");
        for (name, arguments) in [
            (
                "draw_circle",
                json!({"sketch": 3, "center": at(100.0, 100.0), "radius": 5.0}),
            ),
            (
                "draw_circle",
                json!({"sketch": 1, "center": at(100.0, 100.0), "radius": 5.0}),
            ),
            ("change_extrusion", json!({"step": 8, "distance": 6.0})),
            ("change_extrusion", json!({"step": 3, "distance": 6.0})),
        ] {
            let said = placed.refused(name, arguments);
            says(&said, &["sketch 2", "release"]);
        }
    }
}

#[test]
fn released_the_work_goes_on_at_the_end() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.holds("sketch 2");
        placed.done("start_sketch", json!({"plane": "xz"}));
        placed.done("release", json!({}));

        let report = placed.done("extrude", cut_the_square());

        assert_eq!(placed.order(), [0, 2, 3, 8, 5, 7, 9], "{}", placed.place());
        let told = number(&answer_of(&report)["volume"]);
        assert!(is_worth(told, PLATE + SLAB - HOLE), "{told}");
        assert_eq!(working_at(&report), Value::Null);
    }
}

/// The plate, a sketch started since by step 4, and the upper edge of the plate
/// along x rounded by step 5, which stands on that sketch: a blend that follows
/// the plate at once would be part of what is held there.
fn a_plate_the_user_rounded() -> Model {
    let mut model = a_model_at_work::matter::a_block();
    model.done("start_sketch", json!({"plane": "yz"}));
    let [edge, _] = a_model_at_work::matter::the_long_top_edges(&mut model);
    model.done("blend_edges", blended("fillet", &edge));
    model
}

#[test]
fn a_later_step_broken_is_named_once() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.holds("sketch 3");

        let opened = placed.done("erase", json!({"sketch": 3, "of": ["line 1"]}));
        let opened_wider = placed.done("erase", json!({"sketch": 3, "of": ["line 2"]}));

        let broken = json!({"note": "step_broken", "step": 8});
        assert_eq!(working_at(&opened), "sketch 3", "{}", placed.place());
        assert!(notes_of(&opened).contains(&broken), "{opened:?}");
        assert!(!notes_of(&opened_wider).contains(&broken), "said again");
    }
}

#[test]
fn a_later_step_no_longer_built_is_named_once() {
    for mut placed in everywhere(a_plate_the_user_rounded) {
        placed.holds("step 3");
        let [edge, _] = a_model_at_work::matter::the_long_top_edges(&mut placed.model);

        let report = placed.done("blend_edges", blended("chamfer", &edge));

        let gone = json!({"note": "step_not_built", "step": 5});
        assert_eq!(notes_of(&report), [gone], "{}", placed.place());
        let next = placed.done("start_sketch", json!({"plane": "xz"}));
        assert!(next.notes.is_empty(), "said again: {next:?}");
        placed.done("release", json!({}));
        if placed.application.is_none() {
            holds_a_volume_of(&mut placed.model, PLATE - 80.0);
        }
    }
}
