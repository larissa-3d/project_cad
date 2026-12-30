//! A 3D part, imported from a STEP or made in the application, measured and
//! cut through the whole application: « Mesurer » lights the vertex, the edge
//! or the face of its body under the pointer and writes what it measures in
//! the view, as the measure of a sketch does, the top bar keeping only the
//! tool's prompt; what it measures is what is drawn, the part read back to an
//! earlier step or a volume hidden; it writes nothing in the part; and the
//! section view cuts an imported part as it cuts a part of one's own. An
//! imported STL is a mesh, which has no face to measure.
//!
//! The parts of one's own are written in code, in the application's own
//! steps, over the block the driver makes, and opened from the start screen's
//! recent parts.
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
//! - With « Mesurer » (Sketch tab or Extrusion tab) on a 3D body, a part of
//!   one's own or an imported STEP, a vertex, an edge or a face lights up under
//!   the pointer; pointing at a face writes its area in the view; pointing at
//!   two vertices or edges writes the shortest distance between them, with a
//!   line between the two nearest points; under test, on an imported body with
//!   a curved face and a void and on a part of one's own, also when it is read
//!   back to an earlier step; the palette shows the current reading — on the
//!   box with a hole made in the application, as on the imported one: a
//!   corner lights, the top, the rim and a corner write their area, length and
//!   distance, the palette shows the distance read, and two corners write the
//!   three components —
//!   `on_a_part_of_one_s_own_the_measure_tool_lights_and_writes_as_on_an_imported_body`;
//!   read back to the block before its hole, the top lights where the rim will
//!   be and writes its whole area, and read to its end, the rim and the holed
//!   top — `a_part_of_one_s_own_read_back_to_an_earlier_step_is_measured_as_it_is_drawn`;
//!   on the imported box, a corner, an edge and a face of the box FreeCAD bored each
//!   light up under the pointer, and nothing beside it —
//!   `under_the_measure_tool_a_vertex_wins_over_an_edge_and_an_edge_over_a_face`;
//!   the narrow wall of the turned shaft FreeCAD exported, a cylinder, writes
//!   its area and its perimeter on one pill in the view where it was clicked,
//!   as a sketch writes an area —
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
//!   the palette shows the reading made now and no history: a face's area and
//!   perimeter, an edge's length alone with « — » for X, Y and Z, a distance
//!   with its three components, « — » for nothing read and for a vertex
//!   alone, each reading replacing the last; its « Fermer » leaves the tool,
//!   and the tool taken again shows nothing read —
//!   `the_measure_tool_s_palette_shows_the_reading_made_now_and_closes`; it
//!   floats with the tool in hand on an exact body, imported or of one's own,
//!   never on an STL nor with no tool —
//!   `the_measure_tool_s_palette_floats_with_the_tool_in_hand_on_an_exact_body_and_never_on_a_mesh`;
//!   it writes its rows where the user reads them —
//!   `the_palette_writes_its_rows_where_the_user_reads_them`; it shows nothing
//!   read when the tool is put down otherwise than by « Fermer » and taken
//!   again —
//!   `the_palette_shows_nothing_read_when_the_tool_is_put_down_with_escape_and_taken_again`;
//!   it keeps one size, width and height, whatever it shows —
//!   `the_palette_keeps_one_size_whatever_it_shows`; it is dressed in colours,
//!   X, Y and Z in the colours of their axes —
//!   `the_palette_writes_x_y_and_z_in_the_colours_of_their_axes` — the rest of
//!   its dress, the headline in the measure's colour, the values in the
//!   pills' monospace face, the labels dimmer, a bar or a chip per row, is
//!   left to the eye: no test reads it; and each figure against its closed
//!   form is the kernel's, held beside its tests. Two tests went with the
//!   history the palette no longer keeps: the one reading every reading on a
//!   line of its own, now the rows of the reading made now, and the one keeping
//!   the switch in view however long the list grew, there being no list and no
//!   switch in it any more
//! - from the issue's "What it does", a distance is written by default with
//!   its three components along X, Y and Z, each on a side running along its
//!   axis, in that axis' colour, as a sketch writes how far across and up a
//!   distance reaches; as in a sketch, a reach of nothing is not written —
//!   `a_distance_is_written_with_its_three_components_along_x_y_and_z`;
//!   switching them off is a setting of the application, « Composantes d'une
//!   distance » in the preferences next to the figures of a measure, which
//!   takes them out of the view and leaves them read in the palette, and is
//!   kept in the user's settings —
//!   `the_components_switched_off_in_the_preferences_leave_the_view_and_stay_in_the_palette`,
//!   the switch held to its field in `the_preferences.rs`; and the palette
//!   holds no switch of them any more —
//!   `the_palette_holds_no_switch_of_the_components`. The palette's own switch,
//!   and its test, went with the decision to move it to the preferences
//! - from the issue's "What it does", an edge picked alone writes its length
//!   near its middle at once, a second pick writes the distance and ends the
//!   measure, the next click starting another, and the top bar keeps only the
//!   prompt « Cliquez ce que vous voulez mesurer » —
//!   `the_measure_tool_writes_an_edge_s_length_at_once_and_the_shortest_distance_to_a_second_pick_then_starts_again`;
//!   and a vertex wins over an edge, and an edge over a face, when several are
//!   under the pointer, a vertex picked alone writing nothing —
//!   `under_the_measure_tool_a_vertex_wins_over_an_edge_and_an_edge_over_a_face`
//! - from the issue's "What it does" and its decision 8, what is measured is
//!   what is drawn: a volume made invisible is neither lit nor measured, the
//!   part measured as it is drawn without it —
//!   `a_volume_made_invisible_is_neither_lit_nor_measured`; and under the
//!   section view a part of one's own is measured whole, as an imported one is
//!   — `under_the_section_a_part_of_one_s_own_is_measured_whole`
//! - from the issue's "What it does", a part of one's own with a sketch open
//!   keeps the sketch's measure, as before — no test: `measuring.rs` and the
//!   tests of `input/reading.rs` are the net, and they hold as they were
//! - from the issue's "What must not break", a measure writes nothing in a
//!   part of one's own either: its history, what is left to undo and its file
//!   are as they were — `measuring_a_part_of_one_s_own_writes_nothing_in_it`
//! - found in review: on a part of one's own, where tools other than
//!   « Mesurer » are offered, another tool taken drops the measure and
//!   leaves the palette showing nothing read when « Mesurer » is taken again —
//!   `on_a_part_of_one_s_own_another_tool_taken_drops_the_measure_and_empties_the_palette`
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
//!   from is as it was, nothing is written beside it, and the recent parts are
//!   as opening it left them, which remembers it since #1214 —
//!   `measuring_an_imported_step_body_writes_nothing_in_the_part`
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
//!
//! Closes #1216 — the screen's half of "A STEP of two solids opens as two
//! reference bodies"; the reader's half is transcribed in
//! `crates/solid/tests/a_step_file_of_several_solids.rs` and the part's in
//! `crates/part/tests/a_step_file_opens_as_a_reference_part.rs`.
//! - both bodies are drawn —
//!   `both_bodies_of_an_imported_step_of_two_are_drawn`; in the part's picture —
//!   no test: here; `picture` is private to the crate, so it is held in
//!   `crates/app/src/picture/scene/tests.rs`
//! - both bodies are picked and measured, the distance between the two
//!   included —
//!   `the_second_body_s_vertex_edge_and_face_are_lit_and_measured_as_the_first_s_are`,
//!   `a_distance_is_measured_between_an_element_of_one_body_and_an_element_of_the_other`,
//!   `a_body_in_front_hides_the_corner_of_the_other_from_the_hand`; that the
//!   face lit is that body's and not the one of the same number on the other —
//!   no test: the harness reads a lit face as its number alone, so only the
//!   area measured on it tells which body it is of
//! - both bodies are sectioned —
//!   `the_section_view_cuts_both_bodies_of_an_imported_step_of_two`,
//!   `the_section_s_handle_lies_over_the_middle_of_both_bodies_and_is_pulled_past_the_shorter`;
//!   and cut once, not every frame — no test: here; the cuts are counted in
//!   `crates/app/src/screens/viewport/matter/tests.rs`
//! - both bodies are framed —
//!   `an_imported_step_of_two_bodies_far_apart_opens_framed_on_both_and_recadrer_frames_both`
//! - from the issue, a file of one solid opens as before: the part is framed on
//!   opening only when the file holds several bodies, one solid placed far from
//!   the origin opening on the camera it opened on, « Recadrer » still bringing
//!   it into view —
//!   `an_imported_step_of_one_body_opens_on_the_camera_it_opened_on_before_and_recadrer_frames_it`
//! - the part is not refused what one body is offered, the open-mesh notice
//!   and the STEP export — no test: a body read from a STEP is exact, so it is
//!   always closed and never empty, and the first body answers as both would
//!
//! Closes #1469 — the whole transcription is in
//! `crates/solid/tests/the_section_of_a_part_with_a_b_spline_face_is_filled.rs`;
//! this is the section view's half.
//! - In the application the section view of the box is filled, and does not
//!   change from frame to frame —
//!   `the_section_view_of_an_imported_bulging_box_is_filled_and_stays_as_it_is`
//! - the face that fills the cut is no face of the part: the pointer on it
//!   lights nothing and a click writes nothing —
//!   `the_measure_tool_on_the_cut_of_an_imported_bulging_box_lights_and_writes_nothing`
//! - found in review: a flat face of the part lying in the cutting plane is
//!   still measured there, with a free form as without —
//!   `a_flat_face_in_the_plane_of_the_section_is_lit_and_measured_beside_the_cut`

