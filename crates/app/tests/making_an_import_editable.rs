//! An import made editable, through the whole application: the button beside
//! the notice that says it cannot be modified, the part it is saved as, and
//! what the Part panel, the title bar and the ribbon say of a part that stands
//! on an import.
//!
//! Closes #1196 — the whole transcription is here. What the part document
//! holds of it by itself is transcribed again, checked, in
//! `crates/part/tests/an_import_is_made_a_part_of_its_own.rs`, and what the
//! presenters hold in the test files the bullets name.
//! - An imported part made editable is saved as an `.lpart` whose first step is
//!   the import, and reopening it gives the same body: the same volume and face
//!   count — asked from the title bar, the file read back from the disk —
//!   `made_editable_an_import_is_written_as_an_lpart_and_its_step_file_is_left_as_it_was`
//! - A sketch on a face of the imported body, extruded, gives the expected
//!   volume — drawn on the part just made, by the gestures of the user, and
//!   read back from its file —
//!   `a_square_raised_on_a_face_of_an_import_made_editable_is_there_when_it_is_opened_again`
//! - A version-1 part opens unchanged; a part with an import step is refused by
//!   name by a reader of version 1 — no test: here, the interface writes no
//!   version; held in `crates/part/tests/an_import_is_made_a_part_of_its_own.rs`
//!   by `a_part_with_an_import_says_version_2_and_one_without_says_version_1`,
//!   and the sentence of the refusal in
//!   `crates/app/src/wording/part_file/tests.rs`
//! - The interface marks the import and the steps on it as experimental — each
//!   row of the tree and each line of the history that opens a step, and not
//!   the strokes of a sketch —
//!   `the_import_and_every_step_on_it_say_they_are_experimental`; a part of
//!   one's own is marked nowhere —
//!   `a_part_with_no_import_says_nothing_of_the_kind`; the title bar says what
//!   the part stands on for as long as it is open —
//!   `the_title_bar_names_the_file_an_editable_part_stands_on`, its sentence
//!   held in `crates/app/src/screens/title_bar/state/tests.rs`
//!
//! What the issue says must not break:
//! - #1185: an imported part that was not made editable stays read-only and is
//!   never written — the dialog given up, a file already there or a write that
//!   fails leaves it so — `giving_up_the_save_dialog_changes_nothing`,
//!   `a_file_already_there_is_not_replaced`,
//!   `a_write_that_fails_leaves_the_import_open_and_says_why`; the rest is held
//!   as it was in `importing_a_step_file.rs`
//! - Old `.lpart` files open unchanged — no test: here; held as it was in
//!   `crates/part/tests/a_part_saved_by_an_older_zip_opens.rs`
//! - `architecture.rs`: the STEP text is read through the `Files` port, and
//!   `larissa_solid` gains no I/O — no test: here; `architecture.rs` itself
//!   refuses both
//!
//! From the issue's "What it does", and from the design written on it:
//! - An imported part offers « Rendre modifiable (expérimental) » — in the title
//!   bar, beside the notice; greyed with its reason on a file of several bodies
//!   and on a mesh, and absent from a part of one's own —
//!   `an_import_offers_to_be_made_editable_and_a_part_of_ones_own_does_not`,
//!   `an_import_of_two_bodies_and_an_stl_show_the_button_greyed_with_its_reason`;
//!   greyed too on a STEP longer than a part keeps, which `crates/part` refuses
//!   and the design forgot —
//!   `an_import_too_long_for_a_part_shows_the_button_greyed_with_its_reason`
//! - The user chooses where to save, and the `.step` it came from is never
//!   written —
//!   `made_editable_an_import_is_written_as_an_lpart_and_its_step_file_is_left_as_it_was`
//! - the part made is called after the file the user chose, as a part renamed
//!   from the home screen is, and not after the import —
//!   `made_editable_an_import_is_written_as_an_lpart_and_its_step_file_is_left_as_it_was`
//! - a path that is not an `.lpart`'s is refused before anything is written, the
//!   import's own `.step` first of all —
//!   `a_path_that_is_not_an_lpart_s_is_refused_and_nothing_is_written`
//! - the part made is on screen where the import was, seen from the same place —
//!   `the_view_does_not_move_when_an_import_is_made_editable`
//! - the part made is remembered among the recent parts, and the import still —
//!   `the_new_part_heads_the_recent_parts_and_the_step_file_stays_among_them`
//! - the import stands first under « VOLUMES », named by its file; it is not
//!   hidden nor seen through, and has no eye —
//!   `the_import_heads_the_volumes_and_has_no_eye`
//! - the import is a step of the part, and the first box of the step reader —
//!   `the_import_is_the_first_box_of_the_step_reader`
//! - the import is never undone: « Annuler » stops at it, from the ribbon and
//!   from the keyboard, and the part keeps its file —
//!   `undo_is_greyed_once_only_the_import_is_left`
//! - the button stays within reach on a file whose name is long, which both the
//!   breadcrumb and the notice before it spell out —
//!   `a_long_file_name_does_not_push_the_button_out_of_the_window`
//!
//! What a user in a hurry does:
//! - the button pressed twice — `the_button_pressed_twice_makes_one_part`
//! - a place refused, then another chosen —
//!   `an_import_refused_a_place_is_made_editable_at_the_next_one_chosen`
//! - the `.step` moved, deleted or written over since it was opened: the part
//!   made holds what was read then —
//!   `an_import_whose_file_is_gone_or_replaced_since_is_made_editable_as_it_was_read`
//! - the import made editable while it is measured or cut through — the only
//!   gestures under way on a part nothing models —
//!   `an_import_made_editable_while_measured_or_cut_through_is_drawn_on_at_once`
//! - another part opened while the save dialog is — no test: the dialog holds
//!   the window until it is answered, so that nothing else is clicked meanwhile
//!
//! Found in review of the part's half:
//! - the step reader left the import out, so that each box read the part to the
//!   step before its own: a sketch drawn there went in one place too early —
//!   wrong geometry, and no error —
//!   `a_sketch_drawn_while_an_import_is_read_to_a_box_goes_right_after_the_step_it_names`;
//!   every box, with no window, in
//!   `crates/app/src/screens/part_tree/state/tests/on_an_import.rs`
//! - compacting was offered on a part holding its import alone, from the ribbon
//!   and from the history — the history's link,
//!   `compacting_is_not_asked_of_a_part_holding_its_import_alone`; the command,
//!   held in `crates/app/src/screens/ribbon/state/tests.rs`

mod driver;

use std::path::PathBuf;

use driver::step_files;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use glam::{DVec2, DVec3};
use larissa_part::history::{BlendShape, ExtrusionMode, FaceAnchor, Operation, PointRef};
use larissa_part::{Files as _, InMemoryFiles, PartDocument};
use larissa_sketch::WorkPlane;

