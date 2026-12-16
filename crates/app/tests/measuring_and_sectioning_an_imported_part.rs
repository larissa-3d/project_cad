//! A part imported from a STEP, measured and cut through the whole
//! application: « Mesurer » lights the vertex, the edge or the face of its body
//! under the pointer and writes what it measures in the view, as the measure of
//! a sketch does, the top bar keeping only the tool's prompt; it writes nothing
//! in the part; and the section view cuts it as it cuts a part of one's own.
//! An imported STL is a mesh, which has no face to measure, and a part of
//! one's own is not measured without a sketch.
//!
//! What the view lights and writes is read off the presenter, through
//! `CaoApp::what_the_measure_lights` and `CaoApp::what_the_measure_writes`:
//! the driver has no image of the frame (#258), and the view draws what the
//! presenter holds.
//!
//! The parts are the FreeCAD exports the kernel's tests read, under
//! `crates/solid/tests/fixtures/`, imported from the start screen as a user
//! imports a file: the system's open dialog answers with the file laid in the
//! documents of the run.
//!
//! Closes #1197. What the body answers — an area, a length, a shortest
//! distance and its two ends, what is left of it behind a plane — is the
//! kernel's, held in `crates/solid/tests/a_body_read_from_step_is_measured.rs`;
//! these are the bullets only the whole application holds. The issue writes the
//! tool's name in bold; it is quoted here, as the interface's own words are.
//! - With « Mesurer » (Sketch tab or Extrusion tab) on an imported STEP body, a
//!   vertex, an edge or a face lights up under the pointer; pointing at a face
//!   writes its area in the view; pointing at two vertices or edges writes the
//!   shortest distance between them, with a line between the two nearest
//!   points; under test, on a body with a curved face and a void; the palette
//!   lists them — a corner, an edge and a face of the box FreeCAD bored each
//!   light up under the pointer, and nothing beside it —
//!   `under_the_measure_tool_a_vertex_wins_over_an_edge_and_an_edge_over_a_face`;
//!   the narrow wall of the turned shaft FreeCAD exported, a cylinder, writes
//!   its area in the view where it was clicked —
//!   `the_measure_tool_on_a_curved_face_of_an_imported_step_body_writes_its_area_in_the_view`;
//!   the rim of the box's hole and then a corner write the shortest distance
//!   between them at the middle of the line joining their nearest points, and
//!   the box's edge and then the rim theirs —
//!   `the_measure_tool_writes_an_edge_s_length_at_once_and_the_shortest_distance_to_a_second_pick_then_starts_again`;
//!   the box FreeCAD hollowed by a ball, cut open through the section view,
//!   writes the area of the whole ball where its wall is seen —
//!   `the_measure_tool_on_the_ball_of_an_imported_void_writes_its_area_in_the_view`;
//!   and under the section, only what lies on the side drawn opaque and in
//!   sight lights up, the side drawn see-through letting the pointer through —
//!   `with_the_section_view_on_the_measure_lights_only_what_is_on_the_opaque_side_and_in_sight`;
//!   with no section, a corner and an edge behind the body are neither lit nor
//!   picked — `a_corner_and_an_edge_behind_the_box_are_neither_lit_nor_picked`.
//!   How each is drawn — the lit vertex, edge and face, the dashed line and
//!   the components in their axes' colours — is held in
//!   `crates/app/src/screens/viewport/render/part_measure/tests.rs`.
//!   « Mesurer » is offered in the Extrusion tab as in the Sketch tab, and taken
//!   there it lights and writes as it does —
//!   `the_measure_tool_is_offered_in_the_extrusion_tab_as_well_as_the_sketch_tab`;
//!   the palette lists every reading made since the tool was taken while the
//!   view writes only the last, and its « Fermer » leaves the tool, the list
//!   starting empty when it is taken again —
//!   `the_measure_tool_s_palette_lists_what_is_measured_and_closes`; it floats
//!   only with the tool in hand on an imported exact body, never on an STL nor
//!   on a part of one's own —
//!   `the_measure_tool_s_palette_floats_only_with_the_tool_in_hand_on_an_imported_exact_body`;
//!   it writes each reading on a line of its own where the user reads it —
//!   `the_palette_writes_each_reading_on_a_line_of_its_own`; it starts empty
//!   when the tool is put down otherwise than by « Fermer » and taken again —
//!   `the_palette_starts_empty_when_the_tool_is_put_down_with_escape_and_taken_again`;
//!   and however long its list grows, its switch stays in the view —
//!   `after_a_hundred_readings_the_palette_s_switch_still_stands_in_the_view`;
//!   and each figure against its closed form is the kernel's, held beside its
//!   tests
//! - from the issue's "What it does", a distance is written by default with
//!   its three components along X, Y and Z, each on a side running along its
//!   axis, in that axis' colour, as a sketch writes how far across and up a
//!   distance reaches; as in a sketch, a reach of nothing is not written —
//!   `a_distance_is_written_with_its_three_components_along_x_y_and_z`; the
//!   palette's « Composantes » turns them off and on, and the choice is kept in
//!   the user's settings, as how many figures a measure is read to is —
//!   `the_palette_s_switch_turns_the_components_off_and_on_and_the_choice_is_kept`
//! - from the issue's "What it does", an edge picked alone writes its length
//!   near its middle at once, a second pick writes the distance and ends the
//!   measure, the next click starting another, and the top bar keeps only the
//!   prompt « Cliquez ce que vous voulez mesurer » —
//!   `the_measure_tool_writes_an_edge_s_length_at_once_and_the_shortest_distance_to_a_second_pick_then_starts_again`;
//!   and a vertex wins over an edge, and an edge over a face, when several are
//!   under the pointer, a vertex picked alone writing nothing —
//!   `under_the_measure_tool_a_vertex_wins_over_an_edge_and_an_edge_over_a_face`
//! - from the issue's "What it does", on a part of one's own « Mesurer » with
//!   no sketch open does what it did before: nothing, neither lit nor written
//!   nor said, the history as it was —
//!   `on_a_part_of_one_s_own_with_no_sketch_open_the_measure_tool_lights_and_writes_nothing`
//! - found in review: a first pick waiting for its second is dropped by
//!   « Échap », by « Mesurer » taken again — the one change of tool an imported
//!   part offers — and by a click on a face, so that the next vertex starts a
//!   measure rather than ending the forgotten one —
//!   `escape_drops_the_first_pick_the_measure_tool_waits_with`,
//!   `taking_the_tool_again_drops_the_first_pick_and_the_distance_written`,
//!   `a_click_on_a_face_drops_the_first_pick_the_measure_tool_waits_with`;
//!   while a command that only moves or shows the view, « Recadrer » or
//!   « Vue en coupe », keeps the pick waiting and the distance written, as a
//!   sketch's measure survives them; it is dropped by a command that changes
//!   the tool or the part —
//!   `a_command_that_only_moves_or_shows_the_view_keeps_the_first_pick_and_the_distance_written`;
//!   and a second « Échap », nothing left waiting, puts the tool down, as it
//!   does a sketch's tool — `a_second_escape_puts_the_measure_tool_down`
//! - found in review: the components switched off and kept so are off when
//!   the application opens again —
//!   `the_components_switched_off_stay_off_when_the_application_opens_again`
//! - found in review: the section's step stands in the top bar over nothing
//!   but its own word, so that the prompt of « Mesurer » and the mesh's sentence
//!   stand under an open section —
//!   `the_section_s_step_stands_in_the_bar_only_over_its_own_word`
//! - from the issue's "What must not break", a measure writes nothing in the
//!   part: after a face, a vertex and edges are measured, the history is still
//!   empty and no sketch is open; and once the part is left, the file it came
//!   from is as it was, nothing is written beside it, and it is not among the
//!   recent parts — `measuring_an_imported_step_body_writes_nothing_in_the_part`
//! - On an imported STL, « Mesurer » writes nothing and says a mesh has no
//!   faces — the tool pointed at the mesh, where an exact body would have a
//!   face, a corner and an edge, lights nothing and writes nothing, and the top
//!   bar says a mesh has no faces; while on a STEP part, a click beside the
//!   body lights and writes nothing and says nothing of a mesh —
//!   `the_measure_tool_on_an_imported_stl_writes_nothing_and_says_a_mesh_has_no_faces`;
//!   that the kernel gives a mesh no area and no length is held beside its
//!   tests
//! - The section view cuts an imported STEP body through its void, under
//!   test, and leaves the part as it was — the box FreeCAD hollowed by a ball,
//!   the section panel opened on « Plan XY » at the middle of its height,
//!   through the ball's centre: the point the view bar reads under the pointer
//!   is on the void's wall, seen through the cut, where without the cut it is
//!   on the box's top; keeping the section adds no step to the part; and the
//!   view turned off, the box is seen whole again, its history empty, the
//!   notice still standing and its file as it was —
//!   `the_section_view_cuts_an_imported_step_body_through_its_void_and_leaves_the_part_as_it_was`;
//!   the cut itself is the kernel's, held beside its tests. The drawing of the
//!   cut is not read: the driver has no image of the frame (#258), and the
//!   point under the pointer, read off what is drawn, is what stands for it
//! - from the issue's "What must not break", « Mesurer » on a sketch reads as
//!   before — no test: `measuring.rs` is the net, and this issue changes none
//!   of its tests
//! - from the issue's "What must not break", the section view of a part of
//!   one's own and of an STL reference — no test: `section_view.rs` and
//!   `importing_an_stl_file.rs` are the net, and this issue changes none of
//!   their tests
//! - from the issue's "What must not break", STEP export and its round trip —
//!   no test: `crates/solid/tests/a_part_read_from_step.rs` and
//!   `a_part_written_to_step.rs` are the net, and this issue changes none of
//!   their tests