mod driver;
#[path = "../../solid/tests/patches/mod.rs"]
mod patches;

use std::path::PathBuf;

use driver::step_files::{a_block_s_step, in_one_file};
use driver::{corners_of, out_of_the_view};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use glam::{DVec2, DVec3};
use larissa_app::app::on_screen::{Along, MeasureLit, MeasureWritten};
use larissa_part::PartDocument;
use larissa_part::history::{ExtrusionMode, Operation, PointRef};
use larissa_sketch::WorkPlane;

/// Reads a file of one solid.
fn read_solid(
    text: &str,
    millimetres_per_unit: f64,
) -> Result<larissa_solid::Body, larissa_solid::step::Unread> {
    larissa_solid::step::read(text, millimetres_per_unit).map(|mut bodies| {
        assert_eq!(bodies.len(), 1, "a file of one solid is read as several");
        bodies.remove(0)
    })
}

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

/// The box's top as the view writes it: its area, 40·30 less the hole's 6² π,
/// and its perimeter, its four sides and the hole's rim, 2·(40 + 30) + 2π·6.
const THE_TOP_S_READING: &str = "Aire 1086.9 mm²\nPérimètre 177.6991 mm";

/// A block's top of 40 by 30 with no hole, as the view writes it.
const THE_WHOLE_TOP: &str = "Aire 1200 mm²\nPérimètre 140 mm";

/// What the palette shows of nothing measured, or of a vertex picked alone,
/// which measures nothing yet: the card of a length, every value « — ».
fn nothing_read() -> Vec<(String, String)> {
    rows(&[("Longueur", "—"), ("X", "—"), ("Y", "—"), ("Z", "—")])
}

/// The palette's rows, each its label and its value as written.
fn rows(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(label, value)| ((*label).to_owned(), (*value).to_owned()))
        .collect()
}

/// What the palette shows of the box's top: its area and its perimeter.
fn the_top_s_rows() -> Vec<(String, String)> {
    rows(&[("Aire", "1086.9 mm²"), ("Périmètre", "177.6991 mm")])
}

/// What the palette shows of the rim picked alone: its length, and no
/// component, a lone edge having none.
fn the_rim_s_rows() -> Vec<(String, String)> {
    rows(&[
        ("Longueur", "37.6991 mm"),
        ("X", "—"),
        ("Y", "—"),
        ("Z", "—"),
    ])
}

/// What the palette shows of the distance from the rim to the corner
/// `(0, 0, 20)`: 19, from `(15.2, 11.4, 20)`, its reach along Z nothing, which
/// the palette, a fixed row, writes « 0 mm ».
fn the_rim_to_the_corner_s_rows() -> Vec<(String, String)> {
    rows(&[
        ("Distance", "19 mm"),
        ("X", "15.2 mm"),
        ("Y", "11.4 mm"),
        ("Z", "0 mm"),
    ])
}

