//! A part imported from a STEP, measured and cut through the whole
//! application: « Mesurer » pointed at a face, a vertex or an edge of its body
//! reads in the top bar, where the measure of a sketch says what it waits
//! for, and writes nothing in the part; the section view cuts it as it cuts a
//! part of one's own. An imported STL is a mesh, which has no face to measure.
//!
//! The parts are the FreeCAD exports the kernel's tests read, under
//! `crates/solid/tests/fixtures/`, imported from the start screen as a user
//! imports a file: the system's open dialog answers with the file laid in the
//! documents of the run.
//!
//! Closes #1197. What the body answers — an area, a length, a shortest
//! distance, what is left of it behind a plane — is the kernel's, held in
//! `crates/solid/tests/a_body_read_from_step_is_measured.rs`; these are the
//! bullets only the whole application holds. The issue writes the tool's name
//! in bold; it is quoted here, as the interface's own words are.
//! - Pointing at a face of an imported STEP body with « Mesurer » reads its
//!   area; pointing at two vertices or edges reads the shortest distance
//!   between them; under test, on a body with a curved face and a void — the
//!   narrow wall of the turned shaft FreeCAD exported, a cylinder, pointed at
//!   with « Mesurer », reads its area in the top bar, and no sketch starts —
//!   `the_measure_tool_on_a_curved_face_of_an_imported_step_body_reads_its_area_in_the_top_bar`;
//!   the box FreeCAD hollowed by a ball, cut open through the section view, its
//!   void's ball pointed at with « Mesurer », reads the area of the sphere in
//!   the top bar —
//!   `the_measure_tool_on_the_ball_of_an_imported_void_reads_its_area_in_the_top_bar`;
//!   on the box FreeCAD bored, the rim of its hole and then a corner read the
//!   shortest distance between them, and the box's edge and then the rim
//!   theirs —
//!   `the_measure_tool_reads_an_edge_s_length_at_once_and_the_shortest_distance_to_a_second_pick_then_starts_again`;
//!   two corners read their distance —
//!   `under_the_measure_tool_a_vertex_wins_over_an_edge_and_an_edge_over_a_face`;
//!   each figure against its closed form is the kernel's, held beside its
//!   tests
//! - from the issue's "What it does", an edge picked alone reads its length at
//!   once, and a second pick reads the distance and ends the measure, the
//!   next click starting another —
//!   `the_measure_tool_reads_an_edge_s_length_at_once_and_the_shortest_distance_to_a_second_pick_then_starts_again`;
//!   and a vertex wins over an edge, and an edge over a face, when several are
//!   under the pointer —
//!   `under_the_measure_tool_a_vertex_wins_over_an_edge_and_an_edge_over_a_face`
//! - from the issue's "What must not break", a measure writes nothing in the
//!   part: after a face, a vertex and an edge are measured, the history, the
//!   body and the file it came from are as they were, and nothing is written —
//!   `measuring_an_imported_step_body_writes_nothing_in_the_part`
//! - On an imported STL, « Mesurer » reads nothing and says a mesh has no faces
//!   — the tool pointed at the mesh reads no figure, and the top bar says a
//!   mesh has no faces —
//!   `the_measure_tool_on_an_imported_stl_reads_nothing_and_says_a_mesh_has_no_faces`;
//!   that the kernel gives a mesh no area and no length is held beside its
//!   tests
//! - The section view cuts an imported STEP body through its void, under
//!   test, and leaves the part as it was — the box FreeCAD hollowed by a ball,
//!   the section panel opened and its plane set through the ball's centre,
//!   shows the void, and once the view is turned off the part's history and
//!   body are as they were and nothing is written —
//!   `the_section_view_cuts_an_imported_step_body_through_its_void_and_leaves_the_part_as_it_was`;
//!   the cut itself is the kernel's, held beside its tests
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

use std::path::PathBuf;

use glam::DVec3;

/// The start screen's one import, as the user reads it.
const IMPORT: &str = "Importer un STEP ou un STL…";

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

/// Halfway up the shaft's narrow wall, on the side facing the corner the view
/// opens on, `(1, -1, 1)`.
const ON_THE_NARROW_WALL: DVec3 = DVec3::new(9.899_494_936_611_665, -9.899_494_936_611_665, 28.0);

/// The application for `test` on the part `text` opens as, imported from the
/// start screen under the name `file`.
fn imported(test: &str, file: &str, text: &str) -> driver::App {
    let path: PathBuf = driver::locations_of(test)
        .documents
        .expect("the driver gives every run a documents folder")
        .join("Imports")
        .join(file);
    let dialogs = driver::Dialogs::answering(None, Some(path.clone()));
    let mut app =
        driver::open_with_profiles_and_dialogs(test, &larissa_prefs::Profiles::default(), &dialogs);
    std::fs::create_dir_all(path.parent().expect("a folder holds the file"))
        .expect("the folder is made");
    std::fs::write(&path, text).expect("the STEP file is laid");
    driver::click(&mut app, IMPORT);
    assert!(
        app.state().where_the_view_shows(DVec3::ZERO).is_some(),
        "{file} does not open, the bar saying {:?}",
        driver::said(&app)
    );
    app
}