mod driver;

use std::path::{Path, PathBuf};

use egui_kittest::kittest::{NodeT as _, Queryable as _};
use glam::DVec3;
use larissa_app::app::on_screen::{Along, MeasureLit, MeasurePalette, MeasureWritten};

/// The start screen's one import, as the user reads it.
const IMPORT: &str = "Importer un STEP ou un STL…";

/// What the top bar says while « Mesurer » is in hand, and all it says of a
/// measure.
const PROMPT: &str = "Cliquez ce que vous voulez mesurer";

/// FreeCAD's export of a shaft turned about Z: radius 20 from 0 to 10, a
/// quarter round up to radius 14 at 16, radius 14 up to 40.
const TURNED_SHAFT: &str = include_str!(
    "../../solid/tests/fixtures/a_turned_shaft_with_a_rounded_shoulder_exported_by_freecad.step"
);

/// FreeCAD's export of a block 40 by 30 by 20 bored through its height by a
/// hole of radius 6 about `(20, 15)`.
const BOX_WITH_A_HOLE: &str =
    include_str!("../../solid/tests/fixtures/a_box_with_a_hole_exported_by_freecad.step");

/// The point of the box's top rim nearest the corner the view opens on,
/// `(1, -1, 1)`: no vertex stands on the rim, a whole circle.
const ON_THE_TOP_RIM: DVec3 = DVec3::new(
    20.0 + 4.242_640_687_119_285,
    15.0 - 4.242_640_687_119_285,
    20.0,
);

/// The middle of the box's top edge along `y = 0`, 20 from either corner.
const ON_THE_FRONT_TOP_EDGE: DVec3 = DVec3::new(20.0, 0.0, 20.0);

/// A point of the box's top, clear of its edges and of the hole.
const ON_THE_TOP: DVec3 = DVec3::new(10.0, 5.0, 20.0);

/// The box's top, 40·30 less the hole's 6² π, as the view writes it.
const THE_TOP_S_AREA: &str = "Aire 1086.9 mm²";

/// Halfway up the shaft's narrow wall, on the side facing the corner the view
/// opens on, `(1, -1, 1)`.
const ON_THE_NARROW_WALL: DVec3 = DVec3::new(9.899_494_936_611_665, -9.899_494_936_611_665, 28.0);

/// How far from where it belongs a pill or a line's end may stand: a place
/// to draw at, held to a micron.
const DRAWN_WITHIN: f64 = 1e-3;

/// How far from the point clicked a face's area may stand: where the pointer
/// met the face, give or take the triangles a round face is drawn with.
const NEAR_THE_CLICK: f64 = 0.05;

/// The documents of the run of `test`.
fn documents(test: &str) -> PathBuf {
    driver::locations_of(test)
        .documents
        .expect("the driver gives every run a documents folder")
}

/// Where the file named `file` is laid for `test`: in a folder of the
/// documents of its own, beside no part.
fn where_it_lies(test: &str, file: &str) -> PathBuf {
    documents(test).join("Imports").join(file)
}

/// The application for `test` on the part `bytes` opens as, imported from the
/// start screen under the name `file`; an STL's unit, when it is asked, is
/// answered with the one chosen first, millimetres.
fn imported(test: &str, file: &str, bytes: impl AsRef<[u8]>) -> driver::App {
    imported_with(test, file, bytes, &larissa_prefs::Profiles::default())
}

/// The same, the application opened on `profiles`.
fn imported_with(
    test: &str,
    file: &str,
    bytes: impl AsRef<[u8]>,
    profiles: &larissa_prefs::Profiles,
) -> driver::App {
    let path = where_it_lies(test, file);
    let dialogs = driver::Dialogs::answering(None, Some(path.clone()));
    let mut app = driver::open_with_profiles_and_dialogs(test, profiles, &dialogs);
    std::fs::create_dir_all(path.parent().expect("a folder holds the file"))
        .expect("the folder is made");
    std::fs::write(&path, bytes).expect("the file is laid");
    driver::click(&mut app, IMPORT);
    if app.query_all_by_label("Millimètres").next().is_some() {
        driver::click_exactly(&mut app, "Ouvrir");
    }
    assert!(
        app.state().where_the_view_shows(DVec3::ZERO).is_some(),
        "{file} does not open, the bar saying {:?}",
        driver::said(&app)
    );
    app
}

/// The box with a hole, imported for `test`, « Mesurer » in hand.
fn measuring_the_box(test: &str) -> driver::App {
    let mut app = imported(test, "box.step", BOX_WITH_A_HOLE);
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    app
}

/// The pills the view writes that say what they measure — an area, a length
/// or a distance — leaving aside any that only carry a figure.
fn headlines(app: &driver::App) -> Vec<MeasureWritten> {
    app.state()
        .what_the_measure_writes()
        .into_iter()
        .filter(|written| {
            ["Aire ", "Longueur ", "Distance "]
                .iter()
                .any(|word| written.text.starts_with(word))
        })
        .collect()
}

/// The text of each headline pill.
fn texts(written: &[MeasureWritten]) -> Vec<&str> {
    written.iter().map(|each| each.text.as_str()).collect()
}

/// Clicks with « Mesurer » at `point` of the world, and says the headline
/// pills the view writes then.
fn measured_at(app: &mut driver::App, point: DVec3) -> Vec<MeasureWritten> {
    driver::click_at_world_point(app, point);
    headlines(app)
}

/// The pointer left over `point` of the world, and what the measure tool
/// lights there.
fn lit_at(app: &mut driver::App, point: DVec3) -> Option<MeasureLit> {
    driver::hold_the_canvas(app);
    let at = driver::world_point_on_screen(app, point);
    app.hover_at(at);
    app.run();
    app.state().what_the_measure_lights()
}

/// Whether the top bar says anything of a measure: an area, a length or a
/// distance, outside the view, never in the palette floating over it, which
/// lists them.
fn the_bar_reads_a_measure(app: &driver::App) -> bool {
    app.query_all_by_role(egui::accesskit::Role::Label)
        .filter(|node| !driver::stands_inside_the_view(app, node.rect()))
        .filter_map(|node| node.accesskit_node().value())
        .any(|said| {
            ["Aire ", "Longueur ", "Distance "]
                .iter()
                .any(|word| said.starts_with(word))
        })
}

/// Whether `written` is the one pill `text`, standing at `at` — near the
/// click for an area, where it belongs otherwise — with the line `between`
/// for a distance.
fn writes(written: &[MeasureWritten], text: &str, at: DVec3, between: Option<[DVec3; 2]>) -> bool {
    let [only] = written else {
        return false;
    };
    let ends = match (only.between, between) {
        (None, None) => true,
        (Some(drawn), Some(expected)) => drawn
            .iter()
            .zip(expected)
            .all(|(drawn, expected)| drawn.distance(expected) <= DRAWN_WITHIN),
        _ => false,
    };
    let within = match text.starts_with("Aire ") {
        true => NEAR_THE_CLICK,
        false => DRAWN_WITHIN,
    };
    only.text == text && only.at.distance(at) <= within && ends
}