/// The part made of `bracket.step`, as the home screen names it.
const THE_PART: &str = "bracket";

const THE_IMPORT: &str = "Import — bracket.step";

/// What the title bar says of a part that stands on `bracket.step`.
const NOTICE: &str = "Pièce construite sur un import (expérimental) : bracket.step";

const THE_MARK: &str = "expérimental";

const COMPACT: &str = "Compacter l'historique…";

/// The bracket: a block of 30 by 20 by 10 from the origin, in mm³.
const THE_BRACKET_S_VOLUME: f64 = 6000.0;

/// The square raised on the bracket's top face, 10 by 10, as two corners.
const THE_SQUARE: [DVec3; 2] = [DVec3::new(5.0, 5.0, 10.0), DVec3::new(15.0, 15.0, 10.0)];

const IMPORT: &str = "Importer un STEP ou un STL…";

const MAKE_EDITABLE: &str = "Rendre modifiable (expérimental)…";

const WHAT_IT_DOES: &str = "Enregistre une nouvelle pièce, qui garde une copie du fichier STEP. \
                            Le fichier d'origine n'est pas touché.";

/// The part made in these tests, by the name its file is given: another than
/// the import's, so that neither is read for the other.
const THE_NEW_PART: &str = "Support";

/// The middle of the bracket's top face, in the part's millimetres.
const ON_THE_TOP_FACE: DVec3 = DVec3::new(15.0, 10.0, 10.0);

/// Two opposite corners of the square drawn by hand on that face: the first
/// where the grid holds the pointer at the zoom the import opens at.
const DRAWN_BY_HAND: [DVec3; 2] = [DVec3::new(12.5, 12.5, 10.0), DVec3::new(22.5, 2.5, 10.0)];

fn at(text: &str) -> chrono::DateTime<chrono::Utc> {
    text.parse().expect("a date")
}

/// The part the bracket's STEP file becomes once made editable, nothing done
/// to it since.
fn the_bracket_made_editable() -> PartDocument {
    let files = InMemoryFiles::default();
    let path = std::path::Path::new("/imports/bracket.step");
    let text = step_files::a_block_s_step(DVec2::ZERO, DVec2::new(30.0, 20.0), 10.0);
    files
        .write(path, text.as_bytes())
        .expect("the file is laid");
    PartDocument::imported(&files, path, at("2026-12-23T09:00:00Z"))
        .expect("the bracket's STEP opens")
        .made_editable(at("2026-12-23T09:00:00Z"))
        .expect("the bracket is made editable")
}

/// The face of the body that looks along `normal`.
fn the_face_looking(part: &PartDocument, normal: DVec3) -> usize {
    let body = part.body();
    (0..body.faces_end())
        .find(|&face| {
            body.plane_of(face)
                .is_some_and(|plane| plane.normal.dot(normal) > 1.0 - 1e-9)
        })
        .unwrap_or_else(|| panic!("no face of the bracket looks along {normal}"))
}

/// A square drawn on the bracket's top face and raised 5: « Esquisse 1 »,
/// « Rectangle » and « Extrusion 1 ».
fn raise_the_square(part: &mut PartDocument) {
    let top = the_face_looking(part, DVec3::Z);
    let face = part.body().plane_of(top).expect("a flat face");
    let plane = WorkPlane::from_face(&face.corners, face.normal, DVec3::Y);
    part.apply(Operation::CreateSketch {
        plane,
        on: Some(FaceAnchor {
            face: top,
            up: DVec3::Y,
        }),
    });
    let [corner, opposite] = THE_SQUARE.map(|corner| plane.to_local(corner));
    part.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(corner),
        opposite: PointRef::New(opposite),
        construction: false,
    });
    let areas = part.areas_at(0, &[(corner + opposite) / 2.0]);
    part.apply(Operation::Extrude {
        sketch: 0,
        areas,
        distance: 5.0.into(),
        mode: ExtrusionMode::Add,
    });
    assert!(
        (part.body().volume() - THE_BRACKET_S_VOLUME - 500.0).abs() < 1e-6,
        "the fixture wants a square of 10 by 10 raised 5 on the bracket: {} mm³",
        part.body().volume(),
    );
}

/// Two millimetres taken off the upright edge of the bracket at the origin:
/// « Arête chanfreinée ».
fn chamfer_the_upright_edge(part: &mut PartDocument) {
    let sides = [-DVec3::X, -DVec3::Y]
        .map(|normal| u32::try_from(the_face_looking(part, normal)).expect("a small number"));
    let mut edges = part.body().edge_names();
    edges.retain(|name| sides.iter().all(|side| name.between.contains(&vec![*side])));
    assert_eq!(edges.len(), 1, "one edge between the faces {sides:?}");
    let outcome = part.apply(Operation::Blend {
        edges,
        shape: BlendShape::Chamfer,
        size: 2.0.into(),
    });
    assert_eq!(
        outcome, None,
        "the upright edge of the bracket is chamfered"
    );
}

/// A sketch on XZ with nothing drawn on it, a plane no other sketch of these
/// parts is on.
fn start_an_empty_sketch(part: &mut PartDocument) {
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XZ,
        on: None,
    });
}

/// The import, « Esquisse 1 », « Extrusion 1 » and « Esquisse 2 »: a part of
/// four key steps.
fn four_key_steps() -> PartDocument {
    let mut part = the_bracket_made_editable();
    raise_the_square(&mut part);
    start_an_empty_sketch(&mut part);
    part
}

/// The application for `test` with `part` open, its file in the parts folder.
fn opened(test: &str, part: PartDocument) -> driver::App {
    let name = part.name().to_string();
    let mut app = driver::open_remembering_parts(
        test,
        vec![driver::RecentPart {
            lies_at: PathBuf::from(format!("{name}.lpart")),
            part,
            opened_at: at("2026-12-23T10:00:00Z"),
        }],
    );
    driver::open_the_recent_part(&mut app, &name);
    assert!(
        app.state().where_the_view_shows(DVec3::ZERO).is_some(),
        "the fixture wants « {name} » open: {:?}",
        driver::said(&app),
    );
    app
}

/// Makes the window tall enough for the tree and the unfolded history to stand
/// one above the other with nothing scrolled, so that a text and the row it is
/// read on are never two things drawn at one height. No gesture may follow: the
/// driver's would bring the window back.
fn stand_tall(app: &mut driver::App) {
    app.set_size(egui::vec2(1280.0, 1600.0));
    app.run();
}

