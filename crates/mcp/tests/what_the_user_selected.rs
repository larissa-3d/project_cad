//! Slice 2 of #1369: "this face" is the face selected. `selected` is a name
//! like another wherever a command takes that of a face, an edge, a corner or
//! something of a sketch, and `read_selection {}` tells what it is, in the names
//! every command takes.
//!
//! ```text
//! pub enum Selected {                    // Clone, Debug, Default, PartialEq
//!     #[default]
//!     Nothing,
//!     OfThePart(Vec<Thing>),             // faces, edges, corners, in the order picked
//!     InASketch { sketch: usize, of: Vec<larissa_sketch::Selection> },   // rank of the sketch
//! }
//! ```
//!
//! The application hands it to `carry_out_on_the_screen` as it stands; only
//! there is it known, so that names are read on that side. An empty list is
//! nothing selected. `read_selection` answers `{"selected": ["edge 7", ..]}`,
//! with `"sketch": 2` before it for things drawn, by the number shown.
//!
//! In a list `selected` stands for all that is, among other names or alone;
//! where one name goes, for the one thing selected. It is a name of those
//! things alone: a variable may be called so. What is selected is what it is,
//! and never another by the same rank: `change_edge_blend`, whose names are of
//! the part before the step, finds the same edge there.
//!
//! - one command per argument that takes such a name, each held to the same
//!   command given the names —
//!   `selected_stands_for_the_faces_edges_and_corners_picked`,
//!   `selected_stands_for_what_is_picked_in_a_sketch`,
//!   `selected_finds_the_same_edge_before_the_step`
//! - `selected_goes_among_other_names`
//! - `a_variable_may_be_called_selected`
//! - refused in words: nothing selected, of the wrong kind, several where one
//!   goes, in another sketch, no longer there —
//!   `nothing_selected_is_refused_and_says_how_to_select`,
//!   `what_is_of_the_wrong_kind_is_refused_by_its_name`,
//!   `several_selected_where_one_goes_are_refused_by_name`,
//!   `what_is_selected_in_another_sketch_is_refused`,
//!   `what_is_no_longer_there_is_refused`
//! - `read_selection_gives_the_names_every_command_takes`,
//!   `read_selection_tells_the_sketch_and_everything_of_it`,
//!   `a_face_of_the_second_body_of_an_import_is_told_and_measured`
//! - the application closed, or another part on its screen —
//!   `a_part_worked_on_in_its_file_has_nothing_selected`
//! - from the server through to the screen —
//!   `the_selection_is_that_of_the_moment_the_command_arrives`

mod a_model_at_work;
mod an_application_running;

use a_model_at_work::a_drawing::a_rich_sketch;
use a_model_at_work::copies::{a_line_and_a_wall, a_short_line};
use a_model_at_work::corners::two_lines_at_a_corner;
use a_model_at_work::imports::{THE_STEP_FILE, beside_a_file, two_solids_in_step};
use a_model_at_work::matter::{
    a_block, a_block_with_a_sketch_on_top, a_rectangle, body, faces, name_of, number, vector,
};
use a_model_at_work::sections::a_block_with_a_section;
use a_model_at_work::{Model, at, matter};
use an_application_running::picked::{
    arc, circle, corner_at, cut, edge_between, face_looking, in_sketch, length_of, line,
    of_the_part, point, rule,
};
use an_application_running::{
    Drawer, holding, in_a_file, on_the_screen, says, sentence, with_only,
};
use glam::DVec3;
use larissa_mcp::{Command, Done, Refusal, Selected, Thing, carry_out_on_the_screen};
use larissa_part::PartDocument;
use larissa_sketch::Selection;
use serde_json::{Value, json};

fn asked(
    part: &PartDocument,
    selected: &Selected,
    name: &str,
    arguments: Value,
) -> Result<Done, Refusal> {
    let command = Command::read(name, arguments).expect("the command is read");
    let mut drawer = Drawer("the application");
    carry_out_on_the_screen(part, &with_only(selected), command, &mut drawer, || false)
}

fn refused(part: &PartDocument, selected: &Selected, name: &str, arguments: Value) -> String {
    match asked(part, selected, name, arguments) {
        Err(refusal) => refusal.to_string(),
        Ok(done) => panic!("{name} was carried out: {:?}", done.report),
    }
}