/// The numbers of the faces of the part `text` holds whose area the kernel
/// reads as `area`, and which face `facing` when they are flat.
fn faces_of_area(text: &str, area: f64, facing: Option<DVec3>) -> Vec<usize> {
    let body = larissa_solid::step::read(text, 1.0).expect("the part opens");
    (0..body.faces_end())
        .filter(|&face| {
            body.area_of(face)
                .is_some_and(|read| (read - area).abs() <= 1e-6 * area)
        })
        .filter(|&face| {
            facing.is_none_or(|facing| {
                body.plane_of(face)
                    .is_some_and(|plane| plane.normal.dot(facing) > 1.0 - 1e-9)
            })
        })
        .collect()
}

/// The shaft's narrow wall is a cylinder of radius 14 from 16 up to 40, of
/// area 2π·14·24 = 672π mm², which the view writes to six figures, as many as
/// a measure shows unless asked for fewer, where the wall was clicked; the top
/// bar keeps the prompt alone, and no sketch starts.
#[test]
fn the_measure_tool_on_a_curved_face_of_an_imported_step_body_writes_its_area_in_the_view() {
    let test = "the_measure_tool_on_a_curved_face_of_an_imported_step_body_writes_its_area";
    let mut app = imported(test, "shaft.step", TURNED_SHAFT);
    driver::click_in_the_ribbon(&mut app, "Mesurer");

    let written = measured_at(&mut app, ON_THE_NARROW_WALL);

    assert!(
        writes(&written, "Aire 2111.15 mm²", ON_THE_NARROW_WALL, None),
        "the narrow wall pointed at with « Mesurer » writes {written:?}, not « Aire 2111.15 mm² » \
         where it was clicked"
    );
    assert!(
        driver::says(&app, PROMPT) && !the_bar_reads_a_measure(&app),
        "the top bar does not keep the prompt alone: {:?}",
        driver::said(&app)
    );
    assert!(
        !driver::a_sketch_is_open(&app),
        "a click on the imported shaft with « Mesurer » starts a sketch"
    );
}

/// On the box with a hole: the top's rim alone writes its length, 12π, at once,
/// at a point of the rim; the corner `(0, 0, 20)` then writes its distance from
/// the rim, 25 from the hole's axis less the radius, 19, at the middle of the
/// line from the rim's point facing it, `(15.2, 11.4, 20)`, to the corner, and
/// ends the measure; the front top edge then starts another, writing its own
/// length, 40, at its middle; and the rim after it writes the distance between
/// the two edges, 15 - 6 = 9, on the line from `(20, 0, 20)` to `(20, 9, 20)`.
/// Each pill replaces the last, and the top bar keeps the prompt alone.
#[test]
fn the_measure_tool_writes_an_edge_s_length_at_once_and_the_shortest_distance_to_a_second_pick_then_starts_again()
 {
    let test = "the_measure_tool_writes_an_edge_s_length_at_once_and_the_shortest_distance";
    let mut app = measuring_the_box(test);
    let (corner, facing) = (DVec3::new(0.0, 0.0, 20.0), DVec3::new(15.2, 11.4, 20.0));
    let (on_the_edge, on_the_rim) = (ON_THE_FRONT_TOP_EDGE, DVec3::new(20.0, 9.0, 20.0));

    let rim = measured_at(&mut app, ON_THE_TOP_RIM);
    let rim_s_pill_on_the_rim = rim.first().is_some_and(|pill| {
        (pill.at.truncate().distance(glam::DVec2::new(20.0, 15.0)) - 6.0).abs() <= DRAWN_WITHIN
            && (pill.at.z - 20.0).abs() <= DRAWN_WITHIN
    });
    assert!(
        rim_s_pill_on_the_rim && texts(&rim) == ["Longueur 37.6991 mm"] && rim[0].between.is_none(),
        "the rim picked alone writes {rim:?}, not « Longueur 37.6991 mm » on the rim"
    );
    let to_the_corner = measured_at(&mut app, corner);
    assert!(
        writes(
            &to_the_corner,
            "Distance 19 mm",
            (facing + corner) / 2.0,
            Some([facing, corner])
        ),
        "the corner after the rim writes {to_the_corner:?}, not « Distance 19 mm » at the middle \
         of the line from {facing} to {corner}"
    );
    let edge = measured_at(&mut app, on_the_edge);
    assert!(
        writes(&edge, "Longueur 40 mm", on_the_edge, None),
        "the front top edge, starting another measure, writes {edge:?}, not « Longueur 40 mm » \
         at its middle"
    );
    let to_the_rim = measured_at(&mut app, ON_THE_TOP_RIM);
    assert!(
        writes(
            &to_the_rim,
            "Distance 9 mm",
            (on_the_edge + on_the_rim) / 2.0,
            Some([on_the_edge, on_the_rim])
        ),
        "the rim after the front top edge writes {to_the_rim:?}, not « Distance 9 mm » on the \
         line from {on_the_edge} to {on_the_rim}"
    );
    assert!(
        driver::says(&app, PROMPT) && !the_bar_reads_a_measure(&app),
        "the top bar does not keep the prompt alone: {:?}",
        driver::said(&app)
    );
}

/// On the box with a hole, the pointer resting where several things meet:
/// on the corner `(40, 0, 20)`, where three edges and three faces meet, it
/// lights the corner; on the middle of the front top edge, where two faces
/// meet and no corner is near, the edge; on the top, clear of every edge, the
/// top; beside the box, nothing. A click on that corner then writes nothing,
/// a vertex alone measuring nothing; a second on the corner `(0, 30, 20)`
/// writes the distance between the two, √(40² + 30²) = 50, on the line
/// joining them.
#[test]
fn under_the_measure_tool_a_vertex_wins_over_an_edge_and_an_edge_over_a_face() {
    let test = "under_the_measure_tool_a_vertex_wins_over_an_edge_and_an_edge_over_a_face";
    let mut app = measuring_the_box(test);
    let (corner, other) = (DVec3::new(40.0, 0.0, 20.0), DVec3::new(0.0, 30.0, 20.0));
    let top = faces_of_area(
        BOX_WITH_A_HOLE,
        40.0 * 30.0 - 36.0 * std::f64::consts::PI,
        Some(DVec3::Z),
    );

    let lit = [
        lit_at(&mut app, corner),
        lit_at(&mut app, ON_THE_FRONT_TOP_EDGE),
        lit_at(&mut app, ON_THE_TOP),
        lit_at(&mut app, DVec3::new(40.0, -10.0, 0.0)),
    ];

    let on_the_front_top_edge = |points: &Vec<DVec3>| {
        points.len() >= 2
            && points
                .iter()
                .all(|point| point.y.abs() <= 1e-9 && (point.z - 20.0).abs() <= 1e-9)
    };
    let right = matches!(&lit[0], Some(MeasureLit::Vertex(at)) if at.distance(corner) <= 1e-9)
        && matches!(&lit[1], Some(MeasureLit::Edge(points)) if on_the_front_top_edge(points))
        && matches!(&lit[2], Some(MeasureLit::Face(face)) if top.contains(face))
        && lit[3].is_none();
    assert!(
        right,
        "on a corner, an edge, the top (face {top:?}) and beside the box, « Mesurer » lights \
         {lit:?}"
    );

    let alone = measured_at(&mut app, corner);
    let between = measured_at(&mut app, other);
    assert!(
        alone.is_empty()
            && writes(
                &between,
                "Distance 50 mm",
                (corner + other) / 2.0,
                Some([corner, other])
            ),
        "a corner alone writes {alone:?}, and the second corner {between:?}, not nothing and then \
         « Distance 50 mm » on the line joining them"
    );
}

/// What the top bar says of a mesh pointed at with « Mesurer ».
const A_MESH_HAS_NO_FACES: &str = "Un maillage n'a pas de faces à mesurer.";