/// Every text on screen, where it stands, and whether it is a button.
fn texts_placed(app: &driver::App) -> Vec<(egui::Rect, String, bool)> {
    app.get_all_by(|_| true)
        .filter_map(|node| {
            let read = node.accesskit_node();
            let text = read.label().or_else(|| read.value())?;
            let button = read.role() == egui::accesskit::Role::Button;
            Some((node.rect(), text, button))
        })
        .collect()
}

/// What stands beside the view at the height of the row reading exactly
/// `name`, the row itself left out, as each text and whether it is a button.
fn on_the_row(app: &driver::App, name: &str) -> Vec<(String, bool)> {
    let row = driver::the_row(app, name)
        .unwrap_or_else(|| {
            panic!(
                "no row of the Part panel reads « {name} »: {:?}",
                driver::on_screen(app)
            )
        })
        .rect();
    texts_placed(app)
        .into_iter()
        .filter(|(at, text, _)| {
            text != name
                && row.y_range().contains(at.center().y)
                && driver::stands_beside_the_view(app, *at)
        })
        .map(|(_, text, button)| (text, button))
        .collect()
}

/// The rows of those names, each with whether it is marked experimental.
fn marked<'a>(app: &driver::App, rows: &[&'a str]) -> Vec<(&'a str, bool)> {
    rows.iter()
        .map(|row| {
            let mark = on_the_row(app, row)
                .iter()
                .any(|(text, _)| text.contains(THE_MARK));
            (*row, mark)
        })
        .collect()
}

#[test]
fn the_import_and_every_step_on_it_say_they_are_experimental() {
    let mut part = the_bracket_made_editable();
    raise_the_square(&mut part);
    chamfer_the_upright_edge(&mut part);
    start_an_empty_sketch(&mut part);
    let mut app = opened(
        "the_import_and_every_step_on_it_say_they_are_experimental",
        part,
    );
    driver::open_the_history(&mut app);
    stand_tall(&mut app);

    let lines = [
        "1. Import — bracket.step",
        "2. Esquisse 1",
        "3. Rectangle",
        "4. Extrusion 1",
        "5. Arête chanfreinée",
        "6. Esquisse 2",
    ];
    assert_eq!(
        driver::steps(&app),
        lines,
        "the fixture wants a history that opens five steps and draws one stroke",
    );
    assert_eq!(
        marked(&app, &lines),
        lines.map(|line| (line, line != "3. Rectangle")),
        "the history does not mark « {THE_MARK} » each line that opens a step, and it alone",
    );
    let rows = ["Esquisse 1", "Esquisse 2", THE_IMPORT, "Extrusion 1"];
    assert_eq!(
        marked(&app, &rows),
        rows.map(|row| (row, true)),
        "the tree does not mark « {THE_MARK} » the import and each step on it",
    );
}

#[test]
fn a_part_with_no_import_says_nothing_of_the_kind() {
    let mut part = step_files::a_block_from(DVec2::ZERO, DVec2::new(30.0, 20.0), 10.0);
    start_an_empty_sketch(&mut part);
    let mut app = opened("a_part_with_no_import_says_nothing_of_the_kind", part);
    driver::open_the_history(&mut app);
    stand_tall(&mut app);

    assert_eq!(
        driver::steps(&app),
        [
            "1. Esquisse 1",
            "2. Rectangle",
            "3. Extrusion 1",
            "4. Esquisse 2"
        ],
        "the fixture wants a part drawn here, its history unfolded",
    );
    let saying: Vec<String> = texts_placed(&app)
        .into_iter()
        .map(|(_, text, _)| text)
        .filter(|text| text.to_lowercase().contains(THE_MARK) || text.contains("import"))
        .collect();
    assert_eq!(
        saying,
        Vec::<String>::new(),
        "a part drawn here, standing on no import, says it is experimental or an import",
    );
}

#[test]
fn the_title_bar_names_the_file_an_editable_part_stands_on() {
    let app = opened(
        "the_title_bar_names_the_file_an_editable_part_stands_on",
        four_key_steps(),
    );

    assert!(
        driver::said(&app).iter().any(|said| said == NOTICE),
        "nothing on screen reads « {NOTICE} »: {:?}",
        driver::said(&app),
    );
}

#[test]
fn the_import_heads_the_volumes_and_has_no_eye() {
    let mut app = opened(
        "the_import_heads_the_volumes_and_has_no_eye",
        four_key_steps(),
    );
    stand_tall(&mut app);

    let tops: Vec<f32> = [
        driver::where_it_reads(&app, "VOLUMES"),
        driver::the_row(&app, THE_IMPORT).map(|row| row.rect()),
        driver::the_row(&app, "Extrusion 1").map(|row| row.rect()),
    ]
    .into_iter()
    .map(|at| {
        at.unwrap_or_else(|| {
            panic!(
                "the tree has no « VOLUMES », « {THE_IMPORT} » and « Extrusion 1 »: {:?}",
                driver::on_screen(&app)
            )
        })
        .top()
    })
    .collect();
    assert!(
        tops.is_sorted(),
        "the import does not stand between « VOLUMES » and the volume raised on it, their \
         tops at {tops:?}",
    );

    let buttons = |row: &str| -> Vec<String> {
        on_the_row(&app, row)
            .into_iter()
            .filter_map(|(text, button)| button.then_some(text))
            .collect()
    };
    assert_eq!(
        buttons("Extrusion 1").len(),
        1,
        "the fixture wants the eye of a volume read off its row: {:?}",
        buttons("Extrusion 1"),
    );
    assert_eq!(
        buttons(THE_IMPORT),
        Vec::<String>::new(),
        "the import's row offers a button, where it is neither hidden nor seen through",
    );
}

/// The counter « n / total » the reader shows, as (n, total).
fn the_counter(app: &driver::App) -> Option<(usize, usize)> {
    texts_placed(app).iter().find_map(|(_, text, _)| {
        let (played, total) = text.split_once(" / ")?;
        Some((played.parse().ok()?, total.parse().ok()?))
    })
}

/// The step the reader says the part is read to, while it says the rest is
/// hidden.
fn read_to(app: &driver::App) -> Option<String> {
    texts_placed(app)
        .iter()
        .find_map(|(_, text, _)| text.strip_suffix(" · la suite est masquée"))
        .map(str::to_string)
}

#[test]
fn the_import_is_the_first_box_of_the_step_reader() {
    let mut app = opened(
        "the_import_is_the_first_box_of_the_step_reader",
        four_key_steps(),
    );
    let whole = the_counter(&app);

    let read: Vec<_> = (1..=3)
        .map(|rank| {
            driver::click_the_button(&mut app, &format!("Étape {rank}"));
            (the_counter(&app), read_to(&app))
        })
        .collect();

    let expected = [(1, THE_IMPORT), (2, "Esquisse 1"), (3, "Extrusion 1")]
        .map(|(rank, name)| (Some((rank, 4)), Some(name.to_string())));
    assert_eq!(
        (whole, read.as_slice()),
        (Some((4, 4)), expected.as_slice()),
        "a part of an import and three steps on it is not read by four boxes, the import \
         first, as (the counter on opening, then (counter, step read to) for each of the \
         first three boxes clicked)",
    );
}