/// The palette's rows, while it floats.
fn the_palette_s_rows(app: &driver::App) -> Option<Vec<(String, String)>> {
    app.state()
        .the_measure_palette()
        .map(|palette| palette.rows)
}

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
    let body = read_solid(text, 1.0).expect("the part opens");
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
/// a measure shows unless asked for fewer, with its perimeter, its two rims,
/// 2·2π·14, on one pill where the wall was clicked, as a sketch writes an
/// area; the top bar keeps the prompt alone, and no sketch starts.
#[test]
fn the_measure_tool_on_a_curved_face_of_an_imported_step_body_writes_its_area_in_the_view() {
    let test = "the_measure_tool_on_a_curved_face_of_an_imported_step_body_writes_its_area";
    let mut app = imported(test, "shaft.step", TURNED_SHAFT);
    driver::click_in_the_ribbon(&mut app, "Mesurer");

    let written = measured_at(&mut app, ON_THE_NARROW_WALL);

    assert!(
        writes(
            &written,
            "Aire 2111.15 mm²\nPérimètre 175.9292 mm",
            ON_THE_NARROW_WALL,
            None
        ),
        "the narrow wall pointed at with « Mesurer » writes {written:?}, not its area and its \
         perimeter, « Aire 2111.15 mm² » and « Périmètre 175.9292 mm », where it was clicked"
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
    let exact = read_solid(BOX_WITH_A_HOLE, 1.0).expect("the box opens");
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
        writes(&top, THE_TOP_S_READING, ON_THE_TOP, None)
            && started.is_empty()
            && writes(
                &ended,
                "Distance 30 mm",
                (second + third) / 2.0,
                Some([second, third])
            ),
        "after a corner, the top writes {top:?}, a corner then {started:?} and the next \
         {ended:?}, not « {THE_TOP_S_READING} », nothing and then « Distance 30 mm »"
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
    let laid = driver::everything_under(&documents(test));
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
        driver::everything_under(&documents(test)),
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
/// documents beside it, and the recent parts are as opening it left them.
#[test]
fn measuring_an_imported_step_body_writes_nothing_in_the_part() {
    let test = "measuring_an_imported_step_body_writes_nothing_in_the_part";
    let mut app = measuring_the_box(test);
    let recents = driver::locations_of(test).config.join("recents.json");
    let remembered = std::fs::read(&recents).ok();
    let laid = driver::everything_under(&documents(test));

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
            vec![THE_TOP_S_READING],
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
        driver::everything_under(&documents(test)),
        laid,
        "a file is written for the measured part"
    );
    assert_eq!(
        std::fs::read(&recents).ok(),
        remembered,
        "the recent parts are written by measuring the part"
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
            && writes(&written, THE_TOP_S_READING, ON_THE_TOP, None),
        "« Mesurer » taken from the Extrusion tab lights {lit:?} on the corner and writes \
         {written:?} on the top"
    );
}

/// The box with a hole, « Mesurer » in hand: a palette titled « Mesure »
/// floats over the view and shows the reading made now, and nothing else — no
/// history. Nothing measured yet, it shows the card of a length with « — » for
/// every value. The top clicked, it shows the top's area and perimeter; the
/// rim then, its length, and « — » for X, Y and Z, a lone edge having no
/// components; the corner `(0, 0, 20)` then, the distance from the rim and its
/// three components, the one along Z « 0 mm »; and the corner `(40, 0, 20)`
/// then, a vertex alone, nothing read again. Each reading replaces the last.
/// Its « Fermer » leaves the tool: the palette is gone and nothing is lit any
/// more; and the tool taken again, the palette shows nothing read.
#[test]
fn the_measure_tool_s_palette_shows_the_reading_made_now_and_closes() {
    let mut app =
        measuring_the_box("the_measure_tool_s_palette_shows_the_reading_made_now_and_closes");
    let titled = a_panel_titled(&app, "Mesure");
    let mut shown = vec![the_palette_s_rows(&app)];
    for point in [
        ON_THE_TOP,
        ON_THE_TOP_RIM,
        DVec3::new(0.0, 0.0, 20.0),
        DVec3::new(40.0, 0.0, 20.0),
    ] {
        driver::click_at_world_point(&mut app, point);
        shown.push(the_palette_s_rows(&app));
    }
    assert!(
        titled
            && shown
                == [
                    Some(nothing_read()),
                    Some(the_top_s_rows()),
                    Some(the_rim_s_rows()),
                    Some(the_rim_to_the_corner_s_rows()),
                    Some(nothing_read()),
                ],
        "titled « Mesure »: {titled}; with nothing read, then after the top, the rim, a corner \
         and another corner, the palette shows {shown:?}"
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
    assert_eq!(
        the_palette_s_rows(&app),
        Some(nothing_read()),
        "the tool taken again, the palette does not show nothing read"
    );
}

/// The palette floats over the view with « Mesurer » in hand on an exact
/// body, imported or of one's own, and only then: not on the box with a hole
/// before the tool is taken, nor on the same box imported as an STL, where
/// there is nothing to list; but on the imported box and on the driver's block
/// of one's own once the tool is in hand.
#[test]
fn the_measure_tool_s_palette_floats_with_the_tool_in_hand_on_an_exact_body_and_never_on_a_mesh() {
    let test = "the_measure_tool_s_palette_floats_only_with_the_tool_in_hand";
    let mut exact = imported(&format!("{test}_exact"), "box.step", BOX_WITH_A_HOLE);
    let before = exact.state().the_measure_palette().is_some() || a_panel_titled(&exact, "Mesure");
    driver::click_in_the_ribbon(&mut exact, "Mesurer");
    let in_hand = exact.state().the_measure_palette().is_some() && a_panel_titled(&exact, "Mesure");

    let body = read_solid(BOX_WITH_A_HOLE, 1.0).expect("the box opens");
    let mesh = larissa_solid::stl::of(&body, 0.02, 1.0).expect("the box is written to STL");
    let mut stl = imported(&format!("{test}_stl"), "box.stl", mesh);
    driver::click_in_the_ribbon(&mut stl, "Mesurer");
    let on_a_mesh = stl.state().the_measure_palette().is_some() || a_panel_titled(&stl, "Mesure");

    let mut own = driver::a_block(&format!("{test}_own"));
    driver::click_in_the_ribbon(&mut own, "Mesurer");
    let on_one_s_own =
        own.state().the_measure_palette().is_some() && a_panel_titled(&own, "Mesure");

    assert_eq!(
        (before, in_hand, on_a_mesh, on_one_s_own),
        (false, true, false, true),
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

/// Opens the preferences from the part's ribbon at the « Vue 3D » page, clicks
/// its switch reading `name`, brought into view first, and closes them.
fn switch_in_the_preferences(app: &mut driver::App, name: &str) {
    let the_switch = |app: &driver::App| {
        app.query_all_by_role(egui::accesskit::Role::CheckBox)
            .any(|node| node.accesskit_node().label().as_deref() == Some(name))
    };
    driver::click_exactly(app, "Préférences");
    driver::click_exactly(app, "Vue 3D");
    assert!(
        the_switch(app),
        "the « Vue 3D » page holds no switch « {name} »: {:?}",
        driver::on_screen(app)
    );
    for brought_into_view in [false, true] {
        let switch = app
            .query_all_by_role(egui::accesskit::Role::CheckBox)
            .find(|node| node.accesskit_node().label().as_deref() == Some(name))
            .expect("the switch");
        match brought_into_view {
            false => switch.scroll_to_me(),
            true => switch.click_accesskit(),
        }
        app.run();
    }
    driver::close_the_preferences(app);
}

/// The components of a distance switched on and off from the preferences, on
/// the « Vue 3D » page beside the figures of a measure: on the box with a hole,
/// « Composantes d'une distance » switched off, the two opposite corners write
/// their distance and no component in the view, while the palette still reads
/// the three of them, and the user's settings keep the switch off; switched on
/// again, the view writes them, and the settings keep it on.
#[test]
fn the_components_switched_off_in_the_preferences_leave_the_view_and_stay_in_the_palette() {
    let test = "the_components_switched_off_in_the_preferences_leave_the_view";
    let mut app = measuring_the_box(test);
    let read = rows(&[
        ("Distance", "53.8516 mm"),
        ("X", "40 mm"),
        ("Y", "30 mm"),
        ("Z", "20 mm"),
    ]);

    switch_in_the_preferences(&mut app, "Composantes d'une distance");
    driver::click_at_world_point(&mut app, DVec3::ZERO);
    driver::click_at_world_point(&mut app, DVec3::new(40.0, 30.0, 20.0));
    let off = (
        components(&app).len(),
        the_palette_s_rows(&app) == Some(read.clone()),
        driver::saved_settings(test).viewport.measure_components,
    );
    switch_in_the_preferences(&mut app, "Composantes d'une distance");
    let on = (
        components(&app).len(),
        the_palette_s_rows(&app) == Some(read),
        driver::saved_settings(test).viewport.measure_components,
    );

    assert_eq!(
        (off, on),
        ((0, true, false), (3, true, true)),
        "« Composantes d'une distance » switched off, then on: (the components the view writes, \
         the palette reading the three, the settings keeping the switch)"
    );
}

/// With « Mesurer » in hand, the palette holds no switch of the components:
/// that is the preferences' now.
#[test]
fn the_palette_holds_no_switch_of_the_components() {
    let app = measuring_the_box("the_palette_holds_no_switch_of_the_components");

    let switches: Vec<String> = app
        .get_all_by(|_| true)
        .filter_map(|node| node.accesskit_node().label())
        .filter(|label| label.contains("Composantes"))
        .collect();

    assert!(
        a_panel_titled(&app, "Mesure") && switches.is_empty(),
        "the palette floats with a switch of the components: {switches:?}"
    );
}

/// What a text painted inside the palette and starting with `label` — the
/// label of a row — is inked in.
fn the_ink_of_the_palette_s(app: &driver::App, label: &str) -> Option<egui::Color32> {
    let frame = the_palette_s_frame(app);
    let mut pending: Vec<egui::Shape> = app
        .output()
        .shapes
        .iter()
        .map(|clipped| clipped.shape.clone())
        .collect();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(group) => pending.extend(group),
            egui::Shape::Text(text) => {
                let read = text.galley.text();
                let its_label = read
                    .strip_prefix(label)
                    .is_some_and(|rest| !rest.starts_with(char::is_alphanumeric));
                if its_label && frame.contains(text.pos) {
                    return Some(text.override_text_color.unwrap_or_else(|| {
                        let colour = text.galley.job.sections[0].format.color;
                        if colour == egui::Color32::PLACEHOLDER {
                            text.fallback_color
                        } else {
                            colour
                        }
                    }));
                }
            }
            _ => {}
        }
    }
    None
}

/// A colour of the view's theme as the view writes text in it.
fn ink(colour: larissa_prefs::theme::Rgba) -> egui::Color32 {
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0) as u8;
    egui::Color32::from_rgba_unmultiplied(
        channel(colour.r),
        channel(colour.g),
        channel(colour.b),
        channel(colour.a),
    )
}

/// On the box with a hole, the two opposite corners measured: the palette
/// writes the labels X, Y and Z of the components in the colours of the axes
/// they run along, as the view draws them.
#[test]
fn the_palette_writes_x_y_and_z_in_the_colours_of_their_axes() {
    let mut app = measuring_the_box("the_palette_writes_x_y_and_z_in_the_colours_of_their_axes");
    driver::click_at_world_point(&mut app, DVec3::ZERO);
    driver::click_at_world_point(&mut app, DVec3::new(40.0, 30.0, 20.0));
    let theme = larissa_prefs::theme::Theme::default();

    let inked: Vec<(&str, Option<egui::Color32>, egui::Color32)> = [
        ("X", theme.axis_x),
        ("Y", theme.axis_y),
        ("Z", theme.axis_z),
    ]
    .into_iter()
    .map(|(label, axis)| (label, the_ink_of_the_palette_s(&app, label), ink(axis)))
    .collect();

    assert!(
        inked.iter().all(|(_, read, axis)| *read == Some(*axis)),
        "the palette's X, Y and Z are inked (label, as read, its axis' colour): {inked:?}"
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

/// On the box with a hole, the palette keeps one size, width and height,
/// whatever it shows, so that it never jumps under the hand: nothing read; the
/// top's area and perimeter; the rim's length alone; the distance from the
/// rim to a corner with its components; and the longer distance between two
/// opposite corners.
#[test]
fn the_palette_keeps_one_size_whatever_it_shows() {
    let mut app = measuring_the_box("the_palette_keeps_one_size_whatever_it_shows");
    let mut sizes = vec![("nothing read", the_palette_s_frame(&app).size())];
    for (shown, point) in [
        ("the top", ON_THE_TOP),
        ("the rim", ON_THE_TOP_RIM),
        ("the rim to a corner", DVec3::new(0.0, 0.0, 20.0)),
        ("a first corner", DVec3::ZERO),
        ("two opposite corners", DVec3::new(40.0, 30.0, 20.0)),
    ] {
        driver::click_at_world_point(&mut app, point);
        sizes.push((shown, the_palette_s_frame(&app).size()));
    }

    let first = sizes[0].1;
    assert!(
        sizes
            .iter()
            .all(|(_, size)| (size.x - first.x).abs() <= 0.5 && (size.y - first.y).abs() <= 0.5),
        "the palette's size as it shows each reading: {sizes:?}"
    );
}

/// Every line of text written in the palette, read off the screen: what the
/// user reads there, not only what the palette holds.
fn written_in_the_palette(app: &driver::App) -> Vec<String> {
    let frame = the_palette_s_frame(app);
    app.query_all_by_role(egui::accesskit::Role::Label)
        .filter(|node| frame.contains_rect(node.rect()))
        .filter_map(|node| node.accesskit_node().value())
        .collect()
}

/// The frame the palette titled « Mesure » is drawn in: the smallest filled
/// rectangle painted inside the view around its title.
fn the_palette_s_frame(app: &driver::App) -> egui::Rect {
    let title = app
        .query_all_by_role(egui::accesskit::Role::Label)
        .find(|node| node.accesskit_node().value().as_deref() == Some("Mesure"))
        .unwrap_or_else(|| panic!("no palette titled « Mesure »: {:?}", driver::said(app)))
        .rect();
    let mut pending: Vec<egui::Shape> = app
        .output()
        .shapes
        .iter()
        .map(|clipped| clipped.shape.clone())
        .collect();
    let mut frames = Vec::new();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(group) => pending.extend(group),
            egui::Shape::Rect(rect)
                if rect.fill.a() > 0
                    && rect.rect.contains_rect(title)
                    && driver::stands_inside_the_view(app, rect.rect) =>
            {
                frames.push(rect.rect);
            }
            _ => {}
        }
    }
    frames
        .into_iter()
        .min_by(|one, other| one.area().total_cmp(&other.area()))
        .unwrap_or_else(|| panic!("no frame is painted round the palette's title at {title:?}"))
}

/// On the box with a hole, the rim and then the corner `(0, 0, 20)` measured:
/// the palette writes each of its rows where the user reads them — the label
/// and the value of the distance and of its three components.
#[test]
fn the_palette_writes_its_rows_where_the_user_reads_them() {
    let mut app = measuring_the_box("the_palette_writes_its_rows_where_the_user_reads_them");
    driver::click_at_world_point(&mut app, ON_THE_TOP_RIM);
    driver::click_at_world_point(&mut app, DVec3::new(0.0, 0.0, 20.0));

    let written = written_in_the_palette(&app).join("\n");
    let missing: Vec<String> = the_rim_to_the_corner_s_rows()
        .into_iter()
        .flat_map(|(label, value)| [label, value])
        .filter(|text| !written.contains(text.as_str()))
        .collect();

    assert!(
        missing.is_empty(),
        "the palette does not write {missing:?}, writing {written:?}"
    );
}

/// On the box with a hole, the top and then the rim measured, the palette
/// showing the rim's length; then the tool put down with two « Échap » — the
/// way to leave it other than « Fermer » on an imported part, which offers no
/// other tool — and « Mesurer » taken again: the palette shows nothing read,
/// as after « Fermer ».
#[test]
fn the_palette_shows_nothing_read_when_the_tool_is_put_down_with_escape_and_taken_again() {
    let mut app =
        measuring_the_box("the_palette_shows_nothing_read_when_the_tool_is_put_down_with_escape");
    for point in [ON_THE_TOP, ON_THE_TOP_RIM] {
        driver::click_at_world_point(&mut app, point);
    }
    let before = the_palette_s_rows(&app);

    driver::press(&mut app, egui::Key::Escape);
    driver::press(&mut app, egui::Key::Escape);
    let put_down = the_palette_s_rows(&app);
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    let after = the_palette_s_rows(&app);

    assert!(
        before == Some(the_rim_s_rows()) && put_down.is_none() && after == Some(nothing_read()),
        "the palette showed {before:?}, was {put_down:?} after two « Échap », and with \
         « Mesurer » taken again shows {after:?}, not nothing read"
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
/// taken, the two opposite corners write their distance and no component in
/// the view, while the palette still reads the three of them.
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

    let shown = the_palette_s_rows(&app);
    let written = components(&app);
    assert!(
        shown
            == Some(rows(&[
                ("Distance", "53.8516 mm"),
                ("X", "40 mm"),
                ("Y", "30 mm"),
                ("Z", "20 mm"),
            ]))
            && written.is_empty()
            && texts(&headlines(&app)) == ["Distance 53.8516 mm"],
        "on settings that keep the components off, the palette shows {shown:?} and the view \
         writes the components {written:?} beside {:?}",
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

    let body = read_solid(BOX_WITH_A_HOLE, 1.0).expect("the box opens");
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

/// The plane of a block's top at `height`, looking down into it: what is
/// raised from it along its normal is cut down into the block.
fn the_top_looking_down(height: f64) -> WorkPlane {
    WorkPlane {
        origin: DVec3::new(0.0, 0.0, height),
        u: DVec3::X,
        v: DVec3::NEG_Y,
    }
}

/// A part of one's own: a rectangle of 40 by 30 drawn on XY and raised 20,
/// then, sketched on its top, a circle of radius 6 about `(20, 15)` cut down
/// through it — the box with a hole FreeCAD exported, made in the application
/// in four steps, « Esquisse 1 », « Extrusion 1 », « Esquisse 2 »,
/// « Extrusion 2 ».
fn a_box_with_a_hole_of_one_s_own() -> PartDocument {
    let mut part = PartDocument::new("Bloc", "2026-12-16T09:00:00Z".parse().expect("a date"));
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    part.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::new(40.0, 30.0)),
        construction: false,
    });
    let areas = part.areas_at(0, &[DVec2::new(5.0, 5.0)]);
    part.apply(Operation::Extrude {
        sketch: 0,
        areas,
        distance: 20.0.into(),
        mode: ExtrusionMode::Add,
    });
    part.apply(Operation::CreateSketch {
        plane: the_top_looking_down(20.0),
        on: None,
    });
    part.apply(Operation::AddCircle {
        sketch: 1,
        center: PointRef::New(DVec2::new(20.0, -15.0)),
        radius: 6.0,
        rim: Vec::new(),
        construction: false,
    });
    let areas = part.areas_at(1, &[DVec2::new(20.0, -15.0)]);
    part.apply(Operation::Extrude {
        sketch: 1,
        areas,
        distance: 20.0.into(),
        mode: ExtrusionMode::Cut,
    });
    part
}

/// A part of one's own: a block of 40 by 30 by 20 on XY, and a boss of 10 by
/// 10 standing 10 on its top from `(5, 5)` to `(15, 15)`, raised in a step of
/// its own, « Extrusion 2 ».
fn a_block_with_a_boss_of_one_s_own() -> PartDocument {
    let mut part = PartDocument::new("Bloc", "2026-12-16T09:00:00Z".parse().expect("a date"));
    for (sketch, plane, corner, opposite, height) in [
        (0, WorkPlane::XY, DVec2::ZERO, DVec2::new(40.0, 30.0), 20.0),
        (
            1,
            WorkPlane {
                origin: DVec3::new(0.0, 0.0, 20.0),
                ..WorkPlane::XY
            },
            DVec2::new(5.0, 5.0),
            DVec2::new(15.0, 15.0),
            10.0,
        ),
    ] {
        part.apply(Operation::CreateSketch { plane, on: None });
        part.apply(Operation::AddRectangle {
            sketch,
            corner: PointRef::New(corner),
            opposite: PointRef::New(opposite),
            construction: false,
        });
        let areas = part.areas_at(sketch, &[(corner + opposite) / 2.0]);
        part.apply(Operation::Extrude {
            sketch,
            areas,
            distance: height.into(),
            mode: ExtrusionMode::Add,
        });
    }
    part
}

/// `part`, written over the block `driver::a_block` leaves in the projects
/// folder of `test`, and opened from the start screen's recent parts: a part
/// of one's own, made in the application, with its history.
fn opened_as_one_s_own(test: &str, part: &PartDocument) -> driver::App {
    let mut app = driver::a_block(test);
    driver::the_part_put_away(&mut app, test, "Bloc");
    part.save(
        &larissa_app::adapters::files::DiskFiles,
        &driver::the_part_s_file(test, "Bloc"),
        "2026-12-16T10:00:00Z".parse().expect("a date"),
    )
    .expect("the part is written");
    driver::open_the_recent_part(&mut app, "Bloc");
    driver::hold_the_canvas(&mut app);
    assert!(
        driver::in_the_tree(&app, "Extrusion 2"),
        "the part written did not open with its second extrusion, showing {:?}",
        driver::on_screen(&app)
    );
    app
}

/// The box with a hole of one's own, opened, « Mesurer » in hand.
fn measuring_the_box_of_one_s_own(test: &str) -> driver::App {
    let mut app = opened_as_one_s_own(test, &a_box_with_a_hole_of_one_s_own());
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    app
}

/// The box with a hole made in the application, as the imported box is
/// measured: the corner `(40, 0, 20)` lights under the pointer; the top writes
/// its area, the rim its length, the corner `(0, 0, 20)` then its distance
/// from the rim on the line from `(15.2, 11.4, 20)`; the palette lists the
/// three; and two opposite corners write their distance with its three
/// components, 40, 30 and 20.
#[test]
fn on_a_part_of_one_s_own_the_measure_tool_lights_and_writes_as_on_an_imported_body() {
    let mut app =
        measuring_the_box_of_one_s_own("on_a_part_of_one_s_own_the_measure_tool_lights_and_writes");
    let corner = DVec3::new(40.0, 0.0, 20.0);
    let (near, facing) = (DVec3::new(0.0, 0.0, 20.0), DVec3::new(15.2, 11.4, 20.0));

    let lit = lit_at(&mut app, corner);
    let read = [
        texts(&measured_at(&mut app, ON_THE_TOP)).join(""),
        texts(&measured_at(&mut app, ON_THE_TOP_RIM)).join(""),
    ];
    let to_the_corner = measured_at(&mut app, near);
    let shown = the_palette_s_rows(&app);
    driver::click_at_world_point(&mut app, DVec3::ZERO);
    driver::click_at_world_point(&mut app, DVec3::new(40.0, 30.0, 20.0));
    let across = components(&app);

    assert!(
        matches!(lit, Some(MeasureLit::Vertex(at)) if at.distance(corner) <= 1e-9)
            && read == [THE_TOP_S_READING, "Longueur 37.6991 mm"]
            && writes(
                &to_the_corner,
                "Distance 19 mm",
                (facing + near) / 2.0,
                Some([facing, near])
            )
            && shown == Some(the_rim_to_the_corner_s_rows())
            && components_read(
                &across,
                &[
                    (Along::X, "40 mm", 40.0),
                    (Along::Y, "30 mm", 30.0),
                    (Along::Z, "20 mm", 20.0),
                ]
            ),
        "on the box of one's own, « Mesurer » lights {lit:?} on the corner, writes {read:?} on \
         the top and the rim, {to_the_corner:?} to the corner, shows {shown:?} in the palette, and \
         writes the \
         components {across:?} between opposite corners"
    );
}

/// The box with a hole made in the application, measured on its top, a
/// corner, the rim and two corners: its history is as it was, nothing is left
/// to undo that was not, no sketch is open, and once the part is left for the
/// start screen its file is byte for byte as it was written: a part measured
/// is a part merely looked at, which the application never writes.
#[test]
fn measuring_a_part_of_one_s_own_writes_nothing_in_it() {
    let test = "measuring_a_part_of_one_s_own_writes_nothing_in_it";
    let mut app = opened_as_one_s_own(test, &a_box_with_a_hole_of_one_s_own());
    driver::open_the_history(&mut app);
    let (steps, undo) = (driver::steps(&app), driver::is_enabled(&app, "Annuler"));
    let file = driver::the_part_s_file(test, "Bloc");
    let written = std::fs::read(&file).expect("the part's file is there");
    driver::click_in_the_ribbon(&mut app, "Mesurer");

    let read: Vec<Vec<String>> = [
        ON_THE_TOP,
        DVec3::new(0.0, 0.0, 20.0),
        ON_THE_TOP_RIM,
        DVec3::ZERO,
        DVec3::new(40.0, 30.0, 20.0),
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
            vec![THE_TOP_S_READING],
            vec![],
            vec!["Distance 19 mm"],
            vec![],
            vec!["Distance 53.8516 mm"],
        ],
        "the box of one's own was not measured as it is to be"
    );
    assert!(
        driver::steps(&app) == steps
            && driver::is_enabled(&app, "Annuler") == undo
            && !driver::a_sketch_is_open(&app),
        "measuring the box of one's own changed its history, what is left to undo, or opened a \
         sketch: {:?}",
        driver::on_screen(&app)
    );

    driver::click(&mut app, "Accueil");
    assert!(
        std::fs::read(&file).is_ok_and(|now| now == written),
        "the part's file was written over for a part measured"
    );
}