/// Holds a command given `selected` to the same one given the names.
fn is_the_same(
    part: &PartDocument,
    selected: &Selected,
    name: &str,
    (with_selected, with_names): (Value, Value),
) -> Done {
    let done = |arguments: Value| {
        asked(part, selected, name, arguments.clone())
            .unwrap_or_else(|refusal| panic!("{name} {arguments}: {refusal}"))
    };
    let expected = done(with_names);
    let answered = done(with_selected);
    assert_eq!(answered.report, expected.report, "{name}");
    let operations = |done: &Done| {
        let part = done.part.as_ref();
        part.map(|part| part.history.operations().to_vec())
    };
    assert_eq!(operations(&answered), operations(&expected), "{name}");
    answered
}

fn read_selection(part: &PartDocument, selected: &Selected) -> Value {
    let told = asked(part, selected, "read_selection", json!({}));
    let told = told.unwrap_or_else(|refusal| panic!("read_selection: {refusal}"));
    assert!(told.part.is_none(), "reading hands back a part");
    told.report.answer.expect("the selection is answered")
}

/// `with(names)` as the model says it, by `selected` and by those names.
fn both(names: &[String], with: impl Fn(Value) -> Value) -> (Value, Value) {
    (with(json!(["selected"])), with(json!(names)))
}

/// The same for an argument that is one name.
fn one(name: &str, with: impl Fn(Value) -> Value) -> (Value, Value) {
    (with(json!("selected")), with(json!(name)))
}

/// Two edges of the top of the block that do not meet, and their names.
fn two_long_edges(model: &mut Model) -> (Vec<Thing>, Vec<String>) {
    let part = model.in_the_file();
    let ends = |y: f64| ([0.0, y, 10.0], [40.0, y, 10.0]);
    let picked = [0.0, 30.0].map(|y| edge_between(&part, ends(y).0, ends(y).1));
    (picked.to_vec(), matter::the_long_top_edges(model).to_vec())
}

#[test]
fn selected_stands_for_the_faces_edges_and_corners_picked() {
    let mut block = a_block_with_a_section();
    let part = block.in_the_file();
    let top = of_the_part(vec![face_looking(&part, DVec3::Z)]);
    let the_top = matter::the_top(&mut block);
    for (name, arguments) in [
        ("start_sketch", one(&the_top, |face| json!({"face": face}))),
        (
            "save_section",
            one(&the_top, |face| json!({"face": face, "distance": -4.0})),
        ),
        (
            "change_section",
            one(
                &the_top,
                |face| json!({"section": 1, "face": face, "distance": -3.0}),
            ),
        ),
        (
            "measure",
            both(std::slice::from_ref(&the_top), |of| json!({"of": of})),
        ),
        (
            "look_at_part",
            both(
                std::slice::from_ref(&the_top),
                |only| json!({"views": ["top"], "only": only}),
            ),
        ),
    ] {
        is_the_same(&part, &top, name, arguments);
    }

    let (edges, names) = two_long_edges(&mut block);
    let blended = is_the_same(
        &part,
        &of_the_part(edges),
        "blend_edges",
        both(
            &names,
            |edges| json!({"edges": edges, "shape": "fillet", "size": 2.0}),
        ),
    );
    let quarter_left = (4.0 - std::f64::consts::PI) * 40.0;
    let left = 12000.0 - 2.0 * quarter_left;
    let volume = blended.part.expect("a part").body().volume();
    assert!((volume - left).abs() < 1e-3, "{volume} mm3, not {left}");

    let corners = [[0.0, 0.0, 10.0], [40.0, 30.0, 0.0]];
    let picked = of_the_part(corners.map(|at| corner_at(&part, at)).to_vec());
    let of = json!({"of": ["selected"]});
    let measured = asked(&part, &picked, "measure", of).expect("it is measured");
    let apart = number(&measured.report.answer.expect("a measure")["distance"]);
    assert!((apart - 2600.0_f64.sqrt()).abs() < 1e-9, "{apart}");
}

type Drawn = (Model, Vec<Selection>, &'static str, (Value, Value));

fn dimensioned() -> Model {
    let mut model = two_lines_at_a_corner();
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40.0}),
    );
    model
}

fn chamfered() -> Model {
    let mut model = two_lines_at_a_corner();
    model.done(
        "chamfer_corners",
        json!({
            "sketch": 1, "corners": ["point 2"],
            "first_distance": 3.0, "second_distance": 6.0,
        }),
    );
    model
}

