//! What a model does in one task is one block of the history on the screen,
//! which the user takes back and puts back.
//!
//! #1436, slice 2; its Done when is transcribed in
//! `crates/part/tests/each_undoes_their_own.rs`, what a task is and the order of
//! the list in `crates/part/tests/a_model_s_task_is_one_block.rs`, and what
//! taking one back does in `crates/part/tests/a_model_s_task_is_taken_back.rs`.
//!
//! - `a_model_s_work_shows_as_one_block_after_the_step_held`: while the user
//!   works further on, and once the part is opened again
//! - `the_title_says_how_much_and_a_click_unfolds_it`: folded at first; a click on
//!   the title unfolds and selects it, another folds it and lets go of it
//! - `the_whole_task_goes_and_comes_back_with_a_click`
//! - `ctrl_z_is_the_task_s_once_its_block_is_selected`: and « Rétablir » puts it
//!   back; with nothing of it left to take, or to put back, they are the user's
//!   own again. Selected, a block stands so until Escape, a click on the drawing,
//!   on a line or on another block, or an undo or a redo of the user's own —
//!   `an_undo_of_the_user_s_lets_go_of_a_block.rs`; nothing a model does lets go
//!   of it
//! - `ctrl_z_is_the_user_s_with_no_block_selected`
//! - the user records something, by whatever door, a click on the drawing or not:
//!   the block is let go, and Ctrl+Z is that change —
//!   `whatever_the_user_records_lets_go_of_the_block`; what a model records does
//!   not — `what_a_model_records_leaves_the_block_selected`
//! - `a_piece_the_model_had_undone_stays_out_with_its_block`: whatever line is
//!   clicked; and `a_click_on_the_line_the_part_stands_at_changes_nothing`
//! - `a_task_held_is_asked_for_first`: « Tout annuler » and Ctrl+Z alike, by the
//!   question asked before any undo; « Interrompre » does what was asked
//! - with something resting on it, it is asked what to do of it: slice 3, in
//!   `keeping_a_part_of_a_model_s_task.rs`, whose
//!   `with_something_resting_on_it_three_ways_are_offered` takes the place of
//!   `with_something_resting_on_it_it_stays_and_says_what`
//! - `a_name_taken_since_keeps_it_out_and_says_so`
//! - no longer seen, the history folded away or the panel shut, it is let go:
//!   Ctrl+Z never acts on what nobody sees —
//!   `ctrl_z_is_the_user_s_with_no_block_selected`,
//!   `a_block_put_out_of_sight_is_not_selected_once_seen_again`
//! - `a_folded_block_says_it_is_held`: « réservé » on its title, one of its steps
//!   or the step it follows being held
//! - `what_an_unfolded_block_holds_is_set_in_from_its_title`: its buttons and its
//!   lines, for its end to be seen
//! - `a_click_on_a_line_keeps_what_is_shown_above_it`: the blocks among it, and
//!   one taken back stays so
//! - what the user changes in the model's work is the user's —
//!   `a_size_typed_in_a_sketch_of_the_model_s_is_what_ctrl_z_takes_back`; and is
//!   not folded into the model's own step, as the « Cote » tool does of the points
//!   it lays on a cut — `a_size_from_a_point_the_model_hung_on_a_cut_is_the_user_s`
//! - with no model in the part, the history is what it was: `the_history.rs`,
//!   `the_part_panel_with_a_long_history.rs` and
//!   `src/screens/part_tree/state/tests/history.rs`, none of which changes
//!
//! Every line keeps its number, and reads « modèle » as before; the header
//! counts the lines, folded away or not. Under the title, unfolded, stand
//! « Tout annuler » while something of the task is in effect, « Remettre » while
//! something of it was taken back. A block with nothing left in effect is dimmed:
//! no test, to be looked at in the window.
//!
//! The sentences, in `lang/fr.json`; the last one where a gesture refused by a
//! hold is said:
//! ```text
//! part_tree.block.actions_one    Modèle · {count} action
//! part_tree.block.actions_many   Modèle · {count} actions
//! part_tree.block.take_back      Tout annuler
//! part_tree.block.put_back       Remettre
//! part_tree.block.name_taken     Impossible de remettre : une autre variable s'appelle « {name} » maintenant
//! ```
//! What has no line is counted when a block has nothing else to count.