/// The box with a hole, written to an STL by Larissa at the normal level and
/// imported: a closed mesh. Pointed at with « Mesurer » on its top, on a
/// corner and on the rim of its hole, it lights nothing and writes nothing,
/// and the top bar says a mesh has no faces. Imported from its STEP instead,
/// the pointer beside the box lights nothing, a click there writes nothing,
/// and nothing is said of a mesh.
#[test]
fn the_measure_tool_on_an_imported_stl_writes_nothing_and_says_a_mesh_has_no_faces() {
    let test = "the_measure_tool_on_an_imported_stl_writes_nothing";
    let exact = larissa_solid::step::read(BOX_WITH_A_HOLE, 1.0).expect("the box opens");
    let mesh = larissa_solid::stl::of(&exact, 0.02, 1.0).expect("the box is written to STL");
    let mut app = imported(test, "box.stl", mesh);
    driver::click_in_the_ribbon(&mut app, "Mesurer");

    let read: Vec<(Option<MeasureLit>, usize, bool)> =
        [ON_THE_TOP, DVec3::new(40.0, 0.0, 20.0), ON_THE_TOP_RIM]
            .into_iter()
            .map(|point| {
                let lit = lit_at(&mut app, point);
                driver::click_at_world_point(&mut app, point);
                let written = app.state().what_the_measure_writes().len();
                (lit, written, driver::says(&app, A_MESH_HAS_NO_FACES))
            })
            .collect();

    assert_eq!(
        read,
        vec![(None, 0, true); 3],
        "the mesh pointed at on its top, a corner and its rim with « Mesurer » lights or writes \
         something, or the top bar does not say « {A_MESH_HAS_NO_FACES} »: {:?}",
        driver::said(&app)
    );

    let mut app = measuring_the_box(&format!("{test}_beside_a_step"));
    let beside = DVec3::new(40.0, -10.0, 0.0);
    let lit = lit_at(&mut app, beside);
    driver::click_at_world_point(&mut app, beside);
    let written = app.state().what_the_measure_writes();
    assert!(
        lit.is_none() && written.is_empty() && !driver::says(&app, "maillage"),
        "beside the box imported from its STEP, « Mesurer » lights {lit:?} and writes \
         {written:?}, or speaks of a mesh: {:?}",
        driver::said(&app)
    );
}

/// A part of one's own, the driver's block raised 10 off the plane YZ, its
/// sketch finished: « Mesurer » taken from the ribbon with no sketch open
/// lights nothing under the pointer on the block, and a click there writes
/// nothing, says no measure in the top bar and leaves the history as it was.
/// That click lands on the block: « Nouvelle esquisse » and the same click
/// start a sketch on its face.
#[test]
fn on_a_part_of_one_s_own_with_no_sketch_open_the_measure_tool_lights_and_writes_nothing() {
    let test =
        "on_a_part_of_one_s_own_with_no_sketch_open_the_measure_tool_lights_and_writes_nothing";
    let mut app = driver::a_block(test);
    driver::open_the_history(&mut app);
    let steps = driver::steps(&app);
    let on_the_block = DVec3::new(10.0, driver::ON_THE_BLOCK.x, driver::ON_THE_BLOCK.y);
    driver::click_in_the_ribbon(&mut app, "Mesurer");

    let lit = lit_at(&mut app, on_the_block);
    driver::click_at_world_point(&mut app, on_the_block);

    let written = app.state().what_the_measure_writes();
    assert!(
        lit.is_none() && written.is_empty() && !the_bar_reads_a_measure(&app),
        "« Mesurer » on the block of one's own lights {lit:?}, writes {written:?}, or says a \
         measure in the top bar: {:?}",
        driver::said(&app)
    );
    assert_eq!(
        driver::steps(&app),
        steps,
        "« Mesurer » on the block of one's own changed its history"
    );

    driver::click_in_the_ribbon(&mut app, "Nouvelle esquisse");
    driver::click_at_world_point(&mut app, on_the_block);
    assert!(
        driver::a_sketch_is_open(&app),
        "the click « Mesurer » left alone lands on no face of the block: « Nouvelle esquisse » \
         and the same click start no sketch there, showing {:?}",
        driver::on_screen(&app)
    );
}

/// On the box with a hole: the corner `(0, 0, 20)` picked, then let go of with
/// « Échap »; the corner `(40, 0, 20)` then starts a measure, writing nothing,
/// rather than ending the one let go of 40 away; and the corner `(40, 30, 20)`
/// ends it, 30 from the second.
#[test]
fn escape_drops_the_first_pick_the_measure_tool_waits_with() {
    let mut app = measuring_the_box("escape_drops_the_first_pick_the_measure_tool_waits_with");
    let (second, third) = (DVec3::new(40.0, 0.0, 20.0), DVec3::new(40.0, 30.0, 20.0));
    measured_at(&mut app, DVec3::new(0.0, 0.0, 20.0));

    driver::press(&mut app, egui::Key::Escape);
    let started = measured_at(&mut app, second);
    let ended = measured_at(&mut app, third);

    assert!(
        started.is_empty()
            && writes(
                &ended,
                "Distance 30 mm",
                (second + third) / 2.0,
                Some([second, third])
            ),
        "after « Échap », a corner writes {started:?} and the next {ended:?}, not nothing and then \
         « Distance 30 mm » between the two"
    );
}

/// On the box with a hole: the corner `(0, 0, 20)` picked, then the view
/// reframed and the section view turned on and off from the view bar, which
/// only move or show the view; the corner `(40, 0, 20)` then ends the measure,
/// 40 from the first. The distance written, the same commands again leave it
/// written. A measure is dropped by what changes the tool or the part, not by
/// what only moves or shows the view, as a sketch's measure survives them.
#[test]
fn a_command_that_only_moves_or_shows_the_view_keeps_the_first_pick_and_the_distance_written() {
    let mut app =
        measuring_the_box("a_command_that_only_moves_or_shows_the_view_keeps_the_first_pick");
    let (first, second) = (DVec3::new(0.0, 0.0, 20.0), DVec3::new(40.0, 0.0, 20.0));
    let moved_and_shown = |app: &mut driver::App| {
        driver::click_in_the_bar(app, "Recadrer");
        driver::click_in_the_bar(app, "Vue en coupe");
        driver::click_in_the_bar(app, "Vue en coupe");
    };
    measured_at(&mut app, first);

    moved_and_shown(&mut app);
    let ended = measured_at(&mut app, second);
    moved_and_shown(&mut app);
    let kept = headlines(&app);

    let the_distance = |written: &[MeasureWritten]| {
        writes(
            written,
            "Distance 40 mm",
            (first + second) / 2.0,
            Some([first, second]),
        )
    };
    assert!(
        the_distance(&ended) && the_distance(&kept),
        "after the view is reframed and the section turned on and off, the second corner writes \
         {ended:?}, and the same again leaves {kept:?}, not « Distance 40 mm » both times"
    );
}

/// On the box with a hole: the corner `(0, 0, 20)` picked, then « Mesurer »
/// taken again, which starts the tool afresh as taking any tool does — the one
/// change of tool an imported part offers, « Sélection » and every tool of a
/// sketch changing the part; the corner `(40, 0, 20)` then starts a measure,
/// writing nothing, and `(40, 30, 20)` ends it, 30 from the second. The
/// distance written, taking the tool again leaves nothing written.
#[test]
fn taking_the_tool_again_drops_the_first_pick_and_the_distance_written() {
    let mut app = measuring_the_box("taking_the_tool_again_drops_the_first_pick_and_the_distance");
    let (second, third) = (DVec3::new(40.0, 0.0, 20.0), DVec3::new(40.0, 30.0, 20.0));
    measured_at(&mut app, DVec3::new(0.0, 0.0, 20.0));

    driver::click_in_the_ribbon(&mut app, "Mesurer");
    let started = measured_at(&mut app, second);
    let ended = measured_at(&mut app, third);
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    let left = headlines(&app);

    assert!(
        started.is_empty()
            && writes(
                &ended,
                "Distance 30 mm",
                (second + third) / 2.0,
                Some([second, third])
            )
            && left.is_empty(),
        "after « Mesurer » taken again, a corner writes {started:?} and the next {ended:?}, and \
         taking it again leaves {left:?}, not nothing, « Distance 30 mm », and nothing"
    );
}

/// On the box with a hole: the corner `(0, 0, 20)` picked, then the top
/// clicked, which writes its area; the corner `(40, 0, 20)` then starts a
/// measure, writing nothing, and the corner `(40, 30, 20)` ends it, 30 from
/// the second.
#[test]
fn a_click_on_a_face_drops_the_first_pick_the_measure_tool_waits_with() {
    let mut app =
        measuring_the_box("a_click_on_a_face_drops_the_first_pick_the_measure_tool_waits_with");
    let (second, third) = (DVec3::new(40.0, 0.0, 20.0), DVec3::new(40.0, 30.0, 20.0));
    measured_at(&mut app, DVec3::new(0.0, 0.0, 20.0));

    let top = measured_at(&mut app, ON_THE_TOP);
    let started = measured_at(&mut app, second);
    let ended = measured_at(&mut app, third);

    assert!(
        writes(&top, THE_TOP_S_AREA, ON_THE_TOP, None)
            && started.is_empty()
            && writes(
                &ended,
                "Distance 30 mm",
                (second + third) / 2.0,
                Some([second, third])
            ),
        "after a corner, the top writes {top:?}, a corner then {started:?} and the next \
         {ended:?}, not « {THE_TOP_S_AREA} », nothing and then « Distance 30 mm »"
    );
}