/// The key steps of a part, each told by what no other step of these parts is:
/// the sketch on the bracket's face, the one on XZ the part was opened with,
/// and the one drawn since on YZ.
fn key_steps(part: &PartDocument) -> Vec<&'static str> {
    part.history
        .key_steps()
        .map(
            |(_, opened_at)| match &part.history.operations()[opened_at] {
                Operation::Import(_) => "the import",
                Operation::Extrude { .. } => "the square raised",
                Operation::CreateSketch { on: Some(_), .. } => "the square's sketch",
                Operation::CreateSketch { plane, .. } if *plane == WorkPlane::XZ => {
                    "the last sketch"
                }
                Operation::CreateSketch { .. } => "the sketch drawn since",
                _ => "another step",
            },
        )
        .collect()
}

#[test]
fn a_sketch_drawn_while_an_import_is_read_to_a_box_goes_right_after_the_step_it_names() {
    let test = "a_sketch_drawn_while_an_import_is_read_to_a_box";
    let part = four_key_steps();
    assert_eq!(
        key_steps(&part),
        [
            "the import",
            "the square's sketch",
            "the square raised",
            "the last sketch"
        ],
        "the fixture wants four key steps told apart",
    );
    let mut app = opened(test, part);
    let (_, boxes) = the_counter(&app).expect("the step reader counts its boxes");
    let named = (1..=boxes).find(|rank| {
        driver::click_the_button(&mut app, &format!("Étape {rank}"));
        read_to(&app).as_deref() == Some("Extrusion 1")
    });
    assert!(
        named.is_some(),
        "the fixture wants a box that reads the part to « Extrusion 1 »",
    );

    driver::bring_into_the_ribbon(&mut app, "Nouvelle esquisse");
    driver::start_a_sketch(&mut app);
    driver::draw_a_segment(&mut app);
    driver::finish_the_sketch(&mut app);

    let saved = driver::the_part_put_away(&mut app, test, THE_PART);
    assert_eq!(
        key_steps(&saved),
        [
            "the import",
            "the square's sketch",
            "the square raised",
            "the sketch drawn since",
            "the last sketch",
        ],
        "a sketch drawn while the reader says the part is read to « Extrusion 1 » does not \
         go right after that extrusion",
    );
}

#[test]
fn undo_is_greyed_once_only_the_import_is_left() {
    let test = "undo_is_greyed_once_only_the_import_is_left";
    let mut part = the_bracket_made_editable();
    raise_the_square(&mut part);
    let mut app = opened(test, part);

    let mut undone = 0;
    while driver::is_enabled(&app, "Annuler") && undone < 10 {
        driver::click(&mut app, "Annuler");
        undone += 1;
    }
    assert_eq!(
        undone, 3,
        "« Annuler » does not take back the extrusion, the rectangle and the sketch, and \
         stop there",
    );
    assert!(
        driver::is_enabled(&app, "Rétablir"),
        "the three steps taken back cannot be done again",
    );

    driver::press_with_command(&mut app, egui::Key::Z);
    let saved = driver::the_part_put_away(&mut app, test, THE_PART);
    assert_eq!(
        (saved.stands_on_an_import(), saved.body().volume().round()),
        (Some("bracket.step"), THE_BRACKET_S_VOLUME),
        "undone as far as it goes, from the ribbon then from the keyboard, the part has lost \
         the file it stands on or its matter",
    );
}

/// Whether the history's link asks before compacting, the link absent, greyed
/// or doing nothing all being a no.
fn compacting_is_asked(app: &mut driver::App) -> bool {
    driver::open_the_history(app);
    let offered =
        driver::the_row(app, COMPACT).is_some_and(|link| !link.accesskit_node().is_disabled());
    if offered {
        driver::click_the_button(app, COMPACT);
    }
    driver::says(app, "Compacter l'historique ?")
}

#[test]
fn compacting_is_not_asked_of_a_part_holding_its_import_alone() {
    let mut alone = opened(
        "compacting_is_not_asked_of_an_import_alone",
        the_bracket_made_editable(),
    );
    let mut with_steps = opened("compacting_is_asked_with_steps", four_key_steps());

    assert_eq!(
        [
            compacting_is_asked(&mut alone),
            compacting_is_asked(&mut with_steps)
        ],
        [false, true],
        "the history's link does not ask to compact a part from the first step made on its \
         import and not before, as [the import alone, with steps on it]",
    );
}

/// What the title bar says of a part read from `file` that nothing here
/// modifies.
fn read_only(file: &str) -> String {
    format!("Corps de référence importé de {file} : il ne peut pas être modifié.")
}

fn the_bracket_s_step() -> String {
    step_files::a_block_s_step(DVec2::ZERO, DVec2::new(30.0, 20.0), 10.0)
}

/// A file laid on the disk for a test, and what it held then. It is dated long
/// before the test: written again with the very same bytes, it would differ by
/// its date alone.
struct Laid {
    path: PathBuf,
    bytes: Vec<u8>,
}

impl Laid {
    fn at(path: PathBuf, bytes: &[u8]) -> Self {
        std::fs::create_dir_all(path.parent().expect("a folder holds the file"))
            .expect("the folder is made");
        std::fs::write(&path, bytes).expect("the file is laid");
        std::fs::File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(long_ago()))
            .expect("the file is dated");
        Self {
            path,
            bytes: bytes.to_vec(),
        }
    }

    fn assert_untouched(&self, when: &str) {
        let held = std::fs::read(&self.path).ok();
        let dated = std::fs::metadata(&self.path).and_then(|file| file.modified());
        assert_eq!(
            (held.as_ref() == Some(&self.bytes), dated.ok()),
            (true, Some(long_ago())),
            "{when}, {} is no longer as it was laid, as (its bytes are the same, its date)",
            self.path.display(),
        );
    }
}

fn long_ago() -> std::time::SystemTime {
    std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000)
}

/// A file imported from the start screen and left open.
struct Imported {
    app: driver::App,
    dialogs: driver::Dialogs,
    file: Laid,
    documents: PathBuf,
}

impl Imported {
    /// Every file below the documents, folders left out, as paths relative to
    /// them.
    fn files(&self) -> Vec<String> {
        let mut files = driver::everything_under(&self.documents);
        files.retain(|path| self.documents.join(path).is_file());
        files
    }

