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
//!   part: after a face, a vertex and edges are measured, the history is still
//!   empty and no sketch is open; and once the part is left, the file it came
//!   from is as it was, nothing is written beside it, and it is not among the
//!   recent parts — `measuring_an_imported_step_body_writes_nothing_in_the_part`
//! - On an imported STL, « Mesurer » reads nothing and says a mesh has no faces
//!   — the tool pointed at the mesh, where an exact body would have a face, a
//!   corner and an edge, reads no figure, and the top bar says a mesh has no
//!   faces; while on a STEP part, a click beside the body reads no figure and
//!   says nothing of a mesh —
//!   `the_measure_tool_on_an_imported_stl_reads_nothing_and_says_a_mesh_has_no_faces`;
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

use egui_kittest::kittest::Queryable as _;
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
    let path = where_it_lies(test, file);
    let dialogs = driver::Dialogs::answering(None, Some(path.clone()));
    let mut app =
        driver::open_with_profiles_and_dialogs(test, &larissa_prefs::Profiles::default(), &dialogs);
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

/// What the top bar says of a mesh pointed at with « Mesurer ».
const A_MESH_HAS_NO_FACES: &str = "Un maillage n'a pas de faces à mesurer.";

/// The box with a hole, written to an STL by Larissa at the normal level and
/// imported: a closed mesh. Pointed at with « Mesurer » on its top, on a
/// corner and on the rim of its hole, it reads no figure, and the top bar says
/// a mesh has no faces. Imported from its STEP instead, a click beside the box
/// reads no figure either, and says nothing of a mesh.
#[test]
fn the_measure_tool_on_an_imported_stl_reads_nothing_and_says_a_mesh_has_no_faces() {
    let test = "the_measure_tool_on_an_imported_stl_reads_nothing";
    let exact = larissa_solid::step::read(BOX_WITH_A_HOLE, 1.0).expect("the box opens");
    let mesh = larissa_solid::stl::of(&exact, 0.02, 1.0).expect("the box is written to STL");
    let mut app = imported(test, "box.stl", mesh);
    driver::click_in_the_ribbon(&mut app, "Mesurer");

    let read: Vec<(Option<String>, bool)> = [
        DVec3::new(10.0, 5.0, 20.0),
        DVec3::new(40.0, 0.0, 20.0),
        ON_THE_TOP_RIM,
    ]
    .into_iter()
    .map(|point| {
        let read = measured_at(&mut app, point);
        (read, driver::says(&app, A_MESH_HAS_NO_FACES))
    })
    .collect();

    assert_eq!(
        read,
        vec![(None, true); 3],
        "the mesh pointed at on its top, a corner and its rim with « Mesurer » reads a figure, \
         or the top bar does not say « {A_MESH_HAS_NO_FACES} »: {:?}",
        driver::said(&app)
    );

    let mut app = imported(
        &format!("{test}_beside_a_step"),
        "box.step",
        BOX_WITH_A_HOLE,
    );
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    let beside = measured_at(&mut app, DVec3::new(40.0, -10.0, 0.0));
    assert!(
        beside.is_none() && !driver::says(&app, "maillage"),
        "a click beside the box imported from its STEP reads {beside:?}, or speaks of a mesh: \
         {:?}",
        driver::said(&app)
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

/// The box hollowed by a ball, cut by the section view through the ball's
/// centre, and the void's wall pointed at with « Mesurer » where the cut shows
/// it: the measure reads the face of the part, the whole ball, 4π·10² =
/// 1256.64 mm² to six figures, and not the half the cut leaves of it.
#[test]
fn the_measure_tool_on_the_ball_of_an_imported_void_reads_its_area_in_the_top_bar() {
    let test = "the_measure_tool_on_the_ball_of_an_imported_void_reads_its_area";
    let mut app = imported(test, "hollow.step", BOX_WITH_A_SPHERICAL_VOID);
    driver::click_in_the_bar(&mut app, "Vue en coupe");
    driver::click(&mut app, "Plan XY");
    let cut = pointed_at(&mut app, ON_THE_VOID_S_WALL);
    assert!(
        is_near(cut, ON_THE_VOID_S_WALL),
        "the cut does not show the void's wall: the pointer there meets {cut:?}"
    );

    driver::click_in_the_ribbon(&mut app, "Mesurer");
    let read = measured_at(&mut app, ON_THE_VOID_S_WALL);

    assert_eq!(
        read.as_deref(),
        Some("Aire 1256.64 mm²"),
        "the void's ball pointed at through the cut with « Mesurer » reads in the top bar: {:?}",
        driver::said(&app)
    );
}

/// The box with a hole, imported, and measured with « Mesurer » on its top,
/// 40·30 - π·6², a corner and the rim of its hole, 19 apart, and its front top
/// edge and the rim again, 9 apart: the measures read as they do, the history
/// is still empty and no sketch is open, and once the part is
/// left for the start screen, the STEP file is as it was, nothing is written
/// in the documents beside it, the recent parts are as they were and the box
/// is not among them.
#[test]
fn measuring_an_imported_step_body_writes_nothing_in_the_part() {
    let test = "measuring_an_imported_step_body_writes_nothing_in_the_part";
    let recents = driver::locations_of(test).config.join("recents.json");
    let remembered = std::fs::read(&recents).ok();
    let mut app = imported(test, "box.step", BOX_WITH_A_HOLE);
    let laid = everything_under(&documents(test));

    driver::click_in_the_ribbon(&mut app, "Mesurer");
    let read: Vec<Option<String>> = [
        DVec3::new(10.0, 5.0, 20.0),
        DVec3::new(0.0, 0.0, 20.0),
        ON_THE_TOP_RIM,
        ON_THE_FRONT_TOP_EDGE,
        ON_THE_TOP_RIM,
    ]
    .into_iter()
    .map(|point| measured_at(&mut app, point))
    .collect();
    assert_eq!(
        read.iter().map(Option::as_deref).collect::<Vec<_>>(),
        [
            Some("Aire 1086.9 mm²"),
            None,
            Some("Distance 19 mm"),
            Some("Longueur 40 mm"),
            Some("Distance 9 mm"),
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