/// The box with a hole made in the application, read back with the step
/// reader to its second step, « Extrusion 1 », the block before its hole: the
/// point of the top where the rim will stand lights the top, which has no rim
/// yet, and the top writes its whole area, 40·30. Read to its last step, the
/// same point lights the rim, and the top writes its area less the hole's.
/// What is measured is what is drawn.
#[test]
fn a_part_of_one_s_own_read_back_to_an_earlier_step_is_measured_as_it_is_drawn() {
    let mut app =
        measuring_the_box_of_one_s_own("a_part_of_one_s_own_read_back_to_an_earlier_step");
    let on_the_rim = |lit: &Option<MeasureLit>| {
        matches!(lit, Some(MeasureLit::Edge(points)) if points.iter().all(|point| {
            (point.truncate().distance(DVec2::new(20.0, 15.0)) - 6.0).abs() <= 1e-3
                && (point.z - 20.0).abs() <= 1e-3
        }))
    };

    driver::click_the_button(&mut app, "Étape 2");
    let before = (
        lit_at(&mut app, ON_THE_TOP_RIM),
        texts(&measured_at(&mut app, ON_THE_TOP)).join(""),
    );
    driver::click_the_button(&mut app, "Étape 4");
    let after = (
        lit_at(&mut app, ON_THE_TOP_RIM),
        texts(&measured_at(&mut app, ON_THE_TOP)).join(""),
    );

    assert!(
        matches!(before.0, Some(MeasureLit::Face(_)))
            && before.1 == THE_WHOLE_TOP
            && on_the_rim(&after.0)
            && after.1 == THE_TOP_S_READING,
        "read to « Extrusion 1 », the rim's place lights {:?} and the top writes « {} »; read to \
         the end, {:?} and « {} »: not the top and « {THE_WHOLE_TOP} », then the rim and \
         « {THE_TOP_S_READING} »",
        before.0,
        before.1,
        after.0,
        after.1
    );
}