    /// What the save dialog was opened on each time it was: the name it
    /// suggested and the extension it offered to write.
    fn asked_where_to_save(&self) -> Vec<(String, String)> {
        let extensions = (self.dialogs.asked().into_iter()).filter_map(|asked| match asked {
            driver::Asked::Save(extension) => Some(extension),
            driver::Asked::Open(_) => None,
        });
        (self.dialogs.suggested().into_iter())
            .zip(extensions)
            .collect()
    }

    /// The import is on screen as it was opened, still to be made editable,
    /// and its file was not written.
    fn assert_still_open_as_it_was(&self, when: &str) {
        let notice = read_only("bracket.step");
        assert!(
            driver::reads(&self.app, &notice)
                && driver::reads(&self.app, THE_PART)
                && offered(&self.app) == Some(true)
                && self.app.state().where_the_view_shows(DVec3::ZERO).is_some(),
            "{when}, the import is no longer open under its name, said read-only and offering \
             « {MAKE_EDITABLE} »: {:?}",
            driver::on_screen(&self.app),
        );
        self.file.assert_untouched(when);
    }
}

/// The application for `test` with `bytes` laid as the file `named`, imported
/// from the start screen, the save dialog answering with `saving`.
fn imported(test: &str, named: &str, bytes: &[u8], saving: Option<PathBuf>) -> Imported {
    let path = driver::where_it_is_laid(test, named);
    let dialogs = driver::Dialogs::answering(saving, Some(path.clone()));
    let mut app =
        driver::open_with_profiles_and_dialogs(test, &larissa_prefs::Profiles::default(), &dialogs);
    let file = Laid::at(path, bytes);
    driver::click(&mut app, IMPORT);
    if named.ends_with(".stl") {
        driver::click_exactly(&mut app, "Ouvrir");
    }
    assert!(
        driver::reads(&app, &read_only(named)),
        "the fixture wants {named} open, said read-only: {:?}",
        driver::on_screen(&app),
    );
    driver::hold_the_canvas(&mut app);
    Imported {
        app,
        dialogs,
        file,
        documents: driver::locations_of(test)
            .documents
            .expect("the driver gives every run a documents folder"),
    }
}

/// The bracket's STEP file imported for `test`, the save dialog answering with
/// `saving`.
fn the_bracket_imported(test: &str, saving: Option<PathBuf>) -> Imported {
    imported(
        test,
        "bracket.step",
        the_bracket_s_step().as_bytes(),
        saving,
    )
}

/// The same made editable, as `THE_NEW_PART` in the folder the application
/// keeps its parts in.
fn made_the_new_part(test: &str) -> Imported {
    let mut import = the_bracket_imported(test, Some(driver::the_part_s_file(test, THE_NEW_PART)));
    driver::click_the_button(&mut import.app, MAKE_EDITABLE);
    assert_the_new_part_is_open(&import.app, "once made editable");
    import
}

/// The button that makes an import editable, wherever it stands.
fn the_button(app: &driver::App) -> Option<egui_kittest::Node<'_>> {
    app.query_all_by_label(MAKE_EDITABLE)
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
}

/// Whether the button can be pressed, `None` when there is none.
fn offered(app: &driver::App) -> Option<bool> {
    the_button(app).map(|button| !button.accesskit_node().is_disabled())
}

fn where_the_button_is(app: &driver::App) -> egui::Rect {
    the_button(app)
        .unwrap_or_else(|| {
            panic!(
                "no button reads « {MAKE_EDITABLE} »: {:?}",
                driver::on_screen(app)
            )
        })
        .rect()
}

fn texts_painted(app: &driver::App) -> Vec<String> {
    let mut found = Vec::new();
    for clipped in &app.output().shapes {
        let mut pending = vec![&clipped.shape];
        while let Some(shape) = pending.pop() {
            match shape {
                egui::Shape::Vec(group) => pending.extend(group),
                egui::Shape::Text(text) => found.push(text.galley.text().to_owned()),
                _ => {}
            }
        }
    }
    found
}

/// What the pointer resting on the button makes appear on screen.
fn what_hovering_the_button_says(app: &mut driver::App) -> Vec<String> {
    let at = where_the_button_is(app).center();
    let before = texts_painted(app);
    app.hover_at(at);
    app.run_steps(4);
    let mut after = texts_painted(app);
    after.retain(|text| !before.contains(text));
    after
}

/// The new part is on screen under the name of its file, said to stand on the
/// import, with nothing left of the import's own bar.
fn assert_the_new_part_is_open(app: &driver::App, when: &str) {
    assert_eq!(
        (
            driver::reads(app, THE_NEW_PART),
            driver::reads(app, NOTICE),
            driver::reads(app, &read_only("bracket.step")),
            offered(app),
        ),
        (true, true, false, None),
        "{when}, the part on screen is not the new one, as (it reads « {THE_NEW_PART} », it \
         says what it stands on, it says it cannot be modified, it offers the button): {:?}",
        driver::on_screen(app),
    );
}

fn read_back(path: &std::path::Path) -> PartDocument {
    PartDocument::load(&larissa_app::adapters::files::DiskFiles, path)
        .unwrap_or_else(|err| panic!("the part at {path:?} does not open: {err:?}"))
}

/// The part in that file is `THE_NEW_PART`, the bracket alone: 30 by 20 by 10
/// within its six faces, on its import and no other step.
fn assert_the_file_holds_the_bracket(path: &std::path::Path, when: &str) {
    let part = read_back(path);
    assert_eq!(
        (
            part.name(),
            part.stands_on_an_import(),
            part.history.operations().len(),
            part.body().faces_end(),
        ),
        (THE_NEW_PART, Some("bracket.step"), 1, 6),
        "{when}, the file does not hold the bracket imported, as (its name, the file it stands \
         on, its steps, its faces)",
    );
    let volume = part.body().volume();
    assert!(
        (volume - THE_BRACKET_S_VOLUME).abs() < 1e-6,
        "{when}, the file holds {volume} mm³ and not {THE_BRACKET_S_VOLUME}",
    );
}

#[test]
fn an_import_offers_to_be_made_editable_and_a_part_of_ones_own_does_not() {
    let test = "an_import_offers_to_be_made_editable";
    let mut import = the_bracket_imported(test, None);
    let of_ones_own = [
        step_files::a_block_from(DVec2::ZERO, DVec2::new(30.0, 20.0), 10.0),
        the_bracket_made_editable(),
    ]
    .map(|part| offered(&opened("a_part_of_ones_own_does_not", part)));

    assert_eq!(
        (offered(&import.app), of_ones_own),
        (Some(true), [None, None]),
        "« {MAKE_EDITABLE} » is not offered on an import and on no other part, as (on an \
         import, [on a part drawn here, on an import already made editable])",
    );
    let button = where_the_button_is(&import.app);
    let notice = driver::where_it_reads(&import.app, &read_only("bracket.step"))
        .expect("the import is said read-only");
    assert!(
        button.left() >= notice.right() && notice.y_range().contains(button.center().y),
        "the button stands at {button:?}, not right of the notice, at {notice:?}",
    );
    assert_eq!(
        what_hovering_the_button_says(&mut import.app),
        [WHAT_IT_DOES],
        "the button does not say on hover what it does",
    );
}