/// One use of each argument that takes the name of something of a sketch.
fn one_use_of_each_argument() -> Vec<Drawn> {
    let on = |rest: Value| {
        let mut asked = rest;
        asked["sketch"] = json!(1);
        asked
    };
    let of = |names: &[&str], with: &dyn Fn(Value) -> Value| {
        let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
        both(&names, |given| on(with(given)))
    };
    let single = |name: &str, with: &dyn Fn(Value) -> Value| one(name, |given| on(with(given)));
    let rich = || a_rich_sketch().model;
    let corner = two_lines_at_a_corner;
    let mut revolved = a_rectangle();
    revolved.done(
        "revolve",
        json!({"sketch": 1, "axis": "y axis", "angle": 90.0, "mode": "add"}),
    );
    vec![
        (
            corner(),
            vec![line(1)],
            "set_dimension",
            of(&["line 1"], &|of| json!({"of": of, "value": 50.0})),
        ),
        (
            corner(),
            vec![line(1), line(2)],
            "add_rule",
            of(
                &["line 1", "line 2"],
                &|of| json!({"rule": "perpendicular", "of": of}),
            ),
        ),
        (
            rich(),
            vec![point(1)],
            "merge_points",
            single(
                "point 1",
                &|kept| json!({"kept": kept, "dropped": a_rich_sketch().free_point}),
            ),
        ),
        (
            dimensioned(),
            vec![length_of(1)],
            "move_dimension",
            single(
                "dimension 1",
                &|dimension| json!({"dimension": dimension, "at": at(30.0, -25.0)}),
            ),
        ),
        (
            rich(),
            vec![line(1)],
            "trim",
            single("line 1", &|of| json!({"of": of, "at": at(18.0, 16.0)})),
        ),
        (
            corner(),
            vec![point(2)],
            "fillet_corners",
            of(
                &["point 2"],
                &|corners| json!({"corners": corners, "radius": 5.0}),
            ),
        ),
        (
            corner(),
            vec![line(1)],
            "chamfer_corners",
            single(
                "line 1",
                &|side| json!({"corners": [{"between": [side, "line 2"]}], "distance": 4.0}),
            ),
        ),
        (
            chamfered(),
            vec![cut(1)],
            "change_corner_cut",
            single(
                "cut 1",
                &|cut| json!({"cut": cut, "first_distance": 4.0, "second_distance": 5.0}),
            ),
        ),
        (
            chamfered(),
            vec![cut(1)],
            "swap_chamfer_sides",
            single("cut 1", &|cut| json!({"cut": cut})),
        ),
        (
            chamfered(),
            vec![cut(1)],
            "remove_corner_cuts",
            of(&["cut 1"], &|cuts| json!({"cuts": cuts})),
        ),
        (
            a_line_and_a_wall(),
            vec![line(1)],
            "mirror",
            of(
                &["line 1"],
                &|elements| json!({"elements": elements, "axis": "line 2"}),
            ),
        ),
        (
            a_line_and_a_wall(),
            vec![line(2)],
            "mirror",
            single(
                "line 2",
                &|axis| json!({"elements": ["line 1"], "axis": axis}),
            ),
        ),
        (
            a_line_and_a_wall(),
            vec![point(3)],
            "circular_pattern",
            single("point 3", &|centre| {
                json!({
                    "elements": ["line 1"], "centre": centre,
                    "count": 3, "angle_between": 90.0,
                })
            }),
        ),
        (
            a_line_and_a_wall(),
            vec![line(2)],
            "rectangular_pattern",
            single("line 2", &|direction| {
                json!({
                    "elements": ["line 1"], "direction": direction,
                    "along": {"count": 2, "step": 10.0},
                })
            }),
        ),
        (
            corner(),
            vec![point(3)],
            "move_point",
            single(
                "point 3",
                &|point| json!({"point": point, "to": at(60.0, 70.0)}),
            ),
        ),
        (
            corner(),
            vec![line(1)],
            "move_elements",
            of(
                &["line 1"],
                &|elements| json!({"elements": elements, "by": at(0.0, -5.0)}),
            ),
        ),
        (
            corner(),
            vec![line(1)],
            "move_line",
            single("line 1", &|line| json!({"line": line, "by": at(0.0, -5.0)})),
        ),
        (
            a_short_line(),
            vec![line(1)],
            "turn_elements",
            of(
                &["line 1"],
                &|elements| json!({"elements": elements, "about": at(15.0, 5.0), "angle": 30.0}),
            ),
        ),
        (
            rich(),
            vec![circle(1)],
            "resize_curve",
            single("circle 1", &|curve| json!({"curve": curve, "reach": 6.0})),
        ),
        (
            rich(),
            vec![line(3), circle(2), arc(1)],
            "erase",
            of(&["line 3", "circle 2", "arc 1"], &|of| json!({"of": of})),
        ),
        (
            dimensioned(),
            vec![length_of(1)],
            "erase",
            of(&["dimension 1"], &|of| json!({"of": of})),
        ),
        (
            corner(),
            vec![point(3)],
            "draw_line",
            single(
                "point 3",
                &|point| json!({"from": {"point": point}, "to": at(90.0, 60.0)}),
            ),
        ),
        (
            rich(),
            vec![line(1)],
            "draw_point",
            of(
                &["line 1"],
                &|on| json!({"at": {"x": 30.0, "y": 25.0, "on": on}}),
            ),
        ),
        (
            rich(),
            vec![line(1), line(2)],
            "draw_tangent_circle",
            of(
                &["line 1", "line 2"],
                &|lines| json!({"tangent_to": lines, "near": at(50.0, 25.0), "radius": 5.0}),
            ),
        ),
        (
            corner(),
            vec![line(1)],
            "measure",
            of(&["line 1"], &|of| json!({"of": of})),
        ),
        (
            dimensioned(),
            vec![length_of(1)],
            "look_at_part",
            of(
                &["dimension 1"],
                &|only| json!({"views": ["top"], "only": only}),
            ),
        ),
        (
            a_rectangle(),
            vec![line(1)],
            "revolve",
            single(
                "line 1",
                &|axis| json!({"axis": axis, "angle": 90.0, "mode": "add"}),
            ),
        ),
        (
            revolved,
            vec![line(1)],
            "change_revolution",
            one("line 1", |axis| json!({"step": 3, "axis": axis})),
        ),
    ]
}