/// The shaft's narrow wall is a cylinder of radius 14 from 16 up to 40, of
/// area 2π·14·24 = 672π mm², which the top bar reads to six figures, as many
/// as a measure shows unless asked for fewer.
#[test]
fn the_measure_tool_on_a_curved_face_of_an_imported_step_body_reads_its_area_in_the_top_bar() {
    let test = "the_measure_tool_on_a_curved_face_of_an_imported_step_body_reads_its_area";
    let mut app = imported(test, "shaft.step", TURNED_SHAFT);

    driver::click_in_the_ribbon(&mut app, "Mesurer");
    driver::click_at_world_point(&mut app, ON_THE_NARROW_WALL);

    assert!(
        driver::says(&app, "Aire 2111.15 mm²"),
        "the narrow wall pointed at with « Mesurer » does not read « Aire 2111.15 mm² » in the \
         top bar, which says {:?}",
        driver::said(&app)
    );
    assert!(
        !driver::a_sketch_is_open(&app),
        "a click on the imported shaft with « Mesurer » starts a sketch"
    );
}

/// What the top bar reads of a measure, if anything: an area, a length or a
/// distance.
fn a_measure_read(app: &driver::App) -> Option<String> {
    driver::said(app).into_iter().find(|said| {
        ["Aire ", "Longueur ", "Distance "]
            .iter()
            .any(|reading| said.starts_with(reading))
    })
}

/// Clicks with « Mesurer » at `point` of the world, and says what the top bar
/// reads of a measure then.
fn measured_at(app: &mut driver::App, point: DVec3) -> Option<String> {
    driver::click_at_world_point(app, point);
    a_measure_read(app)
}

/// On the box with a hole: the top's rim alone reads its length, 12π, at once;
/// the corner `(0, 0, 20)` then reads its distance from the rim, 25 from the
/// hole's axis less the radius, 19, and ends the measure; the front top edge
/// then starts another, reading its own length, 40; and the rim after it reads
/// the distance between the two edges, 15 - 6 = 9.
#[test]
fn the_measure_tool_reads_an_edge_s_length_at_once_and_the_shortest_distance_to_a_second_pick_then_starts_again()
 {
    let test = "the_measure_tool_reads_an_edge_s_length_at_once_and_the_shortest_distance";
    let mut app = imported(test, "box.step", BOX_WITH_A_HOLE);
    driver::click_in_the_ribbon(&mut app, "Mesurer");

    let read = [
        measured_at(&mut app, ON_THE_TOP_RIM),
        measured_at(&mut app, DVec3::new(0.0, 0.0, 20.0)),
        measured_at(&mut app, ON_THE_FRONT_TOP_EDGE),
        measured_at(&mut app, ON_THE_TOP_RIM),
    ];

    let expected = [
        "Longueur 37.6991 mm",
        "Distance 19 mm",
        "Longueur 40 mm",
        "Distance 9 mm",
    ];
    assert_eq!(
        read.each_ref().map(Option::as_deref),
        expected.map(Some),
        "the rim, the corner, the front top edge and the rim again, picked in turn with \
         « Mesurer », read in the top bar"
    );
}

/// On the box with a hole: a click on the corner `(40, 0, 20)`, where three
/// edges and three faces meet, takes the vertex, which reads nothing alone,
/// neither an edge's length nor a face's area; a second on the corner
/// `(0, 30, 20)` reads the distance between the two corners, √(40² + 30²) =
/// 50. A click then on the middle of the front top edge, where two faces meet
/// and no vertex is near, starts another measure with the edge, which reads
/// its length rather than a face's area.
#[test]
fn under_the_measure_tool_a_vertex_wins_over_an_edge_and_an_edge_over_a_face() {
    let test = "under_the_measure_tool_a_vertex_wins_over_an_edge_and_an_edge_over_a_face";
    let mut app = imported(test, "box.step", BOX_WITH_A_HOLE);
    driver::click_in_the_ribbon(&mut app, "Mesurer");

    let read = [
        measured_at(&mut app, DVec3::new(40.0, 0.0, 20.0)),
        measured_at(&mut app, DVec3::new(0.0, 30.0, 20.0)),
        measured_at(&mut app, ON_THE_FRONT_TOP_EDGE),
    ];

    assert_eq!(
        read.each_ref().map(Option::as_deref),
        [None, Some("Distance 50 mm"), Some("Longueur 40 mm")],
        "a corner, another corner and the front top edge, picked in turn with « Mesurer », \
         read in the top bar"
    );
}