#[test]
fn a_long_file_name_does_not_push_the_button_out_of_the_window() {
    let named = "Support de moteur pas à pas NEMA 17, version 3 finale, côté gauche.step";
    let import = imported(
        "a_long_file_name_does_not_push_the_button_out",
        named,
        the_bracket_s_step().as_bytes(),
        None,
    );

    let button = where_the_button_is(&import.app);

    assert!(
        egui::Rect::from_min_size(egui::Pos2::ZERO, driver::SCREEN).contains_rect(button),
        "on an import named {named}, the button stands at {button:?}, out of a window of {:?}",
        driver::SCREEN,
    );
}

/// The button of an import that cannot be made editable is greyed, a click on
/// it asks nothing, and what it says on hover is given back.
fn why_it_is_greyed(import: &mut Imported, what: &str) -> Vec<String> {
    let at = where_the_button_is(&import.app).center();
    driver::click_at(&mut import.app, at);
    assert_eq!(
        (offered(&import.app), import.asked_where_to_save()),
        (Some(false), Vec::new()),
        "the button of {what} is not greyed, or asks where to save, as (it can be pressed, the \
         save dialogs opened)",
    );
    import.app.hover_at(import.app.ctx.content_rect().center());
    import.app.run_steps(4);
    what_hovering_the_button_says(&mut import.app)
}

#[test]
fn an_import_of_two_bodies_and_an_stl_show_the_button_greyed_with_its_reason() {
    let two_bodies = step_files::in_one_file(
        &the_bracket_s_step(),
        &step_files::a_block_s_step(DVec2::new(50.0, 0.0), DVec2::new(60.0, 10.0), 10.0),
    );
    let bracket = step_files::a_block_from(DVec2::ZERO, DVec2::new(30.0, 20.0), 10.0);
    let mesh = larissa_solid::stl::of(bracket.body(), 0.02, 1.0).expect("the bracket is written");

    let said = [
        ("two_bodies.step", two_bodies.as_bytes()),
        ("bracket.stl", &mesh),
    ]
    .map(|(named, bytes)| {
        let test = format!("greyed_with_its_reason_{named}");
        let saving = driver::the_part_s_file(&test, THE_NEW_PART);
        let mut import = imported(&test, named, bytes, Some(saving));
        let said = why_it_is_greyed(&mut import, named);
        import.file.assert_untouched("a greyed button clicked");
        said
    });

    assert_eq!(
        said,
        [
            [
                "Ce fichier contient 2 corps : seule une pièce d'un seul corps peut être rendue \
                 modifiable pour l'instant."
            ],
            ["Un maillage STL ne peut pas être rendu modifiable."],
        ],
        "the greyed button does not give its reason on hover, as [a STEP of two bodies, an STL]",
    );
}

/// One byte more than a part keeps of the STEP file it stands on, as
/// `crates/part/tests/an_import_is_made_a_part_of_its_own.rs` holds.
const TOO_LONG: usize = 256 * 1024 * 1024 + 1;

#[test]
fn an_import_too_long_for_a_part_shows_the_button_greyed_with_its_reason() {
    let test = "an_import_too_long_for_a_part";
    let mut bytes = the_bracket_s_step().into_bytes();
    bytes.resize(TOO_LONG, b' ');
    let saving = driver::the_part_s_file(test, THE_NEW_PART);
    let mut import = imported(test, "bracket.step", &bytes, Some(saving));
    std::fs::remove_file(&import.file.path).expect("the long file is taken away");

    let said = why_it_is_greyed(&mut import, "a file too long for a part");

    assert!(
        matches!(said.as_slice(), [reason] if reason.contains("256")),
        "the greyed button does not say on hover that a part keeps no STEP file past 256 MiB: \
         {said:?}",
    );
}

#[test]
fn made_editable_an_import_is_written_as_an_lpart_and_its_step_file_is_left_as_it_was() {
    let test = "made_editable_an_import_is_written_as_an_lpart";
    let path = driver::the_part_s_file(test, THE_NEW_PART);
    let mut import = the_bracket_imported(test, Some(path.clone()));
    let laid = import.files();

    driver::click_the_button(&mut import.app, MAKE_EDITABLE);

    assert_eq!(
        import.asked_where_to_save(),
        [(THE_PART.to_owned(), "lpart".to_owned())],
        "the save dialog is not opened once, on the import's name and for an `.lpart`, as (the \
         name suggested, the extension)",
    );
    assert_the_new_part_is_open(&import.app, "once made editable");
    assert_the_file_holds_the_bracket(&path, "as soon as it is made");
    import.file.assert_untouched("once made editable");

    driver::click(&mut import.app, "Accueil");
    assert_the_file_holds_the_bracket(&path, "once put away");
    import.file.assert_untouched("the new part put away");
    let mut written = import.files();
    written.retain(|file| !laid.contains(file));
    let expected = path
        .strip_prefix(&import.documents)
        .expect("the parts are kept among the documents");
    assert_eq!(
        written,
        [expected.display().to_string()],
        "the switch writes another file than the new part",
    );
}

/// Every text the application says, a sentence said twice counted twice.
fn everything_said(app: &driver::App) -> Vec<String> {
    let mut said = driver::said(app);
    said.sort();
    said
}

#[test]
fn giving_up_the_save_dialog_changes_nothing() {
    let test = "giving_up_the_save_dialog_changes_nothing";
    let mut import = the_bracket_imported(test, None);
    let recents = driver::locations_of(test).config.join("recents.json");
    let state = |import: &Imported| {
        (
            everything_said(&import.app),
            driver::everything_under(&import.documents),
            std::fs::read(&recents).ok(),
        )
    };
    let before = state(&import);

    driver::click_the_button(&mut import.app, MAKE_EDITABLE);

    assert_eq!(
        import.asked_where_to_save().len(),
        1,
        "the button does not ask where to save",
    );
    import.assert_still_open_as_it_was("the save dialog given up");
    assert!(
        state(&import) == before,
        "the save dialog given up, something is said, written or remembered: {:?}, where it \
         was {before:?}",
        state(&import),
    );
}