/// Clicks the button `label` on the row of the part panel that names `volume`.
fn click_on_the_row(app: &mut driver::App, volume: &str, label: &str) {
    let row = driver::the_row(app, volume)
        .unwrap_or_else(|| panic!("no row « {volume} »: {:?}", driver::on_screen(app)))
        .rect();
    let button = app
        .query_all_by_label(label)
        .min_by(|one, other| {
            let off = |rect: egui::Rect| (rect.center().y - row.center().y).abs();
            off(one.rect()).total_cmp(&off(other.rect()))
        })
        .unwrap_or_else(|| panic!("no « {label} » on the part panel"));
    assert!(
        (button.rect().center().y - row.center().y).abs() < row.height(),
        "no « {label} » on the row « {volume} »"
    );
    button.click();
    app.run();
    driver::hold_the_canvas(app);
}

/// The block with a boss made in the application, the boss's volume made
/// invisible from the part panel: the pointer on the boss's top corner
/// nearest the eye, `(15, 5, 30)`, lights what is drawn there instead, a face,
/// not the hidden corner; and a click where the boss's front face stood,
/// `(12, 5, 22)`, writes the block's top, whole, 40·30, as it is drawn with the
/// boss hidden. The line from the eye through that click goes on to meet the
/// top at about `(9.8, 7.4, 20)`, which the view shows 13 points from the
/// nearest of the block's edges, hidden ones included, and 21 from its
/// nearest corner: past twice the 6 points an edge or a vertex is picked
/// within. A click over the boss's top would not do: from the corner the view
/// opens on, its line reaches the top beside the block's far edge, which
/// nothing hides once the boss is gone, and the edge is rightly picked.
#[test]
fn a_volume_made_invisible_is_neither_lit_nor_measured() {
    let test = "a_volume_made_invisible_is_neither_lit_nor_measured";
    let mut app = opened_as_one_s_own(test, &a_block_with_a_boss_of_one_s_own());
    click_on_the_row(&mut app, "Extrusion 2", "Rendre transparente");
    click_on_the_row(&mut app, "Extrusion 2", "Rendre invisible");
    driver::click_in_the_ribbon(&mut app, "Mesurer");

    let lit = lit_at(&mut app, DVec3::new(15.0, 5.0, 30.0));
    let written = measured_at(&mut app, DVec3::new(12.0, 5.0, 22.0));

    assert!(
        matches!(lit, Some(MeasureLit::Face(_))) && texts(&written) == [THE_WHOLE_TOP],
        "with the boss invisible, its corner lights {lit:?} and a click where its front stood \
         writes {written:?}, not a face drawn there and the block's whole top, « {THE_WHOLE_TOP} »"
    );
}

