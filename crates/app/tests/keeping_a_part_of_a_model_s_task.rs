//! Of what a model did in one task, the user ticks what they keep and takes the
//! rest back; and with something resting on what goes, they are asked.
//!
//! #1436, slice 3; its Done when is transcribed in
//! `crates/part/tests/each_undoes_their_own.rs`, what is kept with what in
//! `crates/part/tests/a_part_of_a_model_s_task_is_kept.rs`, and the block itself
//! in `a_model_s_block_in_the_history.rs`.
//!
//! - `the_lines_ticked_are_kept_and_the_others_go`: a box on each line in effect
//!   of an unfolded block, none ticked at first; « Tout annuler » is then
//!   « Annuler le reste », and once done the lines left are not ticked any more.
//!   « Remettre » puts all of it back, the part opened again too
//! - `what_a_ticked_line_needs_is_ticked_with_it_and_says_why`: such a box does
//!   not move by itself, and goes with the one that needs it
//! - `with_every_line_kept_there_is_no_rest_to_take_back`: the button is greyed,
//!   and Ctrl+Z is the user's own
//! - `what_has_no_line_goes_with_the_line_before_it`: a section; one that begins
//!   the task goes with the rest
//! - `once_the_rest_is_taken_back_the_block_is_let_go`: by the button, by Ctrl+Z
//!   and by an answer; the next Ctrl+Z is the user's own
//! - `folded_a_block_forgets_what_was_ticked`; Escape does not make it, and the
//!   history folded or the panel shut do —
//!   `put_out_of_sight_a_block_forgets_what_was_ticked`; what the ticks cost, in
//!   `what_the_ticks_of_a_block_cost.rs`
//! - `with_something_resting_on_it_three_ways_are_offered`, by the button and by
//!   Ctrl+Z on the block selected; Escape is « Ne rien faire »
//! - `the_question_names_the_first_and_counts_the_others`: another model's too; and
//!   where all would be kept, « Garder ce qu'il faut » is not offered
//! - `what_is_ticked_is_kept_whatever_is_answered`: and nothing is asked where
//!   nothing rests on the rest
//! - `what_is_held_is_asked_about_before_what_rests_on_it`
//! - `nothing_is_asked_of_an_erase_or_a_move_of_several`: done to the rest, they
//!   do not rest on what they name, and nothing is said broken
//!
//! What a ticked line needs is worked out at the click that ticks, not at every
//! frame. A box has the role of one, and reads « Garder 4. Cercle ». The
//! sentences, in `lang/fr.json`; the title of the question is one of the first
//! three, `{what}` the name on the line of the first that rests on it:
//! ```text
//! part_tree.block.rested_on             {what} s'appuie dessus
//! part_tree.block.rested_on_one_more    {what} et 1 autre s'appuient dessus
//! part_tree.block.rested_on_more        {what} et {count} autres s'appuient dessus
//! part_tree.block.rested_on_body        Annuler quand même casse ce qui s'appuie dessus, jusqu'à « Remettre ».
//! part_tree.block.keep_what_it_rests_on Garder ce qu'il faut
//! part_tree.block.take_back_anyway      Annuler quand même
//! part_tree.block.do_nothing            Ne rien faire
//! part_tree.block.take_back_the_rest    Annuler le reste
//! part_tree.block.keep                  Garder {line}
//! part_tree.block.needed_by             nécessaire à l'étape {number}
//! ```
//! The last one is read on the line, `{number}` being that of the first line
//! ticked by hand that needs it.

mod a_model_beside;
mod driver;
mod meeting;

use a_model_beside::blocks::{
    PUT_BACK, TAKE_BACK, a_circle, a_rectangle_of_the_model_s, answers, answers_to, by_hand,
    by_that_model, by_the_model, raised, stands, undo,
};
use a_model_beside::held::{a_model_on, fold_the_history};
use a_model_beside::{open_on, the_block};
use driver::App;
use glam::{DVec2, DVec3};
use larissa_part::history::{SectionAsked, SideDrawing};
use larissa_part::{Holder, Operation, PartDocument};
use larissa_sketch::{CircleId, Element, WorkPlane};
use meeting::Meeting;
use serde_json::json;

const TAKE_BACK_THE_REST: &str = "Annuler le reste";
const KEEP_WHAT_IT_RESTS_ON: &str = "Garder ce qu'il faut";
const TAKE_BACK_ANYWAY: &str = "Annuler quand même";
const DO_NOTHING: &str = "Ne rien faire";
const RESTS_ON_IT: &str = "Extrusion 3 s'appuie dessus";