#[test]
fn selected_stands_for_what_is_picked_in_a_sketch() {
    for (made, picked, name, arguments) in one_use_of_each_argument() {
        is_the_same(&made.in_the_file(), &in_sketch(0, picked), name, arguments);
    }
    let mut patterned = a_line_and_a_wall();
    patterned.done(
        "circular_pattern",
        json!({
            "sketch": 1, "elements": ["line 1"], "centre": "origin",
            "count": 3, "angle_between": 90.0,
        }),
    );
    for (picked, arguments) in [
        (
            point(3),
            one("point 3", |centre| json!({"step": 4, "centre": centre})),
        ),
        (
            line(2),
            both(
                &["line 2".to_string()],
                |elements| json!({"step": 4, "elements": elements}),
            ),
        ),
    ] {
        is_the_same(
            &patterned.in_the_file(),
            &in_sketch(0, vec![picked]),
            "change_circular_pattern",
            arguments,
        );
    }
}

/// The names of the part before a step are not those of the part as it stands:
/// the edge picked keeps none of the numbers it had.
#[test]
fn selected_finds_the_same_edge_before_the_step() {
    let mut block = a_block();
    let ends = ([0.0, 30.0, 10.0], [40.0, 30.0, 10.0]);
    let before = name_of(&matter::edge_between(&body(&mut block), ends.0, ends.1));
    let [first, _] = matter::the_long_top_edges(&mut block);
    block.done(
        "blend_edges",
        json!({"edges": [first], "shape": "fillet", "size": 2.0}),
    );
    let now = name_of(&matter::edge_between(&body(&mut block), ends.0, ends.1));
    assert_ne!(now, before, "the case is not one: the edge kept its number");
    let part = block.in_the_file();
    let picked = of_the_part(vec![edge_between(&part, ends.0, ends.1)]);

    is_the_same(
        &part,
        &picked,
        "change_edge_blend",
        both(&[before], |edges| json!({"step": 4, "edges": edges})),
    );
}

#[test]
fn selected_goes_among_other_names() {
    let mut block = a_block();
    let part = block.in_the_file();
    let (mut edges, names) = two_long_edges(&mut block);
    let picked = of_the_part(vec![edges.remove(1)]);
    let with = |edges: Value| json!({"edges": edges, "shape": "fillet", "size": 2.0});
    is_the_same(
        &part,
        &picked,
        "blend_edges",
        (with(json!([names[0], "selected"])), with(json!(names))),
    );

    let corner = two_lines_at_a_corner().in_the_file();
    let with = |of: Value| json!({"sketch": 1, "of": of});
    is_the_same(
        &corner,
        &in_sketch(0, vec![line(1)]),
        "measure",
        (
            with(json!(["selected", "point 3"])),
            with(json!(["line 1", "point 3"])),
        ),
    );
}

