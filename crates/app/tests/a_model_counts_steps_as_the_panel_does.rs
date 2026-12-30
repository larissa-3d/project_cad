//! The number a model is told a step by is the number the history panel shows
//! its line under, in the very same file, opened in the application: a section
//! and a change of a circular pattern take no line and shift no number.
//!
//! The sibling of `a_model_raises_what_the_tools_raise.rs`; what the numbers are
//! used for is held in `crates/mcp/tests/step_numbers.rs`.
//!
//! - `a_step_has_the_number_of_its_line_in_the_history_panel`

mod driver;

use larissa_app::adapters::files::DiskFiles;
use larissa_mcp::{Command, Session};
use serde_json::{Value, json};

fn ask(session: &mut Session<DiskFiles>, name: &str, arguments: Value) -> Value {
    let command = Command::read(name, arguments).unwrap_or_else(|said| panic!("{name}: {said}"));
    session
        .carry_out(command)
        .unwrap_or_else(|said| panic!("{name} was refused: {said}"))
        .answer
        .unwrap_or_default()
}

fn at(x: f64, y: f64) -> Value {
    json!({"x": x, "y": y})
}

#[test]
fn a_step_has_the_number_of_its_line_in_the_history_panel() {
    let mut told = Value::Null;
    let mut app = driver::open_given("a_step_has_the_number", "Bracket.lpart", |path| {
        let folder = path.parent().expect("a folder holds the part");
        let mut session = Session::new(DiskFiles, chrono::Utc::now, Some(folder.into()));
        ask(&mut session, "create_part", json!({"name": "Bracket"}));
        ask(&mut session, "start_sketch", json!({"plane": "xy"}));
        ask(
            &mut session,
            "draw_circle",
            json!({"sketch": 1, "center": at(50.0, 0.0), "radius": 5.0}),
        );
        ask(
            &mut session,
            "circular_pattern",
            json!({
                "sketch": 1, "elements": ["circle 1"], "centre": "origin",
                "count": 2, "angle_between": 90.0,
            }),
        );
        ask(
            &mut session,
            "change_circular_pattern",
            json!({"step": 3, "count": 3}),
        );
        ask(
            &mut session,
            "extrude",
            json!({
                "sketch": 1, "areas": [at(50.0, 0.0)], "distance": 10.0, "mode": "add",
            }),
        );
        ask(&mut session, "save_section", json!({"plane": "xy"}));
        ask(&mut session, "start_sketch", json!({"section": 1}));
        told = ask(&mut session, "describe_part", json!({}))["steps"].clone();
    });
    driver::hold_the_canvas(&mut app);
    driver::open_the_history(&mut app);
    driver::unfold_the_blocks(&mut app);

    let of_the_model: Vec<(u64, &str)> = told
        .as_array()
        .expect("a list of steps")
        .iter()
        .map(|step| {
            (
                step["step"].as_u64().expect("a number"),
                step["kind"].as_str().expect("a kind"),
            )
        })
        .collect();
    let of_the_panel: Vec<(u64, &str)> = driver::steps(&app)
        .iter()
        .map(|line| {
            let (number, name) = line.split_once(". ").expect("a number, then a name");
            let kind = match name {
                "Esquisse 1" | "Esquisse 2" => "sketch",
                "Cercle" => "circle",
                "Réseau circulaire" => "circular_pattern",
                "Extrusion 1" => "extrude",
                other => panic!("the panel names a line « {other} »"),
            };
            (number.parse().expect("a number"), kind)
        })
        .collect();
    assert_eq!(of_the_panel.len(), 5, "{of_the_panel:?}");
    assert_eq!(of_the_model, of_the_panel);
}