/// FreeCAD's export of a cube of side 40 hollowed by a ball of radius 10
/// about its centre, `(20, 20, 20)`.
const BOX_WITH_A_SPHERICAL_VOID: &str =
    include_str!("../../solid/tests/fixtures/a_box_with_a_spherical_void_exported_by_freecad.step");

/// A point of the void's wall below its centre, `C + 10·(-0.8, 0.1, -0.592)`,
/// on the side away from the corner the view opens on, `(1, -1, 1)`: the line
/// from it towards that corner stays inside the ball until it rises past the
/// ball's centre, so with everything above the centre cut away it is seen
/// through the hole the cut leaves, and with nothing cut, a face of the box
/// hides it.
const ON_THE_VOID_S_WALL: DVec3 = DVec3::new(12.0, 21.0, 14.08);

/// The cube's corner nearest the eye, `(40, 0, 40)`, on the line from the eye
/// through the ball's centre, where the view opens framed on the cube.
const THE_NEAREST_CORNER: DVec3 = DVec3::new(40.0, 0.0, 40.0);

/// Where the view bar says the pointer, resting on the pixel `point` of the
/// world is drawn at, meets the part: nothing when it reads no point.
fn pointed_at(app: &mut driver::App, point: DVec3) -> Option<DVec3> {
    driver::hold_the_canvas(app);
    let at = driver::world_point_on_screen(app, point);
    app.hover_at(at);
    app.run();
    let read = driver::the_bar_s_coordinates(app);
    let figure = |axis: &str| -> Option<f64> {
        let words: Vec<&str> = read.split_whitespace().collect();
        let at = words.iter().position(|word| *word == axis)?;
        words.get(at + 1)?.replace(',', ".").parse().ok()
    };
    Some(DVec3::new(figure("X")?, figure("Y")?, figure("Z")?))
}

/// Whether `pointed` is `point`, to the bar's two decimals give or take the
/// triangles a round wall is drawn with.
fn is_near(pointed: Option<DVec3>, point: DVec3) -> bool {
    pointed.is_some_and(|pointed| pointed.distance(point) <= 0.05)
}

/// Every file and folder below `folder`, as paths relative to it, sorted.
fn everything_under(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(current) = pending.pop() {
        for entry in std::fs::read_dir(&current).into_iter().flatten().flatten() {
            let path = entry.path();
            found.push(
                path.strip_prefix(folder)
                    .unwrap_or(&path)
                    .display()
                    .to_string(),
            );
            if path.is_dir() {
                pending.push(path);
            }
        }
    }
    found.sort();
    found
}

/// What the tree of a part with no step says.
const NO_STEP: &str = "Rien encore. Commencez par une esquisse.";

/// The box hollowed by a ball, imported: without the section, the pointer on
/// the pixel of a point of the void's wall meets a face of the box outside,
/// on one of the planes at 0 or 40 that bound the cube. The
/// section view opened on « Plan XY », at the middle of the box's height,
/// through the ball's centre, the same pixel meets that point of the void's
/// wall, seen through the cut. « Enregistrer la coupe » then adds no step to
/// the part, and the view turned off, the pixel meets the top again: the part
/// is as it was, its notice standing and its file untouched.
#[test]
fn the_section_view_cuts_an_imported_step_body_through_its_void_and_leaves_the_part_as_it_was() {
    let test = "the_section_view_cuts_an_imported_step_body_through_its_void";
    let mut app = imported(test, "hollow.step", BOX_WITH_A_SPHERICAL_VOID);
    let laid = everything_under(&documents(test));
    let uncut = pointed_at(&mut app, ON_THE_VOID_S_WALL);
    let outside = |point: DVec3| {
        point
            .to_array()
            .iter()
            .any(|figure| figure.abs() <= 0.01 || (figure - 40.0).abs() <= 0.01)
    };
    assert!(
        uncut.is_some_and(outside),
        "the pointer on the void's wall, with nothing cut, meets {uncut:?}, not a face of \
         the box outside"
    );

    driver::click_in_the_bar(&mut app, "Vue en coupe");
    driver::click(&mut app, "Plan XY");
    let distance = driver::field_beside(&app, "Distance");
    assert_eq!(
        distance.parse::<f64>().ok(),
        Some(20.0),
        "the section panel on « Plan XY » reads its distance as « {distance} », not the \
         middle of the box's height"
    );
    let cut = pointed_at(&mut app, ON_THE_VOID_S_WALL);
    assert!(
        is_near(cut, ON_THE_VOID_S_WALL),
        "with the section through the ball's centre, the pointer on the void's wall meets \
         {cut:?}, not {ON_THE_VOID_S_WALL}"
    );

    driver::click_exactly(&mut app, "Enregistrer la coupe");
    assert!(
        driver::says(&app, NO_STEP),
        "keeping the section adds a step to the imported part: {:?}",
        driver::on_screen(&app)
    );
    if driver::a_button_reads(&app, "Plan XY") {
        driver::click_in_the_bar(&mut app, "Vue en coupe");
    }

    let whole = pointed_at(&mut app, ON_THE_VOID_S_WALL);
    assert!(
        whole == uncut
            && driver::says(&app, NO_STEP)
            && driver::says(&app, "Corps de référence importé de hollow.step"),
        "the section turned off, the pointer meets {whole:?} where it met {uncut:?}, or the \
         part has a step or lost its notice: {:?}",
        driver::said(&app)
    );
    assert!(
        std::fs::read_to_string(where_it_lies(test, "hollow.step"))
            .is_ok_and(|held| held == BOX_WITH_A_SPHERICAL_VOID),
        "the STEP file the part came from is written over"
    );
    assert_eq!(
        everything_under(&documents(test)),
        laid,
        "a file is written for the imported part"
    );
}

/// The box hollowed by a ball, imported for `test`, the section view opened on
/// « Plan XY » through the ball's centre and showing its wall.
fn the_hollow_box_cut_through_its_void(test: &str) -> driver::App {
    let mut app = imported(test, "hollow.step", BOX_WITH_A_SPHERICAL_VOID);
    driver::click_in_the_bar(&mut app, "Vue en coupe");
    driver::click(&mut app, "Plan XY");
    let cut = pointed_at(&mut app, ON_THE_VOID_S_WALL);
    assert!(
        is_near(cut, ON_THE_VOID_S_WALL),
        "the cut does not show the void's wall: the pointer there meets {cut:?}"
    );
    app
}

/// The box hollowed by a ball, cut by the section view through the ball's
/// centre, and the void's wall pointed at with « Mesurer » where the cut shows
/// it: the view writes the area of the part's face, the whole ball, 4π·10² =
/// 1256.64 mm² to six figures, and not the half the cut leaves of it, where
/// the wall was clicked.
#[test]
fn the_measure_tool_on_the_ball_of_an_imported_void_writes_its_area_in_the_view() {
    let mut app = the_hollow_box_cut_through_its_void(
        "the_measure_tool_on_the_ball_of_an_imported_void_writes_its_area",
    );
    driver::click_in_the_ribbon(&mut app, "Mesurer");

    let written = measured_at(&mut app, ON_THE_VOID_S_WALL);

    assert!(
        writes(&written, "Aire 1256.64 mm²", ON_THE_VOID_S_WALL, None)
            && !the_bar_reads_a_measure(&app),
        "the void's ball pointed at through the cut with « Mesurer » writes {written:?}, not \
         « Aire 1256.64 mm² » where it was clicked, or says a measure in the top bar: {:?}",
        driver::said(&app)
    );
}

/// The state the section's panel draws a side in: the chip standing under
/// that side's name, « Derrière : » or « Devant : ».
fn drawn_as(app: &driver::App, side: &str) -> String {
    let name = format!("{side} :");
    let buttons = || app.query_all_by_role(egui::accesskit::Role::Button);
    let named = buttons()
        .find(|node| node.accesskit_node().label().as_deref() == Some(name.as_str()))
        .unwrap_or_else(|| panic!("no side of the panel is named « {name} »"))
        .rect();
    buttons()
        .filter_map(|node| {
            let read = node.accesskit_node().label()?;
            let at = node.rect();
            let under = at.top() >= named.bottom()
                && at.left() < named.right()
                && at.right() > named.left();
            (under && ["cachée", "transparente", "opaque"].contains(&read.as_str()))
                .then_some((read, at))
        })
        .min_by(|(_, one), (_, other)| one.top().total_cmp(&other.top()))
        .map(|(read, _)| read)
        .unwrap_or_else(|| panic!("no state stands under « {name} »"))
}