/// The import once the save dialog has answered `saving` and been refused:
/// what the title bar says of it that it did not.
fn refused(import: &mut Imported, saving: PathBuf, when: &str) -> Vec<String> {
    let before = driver::said(&import.app);
    let files = import.files();
    import.dialogs.answer_saving(Some(saving));
    driver::click_the_button(&mut import.app, MAKE_EDITABLE);
    import.assert_still_open_as_it_was(when);
    assert_eq!(import.files(), files, "{when}, a file is written");
    let mut said = driver::said(&import.app);
    said.retain(|text| !before.contains(text));
    said
}

#[test]
fn a_file_already_there_is_not_replaced() {
    let test = "a_file_already_there_is_not_replaced";
    let mut import = the_bracket_imported(test, None);
    let there = driver::the_part_s_file(test, THE_NEW_PART);
    step_files::a_block_from(DVec2::ZERO, DVec2::new(7.0, 7.0), 7.0)
        .save(
            &larissa_app::adapters::files::DiskFiles,
            &there,
            at("2026-12-23T08:00:00Z"),
        )
        .expect("a part is already there");
    let bytes = std::fs::read(&there).expect("the part already there is read");
    let already_there = Laid::at(there.clone(), &bytes);

    let said = refused(&mut import, there, "a file already there chosen");

    already_there.assert_untouched("chosen to save the new part in");
    assert_eq!(
        said,
        [format!("« {THE_NEW_PART} » est déjà pris à cet endroit.")],
        "the refusal does not say the name is taken",
    );
}

#[test]
fn a_path_that_is_not_an_lpart_s_is_refused_and_nothing_is_written() {
    let test = "a_path_that_is_not_an_lpart_s_is_refused";
    let mut import = the_bracket_imported(test, None);
    let the_import_itself = import.file.path.clone();
    let another = driver::where_it_is_laid(test, "Support.step");

    for chosen in [the_import_itself, another] {
        let when = format!("{} chosen to save in", chosen.display());
        let said = refused(&mut import, chosen.clone(), &when);
        assert!(
            matches!(said.as_slice(), [refusal] if refusal.contains(".lpart")
                && refusal.contains(&chosen.display().to_string())),
            "{when}, the refusal does not name that path and the `.lpart` it should be: {said:?}",
        );
    }
}

/// A path no file can be written at: below a file, where a folder is wanted.
fn a_path_nothing_is_written_at(test: &str) -> PathBuf {
    let in_the_way = driver::where_it_is_laid(test, "in_the_way");
    Laid::at(in_the_way.clone(), b"not a folder");
    in_the_way.join("Support.lpart")
}

#[test]
fn a_write_that_fails_leaves_the_import_open_and_says_why() {
    let test = "a_write_that_fails_leaves_the_import_open";
    let mut import = the_bracket_imported(test, None);
    let nowhere = a_path_nothing_is_written_at(test);

    let said = refused(&mut import, nowhere.clone(), "the write failed");

    assert_eq!(
        said,
        [format!(
            "L'échange avec {} s'est arrêté en chemin.",
            nowhere.display()
        )],
        "the write that failed is not said once, with its path",
    );
}

#[test]
fn an_import_refused_a_place_is_made_editable_at_the_next_one_chosen() {
    let test = "an_import_refused_a_place";
    let mut import = the_bracket_imported(test, None);
    let nowhere = a_path_nothing_is_written_at(test);
    let refusals = refused(&mut import, nowhere, "the write failed");

    let path = driver::the_part_s_file(test, THE_NEW_PART);
    import.dialogs.answer_saving(Some(path.clone()));
    driver::click_the_button(&mut import.app, MAKE_EDITABLE);

    assert_the_new_part_is_open(&import.app, "made at the second place chosen");
    assert_the_file_holds_the_bracket(&path, "made at the second place chosen");
    let still_said: Vec<String> = (driver::said(&import.app).into_iter())
        .filter(|text| refusals.contains(text))
        .collect();
    assert_eq!(
        still_said,
        Vec::<String>::new(),
        "the new part is made, and the refusal of the first place is still said",
    );
}

/// The view turned a little, then brought closer, both by hand.
fn move_the_view(app: &mut driver::App) {
    let from = driver::world_point_on_screen(app, ON_THE_TOP_FACE);
    let to = from + egui::vec2(60.0, 40.0);
    let button = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::ALT,
    };
    app.hover_at(from);
    app.event(egui::Event::ModifiersChanged(egui::Modifiers::ALT));
    app.run();
    app.event(button(from, true));
    app.run();
    app.hover_at(to);
    app.run();
    app.event(button(to, false));
    app.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    app.run();
    app.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, 2.0),
        phase: egui::TouchPhase::Move,
        modifiers: egui::Modifiers::NONE,
    });
    app.run();
    driver::hold_the_canvas(app);
}

/// Where the view shows the bracket's corners, from the view's own corner.
fn where_the_bracket_shows(app: &driver::App) -> Vec<egui::Vec2> {
    driver::corners_of(DVec3::ZERO, DVec3::new(30.0, 20.0, 10.0))
        .into_iter()
        .map(|corner| driver::where_in_the_view(app, corner))
        .collect()
}

/// How far the corner that moved most is from where it was, in points.
fn moved(before: &[egui::Vec2], after: &[egui::Vec2]) -> f32 {
    before
        .iter()
        .zip(after)
        .map(|(one, other)| (*one - *other).length())
        .fold(0.0, f32::max)
}

#[test]
fn the_view_does_not_move_when_an_import_is_made_editable() {
    let test = "the_view_does_not_move_when_an_import_is_made_editable";
    let mut import = the_bracket_imported(test, Some(driver::the_part_s_file(test, THE_NEW_PART)));
    let as_it_opened = where_the_bracket_shows(&import.app);
    move_the_view(&mut import.app);
    let before = where_the_bracket_shows(&import.app);
    assert!(
        moved(&as_it_opened, &before) > 20.0,
        "the fixture wants the view moved by hand: {as_it_opened:?}, then {before:?}",
    );

    driver::click_the_button(&mut import.app, MAKE_EDITABLE);

    assert_the_new_part_is_open(&import.app, "once made editable");
    let after = where_the_bracket_shows(&import.app);
    assert!(
        moved(&before, &after) < 0.5,
        "the bracket's corners, at {before:?} before the switch, show at {after:?} after it",
    );
}

/// The side of the square, typed in the field in hand.
fn type_ten(app: &mut driver::App) {
    driver::key(app, egui::Key::Num1, "1");
    driver::key(app, egui::Key::Num0, "0");
}