mod a_model_beside;
mod driver;
mod meeting;

use a_model_beside::blocks::{
    PUT_BACK, TAKE_BACK, THE_MODEL, a_block_drilled, a_circle, a_line, a_rectangle_of_the_model_s,
    a_sketch_on, a_variable, answers, by_hand, by_the_model, stands, undo,
};
use a_model_beside::held::{a_model_on, double_click_the_row, fold_the_history, held, is_marked};
use a_model_beside::{
    BLOCK, ON_THE_TOP, OVER_THE_FRONT, a_sketch_by_hand, in_the_file, open_on, the_block,
};
use driver::App;
use glam::{DVec2, DVec3};
use larissa_part::history::BlendShape;
use larissa_part::{Hold, Operation, PartDocument, PointRef};
use larissa_sketch::{Corner, CornerCutId, CutPoint, Support, WorkPlane};
use meeting::Meeting;
use serde_json::{Value, json};

const FOLDED: [&str; 6] = [
    "1. Esquisse 1",
    "2. Rectangle",
    "Modèle · 2 actions",
    "3. Extrusion 1",
    "5. Esquisse 2",
    "7. Trait",
];

const WHOLE: [u32; 7] = [1, 2, 3, 4, 5, 6, 7];
const WITHOUT_IT: [u32; 5] = [1, 2, 3, 5, 7];

#[test]
fn a_model_s_work_shows_as_one_block_after_the_step_held() {
    let (test, at) = ("one_block_after_the_step_held", Meeting::new());
    let (mut app, model) = a_model_on(test, &at, the_block());
    let circle =
        |x: f64| -> Value { json!({"sketch": 1, "center": {"x": x, "y": 10.0}, "radius": 4.0}) };
    model.done(&mut app, "hold", json!({"step": "sketch 1"}));
    model.done(&mut app, "draw_circle", circle(10.0));
    let shown = driver::steps_and_blocks(&app);
    let folded = ["1. Esquisse 1", "2. Rectangle", "Modèle · 1 action"];
    assert_eq!(shown[..3], folded);
    a_sketch_by_hand(&mut app);
    driver::open_the_history(&mut app);
    model.done(&mut app, "draw_circle", circle(90.0));
    model.done(&mut app, "release", json!({}));

    assert_eq!(driver::steps_and_blocks(&app), FOLDED[..5]);

    drop(model);
    drop(app);
    let mut app = driver::open_again(test);
    driver::open_the_recent_part(&mut app, "Bloc");
    driver::open_the_history(&mut app);
    assert_eq!(driver::steps_and_blocks(&app), FOLDED[..5], "opened again");
    driver::click_the_block(&mut app, 0);
    driver::click_in_the_history(&mut app, TAKE_BACK);
    assert_eq!(stands(test), [1, 2, 3, 5]);
}

#[test]
fn the_title_says_how_much_and_a_click_unfolds_it() {
    let mut app = open_on("the_title_says_how_much", a_block_drilled());
    assert_eq!(driver::steps_and_blocks(&app), FOLDED);
    assert!(driver::reads(&app, "7 actions"), "those folded are counted");
    assert!(!driver::reads(&app, TAKE_BACK), "on a block folded");

    driver::click_the_block(&mut app, 0);

    let unfolded = [&FOLDED[..3], &["4. Cercle", "6. Cercle"], &FOLDED[3..]].concat();
    assert_eq!(driver::steps_and_blocks(&app), unfolded);
    assert!(driver::reads(&app, TAKE_BACK));
    assert!(!driver::reads(&app, PUT_BACK), "nothing was taken back");
    driver::click_the_block(&mut app, 0);
    assert_eq!(driver::steps_and_blocks(&app), FOLDED);
}