/// The lines of the task of `a_task_of_four`.
const LINES: [&str; 4] = [
    "4. Esquisse 2",
    "5. Rectangle",
    "6. Extrusion 2",
    "7. Cercle",
];

/// The block; the model draws a rectangle in a sketch of its own and raises it, 4
/// to 6, then drills the block, 7.
fn a_task_of_four() -> PartDocument {
    let mut part = a_rectangle_of_the_model_s();
    let post = raised(&part, 10.0);
    by_the_model(&mut part, post);
    by_the_model(&mut part, a_circle(0, 20.0, 5.0));
    part
}

/// The same, and the user raises the model's rectangle higher, by 8.
fn with_an_extrusion_on_it() -> PartDocument {
    let mut part = a_task_of_four();
    let taller = raised(&part, 20.0);
    by_hand(&mut part, taller);
    part
}

const WHOLE: [u32; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

/// Those of the task ticked, each said with `!` when a click does not move it.
fn ticked(app: &App) -> Vec<String> {
    let boxes = driver::boxes(app).into_iter();
    let ticked = boxes.filter(|(_, ticked, _)| *ticked);
    ticked
        .map(|(line, _, moves)| match moves {
            true => line,
            false => format!("{line}!"),
        })
        .collect()
}

/// What the lines say of what needs them.
fn needed(app: &App) -> Vec<String> {
    let mut said = driver::said(app);
    said.retain(|text| text.starts_with("nécessaire"));
    said
}

#[test]
fn the_lines_ticked_are_kept_and_the_others_go() {
    let test = "the_lines_ticked_are_kept";
    let mut app = open_on(test, a_task_of_four());
    assert!(driver::boxes(&app).is_empty(), "the block is folded");
    driver::click_the_block(&mut app, 0);
    let none_ticked = LINES.map(|line| (line.to_string(), false, true));
    assert_eq!(driver::boxes(&app), none_ticked);

    driver::tick(&mut app, LINES[3]);
    assert_eq!(ticked(&app), [LINES[3]]);
    assert!(driver::reads(&app, TAKE_BACK_THE_REST) && !driver::reads(&app, TAKE_BACK));
    driver::tick(&mut app, LINES[3]);
    assert!(ticked(&app).is_empty());
    assert!(driver::reads(&app, TAKE_BACK) && !driver::reads(&app, TAKE_BACK_THE_REST));
    assert_eq!(stands(test), WHOLE[..7], "a box takes nothing back");
    driver::tick(&mut app, LINES[3]);

    driver::click_in_the_history(&mut app, TAKE_BACK_THE_REST);

    assert_eq!(stands(test), [1, 2, 3, 7]);
    let left = [(LINES[3].to_string(), false, true)];
    assert_eq!(driver::boxes(&app), left, "of what is in effect");
    assert_eq!(driver::blocks(&app), ["Modèle · 4 actions"]);
    assert!(driver::reads(&app, TAKE_BACK) && driver::reads(&app, PUT_BACK));

    drop(app);
    let mut app = driver::open_again(test);
    driver::open_the_recent_part(&mut app, "Bloc");
    driver::open_the_history(&mut app);
    driver::click_the_block(&mut app, 0);
    assert_eq!(driver::boxes(&app), left, "opened again");
    driver::click_in_the_history(&mut app, PUT_BACK);
    assert_eq!(stands(test), WHOLE[..7]);
    assert_eq!(driver::boxes(&app), none_ticked);
}

#[test]
fn what_a_ticked_line_needs_is_ticked_with_it_and_says_why() {
    let test = "what_a_ticked_line_needs";
    let mut app = open_on(test, a_task_of_four());
    driver::click_the_block(&mut app, 0);
    let along = [format!("{}!", LINES[0]), format!("{}!", LINES[1])];

    driver::tick(&mut app, LINES[2]);

    let with_it = [&along[..], &[LINES[2].to_string()]].concat();
    assert_eq!(ticked(&app), with_it);
    assert_eq!(needed(&app), ["nécessaire à l'étape 6"; 2]);
    driver::tick(&mut app, LINES[0]);
    assert_eq!(ticked(&app), with_it, "it is needed");
    driver::tick(&mut app, LINES[2]);
    assert!(ticked(&app).is_empty() && needed(&app).is_empty());

    driver::tick(&mut app, LINES[1]);
    assert_eq!(ticked(&app), [along[0].as_str(), LINES[1]]);
    assert_eq!(needed(&app), ["nécessaire à l'étape 5"]);
    driver::tick(&mut app, LINES[2]);
    driver::tick(&mut app, LINES[2]);
    assert_eq!(
        ticked(&app),
        [along[0].as_str(), LINES[1]],
        "by hand, it stays"
    );
    driver::tick(&mut app, LINES[2]);

    driver::click_in_the_history(&mut app, TAKE_BACK_THE_REST);

    assert_eq!(stands(test), [1, 2, 3, 4, 5, 6]);
    assert!(needed(&app).is_empty());
}

#[test]
fn with_every_line_kept_there_is_no_rest_to_take_back() {
    let test = "every_line_kept";
    let mut part = a_task_of_four();
    by_hand(&mut part, a_circle(0, 80.0, 3.0));
    let mut app = open_on(test, part);
    driver::click_the_block(&mut app, 0);
    driver::tick(&mut app, LINES[2]);
    assert!(driver::is_enabled(&app, TAKE_BACK_THE_REST));

    driver::tick(&mut app, LINES[3]);

    assert!(!driver::is_enabled(&app, TAKE_BACK_THE_REST));
    undo(&mut app);
    assert_eq!(stands(test), WHOLE[..7], "the user's circle");
}

fn a_section() -> Operation {
    Operation::SaveSection(SectionAsked {
        plane: WorkPlane::XZ,
        on: None,
        offset: -30.0,
        behind: SideDrawing::SeeThrough,
        in_front: SideDrawing::Opaque,
        tilt_about_u_degrees: 0.0,
        tilt_about_v_degrees: 0.0,
        pivot: DVec3::ZERO,
    })
}

#[test]
fn what_has_no_line_goes_with_the_line_before_it() {
    for (line, left) in [("4. Cercle", [5, 6]), ("5. Cercle", [7, 0])] {
        let test = format!("what_has_no_line_{}", left[0]);
        let mut part = the_block();
        for does in [
            a_section(),
            a_circle(0, 20.0, 5.0),
            a_section(),
            a_circle(0, 80.0, 5.0),
        ] {
            by_the_model(&mut part, does);
        }
        let mut app = open_on(&test, part);
        driver::click_the_block(&mut app, 0);
        driver::tick(&mut app, line);

        driver::click_in_the_history(&mut app, TAKE_BACK_THE_REST);

        let left = left.into_iter().filter(|one| *one > 0);
        let left: Vec<u32> = [1, 2, 3].into_iter().chain(left).collect();
        assert_eq!(stands(&test), left, "{line}");
    }
}

#[test]
fn folded_a_block_forgets_what_was_ticked() {
    let mut app = open_on("a_block_forgets", a_task_of_four());
    driver::click_the_block(&mut app, 0);
    driver::tick(&mut app, LINES[3]);
    driver::press(&mut app, egui::Key::Escape);
    assert_eq!(ticked(&app), [LINES[3]], "still seen");

    driver::unfold_the_blocks(&mut app);
    assert_eq!(driver::blocks(&app).len(), 1);
    assert_eq!(driver::boxes(&app).len(), 4, "folded, then unfolded");
    assert!(ticked(&app).is_empty());
    assert!(driver::reads(&app, TAKE_BACK));
}

#[test]
fn put_out_of_sight_a_block_forgets_what_was_ticked() {
    type OutOfSight = fn(&mut App);
    let ways: [(&str, OutOfSight); 2] = [
        ("the_history_folded", |app| {
            fold_the_history(app);
            driver::open_the_history(app);
        }),
        ("the_panel_shut", |app| {
            driver::click_the_button(app, "Pièce");
            assert!(driver::boxes(app).is_empty(), "it is shut");
            driver::click_the_button(app, "Pièce");
        }),
    ];
    let mut wrong = Vec::new();
    for (way, goes) in ways {
        let mut app = open_on(&format!("ticks_out_of_sight_{way}"), a_task_of_four());
        driver::click_the_block(&mut app, 0);
        driver::tick(&mut app, LINES[3]);

        goes(&mut app);

        assert_eq!(driver::boxes(&app).len(), 4, "{way}: seen again");
        if !ticked(&app).is_empty() || !driver::reads(&app, TAKE_BACK) {
            wrong.push(format!("{way}: {:?} still ticked", ticked(&app)));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

type Asks = fn(&mut App);

#[test]
fn once_the_rest_is_taken_back_the_block_is_let_go() {
    type Made = fn() -> PartDocument;
    let with_a_circle: Made = || {
        let mut part = a_task_of_four();
        by_hand(&mut part, a_circle(0, 80.0, 3.0));
        part
    };
    let ways: [(&str, Made, Asks, &[u32]); 4] = [
        (
            "the_button",
            with_a_circle,
            |app| driver::click_in_the_history(app, TAKE_BACK_THE_REST),
            &[1, 2, 3, 7],
        ),
        ("ctrl_z", with_a_circle, undo, &[1, 2, 3, 7]),
        (
            "kept",
            with_an_extrusion_on_it,
            |app| {
                driver::click_in_the_history(app, TAKE_BACK_THE_REST);
                answers_to(app, RESTS_ON_IT, KEEP_WHAT_IT_RESTS_ON);
            },
            &[1, 2, 3, 4, 5, 7],
        ),
        (
            "anyway",
            with_an_extrusion_on_it,
            |app| {
                driver::click_in_the_history(app, TAKE_BACK_THE_REST);
                answers_to(app, RESTS_ON_IT, TAKE_BACK_ANYWAY);
            },
            &[1, 2, 3, 7],
        ),
    ];
    let mut wrong = Vec::new();
    for (way, made, takes_the_rest, kept) in ways {
        let test = format!("let_go_after_the_rest_{way}");
        let mut app = open_on(&test, made());
        driver::click_the_block(&mut app, 0);
        driver::tick(&mut app, LINES[3]);
        takes_the_rest(&mut app);
        let with_the_user_s = [kept, &[8]].concat();
        assert_eq!(stands(&test), with_the_user_s, "{way}");

        undo(&mut app);

        let left = stands(&test);
        if left != kept {
            wrong.push(format!("{way}: Ctrl+Z left {left:?}, not {kept:?}"));
            continue;
        }
        driver::click(&mut app, "Rétablir");
        assert_eq!(stands(&test), with_the_user_s, "{way}: the user's own");
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

const BY_THE_BUTTON: Asks = |app| driver::click_in_the_history(app, TAKE_BACK);

#[test]
fn with_something_resting_on_it_three_ways_are_offered() {
    let answers: [(&str, Asks, &[u32]); 4] = [
        (
            "nothing",
            |app| answers_to(app, RESTS_ON_IT, DO_NOTHING),
            &WHOLE,
        ),
        (
            "escape",
            |app| driver::press(app, egui::Key::Escape),
            &WHOLE,
        ),
        (
            "kept",
            |app| answers_to(app, RESTS_ON_IT, KEEP_WHAT_IT_RESTS_ON),
            &[1, 2, 3, 4, 5, 8],
        ),
        (
            "anyway",
            |app| answers_to(app, RESTS_ON_IT, TAKE_BACK_ANYWAY),
            &[1, 2, 3, 8],
        ),
    ];
    for (way, asks) in [("the_button", BY_THE_BUTTON), ("ctrl_z", undo)] {
        for (answer, answers, left) in answers {
            let test = format!("three_ways_{way}_{answer}");
            let mut app = open_on(&test, with_an_extrusion_on_it());
            driver::click_the_block(&mut app, 0);
            assert!(!driver::reads(&app, RESTS_ON_IT));

            asks(&mut app);
            assert!(driver::reads(&app, RESTS_ON_IT), "{:?}", driver::said(&app));
            assert_eq!(stands(&test), WHOLE, "{way}: nothing before the answer");
            answers(&mut app);

            assert_eq!(stands(&test), left, "{way}, {answer}");
            assert!(!driver::reads(&app, RESTS_ON_IT), "{way}, {answer}");
            let is_broken = driver::a_button_reads(&app, "1 alerte");
            assert_eq!(is_broken, answer == "anyway", "{way}, {answer}");
            assert_eq!(driver::reads(&app, PUT_BACK), left != WHOLE);
            if left != WHOLE {
                driver::click_in_the_history(&mut app, PUT_BACK);
                assert_eq!(stands(&test), WHOLE, "{way}, {answer}, put back");
                assert!(!driver::a_button_reads(&app, "1 alerte"), "{way}, {answer}");
            }
        }
    }
}

#[test]
fn the_question_names_the_first_and_counts_the_others() {
    let cases = [
        (1, "Extrusion 2 s'appuie dessus"),
        (2, "Extrusion 2 et 1 autre s'appuient dessus"),
        (3, "Extrusion 2 et 2 autres s'appuient dessus"),
    ];
    for by_another_model in [false, true] {
        for (count, title) in cases {
            let test = format!("{count}_rest_on_it_{by_another_model}");
            let mut part = a_rectangle_of_the_model_s();
            if by_another_model {
                // Something of the user's in between: another task.
                by_hand(&mut part, a_circle(0, 80.0, 3.0));
            }
            for rank in 1..=count {
                let on_it = raised(&part, 10.0 * f64::from(rank));
                match by_another_model {
                    true => by_that_model(&mut part, Holder(2), on_it),
                    false => by_hand(&mut part, on_it),
                }
            }
            let mut app = open_on(&test, part);
            let whole = stands(&test);
            driver::click_the_block(&mut app, 0);

            driver::click_in_the_history(&mut app, TAKE_BACK);

            assert!(driver::reads(&app, title), "{:?}", driver::said(&app));
            let offered = [KEEP_WHAT_IT_RESTS_ON, TAKE_BACK_ANYWAY, DO_NOTHING]
                .map(|way| driver::reads(&app, way));
            assert_eq!(offered, [false, true, true], "all of it would be kept");
            answers_to(&mut app, title, TAKE_BACK_ANYWAY);
            let left: Vec<u32> = whole
                .into_iter()
                .filter(|one| ![4, 5].contains(one))
                .collect();
            assert_eq!(stands(&test), left, "{test}");
        }
    }
}

#[test]
fn what_is_ticked_is_kept_whatever_is_answered() {
    for (answer, left) in [
        (KEEP_WHAT_IT_RESTS_ON, &[1, 2, 3, 4, 5, 7, 8][..]),
        (TAKE_BACK_ANYWAY, &[1, 2, 3, 7, 8]),
        (DO_NOTHING, &WHOLE),
    ] {
        let test = format!("ticked_and_{}", left.len());
        let mut app = open_on(&test, with_an_extrusion_on_it());
        driver::click_the_block(&mut app, 0);
        driver::tick(&mut app, LINES[3]);

        driver::click_in_the_history(&mut app, TAKE_BACK_THE_REST);
        answers_to(&mut app, RESTS_ON_IT, answer);

        assert_eq!(stands(&test), left, "{answer}");
        let still_ticked = answer == DO_NOTHING;
        assert_eq!(ticked(&app).len(), usize::from(still_ticked), "{answer}");
    }

    let test = "ticked_and_not_asked";
    let mut app = open_on(test, with_an_extrusion_on_it());
    driver::click_the_block(&mut app, 0);
    driver::tick(&mut app, LINES[1]);
    driver::click_in_the_history(&mut app, TAKE_BACK_THE_REST);
    assert!(!driver::reads(&app, RESTS_ON_IT));
    assert_eq!(stands(test), [1, 2, 3, 4, 5, 8]);
}

#[test]
fn what_is_held_is_asked_about_before_what_rests_on_it() {
    let (test, at) = ("held_before_rested_on", Meeting::new());
    let (mut app, model) = a_model_on(test, &at, with_an_extrusion_on_it());
    model.done(&mut app, "hold", json!({"step": "sketch 2"}));
    driver::click_the_block(&mut app, 0);

    driver::click_in_the_history(&mut app, TAKE_BACK);

    assert!(!driver::reads(&app, RESTS_ON_IT));
    answers(&mut app, "Interrompre");
    assert_eq!(stands(test), WHOLE, "asked again, of what rests on it");
    answers_to(&mut app, RESTS_ON_IT, TAKE_BACK_ANYWAY);
    assert_eq!(stands(test), [1, 2, 3, 8]);
}

#[test]
fn nothing_is_asked_of_an_erase_or_a_move_of_several() {
    let circles = || [CircleId(0), CircleId(1)];
    let erased = |_: &PartDocument| Operation::EraseMany {
        sketch: 0,
        elements: circles().map(Element::Circle).to_vec(),
        dimensions: Vec::new(),
        constraints: Vec::new(),
    };
    let moved = |part: &PartDocument| Operation::MoveMany {
        sketch: 0,
        points: circles()
            .map(|one| part.sketches()[0].circles()[one.0].center)
            .to_vec(),
        by: DVec2::new(0.0, 10.0),
    };
    type Does<'a> = &'a dyn Fn(&PartDocument) -> Operation;
    let cases: [(&str, Does); 2] = [("erased", &erased), ("moved", &moved)];
    let mut wrong = Vec::new();
    for (what, does) in cases {
        let test = format!("done_to_the_rest_{what}");
        let mut part = the_block();
        by_hand(&mut part, a_circle(0, 80.0, 3.0));
        by_the_model(&mut part, a_circle(0, 20.0, 5.0));
        let both = does(&part);
        by_hand(&mut part, both);
        let mut app = open_on(&test, part);
        driver::click_the_block(&mut app, 0);

        driver::click_in_the_history(&mut app, TAKE_BACK);

        let left = stands(&test);
        if left != [1, 2, 3, 4, 6] {
            wrong.push(format!("{what}: {left:?}, saying {:?}", driver::said(&app)));
            continue;
        }
        assert!(!driver::a_button_reads(&app, "1 alerte"), "{what}");
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