/// The box with a hole made in the application, cut by the section view on
/// « Plan XY » at the middle of its height, 10, its top half hidden: a point
/// of the hole's wall below the cut, on the side away from the eye, seen
/// through the hole the cut leaves, writes the wall's whole area, 2π·6·20, as
/// the part's face is, not the half below the cut.
#[test]
fn under_the_section_a_part_of_one_s_own_is_measured_whole() {
    let mut app = opened_as_one_s_own(
        "under_the_section_a_part_of_one_s_own_is_measured_whole",
        &a_box_with_a_hole_of_one_s_own(),
    );
    let on_the_wall = DVec3::new(20.0, 15.0, 5.0) + DVec3::new(-1.0, 1.0, 0.0).normalize() * 6.0;
    driver::click_in_the_bar(&mut app, "Vue en coupe");
    driver::click(&mut app, "Plan XY");
    let pointed = pointed_at(&mut app, on_the_wall);
    assert!(
        is_near(pointed, on_the_wall),
        "the cut does not show the hole's wall below it: the pointer there meets {pointed:?}"
    );
    driver::click_in_the_ribbon(&mut app, "Mesurer");

    let written = measured_at(&mut app, on_the_wall);

    assert_eq!(
        texts(&written),
        ["Aire 753.982 mm²\nPérimètre 75.3982 mm"],
        "the hole's wall, pointed at below the cut, writes {written:?}"
    );
}

/// On the box with a hole made in the application, where tools other than
/// « Mesurer » are offered: a corner picked and the top measured, then
/// « Chanfrein » taken, which leaves « Mesurer » — its palette gone — and
/// « Mesurer » taken again: the palette lists nothing, the corner `(40, 0, 20)`
/// starts a measure, writing nothing, and `(40, 30, 20)` ends it, 30 from it.
#[test]
fn on_a_part_of_one_s_own_another_tool_taken_drops_the_measure_and_empties_the_palette() {
    let mut app = measuring_the_box_of_one_s_own(
        "on_a_part_of_one_s_own_another_tool_taken_drops_the_measure",
    );
    let (second, third) = (DVec3::new(40.0, 0.0, 20.0), DVec3::new(40.0, 30.0, 20.0));
    driver::click_at_world_point(&mut app, ON_THE_TOP);
    measured_at(&mut app, DVec3::new(0.0, 0.0, 20.0));

    driver::click_in_the_ribbon(&mut app, "Chanfrein");
    let left = app.state().the_measure_palette();
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    let taken_again = the_palette_s_rows(&app);
    let started = measured_at(&mut app, second);
    let ended = measured_at(&mut app, third);

    assert!(
        left.is_none()
            && taken_again == Some(nothing_read())
            && started.is_empty()
            && writes(
                &ended,
                "Distance 30 mm",
                (second + third) / 2.0,
                Some([second, third])
            ),
        "« Chanfrein » taken leaves the palette as {left:?}; « Mesurer » taken again lists \
         {taken_again:?}, then a corner writes {started:?} and the next {ended:?}"
    );
}

/// Two blocks in one STEP file: one of 40 by 30 by 20 at the origin, and one
/// of 12 by 8 by 30 from `x = 50`, its top of 96 mm².
fn two_blocks() -> String {
    in_one_file(
        &a_block_s_step(DVec2::ZERO, DVec2::new(40.0, 30.0), 20.0),
        &a_block_s_step(DVec2::new(50.0, 0.0), DVec2::new(62.0, 8.0), 30.0),
    )
}

/// The two blocks imported for `test`, « Mesurer » in hand.
fn measuring_two_blocks(test: &str) -> driver::App {
    let mut app = imported(test, "two.step", two_blocks());
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    app
}