/// Clicks the name of that side in the section's panel until the side reads
/// `state`.
fn the_side_drawn(app: &mut driver::App, side: &str, state: &str) {
    for _ in 0..3 {
        if drawn_as(app, side) == state {
            return;
        }
        driver::click_the_button(app, &format!("{side} :"));
    }
    panic!("« {side} » never read « {state} »");
}

/// The box hollowed by a ball, cut through its centre. With the side in front
/// of the plane hidden, as the section opens, the pointer on the cube's corner
/// nearest the eye, cut away, lights the ball's wall the line from the eye
/// meets below the plane, not the corner. With that side drawn see-through,
/// the corner and the faces in front, drawn see-through, still let the
/// pointer through to the ball, and a click there writes the area of the whole
/// ball.
#[test]
fn with_the_section_view_on_the_measure_lights_only_what_is_on_the_opaque_side_and_in_sight() {
    let mut app = the_hollow_box_cut_through_its_void(
        "with_the_section_view_on_the_measure_lights_only_what_is_on_the_opaque_side",
    );
    let ball = faces_of_area(
        BOX_WITH_A_SPHERICAL_VOID,
        400.0 * std::f64::consts::PI,
        None,
    );
    driver::click_in_the_ribbon(&mut app, "Mesurer");

    let hidden = lit_at(&mut app, THE_NEAREST_CORNER);
    the_side_drawn(&mut app, "Devant", "transparente");
    let see_through = lit_at(&mut app, THE_NEAREST_CORNER);
    let written = measured_at(&mut app, THE_NEAREST_CORNER);

    let the_ball = |lit: &Option<MeasureLit>| matches!(lit, Some(MeasureLit::Face(face)) if ball.contains(face));
    assert!(
        the_ball(&hidden) && the_ball(&see_through) && texts(&written) == ["Aire 1256.64 mm²"],
        "through the cut, the pointer on the corner in front lights {hidden:?} with that side \
         hidden and {see_through:?} with it see-through, and writes {written:?}, not the ball \
         (face {ball:?}) and « Aire 1256.64 mm² »"
    );
}

/// The box with a hole, imported, and measured with « Mesurer » on its top,
/// 40·30 - π·6², a corner and the rim of its hole, 19 apart, and its front top
/// edge and the rim again, 9 apart: the view writes them as it does, the history
/// is still empty and no sketch is open, and once the part is left for the
/// start screen, the STEP file is as it was, nothing is written in the
/// documents beside it, the recent parts are as they were and the box is not
/// among them.
#[test]
fn measuring_an_imported_step_body_writes_nothing_in_the_part() {
    let test = "measuring_an_imported_step_body_writes_nothing_in_the_part";
    let recents = driver::locations_of(test).config.join("recents.json");
    let remembered = std::fs::read(&recents).ok();
    let mut app = measuring_the_box(test);
    let laid = everything_under(&documents(test));

    let read: Vec<Vec<String>> = [
        ON_THE_TOP,
        DVec3::new(0.0, 0.0, 20.0),
        ON_THE_TOP_RIM,
        ON_THE_FRONT_TOP_EDGE,
        ON_THE_TOP_RIM,
    ]
    .into_iter()
    .map(|point| {
        let written = measured_at(&mut app, point);
        texts(&written).into_iter().map(str::to_owned).collect()
    })
    .collect();
    assert_eq!(
        read,
        [
            vec![THE_TOP_S_AREA],
            vec![],
            vec!["Distance 19 mm"],
            vec!["Longueur 40 mm"],
            vec!["Distance 9 mm"],
        ],
        "the box was not measured as it is to be"
    );
    assert!(
        driver::says(&app, NO_STEP) && !driver::a_sketch_is_open(&app),
        "measuring the imported box left a step in its history or a sketch open: {:?}",
        driver::on_screen(&app)
    );

    driver::click(&mut app, "Accueil");

    assert!(
        std::fs::read_to_string(where_it_lies(test, "box.step"))
            .is_ok_and(|held| held == BOX_WITH_A_HOLE),
        "the STEP file the part came from is written over"
    );
    assert_eq!(
        everything_under(&documents(test)),
        laid,
        "a file is written for the measured part"
    );
    assert_eq!(
        std::fs::read(&recents).ok(),
        remembered,
        "the recent parts are written for the measured part"
    );
    assert!(
        driver::among_the_recent_parts(&app, "box").is_none(),
        "the measured part is among the recent parts"
    );
}

/// Whether a panel titled `title` floats over the view: its title is a label
/// reading exactly that.
fn a_panel_titled(app: &driver::App, title: &str) -> bool {
    app.query_all_by_role(egui::accesskit::Role::Label)
        .any(|node| node.accesskit_node().value().as_deref() == Some(title))
}

/// The box with a hole, imported: « Mesurer » is offered in the Extrusion tab
/// as in the Sketch tab; taken from the Extrusion tab, it lights the corner
/// under the pointer, and a click on the top writes its area.
#[test]
fn the_measure_tool_is_offered_in_the_extrusion_tab_as_well_as_the_sketch_tab() {
    let test = "the_measure_tool_is_offered_in_the_extrusion_tab_as_well_as_the_sketch_tab";
    let mut app = imported(test, "box.step", BOX_WITH_A_HOLE);

    let offered: Vec<(&str, bool)> = ["Esquisse", "Extrusion"]
        .into_iter()
        .map(|tab| {
            driver::click_the_button(&mut app, tab);
            (tab, driver::the_ribbon_s(&app, "Mesurer").is_some())
        })
        .collect();
    assert_eq!(
        offered,
        [("Esquisse", true), ("Extrusion", true)],
        "« Mesurer » is not offered in both tabs: {:?}",
        driver::on_screen(&app)
    );

    driver::click_the_button(&mut app, "Extrusion");
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    let corner = DVec3::new(40.0, 0.0, 20.0);
    let lit = lit_at(&mut app, corner);
    let written = measured_at(&mut app, ON_THE_TOP);
    assert!(
        matches!(lit, Some(MeasureLit::Vertex(at)) if at.distance(corner) <= 1e-9)
            && writes(&written, THE_TOP_S_AREA, ON_THE_TOP, None),
        "« Mesurer » taken from the Extrusion tab lights {lit:?} on the corner and writes \
         {written:?} on the top"
    );
}

/// The box with a hole, « Mesurer » in hand: a palette titled « Mesure »
/// floats over the view, listing nothing yet, the components of a distance
/// switched on. The top, the rim and then the corner `(0, 0, 20)` measured,
/// it lists the three readings in turn — the top's area, the rim's length and
/// the distance from the rim to the corner — while the view writes only the
/// last. Its « Fermer » leaves the tool: the palette is gone and nothing is
/// lit any more; and the tool taken again, the palette lists nothing.
#[test]
fn the_measure_tool_s_palette_lists_what_is_measured_and_closes() {
    let mut app = measuring_the_box("the_measure_tool_s_palette_lists_what_is_measured_and_closes");
    let empty = MeasurePalette {
        listed: Vec::new(),
        components: true,
    };
    let taken = app.state().the_measure_palette();
    assert!(
        taken.as_ref() == Some(&empty) && a_panel_titled(&app, "Mesure"),
        "« Mesurer » taken, the palette is {taken:?}, or no panel titled « Mesure » floats over \
         the view: {:?}",
        driver::said(&app)
    );

    for point in [ON_THE_TOP, ON_THE_TOP_RIM, DVec3::new(0.0, 0.0, 20.0)] {
        driver::click_at_world_point(&mut app, point);
    }
    let listed = app
        .state()
        .the_measure_palette()
        .map(|palette| palette.listed);
    let written = headlines(&app);
    assert!(
        listed.as_deref()
            == Some(
                &[THE_TOP_S_AREA, "Longueur 37.6991 mm", "Distance 19 mm"].map(str::to_owned)[..]
            )
            && texts(&written) == ["Distance 19 mm"],
        "after the top, the rim and the corner, the palette lists {listed:?} and the view writes \
         {written:?}"
    );

    driver::click_exactly(&mut app, "Fermer");
    let closed = app.state().the_measure_palette();
    let lit = lit_at(&mut app, DVec3::new(40.0, 0.0, 20.0));
    assert!(
        closed.is_none()
            && !a_panel_titled(&app, "Mesure")
            && lit.is_none()
            && !driver::says(&app, PROMPT),
        "« Fermer » leaves the palette as {closed:?}, or the tool in hand, lighting {lit:?}: {:?}",
        driver::said(&app)
    );

    driver::click_in_the_ribbon(&mut app, "Mesurer");
    let again = app.state().the_measure_palette();
    assert_eq!(
        again,
        Some(empty),
        "the tool taken again, the palette does not start empty"
    );
}

