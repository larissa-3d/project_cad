//! An STL file imported from the start screen, through the whole application:
//! the one import the start screen offers asks the system's dialog for an
//! `.stl` as well as a STEP, and the file chosen opens on the part screen as
//! a reference body, read-only and saying so, nothing written or remembered
//! for it.
//!
//! Closes #1186 — the whole transcription is in
//! `crates/solid/tests/a_part_read_from_stl.rs`, the part document's half in
//! `crates/part/tests/an_stl_file_opens_as_a_reference_part.rs`; these are the
//! bullets only the whole application holds.
//! - A part exported to STL and imported back has the same bounding box, and a
//!   volume within the export's fineness — the STL file the export writes,
//!   imported from the start screen, opens on the part screen named after it,
//!   holding matter, its bar saying it is a reference body that cannot be
//!   modified —
//!   `an_stl_file_imported_from_the_start_screen_opens_on_the_part_screen_as_a_reference_body`;
//!   its box and its volume are the part document's and the kernel's, held
//!   beside their tests
//! - An open mesh shows the alert — the bracket's STL with a facet taken out
//!   still opens, the title bar counting one alert whose list speaks of the
//!   volume, where the whole bracket's counts none —
//!   `an_open_mesh_imported_shows_one_alert_speaking_of_its_volume_and_a_closed_one_none`;
//!   its level, its title and its sentence are the title bar's presenter's,
//!   held in `crates/app/src/screens/title_bar/state/tests.rs`
//! - A file with a corrupt header is refused with a named error — the
//!   bracket's STL cut short leaves the start screen standing, the bar saying
//!   the count its header declares and the length it has —
//!   `an_stl_file_cut_short_is_refused_with_a_message_naming_its_count_and_its_length`;
//!   the sentence for each of the reader's cases is held in
//!   `crates/app/src/wording/part_file/tests.rs`
//! - from the issue's "What it does", a `.stl` file is opened from the start
//!   screen and the open dialog: the start screen's one import asks the
//!   system's dialog for a `.stl` as well as a `.step` or a `.stp` —
//!   `the_import_asks_the_system_s_dialog_for_an_stl_file_as_well_as_a_step`;
//!   a file named in capitals, as `BRACKET.STL`, is opened as an STL all the
//!   same — `an_stl_file_named_in_capitals_opens_all_the_same`
//! - from the issue's "What it does", a mesh reference body is one no feature
//!   acts on — nothing is written for it, over the STL it came from or as a
//!   part file beside it, and it is not remembered among the recent parts —
//!   `a_part_imported_from_stl_is_never_written_nor_remembered_among_the_recent_parts`;
//!   what else a reference part refuses is held for every reference part in
//!   `importing_a_step_file.rs`
//! - from the issue's "What it does", units are asked once when opening, since
//!   STL carries none, millimetres by default: the file chosen opens only once
//!   the unit of its numbers is answered, « Millimètres » chosen first, and the
//!   question is gone with the part open —
//!   `an_stl_file_chosen_asks_once_in_which_unit_its_numbers_are_millimetres_chosen_first`;
//!   each unit opens the bracket at its size in millimetres, the middle of its
//!   height read off the section view 5 mm in millimetres, 50 in centimetres,
//!   5000 in metres and 127 in inches —
//!   `each_unit_chosen_opens_the_file_at_its_size_in_millimetres`; the
//!   question answered « Annuler » opens nothing and leaves the start screen
//!   saying what it said —
//!   `cancelling_the_unit_question_opens_nothing_and_leaves_the_start_screen_as_it_was`;
//!   a STEP file, which carries its unit, asks none —
//!   `a_step_file_asks_no_unit`

mod driver;

use std::path::{Path, PathBuf};

use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use glam::{DVec2, DVec3};
use larissa_part::PartDocument;
use larissa_part::history::{ExtrusionMode, Operation, PointRef};
use larissa_sketch::WorkPlane;

/// The start screen's one import, as the user reads it.
const IMPORT: &str = "Importer un STEP ou un STL…";

