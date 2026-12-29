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

use a_model_beside::a_sketch_of_the_model_s;
use a_model_beside::held::{a_model_on, click_near, the_part};
use egui_kittest::kittest::NodeT as _;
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