/// The palette floats over the view only with « Mesurer » in hand on an
/// imported exact body: not on the box with a hole before the tool is taken,
/// not on the same box imported as an STL, where there is nothing to list,
/// and not on a part of one's own, where the tool measures nothing without a
/// sketch.
#[test]
fn the_measure_tool_s_palette_floats_only_with_the_tool_in_hand_on_an_imported_exact_body() {
    let test = "the_measure_tool_s_palette_floats_only_with_the_tool_in_hand";
    let mut exact = imported(&format!("{test}_exact"), "box.step", BOX_WITH_A_HOLE);
    let before = exact.state().the_measure_palette().is_some() || a_panel_titled(&exact, "Mesure");
    driver::click_in_the_ribbon(&mut exact, "Mesurer");
    let in_hand = exact.state().the_measure_palette().is_some() && a_panel_titled(&exact, "Mesure");

    let body = larissa_solid::step::read(BOX_WITH_A_HOLE, 1.0).expect("the box opens");
    let mesh = larissa_solid::stl::of(&body, 0.02, 1.0).expect("the box is written to STL");
    let mut stl = imported(&format!("{test}_stl"), "box.stl", mesh);
    driver::click_in_the_ribbon(&mut stl, "Mesurer");
    let on_a_mesh = stl.state().the_measure_palette().is_some() || a_panel_titled(&stl, "Mesure");

    let mut own = driver::a_block(&format!("{test}_own"));
    driver::click_in_the_ribbon(&mut own, "Mesurer");
    let on_one_s_own =
        own.state().the_measure_palette().is_some() || a_panel_titled(&own, "Mesure");

    assert_eq!(
        (before, in_hand, on_a_mesh, on_one_s_own),
        (false, true, false, false),
        "the palette floats (before the tool, with it, on an STL, on a part of one's own)"
    );
}

/// The components of a distance written in the view: each with the axis it
/// runs along, and the side of that axis it is written on, as long as it
/// reads.
fn components(app: &driver::App) -> Vec<(Along, String, f64)> {
    let mut components: Vec<(Along, String, f64)> = app
        .state()
        .what_the_measure_writes()
        .into_iter()
        .filter_map(|written| {
            let along = written.along?;
            let [start, end] = written.between?;
            let off = end - start;
            let square = match along {
                Along::X => off.y.abs() + off.z.abs(),
                Along::Y => off.x.abs() + off.z.abs(),
                Along::Z => off.x.abs() + off.y.abs(),
            };
            (square <= 1e-9).then(|| (along, written.text, off.length()))
        })
        .collect();
    components.sort_by_key(|(along, _, _)| *along as u8);
    components
}

/// Whether `components` are these, along these axes, each side as long as it
/// reads.
fn components_read(components: &[(Along, String, f64)], expected: &[(Along, &str, f64)]) -> bool {
    components.len() == expected.len()
        && components
            .iter()
            .zip(expected)
            .all(|((along, text, length), (axis, read, side))| {
                along == axis && text == read && (length - side).abs() <= DRAWN_WITHIN
            })
}

/// On the box with a hole: the two opposite corners `(0, 0, 0)` and
/// `(40, 30, 20)` write their distance, √2900, and its three components, 40
/// along X, 30 along Y and 20 along Z, each on a side running along its axis
/// and written in its colour, as a sketch writes how far across and how far
/// up a distance reaches. The corner `(0, 0, 20)` and the rim, at one height,
/// then write 15.2 along X and 11.4 along Y and nothing along Z: as in a
/// sketch, a reach of nothing is not written.
#[test]
fn a_distance_is_written_with_its_three_components_along_x_y_and_z() {
    let mut app =
        measuring_the_box("a_distance_is_written_with_its_three_components_along_x_y_and_z");

    driver::click_at_world_point(&mut app, DVec3::ZERO);
    let written = measured_at(&mut app, DVec3::new(40.0, 30.0, 20.0));
    let across = components(&app);
    assert!(
        texts(&written) == ["Distance 53.8516 mm"]
            && components_read(
                &across,
                &[
                    (Along::X, "40 mm", 40.0),
                    (Along::Y, "30 mm", 30.0),
                    (Along::Z, "20 mm", 20.0),
                ]
            ),
        "the opposite corners write {written:?} with the components {across:?}"
    );

    driver::click_at_world_point(&mut app, DVec3::new(0.0, 0.0, 20.0));
    driver::click_at_world_point(&mut app, ON_THE_TOP_RIM);
    let level = components(&app);
    assert!(
        components_read(
            &level,
            &[(Along::X, "15.2 mm", 15.2), (Along::Y, "11.4 mm", 11.4)]
        ),
        "the corner and the rim, at one height, write the components {level:?}"
    );
}

/// On the box with a hole, the two opposite corners measured: the palette's
/// « Composantes » switched off takes the components out of the view, the
/// distance staying, and the choice is kept in the user's settings, as how
/// many figures a measure is read to is; switched on again, they are back.
#[test]
fn the_palette_s_switch_turns_the_components_off_and_on_and_the_choice_is_kept() {
    let test = "the_palette_s_switch_turns_the_components_off_and_on";
    let mut app = measuring_the_box(test);
    driver::click_at_world_point(&mut app, DVec3::ZERO);
    driver::click_at_world_point(&mut app, DVec3::new(40.0, 30.0, 20.0));
    let on = app.state().the_measure_palette();
    assert!(
        on.as_ref().is_some_and(|palette| palette.components) && components(&app).len() == 3,
        "the opposite corners measured, the palette is {on:?} and the view writes the \
         components {:?}",
        components(&app)
    );

    driver::click(&mut app, "Composantes");
    let off = (
        app.state()
            .the_measure_palette()
            .map(|palette| palette.components),
        components(&app).len(),
        texts(&headlines(&app)) == ["Distance 53.8516 mm"],
        driver::saved_settings(test).viewport.measure_components,
    );
    driver::click(&mut app, "Composantes");
    let back = (
        app.state()
            .the_measure_palette()
            .map(|palette| palette.components),
        components(&app).len(),
        texts(&headlines(&app)) == ["Distance 53.8516 mm"],
        driver::saved_settings(test).viewport.measure_components,
    );

    assert_eq!(
        (off, back),
        ((Some(false), 0, true, false), (Some(true), 3, true, true)),
        "« Composantes » switched off, then on: (the palette's switch, the components written, \
         the distance still written, the choice kept)"
    );
}

/// Whether « Mesurer » is in hand on the part: its palette floats over the
/// view, and the corner `(40, 0, 20)` lights under the pointer.
fn the_measure_is_in_hand(app: &mut driver::App) -> bool {
    let corner = DVec3::new(40.0, 0.0, 20.0);
    let lit = lit_at(app, corner);
    app.state().the_measure_palette().is_some()
        && matches!(lit, Some(MeasureLit::Vertex(at)) if at.distance(corner) <= 1e-9)
}

/// On the box with a hole, as « Échap » steps out of a sketch's tool: with a
/// corner picked and waiting, the first « Échap » lets go of the pick and
/// leaves « Mesurer » in hand; the second, nothing left waiting, puts the tool
/// down — no palette, nothing lit. Taken again, one « Échap » with nothing
/// waiting puts it down at once.
#[test]
fn a_second_escape_puts_the_measure_tool_down() {
    let mut app = measuring_the_box("a_second_escape_puts_the_measure_tool_down");
    measured_at(&mut app, DVec3::new(0.0, 0.0, 20.0));

    driver::press(&mut app, egui::Key::Escape);
    let after_one = the_measure_is_in_hand(&mut app);
    driver::press(&mut app, egui::Key::Escape);
    let after_two = the_measure_is_in_hand(&mut app);
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    let taken_again = the_measure_is_in_hand(&mut app);
    driver::press(&mut app, egui::Key::Escape);
    let with_nothing_waiting = the_measure_is_in_hand(&mut app);

    assert_eq!(
        (after_one, after_two, taken_again, with_nothing_waiting),
        (true, false, true, false),
        "« Mesurer » in hand: after an « Échap » with a corner waiting, after a second, taken \
         again, after an « Échap » with nothing waiting"
    );
}