/// The middle of the second block's top, and of its top edge along `y = 0`.
const ON_THE_SECOND_S_TOP: DVec3 = DVec3::new(56.0, 4.0, 30.0);
const ON_THE_SECOND_S_EDGE: DVec3 = DVec3::new(56.0, 0.0, 30.0);

#[test]
fn both_bodies_of_an_imported_step_of_two_are_drawn() {
    let test = "both_bodies_of_an_imported_step_of_two_are_drawn";
    let mut app = imported(test, "two.step", two_blocks());

    let first = pointed_at(&mut app, ON_THE_TOP);
    let second = pointed_at(&mut app, ON_THE_SECOND_S_TOP);

    assert!(
        is_near(first, ON_THE_TOP) && is_near(second, ON_THE_SECOND_S_TOP),
        "the pointer on the two tops meets {first:?} and {second:?}, not {ON_THE_TOP} and \
         {ON_THE_SECOND_S_TOP}"
    );
}

#[test]
fn the_second_body_s_vertex_edge_and_face_are_lit_and_measured_as_the_first_s_are() {
    let mut app = measuring_two_blocks("the_second_body_s_vertex_edge_and_face_are_lit");
    let corner = DVec3::new(62.0, 0.0, 30.0);

    let lit_corner = lit_at(&mut app, corner);
    let lit_edge = lit_at(&mut app, ON_THE_SECOND_S_EDGE);
    let lit_face = lit_at(&mut app, ON_THE_SECOND_S_TOP);
    let face = measured_at(&mut app, ON_THE_SECOND_S_TOP);
    let edge = measured_at(&mut app, ON_THE_SECOND_S_EDGE);
    let first_s_face = measured_at(&mut app, ON_THE_TOP);

    assert!(
        matches!(lit_corner, Some(MeasureLit::Vertex(at)) if at.distance(corner) <= DRAWN_WITHIN),
        "the pointer on the second block's corner {corner} lights {lit_corner:?}"
    );
    let the_second_s_edge = |points: &[DVec3]| {
        let on_it = points.iter().all(|point| {
            point.y.abs() <= DRAWN_WITHIN
                && (point.z - 30.0).abs() <= DRAWN_WITHIN
                && (50.0 - DRAWN_WITHIN..=62.0 + DRAWN_WITHIN).contains(&point.x)
        });
        on_it && points.len() > 1
    };
    assert!(
        matches!(&lit_edge, Some(MeasureLit::Edge(points)) if the_second_s_edge(points)),
        "the pointer on the second block's top edge lights {lit_edge:?}"
    );
    assert!(
        matches!(lit_face, Some(MeasureLit::Face(_))),
        "the pointer on the second block's top lights {lit_face:?}"
    );
    assert!(
        writes(
            &face,
            "Aire 96 mm²\nPérimètre 40 mm",
            ON_THE_SECOND_S_TOP,
            None
        ) && writes(&edge, "Longueur 12 mm", ON_THE_SECOND_S_EDGE, None)
            && writes(&first_s_face, THE_WHOLE_TOP, ON_THE_TOP, None),
        "the second block's top writes {face:?}, its edge {edge:?}, and then the first block's \
         top {first_s_face:?}"
    );
}

#[test]
fn a_distance_is_measured_between_an_element_of_one_body_and_an_element_of_the_other() {
    let mut app = measuring_two_blocks("a_distance_is_measured_between_an_element_of_one_body");
    let first_s = DVec3::new(40.0, 0.0, 20.0);
    let second_s = DVec3::new(50.0, 0.0, 30.0);
    let between = (first_s + second_s) / 2.0;

    measured_at(&mut app, first_s);
    let corners = measured_at(&mut app, second_s);
    let edge = measured_at(&mut app, ON_THE_SECOND_S_EDGE);
    let edge_to_corner = measured_at(&mut app, first_s);

    assert!(
        writes(
            &corners,
            "Distance 14.1421 mm",
            between,
            Some([first_s, second_s])
        ),
        "a corner of each block picked writes {corners:?}"
    );
    assert!(
        writes(&edge, "Longueur 12 mm", ON_THE_SECOND_S_EDGE, None)
            && writes(
                &edge_to_corner,
                "Distance 14.1421 mm",
                between,
                Some([second_s, first_s])
            ),
        "the second block's top edge writes {edge:?}, and the first block's corner after it \
         {edge_to_corner:?}"
    );
}

/// The block of 40 by 30 by 20, and one of 14 by 28 by 70 standing between its
/// corner `(40, 0, 20)` and the eye: its faces are of 1960, 980 and 392 mm²,
/// none of which the first block has.
#[test]
fn a_body_in_front_hides_the_corner_of_the_other_from_the_hand() {
    let test = "a_body_in_front_hides_the_corner_of_the_other_from_the_hand";
    let file = in_one_file(
        &a_block_s_step(DVec2::ZERO, DVec2::new(40.0, 30.0), 20.0),
        &a_block_s_step(DVec2::new(52.0, -40.0), DVec2::new(66.0, -12.0), 70.0),
    );
    let mut app = imported(test, "two.step", file);
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    let hidden = DVec3::new(40.0, 0.0, 20.0);

    let lit = lit_at(&mut app, hidden);
    let written = measured_at(&mut app, hidden);

    let of_the_block_in_front = [
        "Aire 1960 mm²\nPérimètre 196 mm",
        "Aire 980 mm²\nPérimètre 168 mm",
        "Aire 392 mm²\nPérimètre 84 mm",
    ];
    assert!(
        matches!(lit, Some(MeasureLit::Face(_)))
            && matches!(texts(&written)[..], [text] if of_the_block_in_front.contains(&text)),
        "the pointer on a corner the second block hides lights {lit:?} and writes {written:?}, \
         not a face of that block"
    );
}

#[test]
fn the_section_view_cuts_both_bodies_of_an_imported_step_of_two() {
    let test = "the_section_view_cuts_both_bodies_of_an_imported_step_of_two";
    let mut app = imported(test, "two.step", two_blocks());

    driver::click_in_the_bar(&mut app, "Vue en coupe");
    driver::click(&mut app, "Plan XY");
    let distance = driver::field_beside(&app, "Distance");
    let (first_s, second_s) = (DVec3::new(10.0, 5.0, 15.0), DVec3::new(56.0, 4.0, 15.0));
    let first = pointed_at(&mut app, first_s);
    let second = pointed_at(&mut app, second_s);

    assert!(
        distance.parse::<f64>().ok() == Some(15.0)
            && is_near(first, first_s)
            && is_near(second, second_s),
        "the section on « Plan XY » reads « {distance} », and the pointer on the two cuts meets \
         {first:?} and {second:?}, not 15, {first_s} and {second_s}"
    );
}

/// The two blocks span `x` 0 to 62, `y` 0 to 30 and `z` 0 to 30: the handle
/// stands at `(31, 15, 15)`, and is pulled up to 25, above the first block,
/// whose top is then met whole and the second block cut at 25. The cut is
/// read off the pointer, the panel's focused field keeping what it showed.
#[test]
fn the_section_s_handle_lies_over_the_middle_of_both_bodies_and_is_pulled_past_the_shorter() {
    let test = "the_section_s_handle_lies_over_the_middle_of_both_bodies";
    let mut app = imported(test, "two.step", two_blocks());
    driver::click_in_the_bar(&mut app, "Vue en coupe");
    driver::click(&mut app, "Plan XY");
    driver::hold_the_canvas(&mut app);
    let from = driver::world_point_on_screen(&app, DVec3::new(31.0, 15.0, 15.0));
    let to = driver::world_point_on_screen(&app, DVec3::new(31.0, 15.0, 25.0));

    driver::drag_and_drop(&mut app, from, to);
    let pulled_to = DVec3::new(56.0, 4.0, 25.0);
    let first = pointed_at(&mut app, ON_THE_TOP);
    let second = pointed_at(&mut app, pulled_to);

    assert!(
        is_near(first, ON_THE_TOP) && is_near(second, pulled_to),
        "the handle taken over the middle of the two blocks and pulled up to 25, the pointer on \
         the first block's top and on the second's cut meets {first:?} and {second:?}, not \
         {ON_THE_TOP} and {pulled_to}"
    );
}