/// A square of 10 by 10 drawn by hand on the bracket's top face and raised 5,
/// by the gestures the ribbon and the view offer.
fn raise_the_square_by_hand(app: &mut driver::App) {
    driver::bring_into_the_ribbon(app, "Nouvelle esquisse");
    driver::click_in_the_ribbon(app, "Nouvelle esquisse");
    driver::click_at_world_point(app, ON_THE_TOP_FACE);
    assert!(
        driver::a_sketch_is_open(app),
        "a click on the top face opens no sketch: {:?}",
        driver::on_screen(app),
    );
    driver::click(app, "Rectangle (R)");
    driver::click_at_world_point(app, DRAWN_BY_HAND[0]);
    let towards_the_other_corner = driver::world_point_on_screen(app, DRAWN_BY_HAND[1]);
    app.hover_at(towards_the_other_corner);
    app.run();
    type_ten(app);
    driver::press(app, egui::Key::Tab);
    type_ten(app);
    driver::press(app, egui::Key::Enter);
    driver::finish_the_sketch(app);
    driver::click_in_the_ribbon(app, "Ajout de matière");
    driver::click_at_world_point(app, (DRAWN_BY_HAND[0] + DRAWN_BY_HAND[1]) / 2.0);
    driver::type_the_depth(app, "5");
    driver::click(app, "Appliquer");
}

#[test]
fn a_square_raised_on_a_face_of_an_import_made_editable_is_there_when_it_is_opened_again() {
    let test = "a_square_raised_on_a_face_of_an_import_made_editable";
    let mut import = made_the_new_part(test);

    raise_the_square_by_hand(&mut import.app);
    let saved = driver::the_part_put_away(&mut import.app, test, THE_NEW_PART);
    let assert_raised = |part: &PartDocument, when: &str| {
        let volume = part.body().volume();
        assert!(
            (volume - THE_BRACKET_S_VOLUME - 500.0).abs() < 1e-6
                && part.stands_on_an_import() == Some("bracket.step"),
            "{when}, the file holds {volume} mm³ on {:?}, not 6500 on bracket.step",
            part.stands_on_an_import(),
        );
    };
    assert_raised(&saved, "put away");
    import
        .file
        .assert_untouched("a square raised and the part put away");

    driver::open_the_recent_part(&mut import.app, THE_NEW_PART);
    assert_the_new_part_is_open(&import.app, "opened again");
    let rows = [THE_IMPORT, "Esquisse 1", "Extrusion 1"];
    assert_eq!(
        rows.map(|row| driver::in_the_tree(&import.app, row)),
        [true; 3],
        "opened again, the tree does not hold {rows:?}",
    );
    let saved = driver::the_part_put_away(&mut import.app, test, THE_NEW_PART);
    assert_raised(&saved, "opened again and put away");
    import.file.assert_untouched("the part opened again");
}

#[test]
fn the_new_part_heads_the_recent_parts_and_the_step_file_stays_among_them() {
    let test = "the_new_part_heads_the_recent_parts";
    let mut import = made_the_new_part(test);

    driver::click(&mut import.app, "Accueil");
    assert_eq!(
        driver::the_names_remembered(&import.app),
        [THE_NEW_PART, "bracket.step"],
        "the recent parts are not the new part, then the file it was made from",
    );

    driver::open_the_recent_part(&mut import.app, "bracket.step");
    import.assert_still_open_as_it_was("the STEP file opened again from the recent parts");
}

#[test]
fn the_button_pressed_twice_makes_one_part() {
    let test = "the_button_pressed_twice_makes_one_part";
    let path = driver::the_part_s_file(test, THE_NEW_PART);
    let mut import = the_bracket_imported(test, Some(path.clone()));
    let laid = import.files().len();
    let said = driver::said(&import.app);

    let button = where_the_button_is(&import.app).center();
    driver::double_click_at(&mut import.app, button);

    assert_eq!(
        (import.asked_where_to_save().len(), import.files().len()),
        (1, laid + 1),
        "pressed twice in a row, the button does not ask once and write one file, as (the save \
         dialogs opened, the files among the documents)",
    );
    assert_the_new_part_is_open(&import.app, "the button pressed twice");
    assert_the_file_holds_the_bracket(&path, "the button pressed twice");
    let mut complaints = driver::said(&import.app);
    complaints.retain(|text| text.contains("déjà pris") && !said.contains(text));
    assert_eq!(
        complaints,
        Vec::<String>::new(),
        "the second press complains of the first"
    );
}

#[test]
fn an_import_whose_file_is_gone_or_replaced_since_is_made_editable_as_it_was_read() {
    let another = step_files::a_block_s_step(DVec2::ZERO, DVec2::new(7.0, 7.0), 7.0);
    for (what, now_there) in [("gone", None), ("replaced", Some(another))] {
        let test = format!("an_import_whose_file_is_{what}_since");
        let path = driver::the_part_s_file(&test, THE_NEW_PART);
        let mut import = the_bracket_imported(&test, Some(path.clone()));
        match &now_there {
            Some(another) => std::fs::write(&import.file.path, another),
            None => std::fs::remove_file(&import.file.path),
        }
        .expect("the file changes behind the application");
        let left = std::fs::read(&import.file.path).ok();

        driver::click_the_button(&mut import.app, MAKE_EDITABLE);

        let when = format!("its file {what} since it was opened");
        assert_the_new_part_is_open(&import.app, &when);
        driver::click(&mut import.app, "Accueil");
        assert_the_file_holds_the_bracket(&path, &when);
        assert!(
            std::fs::read(&import.file.path).ok() == left,
            "{when}, the STEP file is written by the switch",
        );
    }
}

#[test]
fn an_import_made_editable_while_measured_or_cut_through_is_drawn_on_at_once() {
    for what in ["measured", "cut_through"] {
        let test = format!("an_import_made_editable_while_{what}");
        let path = driver::the_part_s_file(&test, THE_NEW_PART);
        let mut import = the_bracket_imported(&test, Some(path));
        if what == "measured" {
            driver::click_in_the_ribbon(&mut import.app, "Mesurer");
            driver::click_at_world_point(&mut import.app, DVec3::new(30.0, 0.0, 10.0));
        } else {
            driver::click_in_the_bar(&mut import.app, "Vue en coupe");
        }

        driver::click_the_button(&mut import.app, MAKE_EDITABLE);
        assert_the_new_part_is_open(&import.app, &format!("made editable while {what}"));
        raise_the_square_by_hand(&mut import.app);

        let saved = driver::the_part_put_away(&mut import.app, &test, THE_NEW_PART);
        let volume = saved.body().volume();
        assert!(
            (volume - THE_BRACKET_S_VOLUME - 500.0).abs() < 1e-6,
            "made editable while {what}, the part drawn on holds {volume} mm³, not 6500",
        );
        import
            .file
            .assert_untouched(&format!("made editable while {what}"));
    }
}