/// What the question asked of an STL file offers, as the user reads it, each
/// unit with how many millimetres one of the file's numbers then stands for.
const UNITS: [(&str, f64); 4] = [
    ("Millimètres", 1.0),
    ("Centimètres", 10.0),
    ("Mètres", 1000.0),
    ("Pouces", 25.4),
];

/// The question's answer that opens the file, and the one that opens nothing.
const OPEN: &str = "Ouvrir";
const CANCEL: &str = "Annuler";

/// What the bar of a part imported from `bracket.stl` says for as long as it
/// is open.
const NOTICE: &str = "Corps de référence importé de bracket.stl : il ne peut pas être modifié.";

/// The middle of the bracket's top face, in the part's millimetres.
const ON_THE_TOP_FACE: DVec3 = DVec3::new(15.0, 10.0, 10.0);

fn at(text: &str) -> chrono::DateTime<chrono::Utc> {
    text.parse().expect("a date")
}

/// A part drawn the way the application draws one: a rectangle of 30 by 20
/// on the ground, raised 10.
fn bracket() -> PartDocument {
    let mut document = PartDocument::new("Bracket", at("2026-12-09T09:00:00Z"));
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::new(30.0, 20.0)),
        construction: false,
    });
    let areas = document.areas_at(0, &[DVec2::new(15.0, 10.0)]);
    document.apply(Operation::Extrude {
        sketch: 0,
        areas,
        distance: 10.0.into(),
        mode: ExtrusionMode::Add,
    });
    document
}

/// The STL file Larissa 3D writes for the bracket at the normal level.
fn the_bracket_s_stl() -> Vec<u8> {
    larissa_solid::stl::of(bracket().body(), 0.02, 1.0).expect("the bracket is written to STL")
}

/// Where the STL file of `test` is laid, named `name`: in a folder of the
/// documents of its own, beside no part.
fn where_the_stl_lies(test: &str, name: &str) -> PathBuf {
    driver::locations_of(test)
        .documents
        .expect("the driver gives every run a documents folder")
        .join("Imports")
        .join(name)
}

/// The application for `test` on its start screen, `bytes` laid as the file
/// named `name` the system's open dialog answers with.
fn ready_to_import(test: &str, name: &str, bytes: &[u8]) -> driver::App {
    let path = where_the_stl_lies(test, name);
    let dialogs = driver::Dialogs::answering(None, Some(path.clone()));
    let app =
        driver::open_with_profiles_and_dialogs(test, &larissa_prefs::Profiles::default(), &dialogs);
    std::fs::create_dir_all(path.parent().expect("a folder holds the file"))
        .expect("the folder is made");
    std::fs::write(&path, bytes).expect("the STL file is laid");
    app
}

/// Whether the question of the file's unit stands on screen, every unit it
/// offers there to be chosen.
fn asks_the_unit(app: &driver::App) -> bool {
    UNITS
        .iter()
        .all(|(unit, _)| app.query_all_by_label(unit).next().is_some())
}

/// Whether the choice reading exactly `label` stands chosen.
fn chosen(app: &driver::App, label: &str) -> bool {
    app.query_all_by_label(label)
        .any(|node| node.accesskit_node().toggled() == Some(Toggled::True))
}

/// The start screen's import, the unit of an STL file answered with the one
/// chosen first, millimetres, when it is asked: what a file is imported with
/// by a test about something else.
fn import_in_millimetres(app: &mut driver::App) {
    driver::click(app, IMPORT);
    if asks_the_unit(app) {
        driver::click_exactly(app, OPEN);
    }
}

/// The distance the section view's panel reads once « Plan XY » is chosen:
/// the middle of the part's height, in millimetres.
fn the_middle_of_its_height(app: &mut driver::App) -> f64 {
    driver::click_in_the_bar(app, "Vue en coupe");
    driver::click(app, "Plan XY");
    let read = driver::field_beside(app, "Distance");
    read.parse()
        .unwrap_or_else(|_| panic!("the section panel reads its distance as « {read} »"))
}

