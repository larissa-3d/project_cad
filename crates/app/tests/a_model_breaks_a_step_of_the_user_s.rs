//! Slice 3 of #1370, its criterion "When the model's change breaks a later step
//! of the user's, the application says so and the model is told". The whole
//! transcription is in `a_model_holds_a_step_on_the_screen.rs`.
//!
//! The sentence floats over the view until « Montrer » is clicked, which lights
//! the row of the step as the « Montrer » of an alert does. The alert of the
//! title bar stays: it says what is wrong, and this who did it.
//!
//! - `a_step_of_the_user_s_broken_by_the_model_is_said_and_shown`: and once; a
//!   step broken already is not said again
//! - `a_step_of_its_own_that_the_model_breaks_is_its_own_affair`
//! - `the_pills_and_what_stands_over_the_view_never_meet`: this one and those of
//!   what is held, against « Extruder l'esquisse », the orientation cube, « Vue
//!   d'origine », the view bar and one another, in half a screen and wider; the
//!   cube, which no reader of the screen is told of, where the settings lay it
//!
//! The sentences, in `lang/fr.json`, `{what}` as the tree names it, several
//! after commas:
//! ```text
//! hold.broke            Le modèle a cassé {what}
//! hold.show             Montrer
//! ```

mod a_model_beside;
mod driver;
mod meeting;

use a_model_beside::held::{
    HOLDS, STOP, TAKE_BACK, a_model_on, click_near, held, over_the_view, the_part,
};
use a_model_beside::{AModel, a_sketch_of_the_model_s};
use egui_kittest::kittest::NodeT as _;
use larissa_prefs::config::ViewportConfig;
use meeting::Meeting;
use serde_json::json;

const BROKE: &str = "Le modèle a cassé Extrusion 2";