#[test]
fn a_variable_may_be_called_selected() {
    let part = a_rectangle().in_the_file();
    let picked = in_sketch(0, vec![line(1)]);

    let named = asked(
        &part,
        &picked,
        "set_variable",
        json!({"name": "selected", "value": 5.0}),
    )
    .expect("the name does");
    let part = named.part.expect("a part");
    let raised = asked(
        &part,
        &Selected::Nothing,
        "extrude",
        json!({"sketch": 1, "distance": "selected", "mode": "add"}),
    )
    .expect("the size is read");

    let volume = raised.part.expect("a part").body().volume();
    assert!((volume - 6000.0).abs() < 1e-6, "{volume} mm3");
}

/// A command for each way a name is read, with `selected` in its place.
fn whatever_takes_a_name() -> Vec<(&'static str, Value)> {
    vec![
        ("start_sketch", json!({"face": "selected"})),
        (
            "blend_edges",
            json!({"edges": ["selected"], "shape": "fillet", "size": 2.0}),
        ),
        ("measure", json!({"of": ["selected"]})),
        ("look_at_part", json!({"only": ["selected"]})),
        ("erase", json!({"sketch": 1, "of": ["selected"]})),
        (
            "move_line",
            json!({"sketch": 1, "line": "selected", "by": at(0.0, -5.0)}),
        ),
        (
            "fillet_corners",
            json!({"sketch": 1, "corners": ["selected"], "radius": 2.0}),
        ),
        (
            "draw_line",
            json!({"sketch": 1, "from": {"point": "selected"}, "to": at(90.0, 60.0)}),
        ),
    ]
}

#[test]
fn nothing_selected_is_refused_and_says_how_to_select() {
    let part = a_block().in_the_file();
    let none = [
        Selected::Nothing,
        Selected::OfThePart(Vec::new()),
        in_sketch(0, Vec::new()),
    ];
    for selected in none {
        let said = refused(&part, &selected, "read_selection", json!({}));
        says(&said, &["nothing is selected", "user", "click"]);
        for (name, arguments) in whatever_takes_a_name() {
            assert_eq!(refused(&part, &selected, name, arguments), said, "{name}");
        }
    }
}

