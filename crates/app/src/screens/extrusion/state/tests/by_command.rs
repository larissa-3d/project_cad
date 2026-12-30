//! What a model's `change_extrusion` leaves in a part is what the panel
//! reopened on the step leaves: the same last step, and the same matter.
//!
//! Here rather than in `crates/app/tests/`, beside the commands compared with
//! the tools through the whole application: only an alert reopens an extrusion
//! on screen, and a step that has one is no plain change.
//!
//! - another distance, the areas and the mode left alone:
//!   `a_distance_changed_by_command_is_that_of_the_panel_reopened`

use larissa_mcp::{Command, Session};
use larissa_part::{InMemoryFiles, Operation, PartDocument};
use serde_json::{Value, json};

use super::super::{ExtrusionState, apply_extrusion};
use crate::lang::Catalogue;

fn ask(session: &mut Session<InMemoryFiles>, name: &str, arguments: Value) {
    let command = Command::read(name, arguments).unwrap_or_else(|said| panic!("{name}: {said}"));
    session
        .carry_out(command)
        .unwrap_or_else(|said| panic!("{name} was refused: {said}"));
}

#[test]
fn a_distance_changed_by_command_is_that_of_the_panel_reopened() {
    let mut session = Session::new(
        InMemoryFiles::default(),
        chrono::Utc::now,
        Some("/parts".into()),
    );
    ask(&mut session, "create_part", json!({"name": "Bloc"}));
    ask(&mut session, "start_sketch", json!({"plane": "xy"}));
    ask(
        &mut session,
        "draw_rectangle",
        json!({
            "sketch": 1, "corner": {"x": 0.0, "y": 0.0}, "opposite": {"x": 40.0, "y": 30.0},
        }),
    );
    ask(
        &mut session,
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
    );

    let mut by_hand: PartDocument = session.document().expect("a part is open").clone();
    let mut panel = ExtrusionState::reopened(&by_hand, 2).expect("the extrusion reopens");
    panel.distance_input = "25".to_string();
    let applied = apply_extrusion(&mut by_hand, &mut panel, &mut None, &Catalogue::french());
    assert!(applied, "the panel changed nothing");
    assert!(
        matches!(
            by_hand
                .history
                .in_effect()
                .map(|(_, operation)| operation)
                .last(),
            Some(Operation::EditMatter { .. })
        ),
        "the panel left no change of the step"
    );

    ask(
        &mut session,
        "change_extrusion",
        json!({"step": 3, "distance": 25.0}),
    );

    let by_command = session.document().expect("a part is open");
    assert_eq!(
        by_hand
            .history
            .in_effect()
            .map(|(_, operation)| operation)
            .collect::<Vec<_>>(),
        by_command
            .history
            .in_effect()
            .map(|(_, operation)| operation)
            .collect::<Vec<_>>()
    );
    assert!((by_command.body().volume() - 30000.0).abs() < 1e-6);
    assert_eq!(by_hand.body().volume(), by_command.body().volume());
}