fn is_lit(app: &driver::App, row: &str) -> bool {
    let row = driver::the_row(app, row).expect("a row of the tree");
    row.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

#[test]
fn a_step_of_the_user_s_broken_by_the_model_is_said_and_shown() {
    let at = Meeting::new();
    let (mut app, model) = a_model_on("broken_by_the_model", &at, the_part());
    model.done(&mut app, "hold", json!({"step": "sketch 2"}));

    let erased = json!({"sketch": 2, "of": ["line 1"]});
    let report = model.done(&mut app, "erase", erased);

    let notes = report["notes"].as_array().cloned().unwrap_or_default();
    assert_eq!(notes, [json!({"note": "step_broken", "step": 7})], "told");
    let said = driver::where_it_reads(&app, BROKE)
        .unwrap_or_else(|| panic!("nothing says it: {:?}", driver::said(&app)));
    assert!(driver::stands_inside_the_view(&app, said), "{said:?}");

    assert!(!is_lit(&app, "Extrusion 2"));
    click_near(&mut app, said, "Montrer");
    assert!(is_lit(&app, "Extrusion 2"), "it is not shown");
    assert!(!driver::reads(&app, BROKE), "it is still said");
    model.done(&mut app, "start_sketch", a_sketch_of_the_model_s());
    assert!(!driver::reads(&app, BROKE), "it is said again");
}

#[test]
fn a_step_of_its_own_that_the_model_breaks_is_its_own_affair() {
    let at = Meeting::new();
    let (mut app, model) = a_model_on("broken_its_own", &at, the_part());
    let corners = |y: f64| json!({"x": 400.0 + y, "y": y});
    for (name, arguments) in [
        ("start_sketch", json!({"plane": "xy"})),
        (
            "draw_rectangle",
            json!({"sketch": 4, "corner": corners(0.0), "opposite": corners(20.0)}),
        ),
        (
            "extrude",
            json!({"sketch": 4, "distance": 5.0, "mode": "add"}),
        ),
    ] {
        model.done(&mut app, name, arguments);
    }

    let report = model.done(&mut app, "erase", json!({"sketch": 4, "of": ["line 1"]}));

    let notes = report["notes"].as_array().cloned().unwrap_or_default();
    assert!(
        notes.iter().any(|note| note["note"] == "step_broken"),
        "{report}"
    );
    assert!(
        !driver::says(&app, "Le modèle a cassé"),
        "{:?}",
        driver::said(&app)
    );
}

/// Half the screen of the laptop this was first seen on, and the width most
/// tests open at.
const WINDOWS: [egui::Vec2; 2] = [egui::vec2(756.0, 949.0), egui::vec2(1280.0, 949.0)];

/// How far the frame of what floats over the view reaches past what it holds,
/// at the least, in points.
const FRAME: f32 = 4.0;

fn where_the_cube_stands(app: &driver::App) -> egui::Rect {
    let laid = ViewportConfig::default();
    let size = egui::Vec2::splat(laid.cube_size);
    let corner = driver::canvas(app).right_top();
    let from = corner + egui::vec2(-laid.cube_margin - laid.cube_size, laid.cube_margin);
    egui::Rect::from_min_size(from, size)
}

fn is_of_a_pill(text: &str) -> bool {
    text.starts_with(HOLDS) || text == BROKE || [TAKE_BACK, STOP, "Montrer"].contains(&text)
}

/// What meets a pill in a window of that size, or leaves the view.
fn met(app: &mut driver::App, size: egui::Vec2, (what, pieces): (&str, usize)) -> Vec<String> {
    app.set_size(size);
    app.run();
    let over = over_the_view(app);
    let (pills, mut others): (Vec<_>, Vec<_>) =
        over.into_iter().partition(|(text, _)| is_of_a_pill(text));
    let at = format!("{what}, {} wide", size.x);
    for name in ["Extruder l'esquisse", "Vue d'origine", "Recadrer"] {
        let is_there = others.iter().any(|(text, _)| text.starts_with(name));
        assert!(is_there, "{at}: the fixture shows « {name} »: {others:?}");
    }
    others.push(("the cube".to_string(), where_the_cube_stands(app)));

    let mut wrong = Vec::new();
    if pills.len() != pieces {
        wrong.push(format!(
            "{at}: {} of {pieces} pieces: {pills:?}",
            pills.len()
        ));
    }
    for (rank, (text, piece)) in pills.iter().enumerate() {
        let framed = piece.expand(FRAME);
        if !driver::stands_inside_the_view(app, framed) {
            wrong.push(format!("{at}: « {text} » leaves the view, {piece:?}"));
        }
        let beside = others.iter().filter(|(_, other)| framed.intersects(*other));
        let under = pills[rank + 1..].iter();
        let under = under.filter(|(_, other)| piece.intersects(*other));
        for (other, _) in beside.chain(under) {
            wrong.push(format!("{at}: « {text} » meets « {other} »"));
        }
    }
    wrong
}

#[test]
fn the_pills_and_what_stands_over_the_view_never_meet() {
    let at = Meeting::new();
    let (mut app, model) = a_model_on("the_pills_meet_nothing", &at, the_part());
    let mut wrong = Vec::new();
    let mut look = |app: &mut driver::App, what: (&str, usize)| {
        for size in WINDOWS {
            wrong.extend(met(app, size, what));
        }
    };

    model.done(&mut app, "hold", json!({"step": "sketch 2"}));
    look(&mut app, ("one model", 3));

    let another = AModel::at_work_on_the_screen(&mut app, &at);
    another.done(&mut app, "hold", json!({"step": "sketch 3"}));
    assert_eq!(held(&app), ["l'esquisse 2", "l'esquisse 3"]);
    look(&mut app, ("two models", 5));

    let erased = json!({"sketch": 2, "of": ["line 1"]});
    model.done(&mut app, "erase", erased);
    look(&mut app, ("two models and a broken step", 7));

    another.done(&mut app, "release", json!({}));
    look(&mut app, ("a broken step", 5));

    assert!(wrong.is_empty(), "\n  {}", wrong.join("\n  "));
}