#[test]
fn the_whole_task_goes_and_comes_back_with_a_click() {
    let test = "the_whole_task_goes_and_comes_back";
    let mut app = open_on(test, a_block_drilled());
    driver::click_the_block(&mut app, 0);

    driver::click_in_the_history(&mut app, TAKE_BACK);

    assert_eq!(stands(test), WITHOUT_IT);
    let volume = in_the_file(test, "Bloc").body().volume();
    assert!((volume - the_block().body().volume()).abs() < 1e-3);
    assert_eq!(driver::blocks(&app), ["Modèle · 2 actions"], "it stays");
    assert!(!driver::reads(&app, TAKE_BACK), "nothing is left to take");

    driver::click_in_the_history(&mut app, PUT_BACK);

    assert_eq!(stands(test), WHOLE);
    assert!(driver::reads(&app, TAKE_BACK) && !driver::reads(&app, PUT_BACK));
}

#[test]
fn ctrl_z_is_the_task_s_once_its_block_is_selected() {
    let test = "ctrl_z_is_the_task_s";
    let mut app = open_on(test, a_block_drilled());
    driver::click_the_block(&mut app, 0);

    undo(&mut app);
    assert_eq!(stands(test), WITHOUT_IT);
    driver::click(&mut app, "Rétablir");
    assert_eq!(stands(test), WHOLE, "it stays selected");
    undo(&mut app);
    undo(&mut app);
    assert_eq!(stands(test), [1, 2, 3, 5], "then the user's own");
    driver::click(&mut app, "Rétablir");
    assert_eq!(stands(test), WITHOUT_IT, "which lets go of the block");
    driver::click_in_the_history(&mut app, PUT_BACK);
    assert_eq!(stands(test), WHOLE, "put back all the same");
}

#[test]
fn ctrl_z_is_the_user_s_with_no_block_selected() {
    type LetsGo = fn(&mut App);
    let ways: [(&str, LetsGo); 7] = [
        ("never_selected", |_| {}),
        ("folded_again", |app| {
            driver::click_the_block(app, 0);
            driver::click_the_block(app, 0);
        }),
        ("escape", |app| {
            driver::click_the_block(app, 0);
            driver::press(app, egui::Key::Escape);
        }),
        ("the_drawing", |app| {
            driver::click_the_block(app, 0);
            driver::click_at_world_point(app, ON_THE_TOP);
        }),
        ("a_line", |app| {
            driver::click_the_block(app, 0);
            driver::click_in_the_history(app, FOLDED[5]);
        }),
        ("the_history_folded", |app| {
            driver::click_the_block(app, 0);
            fold_the_history(app);
        }),
        ("the_panel_shut", |app| {
            driver::click_the_block(app, 0);
            driver::click_the_button(app, "Pièce");
        }),
    ];
    for (way, lets_go) in ways {
        let test = format!("ctrl_z_is_the_user_s_{way}");
        let mut app = open_on(&test, a_block_drilled());
        lets_go(&mut app);

        undo(&mut app);

        assert_eq!(stands(&test), [1, 2, 3, 4, 5, 6], "{way}");
        driver::click(&mut app, "Rétablir");
        assert_eq!(stands(&test), WHOLE, "{way}");
    }
}

/// The user's line in sketch 2, 7, by its end and a place on it.
const ITS_END: DVec2 = DVec2::new(150.0, -20.0);
const ON_IT: DVec2 = DVec2::new(60.0, -20.0);

/// Of « Bloc », the model's block and what the user has besides: a variable
/// and a chamfer over the right side, 8 and 9.
fn a_block_and_more() -> PartDocument {
    let mut part = a_block_drilled();
    let is_over_the_right = |point: &DVec3| point.x == BLOCK.x && point.z == BLOCK.z;
    let mut edges = part.body().drawn_edges().into_iter();
    let edge = edges.find(|edge| edge.points.iter().all(is_over_the_right));
    let chamfer = Operation::Blend {
        edges: vec![edge.expect("the edge over the right side").name],
        shape: BlendShape::Chamfer,
        size: 2.0.into(),
    };
    by_hand(&mut part, a_variable("largeur"));
    by_hand(&mut part, chamfer);
    part
}

fn open_its_sketch(app: &mut App) {
    double_click_the_row(app, "Esquisse 2");
    assert!(driver::a_sketch_is_open(app), "the fixture");
    driver::click(app, "Sélection (S)");
    driver::open_the_history(app);
}