/// On the box with a hole, the top measured a hundred times over in one
/// session, far more lines than the view is high: the palette still holds all
/// hundred readings, and its « Composantes » stands
/// inside the view, where a click reaches it and turns the components off —
/// however long the list grows, it never pushes the switch out of the view.
#[test]
fn after_a_hundred_readings_the_palette_s_switch_still_stands_in_the_view() {
    let mut app = measuring_the_box("after_a_hundred_readings_the_palette_s_switch_still_stands");
    for _ in 0..100 {
        driver::click_at_world_point(&mut app, ON_THE_TOP);
    }

    let listed = app
        .state()
        .the_measure_palette()
        .map_or(0, |palette| palette.listed.len());
    let switch = app.get_by_label("Composantes").rect();
    let in_the_view = driver::stands_inside_the_view(&app, switch);
    assert!(
        listed == 100 && in_the_view,
        "after a hundred readings, the palette holds {listed} of them, and its « Composantes » \
         stands at {switch:?}, inside the view: {in_the_view}"
    );
    driver::click_exactly(&mut app, "Composantes");
    let components = app
        .state()
        .the_measure_palette()
        .map(|palette| palette.components);
    assert_eq!(
        components,
        Some(false),
        "a click on « Composantes » does not turn the components off"
    );
}

/// Every line of text written inside the view, in the order it stands from
/// the top: the palette's, which floats there.
fn written_inside_the_view(app: &driver::App) -> Vec<String> {
    let mut lines: Vec<(f32, String)> = app
        .query_all_by_role(egui::accesskit::Role::Label)
        .filter(|node| driver::stands_inside_the_view(app, node.rect()))
        .filter_map(|node| Some((node.rect().top(), node.accesskit_node().value()?)))
        .collect();
    lines.sort_by(|one, other| one.0.total_cmp(&other.0));
    lines.into_iter().map(|(_, line)| line).collect()
}

/// On the box with a hole, the top, the rim and then the corner `(0, 0, 20)`
/// measured: the palette writes each of the three readings on a line of its
/// own, in the order they were made, where the user reads them — not only in
/// what it holds.
#[test]
fn the_palette_writes_each_reading_on_a_line_of_its_own() {
    let mut app = measuring_the_box("the_palette_writes_each_reading_on_a_line_of_its_own");
    for point in [ON_THE_TOP, ON_THE_TOP_RIM, DVec3::new(0.0, 0.0, 20.0)] {
        driver::click_at_world_point(&mut app, point);
    }

    let lines: Vec<String> = written_inside_the_view(&app)
        .into_iter()
        .filter(|line| {
            ["Aire ", "Longueur ", "Distance "]
                .iter()
                .any(|word| line.starts_with(word))
        })
        .collect();

    assert_eq!(
        lines,
        [THE_TOP_S_AREA, "Longueur 37.6991 mm", "Distance 19 mm"],
        "the palette's lines, as written inside the view"
    );
}

/// On the box with a hole, the top and the rim measured, then the tool put
/// down with two « Échap » — the way to leave it other than « Fermer » on an
/// imported part, which offers no other tool — and « Mesurer » taken again:
/// the palette starts empty, as after « Fermer »; it lists what was measured
/// since the tool was last taken, however it was left.
#[test]
fn the_palette_starts_empty_when_the_tool_is_put_down_with_escape_and_taken_again() {
    let mut app =
        measuring_the_box("the_palette_starts_empty_when_the_tool_is_put_down_with_escape");
    for point in [ON_THE_TOP, ON_THE_TOP_RIM] {
        driver::click_at_world_point(&mut app, point);
    }
    let before = app
        .state()
        .the_measure_palette()
        .map(|palette| palette.listed.len());

    driver::press(&mut app, egui::Key::Escape);
    driver::press(&mut app, egui::Key::Escape);
    let put_down = app.state().the_measure_palette();
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    let after = app
        .state()
        .the_measure_palette()
        .map(|palette| palette.listed);

    assert!(
        before == Some(2) && put_down.is_none() && after == Some(Vec::new()),
        "the palette held {before:?} readings, was {put_down:?} after two « Échap », and with \
         « Mesurer » taken again lists {after:?}, not nothing"
    );
}

/// On the box with a hole, with no section: its corner `(0, 30, 0)` and the
/// middle of its edge along `y = 30` on the ground, `(20, 30, 0)`, stand
/// behind it, the box between them and the eye. The pointer on either lights
/// neither, the face in front of them showing there instead; a click on the
/// hidden corner measures that face, writing its area, rather than picking
/// the corner, which would write nothing.
#[test]
fn a_corner_and_an_edge_behind_the_box_are_neither_lit_nor_picked() {
    let mut app =
        measuring_the_box("a_corner_and_an_edge_behind_the_box_are_neither_lit_nor_picked");
    let (corner, middle) = (DVec3::new(0.0, 30.0, 0.0), DVec3::new(20.0, 30.0, 0.0));

    let on_the_corner = lit_at(&mut app, corner);
    let on_the_edge = lit_at(&mut app, middle);
    let written = measured_at(&mut app, corner);

    assert!(
        matches!(on_the_corner, Some(MeasureLit::Face(_)))
            && matches!(on_the_edge, Some(MeasureLit::Face(_)))
            && written.len() == 1
            && written[0].text.starts_with("Aire "),
        "behind the box, the corner lights {on_the_corner:?} and the edge {on_the_edge:?}, and a \
         click on the corner writes {written:?}, not a face in front and its area"
    );
}

/// The components switched off and kept so in the user's settings: the box
/// with a hole imported by an application opened on those settings, « Mesurer »
/// taken, the palette's switch stands off, and the two opposite corners write
/// their distance and no component.
#[test]
fn the_components_switched_off_stay_off_when_the_application_opens_again() {
    let mut profiles = larissa_prefs::Profiles::default();
    profiles.active_mut().viewport.measure_components = false;
    let mut app = imported_with(
        "the_components_switched_off_stay_off_when_the_application_opens_again",
        "box.step",
        BOX_WITH_A_HOLE,
        &profiles,
    );
    driver::click_in_the_ribbon(&mut app, "Mesurer");

    driver::click_at_world_point(&mut app, DVec3::ZERO);
    driver::click_at_world_point(&mut app, DVec3::new(40.0, 30.0, 20.0));

    let switch = app
        .state()
        .the_measure_palette()
        .map(|palette| palette.components);
    let written = components(&app);
    assert!(
        switch == Some(false)
            && written.is_empty()
            && texts(&headlines(&app)) == ["Distance 53.8516 mm"],
        "on settings that keep the components off, the palette's switch is {switch:?} and the \
         view writes the components {written:?} beside {:?}",
        texts(&headlines(&app))
    );
}

/// Whether the top bar — outside the view — says `text`.
fn the_bar_says(app: &driver::App, text: &str) -> bool {
    app.query_all_by_role(egui::accesskit::Role::Label)
        .filter(|node| !driver::stands_inside_the_view(app, node.rect()))
        .filter_map(|node| node.accesskit_node().value())
        .any(|said| said.contains(text))
}

/// The section's step stands in the top bar over nothing but its own word:
/// on the box with a hole, the section view opened says its step there; with
/// « Mesurer » then taken, the tool's prompt stands instead. On the box
/// imported as an STL, the section view opened and « Mesurer » taken, a click
/// on the mesh leaves the bar saying a mesh has no faces.
#[test]
fn the_section_s_step_stands_in_the_bar_only_over_its_own_word() {
    let test = "the_section_s_step_stands_in_the_bar_only_over_its_own_word";
    let mut app = imported(test, "box.step", BOX_WITH_A_HOLE);
    driver::click_in_the_bar(&mut app, "Vue en coupe");
    let alone = the_bar_says(&app, "Vue en coupe — étape");
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    let measuring = (
        the_bar_says(&app, PROMPT),
        the_bar_says(&app, "Vue en coupe — étape"),
    );

    let body = larissa_solid::step::read(BOX_WITH_A_HOLE, 1.0).expect("the box opens");
    let mesh = larissa_solid::stl::of(&body, 0.02, 1.0).expect("the box is written to STL");
    let mut stl = imported(&format!("{test}_stl"), "box.stl", mesh);
    driver::click_in_the_bar(&mut stl, "Vue en coupe");
    driver::click_in_the_ribbon(&mut stl, "Mesurer");
    driver::click_at_world_point(&mut stl, DVec3::new(10.0, 5.0, 0.0));
    let on_the_mesh = the_bar_says(&stl, A_MESH_HAS_NO_FACES);

    assert_eq!(
        (alone, measuring, on_the_mesh),
        (true, (true, false), true),
        "the bar says (the section's step with the section alone, (the prompt, the section's \
         step) with « Mesurer » in hand, the mesh sentence on the mesh under the section)"
    );
}