fn a_part_is_open(app: &driver::App) -> bool {
    app.state().where_the_view_shows(DVec3::ZERO).is_some()
}

/// Whether the part on screen holds matter: the view bar's « Vue en coupe »
/// is offered on such a part and on no other.
fn holds_matter(app: &driver::App) -> bool {
    !driver::the_bar_s(app, "Vue en coupe")
        .accesskit_node()
        .is_disabled()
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

#[test]
fn the_import_asks_the_system_s_dialog_for_an_stl_file_as_well_as_a_step() {
    let test = "the_import_asks_the_system_s_dialog_for_an_stl_file_as_well_as_a_step";
    let dialogs = driver::Dialogs::answering(None, None);
    let mut app =
        driver::open_with_profiles_and_dialogs(test, &larissa_prefs::Profiles::default(), &dialogs);

    driver::click(&mut app, IMPORT);

    assert_eq!(
        dialogs.asked(),
        [driver::Asked::Open(vec![
            "step".to_owned(),
            "stp".to_owned(),
            "stl".to_owned()
        ])],
        "the import does not ask the system's dialog for a .stl as well as a STEP"
    );
    assert!(!a_part_is_open(&app), "a cancelled import opens a part");
}

#[test]
fn an_stl_file_imported_from_the_start_screen_opens_on_the_part_screen_as_a_reference_body() {
    let test = "an_stl_file_imported_from_the_start_screen_opens_on_the_part_screen";
    let mut app = ready_to_import(test, "bracket.stl", &the_bracket_s_stl());

    import_in_millimetres(&mut app);

    assert!(
        a_part_is_open(&app),
        "the bracket's STL file does not open on the part screen, the bar saying {:?}",
        driver::said(&app)
    );
    assert!(
        driver::said(&app).iter().any(|said| said == "bracket"),
        "the part is not named after its file: {:?}",
        driver::said(&app)
    );
    assert!(
        holds_matter(&app),
        "the imported mesh holds no matter, « Vue en coupe » not offered"
    );
    assert!(
        driver::says(&app, NOTICE),
        "the bar of an imported mesh does not say « {NOTICE} »: {:?}",
        driver::said(&app)
    );
}

#[test]
fn an_stl_file_named_in_capitals_opens_all_the_same() {
    let test = "an_stl_file_named_in_capitals_opens_all_the_same";
    let mut app = ready_to_import(test, "BRACKET.STL", &the_bracket_s_stl());

    import_in_millimetres(&mut app);

    assert!(
        a_part_is_open(&app),
        "BRACKET.STL does not open, the bar saying {:?}",
        driver::said(&app)
    );
    assert!(
        driver::said(&app).iter().any(|said| said == "BRACKET"),
        "the part is not named after its file: {:?}",
        driver::said(&app)
    );
}

#[test]
fn a_part_imported_from_stl_is_never_written_nor_remembered_among_the_recent_parts() {
    let test = "a_part_imported_from_stl_is_never_written_nor_remembered_among_the_recent_parts";
    let bytes = the_bracket_s_stl();
    let mut app = ready_to_import(test, "bracket.stl", &bytes);
    let at = driver::locations_of(test);
    let documents = at
        .documents
        .clone()
        .expect("the driver gives every run a documents folder");
    let recents = at.config.join("recents.json");
    let laid = everything_under(&documents);
    let remembered = std::fs::read(&recents).ok();
    import_in_millimetres(&mut app);
    assert!(
        a_part_is_open(&app),
        "the bracket's STL file does not open, the bar saying {:?}",
        driver::said(&app)
    );

    driver::click_at_world_point(&mut app, ON_THE_TOP_FACE);
    driver::click_in_the_bar(&mut app, "Vue en coupe");
    driver::click_in_the_bar(&mut app, "Vue en coupe");
    driver::press_with_command(&mut app, egui::Key::Z);
    driver::click(&mut app, "Accueil");

    assert!(
        std::fs::read(where_the_stl_lies(test, "bracket.stl")).is_ok_and(|held| held == bytes),
        "the STL file the part came from is written over"
    );
    assert_eq!(
        everything_under(&documents),
        laid,
        "a file is written for the imported mesh"
    );
    assert_eq!(
        std::fs::read(&recents).ok(),
        remembered,
        "the recent parts are written for the imported mesh"
    );
    assert!(
        driver::among_the_recent_parts(&app, "bracket").is_none(),
        "the imported mesh is among the recent parts"
    );
}

/// The bracket's STL file with its last facet taken out and its count told
/// so: a mesh with a hole, every byte of it as a reader expects.
fn the_bracket_s_stl_with_a_hole() -> Vec<u8> {
    let mut bytes = the_bracket_s_stl();
    let count = u32::from_le_bytes(bytes[80..84].try_into().expect("a count"));
    bytes.truncate(bytes.len() - 50);
    bytes[80..84].copy_from_slice(&(count - 1).to_le_bytes());
    bytes
}

/// What the title bar's count of alerts reads, while it is drawn.
fn the_count_of_alerts(app: &driver::App) -> Option<String> {
    driver::on_screen(app)
        .into_iter()
        .find(|label| label.contains("alerte"))
}

#[test]
fn an_open_mesh_imported_shows_one_alert_speaking_of_its_volume_and_a_closed_one_none() {
    let test = "an_open_mesh_imported_shows_one_alert_speaking_of_its_volume";
    let mut closed = ready_to_import(
        &format!("{test}_closed"),
        "bracket.stl",
        &the_bracket_s_stl(),
    );
    let mut open = ready_to_import(test, "bracket.stl", &the_bracket_s_stl_with_a_hole());

    import_in_millimetres(&mut closed);
    import_in_millimetres(&mut open);

    assert!(
        a_part_is_open(&closed) && a_part_is_open(&open),
        "the bracket's STL does not open whole or with a hole, the bars saying {:?} and {:?}",
        driver::said(&closed),
        driver::said(&open),
    );
    assert_eq!(
        the_count_of_alerts(&closed),
        None,
        "the part of the whole bracket counts alerts"
    );
    assert_eq!(
        the_count_of_alerts(&open).as_deref(),
        Some("1 alerte"),
        "the part of the bracket with a hole does not count one alert: {:?}",
        driver::on_screen(&open),
    );
    let before = [driver::on_screen(&open), driver::said(&open)].concat();
    driver::click_the_button(&mut open, "1 alerte");
    let listed: Vec<String> = [driver::on_screen(&open), driver::said(&open)]
        .concat()
        .into_iter()
        .filter(|text| !before.contains(text))
        .collect();
    assert!(
        listed.iter().any(|text| text.contains("volume")),
        "the list of the open mesh's alert says nothing of its volume: {listed:?}",
    );
}

#[test]
fn an_stl_file_cut_short_is_refused_with_a_message_naming_its_count_and_its_length() {
    let test = "an_stl_file_cut_short_is_refused_with_a_message_naming_its_count";
    let whole = the_bracket_s_stl();
    let cut = &whole[..whole.len() - 20];
    let count = (whole.len() - 84) / 50;
    let mut app = ready_to_import(test, "bracket.stl", cut);

    import_in_millimetres(&mut app);

    assert!(!a_part_is_open(&app), "an STL file cut short opens");
    assert!(
        driver::says(&app, "Pièces récentes"),
        "the start screen is left for an STL file that does not open"
    );
    let said = driver::said(&app);
    assert!(
        said.iter().any(|said| {
            said.contains(&count.to_string()) && said.contains(&cut.len().to_string())
        }),
        "nothing on screen names the {count} triangles the header declares and the {} bytes \
         the file has: {said:?}",
        cut.len(),
    );
}

#[test]
fn an_stl_file_chosen_asks_once_in_which_unit_its_numbers_are_millimetres_chosen_first() {
    let test = "an_stl_file_chosen_asks_once_in_which_unit_its_numbers_are";
    let mut app = ready_to_import(test, "bracket.stl", &the_bracket_s_stl());

    driver::click(&mut app, IMPORT);

    assert!(
        asks_the_unit(&app),
        "no question asks in which unit the file's numbers are, offering {:?}: {:?}",
        UNITS.map(|(unit, _)| unit),
        driver::on_screen(&app),
    );
    assert!(
        !a_part_is_open(&app),
        "the file opens before its unit is answered"
    );
    let first: Vec<&str> = UNITS
        .iter()
        .map(|(unit, _)| *unit)
        .filter(|unit| chosen(&app, unit))
        .collect();
    assert_eq!(
        first,
        ["Millimètres"],
        "the question does not stand on millimetres alone"
    );
    driver::click_exactly(&mut app, OPEN);
    assert!(
        a_part_is_open(&app),
        "the file does not open once its unit is answered, the bar saying {:?}",
        driver::said(&app)
    );
    assert!(
        !asks_the_unit(&app),
        "the question is still asked with the part open"
    );
    let middle = the_middle_of_its_height(&mut app);
    assert!(
        (middle - 5.0).abs() < 1e-9,
        "the bracket 10 mm high opened in millimetres has its middle at {middle} mm"
    );
}

#[test]
fn each_unit_chosen_opens_the_file_at_its_size_in_millimetres() {
    let mut wrong = Vec::new();
    for (rank, (unit, millimetres)) in UNITS.into_iter().enumerate() {
        let test = format!("each_unit_chosen_opens_the_file_at_its_size_{rank}");
        let mut app = ready_to_import(&test, "bracket.stl", &the_bracket_s_stl());
        driver::click(&mut app, IMPORT);
        if !asks_the_unit(&app) {
            wrong.push(format!("{unit}: no question asks the unit"));
            continue;
        }

        driver::click_exactly(&mut app, unit);
        driver::click_exactly(&mut app, OPEN);

        if !a_part_is_open(&app) {
            wrong.push(format!("{unit}: the file does not open"));
            continue;
        }
        let middle = the_middle_of_its_height(&mut app);
        let expected = 5.0 * millimetres;
        if (middle - expected).abs() > 1e-9 * expected {
            wrong.push(format!(
                "{unit}: the middle of the bracket's height stands at {middle} mm, not {expected}"
            ));
        }
    }

    assert!(
        wrong.is_empty(),
        "a bracket of numbers 10 high is not opened at its size in each unit:\n  {}",
        wrong.join("\n  ")
    );
}

#[test]
fn cancelling_the_unit_question_opens_nothing_and_leaves_the_start_screen_as_it_was() {
    let test = "cancelling_the_unit_question_opens_nothing";
    let mut app = ready_to_import(test, "bracket.stl", &the_bracket_s_stl());
    let before = driver::said(&app);
    driver::click(&mut app, IMPORT);
    assert!(
        asks_the_unit(&app),
        "no question asks in which unit the file's numbers are: {:?}",
        driver::on_screen(&app),
    );

    driver::click_exactly(&mut app, CANCEL);

    assert!(
        !a_part_is_open(&app),
        "the file opens though the question was cancelled"
    );
    assert!(!asks_the_unit(&app), "the question stays once cancelled");
    assert_eq!(
        driver::said(&app),
        before,
        "a cancelled question leaves the start screen other than it was"
    );
}

#[test]
fn a_step_file_asks_no_unit() {
    let test = "a_step_file_asks_no_unit";
    let text =
        larissa_solid::step::of(bracket().body(), 1.0).expect("the bracket is written to STEP");
    let mut app = ready_to_import(test, "bracket.step", text.as_bytes());

    driver::click(&mut app, IMPORT);

    assert!(
        !asks_the_unit(&app),
        "a STEP file, which carries its unit, is asked one"
    );
    assert!(
        a_part_is_open(&app),
        "the bracket's STEP file does not open at once, the bar saying {:?}",
        driver::said(&app)
    );
}