fn drags(app: &mut App, from: DVec2, to: DVec2) {
    let [from, to] = [from, to].map(|at| driver::sketch_point_on_screen(app, at));
    driver::drag_and_drop(app, from, to);
}

type Door = fn(&mut App);

/// Each door by which the user records something: what is made ready, then,
/// the block being selected, what records it without a click on the drawing.
const DOORS: [(&str, Door, Door); 9] = [
    ("an_end_dragged", open_its_sketch, |app| {
        drags(app, ITS_END, ITS_END + DVec2::new(-30.0, 25.0));
    }),
    ("a_line_dragged", open_its_sketch, |app| {
        drags(app, ON_IT, ON_IT + DVec2::new(10.0, 30.0));
    }),
    (
        "a_dimension_typed",
        |app| {
            open_its_sketch(app);
            driver::pick_the_dimension_tool(app);
            driver::click_at_sketch_point(app, ON_IT);
            driver::click_at_sketch_point(app, ON_IT + DVec2::new(0.0, -45.0));
            let fields = driver::fields(app);
            assert!(fields.contains(&"300".to_string()), "{fields:?}");
        },
        |app| {
            driver::type_over(app, "300", "250");
            driver::press(app, egui::Key::Enter);
        },
    ),
    ("a_line_deleted", open_its_sketch, |app| {
        driver::press_with_command(app, egui::Key::A);
        driver::hover_at_sketch_point(app, ON_IT + DVec2::new(0.0, -45.0));
        driver::press(app, egui::Key::Delete);
    }),
    (
        "a_variable_added",
        |app| driver::click_the_button(app, "Variables"),
        |app| {
            driver::type_into(app, "nom", "hauteur");
            driver::type_into(app, "formule", "12");
            driver::click_exactly(app, "Ajouter");
        },
    ),
    (
        "a_variable_changed",
        |app| driver::click_the_button(app, "Variables"),
        |app| {
            driver::type_over(app, "7", "9");
            driver::press(app, egui::Key::Enter);
        },
    ),
    (
        "a_variable_retired",
        |app| driver::click_the_button(app, "Variables"),
        |app| driver::click_exactly(app, "Retirer"),
    ),
    (
        "a_panel_validated",
        |app| {
            driver::click_exactly(app, "Extrusion");
            driver::click_exactly(app, "Chanfrein");
            driver::click_at_world_point(app, OVER_THE_FRONT);
            assert_eq!(app.state().the_edges_chosen().len(), 1, "the fixture");
            driver::type_beside(app, "Distance :", "3");
        },
        |app| driver::click(app, "Appliquer"),
    ),
    (
        "a_step_edited_from_the_list",
        |app| {
            // The line it stands at, clicked for the list to be rolled to it.
            driver::click_in_the_history(app, "9. Arête chanfreinée");
            driver::right_click(app, "9. Arête chanfreinée");
            driver::click_the_button(app, "Modifier le chanfrein");
            driver::type_beside(app, "Distance :", "4");
        },
        |app| driver::click(app, "Appliquer"),
    ),
];