#[test]
fn an_imported_step_of_two_bodies_far_apart_opens_framed_on_both_and_recadrer_frames_both() {
    let test = "an_imported_step_of_two_bodies_far_apart_opens_framed_on_both";
    let blocks = [
        (DVec3::ZERO, DVec3::new(40.0, 30.0, 20.0)),
        (DVec3::new(300.0, 0.0, 0.0), DVec3::new(320.0, 20.0, 10.0)),
    ];
    let [first, second] =
        blocks.map(|(low, high)| a_block_s_step(low.truncate(), high.truncate(), high.z));
    let mut app = imported(test, "apart.step", in_one_file(&first, &second));
    let corners: Vec<DVec3> = blocks
        .iter()
        .flat_map(|&(low, high)| corners_of(low, high))
        .collect();

    let on_opening = out_of_the_view(&mut app, &corners);
    driver::click_in_the_bar(&mut app, "Recadrer");
    let reframed = out_of_the_view(&mut app, &corners);

    assert!(
        on_opening.is_empty() && reframed.is_empty(),
        "these corners of the two blocks are out of the view, on opening {on_opening:?}, and \
         after « Recadrer » {reframed:?}"
    );
}

/// The camera is told by where it shows two points of the world: a file of one
/// block at the origin and one of the same block 300 along `x` show them on the
/// same pixels, neither having moved it.
#[test]
fn an_imported_step_of_one_body_opens_on_the_camera_it_opened_on_before_and_recadrer_frames_it() {
    let test = "an_imported_step_of_one_body_opens_on_the_camera_it_opened_on_before";
    let size = DVec3::new(40.0, 30.0, 20.0);
    let far = DVec3::new(300.0, 0.0, 0.0);
    let at_the_origin = a_block_s_step(DVec2::ZERO, size.truncate(), size.z);
    let far_away = a_block_s_step(far.truncate(), (far + size).truncate(), size.z);
    let mut near_app = imported(&format!("{test}_near"), "near.step", at_the_origin);
    let mut far_app = imported(&format!("{test}_far"), "far.step", far_away);
    let corners = corners_of(far, far + size);
    let shown = |app: &mut driver::App| {
        driver::hold_the_canvas(app);
        [DVec3::ZERO, size].map(|point| app.state().where_the_view_shows(point))
    };

    let (near_camera, far_camera) = (shown(&mut near_app), shown(&mut far_app));
    let on_opening = out_of_the_view(&mut far_app, &corners);
    driver::click_in_the_bar(&mut far_app, "Recadrer");
    let reframed = out_of_the_view(&mut far_app, &corners);

    assert!(
        far_camera == near_camera && on_opening.len() == corners.len() && reframed.is_empty(),
        "the far block opens showing {far_camera:?} where the block at the origin opens showing \
         {near_camera:?}, with these of its corners out of the view {on_opening:?}, and after \
         « Recadrer » {reframed:?}"
    );
}

/// The box of 30 by 20 by 10 whose top and bottom bulge 1.25 on B-spline
/// surfaces, imported for `test`, the section view opened on « Plan XY »,
/// halfway up it.
fn the_bulging_box_cut_level(test: &str) -> driver::App {
    let mut app = imported(test, "bulge.step", patches::bulging_box());
    driver::click_in_the_bar(&mut app, "Vue en coupe");
    driver::click(&mut app, "Plan XY");
    let distance = driver::field_beside(&app, "Distance");
    assert_eq!(
        distance.parse::<f64>().ok(),
        Some(5.0),
        "the section panel on « Plan XY » reads its distance as « {distance} », not the middle \
         of the box's height"
    );
    app
}

/// Three places of the cut through the bulging box, well apart: with the cut
/// open, the pointer there goes on to the wall or the floor inside the box.
const ON_THE_CUT: [DVec3; 3] = [
    DVec3::new(15.0, 10.0, 5.0),
    DVec3::new(6.0, 15.0, 5.0),
    DVec3::new(24.0, 4.0, 5.0),
];

#[test]
fn the_section_view_of_an_imported_bulging_box_is_filled_and_stays_as_it_is() {
    let test = "the_section_view_of_an_imported_bulging_box_is_filled";
    let mut app = the_bulging_box_cut_level(test);

    let met = ON_THE_CUT.map(|point| pointed_at(&mut app, point));
    assert!(
        (met.iter().zip(ON_THE_CUT)).all(|(met, point)| is_near(*met, point)),
        "the pointer on the cut at {ON_THE_CUT:?} meets {met:?}: the cut is open"
    );
    for frame in 0..5 {
        app.run();
        let again = ON_THE_CUT.map(|point| pointed_at(&mut app, point));
        assert_eq!(again, met, "frame {frame} shows another cut");
    }

    the_side_drawn(&mut app, "Derrière", "cachée");
    the_side_drawn(&mut app, "Devant", "opaque");
    let over = DVec3::new(15.0, 10.0, 11.25);
    let top = pointed_at(&mut app, over);
    assert!(
        is_near(top, over),
        "with what stands in front of the plane kept alone, the pointer on the bulge meets {top:?}"
    );
}

#[test]
fn the_measure_tool_on_the_cut_of_an_imported_bulging_box_lights_and_writes_nothing() {
    let test = "the_measure_tool_on_the_cut_of_an_imported_bulging_box";
    let mut app = the_bulging_box_cut_level(test);
    driver::click_in_the_ribbon(&mut app, "Mesurer");

    for point in ON_THE_CUT {
        let lit = lit_at(&mut app, point);
        let written = measured_at(&mut app, point);

        assert!(
            lit.is_none() && written.is_empty(),
            "the cut at {point} lights {lit:?} and writes {written:?}"
        );
    }

    // The front of the box under the cut is still its own.
    let front = DVec3::new(12.0, 0.0, 3.6);
    let written = measured_at(&mut app, front);
    assert!(
        writes(&written, "Aire 300 mm²\nPérimètre 80 mm", front, None),
        "the front under the cut writes {written:?}"
    );
}

/// The block of 30 by 20 by 10 with a step, whose side faces along X at 15,
/// where « Plan YZ » opens the section, imported with its flat top on a plane,
/// then on a B-spline surface.
#[test]
fn a_flat_face_in_the_plane_of_the_section_is_lit_and_measured_beside_the_cut() {
    for (kind, on_a_patch) in [("flat", false), ("free_form", true)] {
        let test = format!("a_flat_face_in_the_plane_of_the_section_{kind}");
        let text = patches::flat_midway(patches::Midway::Step, on_a_patch);
        let mut app = imported(&test, "step.step", text);
        driver::click_in_the_bar(&mut app, "Vue en coupe");
        driver::click(&mut app, "Plan YZ");
        let distance = driver::field_beside(&app, "Distance");
        assert_eq!(distance.parse::<f64>().ok(), Some(15.0), "{kind}");
        driver::click_in_the_ribbon(&mut app, "Mesurer");

        let side = DVec3::new(15.0, 15.0, 5.0);
        let lit = lit_at(&mut app, side);
        let written = measured_at(&mut app, side);
        assert!(
            matches!(lit, Some(MeasureLit::Face(_)))
                && writes(&written, "Aire 100 mm²\nPérimètre 40 mm", side, None),
            "{kind}: the step's side in the plane lights {lit:?} and writes {written:?}"
        );

        let cut = DVec3::new(15.0, 5.0, 5.0);
        let lit = lit_at(&mut app, cut);
        assert!(lit.is_none(), "{kind}: the cut beside it lights {lit:?}");
    }
}