#[test]
fn what_is_of_the_wrong_kind_is_refused_by_its_name() {
    let mut block = a_block();
    let part = block.in_the_file();
    let top = of_the_part(vec![face_looking(&part, DVec3::Z)]);
    let the_top = matter::the_top(&mut block);
    let (edges, names) = two_long_edges(&mut block);
    let one_edge = of_the_part(edges[..1].to_vec());
    let mut mixed = edges[..1].to_vec();
    mixed.push(face_looking(&part, DVec3::Z));
    let mixed = of_the_part(mixed);
    let drawn = in_sketch(0, vec![line(1)]);
    let edge = names[0].as_str();
    let mut wrong = Vec::new();
    for (selected, name, what, wanted) in [
        (&one_edge, "start_sketch", edge, "face"),
        (&drawn, "start_sketch", "line 1", "face"),
        (&top, "blend_edges", the_top.as_str(), "edge"),
        (&mixed, "blend_edges", the_top.as_str(), "edge"),
        (&drawn, "blend_edges", "line 1", "edge"),
        (&drawn, "look_at_part", "line 1", "face"),
        (&top, "erase", the_top.as_str(), "sketch"),
        (&one_edge, "move_line", edge, "line"),
        (&drawn, "fillet_corners", "line 1", "point"),
        (&top, "draw_line", the_top.as_str(), "point"),
    ] {
        let takes = whatever_takes_a_name();
        let given = takes.iter().find(|(command, _)| *command == name);
        let arguments = given.expect("a command of the list").1.clone();
        let said = refused(&part, selected, name, arguments);
        if !(said.contains(what) && said.contains(wanted)) {
            wrong.push(format!(
                "{name}, {what} selected, a {wanted} wanted: {said}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn several_selected_where_one_goes_are_refused_by_name() {
    let mut block = a_block();
    let part = block.in_the_file();
    let sides = [DVec3::Z, DVec3::X].map(|way| face_looking(&part, way));
    let told = body(&mut block);
    let names = [DVec3::Z, DVec3::X].map(|way| name_of(&matter::face_looking(&told, way)));

    let said = refused(
        &part,
        &of_the_part(sides.to_vec()),
        "start_sketch",
        json!({"face": "selected"}),
    );

    says(&said, &[&names[0], &names[1], "one"]);
    let said = refused(
        &part,
        &in_sketch(0, vec![line(1), line(3)]),
        "move_line",
        json!({"sketch": 1, "line": "selected", "by": at(0.0, -5.0)}),
    );
    says(&said, &["line 1", "line 3", "one"]);
}

#[test]
fn what_is_selected_in_another_sketch_is_refused() {
    let mut model = a_block_with_a_sketch_on_top();
    matter::rectangle(&mut model, 2, (5.0, 5.0), (15.0, 15.0));
    let part = model.in_the_file();
    let below = in_sketch(0, vec![line(1)]);
    for (name, arguments) in [
        ("erase", json!({"sketch": 2, "of": ["selected"]})),
        (
            "move_line",
            json!({"sketch": 2, "line": "selected", "by": at(0.0, 1.0)}),
        ),
        ("measure", json!({"sketch": 2, "of": ["selected"]})),
    ] {
        let said = refused(&part, &below, name, arguments);
        says(&said, &["line 1", "sketch 1", "sketch 2"]);
    }
}

#[test]
fn what_is_no_longer_there_is_refused() {
    let mut block = a_block();
    let (edges, _) = two_long_edges(&mut block);
    let empty = a_rectangle().in_the_file();
    let drawn = a_short_line().in_the_file();
    for (part, selected, name, arguments) in [
        (
            &empty,
            of_the_part(edges),
            "blend_edges",
            json!({"edges": ["selected"], "shape": "fillet", "size": 2.0}),
        ),
        (
            &empty,
            of_the_part(vec![Thing::Face { body: 0, face: 900 }]),
            "start_sketch",
            json!({"face": "selected"}),
        ),
        (
            &empty,
            of_the_part(vec![Thing::Face { body: 7, face: 0 }]),
            "measure",
            json!({"of": ["selected"]}),
        ),
        (
            &drawn,
            in_sketch(0, vec![line(9)]),
            "erase",
            json!({"sketch": 1, "of": ["selected"]}),
        ),
        (
            &drawn,
            in_sketch(4, vec![line(1)]),
            "erase",
            json!({"sketch": 1, "of": ["selected"]}),
        ),
    ] {
        for (name, arguments) in [(name, arguments), ("read_selection", json!({}))] {
            let said = refused(part, &selected, name, arguments);
            says(&said, &["selected", "no longer"]);
        }
    }
}

#[test]
fn read_selection_gives_the_names_every_command_takes() {
    let mut block = a_block();
    let part = block.in_the_file();
    let told = body(&mut block);
    let ends = ([40.0, 0.0, 0.0], [40.0, 0.0, 10.0]);
    let face = name_of(&matter::face_looking(&told, DVec3::Y));
    let edge = name_of(&matter::edge_between(&told, ends.0, ends.1));
    let corner = told["corners"].as_array().expect("corners").iter();
    let corner = corner
        .filter(|corner| vector(&corner["at"]).distance(DVec3::new(40.0, 30.0, 0.0)) < 1e-6)
        .map(name_of)
        .next()
        .expect("a corner stands there");
    let picked = of_the_part(vec![
        corner_at(&part, [40.0, 30.0, 0.0]),
        face_looking(&part, DVec3::Y),
        edge_between(&part, ends.0, ends.1),
    ]);

    let read = read_selection(&part, &picked);

    assert_eq!(read, json!({"selected": [corner, face, edge]}));
    let only_the_edge = of_the_part(vec![edge_between(&part, ends.0, ends.1)]);
    let names = read_selection(&part, &only_the_edge)["selected"].clone();
    is_the_same(
        &part,
        &only_the_edge,
        "blend_edges",
        (
            json!({"edges": ["selected"], "shape": "chamfer", "size": 1.0}),
            json!({"edges": names, "shape": "chamfer", "size": 1.0}),
        ),
    );
}

#[test]
fn read_selection_tells_the_sketch_and_everything_of_it() {
    let mut model = a_block_with_a_sketch_on_top();
    matter::rectangle(&mut model, 2, (5.0, 5.0), (15.0, 15.0));
    model.done(
        "set_dimension",
        json!({"sketch": 2, "of": ["line 1"], "value": 12.0}),
    );
    model.done(
        "fillet_corners",
        json!({"sketch": 2, "corners": [{"between": ["line 1", "line 2"]}], "radius": 1.0}),
    );
    model.done(
        "add_rule",
        json!({"sketch": 2, "rule": "fixed", "of": ["point 1"]}),
    );
    let part = model.in_the_file();
    let rules = part.sketches()[1].constraints();
    let last = *rules.last().expect("the rule laid");
    let its_name = format!("rule {}", rules.len());
    let picked = in_sketch(1, vec![line(3), point(1), cut(1), length_of(1), rule(last)]);

    let read = read_selection(&part, &picked);

    let expected = json!(["line 3", "point 1", "cut 1", "dimension 1", its_name]);
    assert_eq!(read, json!({"sketch": 2, "selected": expected}));
    is_the_same(
        &part,
        &picked,
        "erase",
        (
            json!({"sketch": 2, "of": ["selected"]}),
            json!({"sketch": 2, "of": expected}),
        ),
    );
}

#[test]
fn a_face_of_the_second_body_of_an_import_is_told_and_measured() {
    let mut model = beside_a_file(THE_STEP_FILE, two_solids_in_step().as_bytes());
    model.done("open_part", json!({"path": THE_STEP_FILE}));
    let path = model.path().to_path_buf();
    let part = PartDocument::imported(&model.disk, &path, chrono::Utc::now()).expect("it opens");
    let post = &part.bodies()[1];
    let face = post.faces()[0];
    let picked = of_the_part(vec![Thing::Face { body: 1, face }]);

    let read = read_selection(&part, &picked);

    let name = read["selected"][0].as_str().expect("a name").to_string();
    let listed = faces(&body(&mut model));
    let there = listed.iter().find(|entry| entry["name"] == name.as_str());
    let at = vector(&there.expect("a face of that name")["point"]);
    let stands = post.point_on(face).expect("a place on it").at * part.scale();
    assert!(at.distance(stands) < 1e-6, "{name} is another face");
    is_the_same(
        &part,
        &picked,
        "measure",
        both(&[name], |of| json!({"of": of})),
    );
}

#[test]
fn a_part_worked_on_in_its_file_has_nothing_selected() {
    let made = a_block();
    // Of a model each, one refused three times in a row being blocked.
    for (name, arguments) in whatever_takes_a_name() {
        let (closed, application) = in_a_file(&made);
        application.window().is_running = false;
        let (elsewhere, showing_another) = in_a_file(&made);
        showing_another.shows("/elsewhere/Other.lpart".as_ref(), made.in_the_file());
        let top = face_looking(&made.in_the_file(), DVec3::Z);
        showing_another.window().selected = of_the_part(vec![top]);
        let alone = holding(&made.in_the_file());
        for mut model in [closed, elsewhere, alone] {
            let bytes = model.disk_bytes();

            let read = sentence(&mut model, "read_selection", json!({}));
            says(&read, &["selected", "open", "application"]);
            let said = sentence(&mut model, name, arguments.clone());

            assert_eq!(said, read, "{name}");
            assert_eq!(model.disk_bytes(), bytes);
        }
    }
}

#[test]
fn the_selection_is_that_of_the_moment_the_command_arrives() {
    let mut made = a_block();
    let (mut model, application) = on_the_screen(&made);
    let part = made.in_the_file();
    let told = body(&mut made);
    for way in [DVec3::Z, DVec3::X] {
        application.window().selected = of_the_part(vec![face_looking(&part, way)]);
        let name = name_of(&matter::face_looking(&told, way));

        let read = model.done("read_selection", json!({}));
        assert_eq!(read.answer, Some(json!({"selected": [name]})));
    }
    let bytes = made.disk_bytes();

    let started = model.done("start_sketch", json!({"face": "selected"}));

    let normal = vector(&started.answer.expect("how it lies")["normal"]);
    assert!(
        normal.distance(DVec3::X) < 1e-9,
        "on another face: {normal}"
    );
    assert_eq!(made.disk_bytes(), bytes);
    application.window().selected = Selected::Nothing;
    says(
        &sentence(&mut model, "read_selection", json!({})),
        &["nothing is selected"],
    );
}