#[test]
fn whatever_the_user_records_lets_go_of_the_block() {
    let mut wrong = Vec::new();
    for (door, made_ready, records) in DOORS {
        let test = format!("records_{door}");
        let mut app = open_on(&test, a_block_and_more());
        made_ready(&mut app);
        let before = stands(&test);
        driver::click_the_block(&mut app, 0);
        records(&mut app);
        let recorded = stands(&test);
        // A size typed takes the place of the one laid as it was put down.
        assert!(
            recorded.last() > before.last(),
            "{door} records something: {recorded:?}"
        );
        assert!(recorded.starts_with(&[1, 2, 3, 4, 5, 6, 7, 8, 9]), "{door}");

        undo(&mut app);

        let left = stands(&test);
        if left != recorded[..recorded.len() - 1] {
            wrong.push(format!("{door}: Ctrl+Z left {left:?} of {recorded:?}"));
            continue;
        }
        driver::click(&mut app, "Rétablir");
        assert_eq!(stands(&test), recorded, "{door}, redone");
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn what_a_model_records_leaves_the_block_selected() {
    let (test, at) = ("a_model_records_beside_a_block", Meeting::new());
    let (mut app, model) = a_model_on(test, &at, a_block_drilled());
    driver::click_the_block(&mut app, 0);
    let circle = json!({"sketch": 1, "center": {"x": 50.0, "y": 40.0}, "radius": 3.0});
    model.done(&mut app, "draw_circle", circle);
    assert_eq!(stands(test), [1, 2, 3, 4, 5, 6, 7, 8]);

    undo(&mut app);

    assert_eq!(stands(test), [1, 2, 3, 5, 7, 8], "the task of the block");
}

/// The block; the model holds its sketch and drills it by 4 and, once the user
/// began a sketch, 5, by 6, which it takes back itself.
fn a_block_with_a_piece_undone() -> PartDocument {
    let mut part = the_block();
    let held = part.hold(THE_MODEL, Hold::Step(1));
    held.expect("nothing else is held");
    by_the_model(&mut part, a_circle(0, 20.0, 5.0));
    by_hand(&mut part, a_sketch_on(WorkPlane::XZ));
    by_the_model(&mut part, a_circle(0, 80.0, 8.0));
    let mut copy = part.copy_to_work_on_as(THE_MODEL);
    assert!(copy.undo(), "the model undoes its second circle");
    copy.take_holds_of(&part);
    copy.release(THE_MODEL);
    copy
}

#[test]
fn a_click_on_the_line_the_part_stands_at_changes_nothing() {
    let test = "a_click_on_the_current_line";
    let mut app = open_on(test, a_block_with_a_piece_undone());
    assert_eq!(stands(test), [1, 2, 3, 4, 5], "the fixture");

    driver::click_in_the_history(&mut app, "5. Esquisse 2");

    assert_eq!(stands(test), [1, 2, 3, 4, 5]);
}

#[test]
fn a_piece_the_model_had_undone_stays_out_with_its_block() {
    let test = "a_piece_undone_stays_out";
    let mut app = open_on(test, a_block_with_a_piece_undone());
    driver::click_the_block(&mut app, 0);
    driver::click_in_the_history(&mut app, TAKE_BACK);
    assert_eq!(stands(test), [1, 2, 3, 5]);

    for (line, left) in [
        ("5. Esquisse 2", &[1, 2, 3, 5][..]),
        ("6. Cercle", &[1, 2]),
        ("5. Esquisse 2", &[1, 2, 3, 5]),
    ] {
        driver::click_in_the_history(&mut app, line);
        assert_eq!(stands(test), left, "a click on {line}");
    }
    driver::click_in_the_history(&mut app, PUT_BACK);
    assert_eq!(stands(test), [1, 2, 3, 4, 5], "as it was");
}

#[test]
fn a_block_put_out_of_sight_is_not_selected_once_seen_again() {
    let test = "a_block_put_out_of_sight";
    let mut app = open_on(test, a_block_drilled());
    driver::click_the_block(&mut app, 0);
    fold_the_history(&mut app);
    driver::open_the_history(&mut app);

    undo(&mut app);

    assert_eq!(stands(test), [1, 2, 3, 4, 5, 6], "the user's own");
}

#[test]
fn a_folded_block_says_it_is_held() {
    let at = Meeting::new();
    let (mut app, model) = a_model_on("a_folded_block_is_held", &at, a_block_drilled());
    let title = FOLDED[2];
    assert!(!is_marked(&app, title), "nothing is held");
    model.done(&mut app, "hold", json!({"step": "sketch 2"}));
    assert!(!is_marked(&app, title), "another step is held");
    model.done(&mut app, "hold", json!({"step": "sketch 1"}));
    assert!(is_marked(&app, title), "the step it follows is held");
    model.done(&mut app, "release", json!({}));
    assert!(!is_marked(&app, title), "released");

    let (test, at) = ("a_folded_block_a_step_of_it_held", Meeting::new());
    let (mut app, model) = a_model_on(test, &at, a_rectangle_of_the_model_s());
    model.done(&mut app, "hold", json!({"step": "sketch 2"}));
    assert_eq!(driver::blocks(&app), ["Modèle · 2 actions"]);
    assert!(
        is_marked(&app, "Modèle · 2 actions"),
        "a step of it is held"
    );
}

#[test]
fn what_an_unfolded_block_holds_is_set_in_from_its_title() {
    let mut app = open_on("a_block_is_set_in", a_block_drilled());
    driver::click_the_block(&mut app, 0);
    let left = |app: &App, name: &str| {
        let row = driver::the_row(app, name);
        row.unwrap_or_else(|| panic!("no « {name} »")).rect().left()
    };
    let title = left(&app, FOLDED[2]);
    for beside in [FOLDED[1], FOLDED[3]] {
        assert!(left(&app, beside) <= title, "{beside} is not of the block");
    }
    for inside in [TAKE_BACK, "4. Cercle", "6. Cercle"] {
        let by = left(&app, inside) - title;
        assert!(by > 0.0, "{inside} is set in by {by}");
    }
    driver::click_in_the_history(&mut app, TAKE_BACK);
    assert!(left(&app, PUT_BACK) > title, "{PUT_BACK}");
}

#[test]
fn a_task_held_is_asked_for_first() {
    type Asks = fn(&mut App);
    let ways: [(&str, Asks); 2] = [
        ("the_button", |app| {
            driver::click_in_the_history(app, TAKE_BACK)
        }),
        ("ctrl_z", undo),
    ];
    for (way, asks) in ways {
        let (test, at) = (format!("a_task_held_{way}"), Meeting::new());
        let (mut app, model) = a_model_on(&test, &at, the_block());
        model.done(&mut app, "hold", json!({"step": "sketch 1"}));
        let circle = json!({"sketch": 1, "center": {"x": 10.0, "y": 10.0}, "radius": 4.0});
        model.done(&mut app, "draw_circle", circle.clone());
        driver::click_the_block(&mut app, 0);

        asks(&mut app);
        answers(&mut app, "Laisser continuer");
        assert_eq!(stands(&test), [1, 2, 3, 4], "{way}");
        assert_eq!(held(&app), ["l'esquisse 1"], "{way}");

        asks(&mut app);
        answers(&mut app, "Interrompre");
        assert_eq!(stands(&test), [1, 2, 3], "{way}");
        assert!(held(&app).is_empty(), "{way}");
        assert!(driver::reads(&app, PUT_BACK), "{way}");
        let said = model.refused(&mut app, "draw_circle", circle);
        for word in ["the user", "sketch 1", "undone: step 4: circle"] {
            assert!(said.contains(word), "{way}, « {word} »: {said}");
        }
    }
}

#[test]
fn a_name_taken_since_keeps_it_out_and_says_so() {
    let test = "a_name_taken_since";
    let mut part = the_block();
    by_the_model(&mut part, a_variable("largeur"));
    let task = part.history.tasks()[0].operations.iter().copied().collect();
    part.take_back(&task).expect("nothing rests on it");
    by_hand(&mut part, a_variable("largeur"));
    let mut app = open_on(test, part);
    driver::click_the_block(&mut app, 0);

    driver::click_in_the_history(&mut app, PUT_BACK);

    let said = "Impossible de remettre : une autre variable s'appelle « largeur » maintenant";
    assert!(driver::reads(&app, said), "{:?}", driver::said(&app));
    assert_eq!(stands(test), [1, 2, 3, 5]);
}

#[test]
fn a_click_on_a_line_keeps_what_is_shown_above_it() {
    let test = "a_click_across_a_block";
    let mut app = open_on(test, a_block_drilled());
    for (line, left) in [
        ("3. Extrusion 1", &[1, 2, 3, 4, 6][..]),
        ("2. Rectangle", &[1, 2]),
        ("7. Trait", &WHOLE),
    ] {
        driver::click_in_the_history(&mut app, line);
        assert_eq!(stands(test), left, "a click on {line}");
    }
    driver::click_the_block(&mut app, 0);
    driver::click_in_the_history(&mut app, "4. Cercle");
    assert_eq!(stands(test), [1, 2, 4], "in the block");
    driver::click_in_the_history(&mut app, "7. Trait");
    driver::click_in_the_history(&mut app, TAKE_BACK);

    for (line, left) in [("2. Rectangle", &[1, 2][..]), ("7. Trait", &WITHOUT_IT)] {
        driver::click_in_the_history(&mut app, line);
        assert_eq!(stands(test), left, "taken back, a click on {line}");
    }
    assert!(driver::reads(&app, PUT_BACK));
}

fn a_rectangle(sketch: usize, low: DVec2, high: DVec2) -> Operation {
    Operation::AddRectangle {
        sketch,
        corner: PointRef::New(low),
        opposite: PointRef::New(high),
        construction: false,
    }
}

/// Whose each step in effect in the file is, after the three of the block.
fn authors(test: &str) -> Vec<&'static str> {
    let part = in_the_file(test, "Bloc");
    let places = part.history.in_effect().skip(3).map(|(place, _)| place);
    places
        .map(|place| match part.history.is_by_a_model(place) {
            true => "model",
            false => "user",
        })
        .collect()
}

#[test]
fn a_size_typed_in_a_sketch_of_the_model_s_is_what_ctrl_z_takes_back() {
    let test = "a_size_in_a_sketch_of_the_model_s";
    let mut part = the_block();
    by_the_model(&mut part, a_sketch_on(WorkPlane::XZ));
    by_the_model(&mut part, a_line(1));
    let mut app = open_on(test, part);
    let (_, made_ready, types) = DOORS[2];
    made_ready(&mut app);
    types(&mut app);
    // Put down with what the line measures, then typed.
    let both = ["model", "model", "user", "user"];
    assert_eq!(authors(test), both);
    let length = |test: &str| {
        let part = in_the_file(test, "Bloc");
        let sizes = part.sketches()[1].dimensions();
        sizes.first().map(|size| size.value.round())
    };
    assert_eq!(length(test), Some(250.0), "the fixture");

    for (left, still) in [(Some(300.0), &both[..3]), (None, &both[..2])] {
        undo(&mut app);
        assert_eq!(length(test), left, "undone");
        assert_eq!(authors(test), still, "undone");
    }
    for back in [300.0, 250.0] {
        driver::click(&mut app, "Rétablir");
        assert_eq!(length(test), Some(back), "redone");
    }
    assert_eq!(authors(test), both);
}

#[test]
fn a_size_from_a_point_the_model_hung_on_a_cut_is_the_user_s() {
    let test = "a_size_from_a_point_the_model_hung";
    let (low, high) = (DVec2::new(20.0, -60.0), DVec2::new(80.0, -20.0));
    let centre = high - DVec2::splat(10.0);
    let mut part = the_block();
    by_hand(&mut part, a_sketch_on(WorkPlane::XZ));
    by_hand(&mut part, a_rectangle(1, low, high));
    let mut points = part.sketches()[1].live_points();
    let corner = points.find(|(_, at)| at.distance(high) < 1e-6);
    let corner = Corner::At(corner.expect("the corner").0);
    drop(points);
    let rounded = Operation::Fillet {
        sketch: 1,
        corners: vec![corner],
        radius: 10.0.into(),
        construction: false,
    };
    by_hand(&mut part, rounded);
    let hung = Operation::AddPoint {
        sketch: 1,
        position: centre,
        on: vec![Support::CutPoint(CornerCutId(0), CutPoint::Centre)],
    };
    by_the_model(&mut part, hung);
    let mut app = open_on(test, part);
    open_its_sketch(&mut app);
    driver::pick_the_dimension_tool(&mut app);
    for at in [centre, low, DVec2::new(0.0, -10.0)] {
        driver::click_at_sketch_point(&mut app, at);
    }
    driver::press(&mut app, egui::Key::Enter);
    let sizes = |test: &str| in_the_file(test, "Bloc").sketches()[1].dimensions().len();
    assert_eq!(sizes(test), 1, "the fixture");

    assert_eq!(authors(test), ["user", "user", "user", "model", "user"]);
    undo(&mut app);
    assert_eq!(sizes(test), 0, "the user's own");
    assert_eq!(authors(test), ["user", "user", "user", "model"]);
}
