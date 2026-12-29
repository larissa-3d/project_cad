//! Every command that changes a part is refused on a file another program
//! wrote, before anything else is looked at: the sentence says it is a
//! `reference`, and on a STEP file that `make_import_editable` makes a part of
//! it. The file is left as it was, byte for byte.
//!
//! The commands are listed whole below, each with arguments it takes; one
//! added to the application and not listed fails the test until someone says on
//! which side it stands.
//!
//! - `every_command_is_known_to_change_a_part_or_not`
//! - `every_command_that_changes_a_part_is_refused_on_a_reference`

mod a_model_at_work;

use std::collections::BTreeSet;

use a_model_at_work::imports::{a_step_file_open, an_stl_file_open};
use a_model_at_work::{at, line};
use larissa_mcp::Command;
use serde_json::{Value, json};

/// Reading, measuring, letting go of what is held, and what is done to files
/// rather than to the part.
const CHANGES_NO_PART: [&str; 15] = [
    "release",
    "read_selection",
    "read_part",
    "look_at_part",
    "create_part",
    "open_part",
    "make_import_editable",
    "list_parts",
    "describe_part",
    "describe_body",
    "describe_sketch",
    "describe_variables",
    "measure",
    "export_step",
    "export_stl",
];

fn what_changes_a_part() -> Vec<(&'static str, Value)> {
    let on = |rest: Value| {
        let mut asked = rest;
        asked["sketch"] = json!(1);
        asked
    };
    let (a, b, c) = (at(0.0, 0.0), at(10.0, 0.0), at(10.0, 10.0));
    vec![
        ("start_sketch", json!({"plane": "xy"})),
        ("draw_point", on(json!({"at": c}))),
        ("draw_line", line((0.0, 0.0), (10.0, 0.0))),
        ("draw_symmetric_line", on(json!({"middle": a, "end": b}))),
        ("draw_rectangle", on(json!({"corner": a, "opposite": c}))),
        ("draw_circle", on(json!({"center": a, "radius": 5.0}))),
        ("draw_circle_through", on(json!({"points": [a, b, c]}))),
        (
            "draw_tangent_circle",
            on(json!({"tangent_to": ["line 1", "line 2"], "near": c, "radius": 1.0})),
        ),
        (
            "draw_arc",
            on(json!({"center": a, "start": b, "end": at(0.0, 10.0)})),
        ),
        (
            "draw_arc_through",
            on(json!({"from": a, "to": b, "through": at(5.0, 5.0)})),
        ),
        (
            "draw_ellipse",
            on(json!({"center": a, "first_end": b, "reach": at(0.0, 5.0)})),
        ),
        (
            "draw_half_ellipse",
            on(json!({"first_from": a, "first_to": b, "rise": at(5.0, 5.0)})),
        ),
        ("set_dimension", on(json!({"of": ["line 1"], "value": 5.0}))),
        (
            "move_dimension",
            on(json!({"dimension": "dimension 1", "at": a})),
        ),
        ("add_rule", on(json!({"rule": "fixed", "of": ["line 1"]}))),
        (
            "merge_points",
            on(json!({"kept": "point 1", "dropped": "point 2"})),
        ),
        ("trim", on(json!({"of": "line 1", "at": b}))),
        ("split", on(json!({"at": b}))),
        (
            "fillet_corners",
            on(json!({"corners": ["point 1"], "radius": 1.0})),
        ),
        (
            "chamfer_corners",
            on(json!({"corners": ["point 1"], "distance": 1.0})),
        ),
        (
            "change_corner_cut",
            on(json!({"cut": "cut 1", "radius": 1.0})),
        ),
        ("remove_corner_cuts", on(json!({"cuts": ["cut 1"]}))),
        ("swap_chamfer_sides", on(json!({"cut": "cut 1"}))),
        (
            "mirror",
            on(json!({"elements": ["line 1"], "axis": "x axis"})),
        ),
        (
            "circular_pattern",
            on(json!({
                "elements": ["line 1"], "centre": "origin", "count": 3, "angle_between": 90.0,
            })),
        ),
        (
            "rectangular_pattern",
            on(json!({
                "elements": ["line 1"], "direction": "x axis",
                "along": {"count": 2, "step": 10.0},
            })),
        ),
        ("change_circular_pattern", json!({"step": 1, "count": 4})),
        ("move_point", on(json!({"point": "point 1", "to": c}))),
        (
            "move_elements",
            on(json!({"elements": ["line 1"], "by": c})),
        ),
        ("move_line", on(json!({"line": "line 1", "by": c}))),
        (
            "turn_elements",
            on(json!({"elements": ["line 1"], "about": a, "angle": 10.0})),
        ),
        (
            "resize_curve",
            on(json!({"curve": "circle 1", "reach": 4.0})),
        ),
        ("erase", on(json!({"of": ["line 1"]}))),
        ("extrude", on(json!({"distance": 5.0, "mode": "add"}))),
        (
            "revolve",
            on(json!({"axis": "x axis", "angle": 90.0, "mode": "add"})),
        ),
        (
            "blend_edges",
            json!({"edges": ["edge 1"], "shape": "fillet", "size": 1.0}),
        ),
        ("change_extrusion", json!({"step": 1, "distance": 5.0})),
        ("change_revolution", json!({"step": 1, "angle": 5.0})),
        ("change_edge_blend", json!({"step": 1, "size": 5.0})),
        ("save_section", json!({"plane": "xy"})),
        ("change_section", json!({"section": 1, "distance": 1.0})),
        ("delete_section", json!({"section": 1})),
        ("set_variable", json!({"name": "width", "value": 5.0})),
        (
            "rename_variable",
            json!({"name": "width", "new_name": "span"}),
        ),
        ("delete_variable", json!({"name": "width"})),
        ("undo", json!({})),
        ("redo", json!({})),
        ("go_back_to_step", json!({"step": 1})),
        ("compact_history", json!({})),
        ("hold", json!({"whole_part": true})),
    ]
}

#[test]
fn every_command_is_known_to_change_a_part_or_not() {
    let tools = Command::tools();
    let there: BTreeSet<&str> = tools.iter().map(|tool| tool.name).collect();
    let known: BTreeSet<&str> = what_changes_a_part()
        .iter()
        .map(|(name, _)| *name)
        .chain(CHANGES_NO_PART)
        .collect();
    assert_eq!(there, known);
}

#[test]
fn every_command_that_changes_a_part_is_refused_on_a_reference() {
    let mut step = a_step_file_open();
    let mut stl = an_stl_file_open();
    let mut otherwise = Vec::new();
    for (name, arguments) in what_changes_a_part() {
        let said = step.refused(name, arguments.clone());
        if !(said.contains("reference") && said.contains("make_import_editable")) {
            otherwise.push(format!("{name} on a STEP file: {said}"));
        }
        let said = stl.refused(name, arguments);
        if !said.contains("reference") {
            otherwise.push(format!("{name} on an STL file: {said}"));
        }
    }
    assert!(otherwise.is_empty(), "{}", otherwise.join("\n"));
}
