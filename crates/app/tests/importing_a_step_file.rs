//! A STEP file imported from the start screen, through the whole application:
//! the system's dialog asked for a `.step` or a `.stp`, the part screen
//! showing the body the file holds, read-only and saying so, a file the
//! reader declines told by the face it stops at, and nothing written or
//! remembered for any of it.
//!
//! Closes #1185 — the whole transcription is in
//! `crates/solid/tests/a_part_read_from_step.rs`, the part document's half in
//! `crates/part/tests/a_step_file_opens_as_a_reference_part.rs`; these are the
//! bullets only the whole application holds.
//! - A STEP exported by Larissa 3D opens, with the same volume and face count —
//!   the start screen's import asks the system's dialog for a `.step` or a
//!   `.stp` — `the_import_asks_the_system_s_dialog_for_a_step_or_stp_file`;
//!   and the file chosen opens on the part screen, named after it, its body
//!   the one the file holds —
//!   `a_step_file_imported_from_the_start_screen_opens_on_the_part_screen_with_its_body`
//! - A STEP with a B-spline face is declined, and the message names the face —
//!   the start screen stays, and the bar says the sentence naming the face —
//!   `a_step_file_with_a_b_spline_face_is_declined_with_a_message_naming_the_face`;
//!   the sentence itself is held in `crates/app/src/wording/part_file/tests.rs`
//! - An imported body cannot be edited and the interface says so — the bar of
//!   an imported part says it is a reference body that cannot be modified —
//!   `an_imported_part_s_bar_says_it_is_a_reference_body_that_cannot_be_modified`;
//!   no sketch starts on it, from the ribbon or on a face of its body, and
//!   undo gives nothing back —
//!   `no_sketch_starts_on_an_imported_part_from_the_ribbon_or_on_a_face`;
//!   nothing is written for it, neither over the STEP it came from nor as a
//!   part file beside it, on a gesture or on leaving it, and it is not
//!   remembered among the recent parts —
//!   `an_imported_part_is_never_written_nor_remembered_among_the_recent_parts`;
//!   every other command is held in
//!   `crates/app/src/screens/ribbon/state/tests.rs`
//! - found in review: the Variables panel, which no command gates, cannot
//!   empty an imported part — whatever it lets the user add, the part still
//!   holds its matter, and after an undo too —
//!   `the_variables_panel_cannot_empty_an_imported_part`
//! - found in review: the system's dialog shows a STEP file named in
//!   capitals, as `BRACKET.STEP`, which a filter of lower case alone hides on
//!   Linux — the extensions the native dialog filters on hold both cases —
//!   `the_native_dialog_lets_a_step_file_named_in_capitals_through`; that the
//!   dialog filters on them is the adapter's, which no test opens a window
//!   for

mod driver;

use std::path::{Path, PathBuf};

use egui_kittest::kittest::{NodeT as _, Queryable as _};
use glam::{DVec2, DVec3};
use larissa_part::PartDocument;
use larissa_part::history::{ExtrusionMode, Operation, PointRef};
use larissa_sketch::WorkPlane;

/// The start screen's action, as the user reads it: one import for a STEP
/// and an STL since #1186.
const IMPORT: &str = "Importer un STEP ou un STL…";

/// What the bar of a part imported from `bracket.step` says for as long as it
/// is open.
const NOTICE: &str = "Corps de référence importé de bracket.step : il ne peut pas être modifié.";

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

/// The STEP file Larissa 3D writes for the bracket.
fn the_bracket_s_step() -> String {
    larissa_solid::step::of(bracket().body(), 1.0).expect("the bracket is written to STEP")
}

/// The bracket's STEP file, its first face named 'Top' and laid on a B-spline
/// surface rather than its plane: a face the reader declines. Handed back
/// with that face's number.
fn the_bracket_s_step_with_a_b_spline_face() -> (String, usize) {
    let text = the_bracket_s_step();
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let number_of = |line: &str| -> usize {
        let (number, _) = line.split_once('=').expect("an instance line");
        number
            .trim_start_matches('#')
            .parse()
            .expect("an instance number")
    };
    let at_face = (lines.iter())
        .position(|line| line.contains("=ADVANCED_FACE('',"))
        .expect("the file holds a face");
    let face = number_of(&lines[at_face]);
    let (_, after_bounds) = lines[at_face]
        .split_once("),#")
        .expect("the face names its surface");
    let surface: usize = after_bounds[..after_bounds.find(',').expect("then its sense")]
        .parse()
        .expect("a surface number");
    lines[at_face] = lines[at_face].replace("=ADVANCED_FACE('',", "=ADVANCED_FACE('Top',");
    let at_surface = (lines.iter())
        .position(|line| line.starts_with(&format!("#{surface}=PLANE(")))
        .expect("the face stands on a plane");
    let (_, placement) = lines[at_surface]
        .split_once(",#")
        .expect("the plane's placement");
    let placement: usize = placement
        .trim_end_matches(");")
        .parse()
        .expect("a placement");
    let origin = (lines.iter())
        .find(|line| line.starts_with(&format!("#{placement}=AXIS2_PLACEMENT_3D(")))
        .and_then(|line| line.split_once(",#"))
        .and_then(|(_, rest)| rest.split(',').next())
        .expect("the placement's origin")
        .to_owned();
    lines[at_surface] = format!(
        "#{surface}=B_SPLINE_SURFACE_WITH_KNOTS('',1,1,((#{origin},#{origin}),(#{origin},#{origin})),\
         .UNSPECIFIED.,.F.,.F.,.F.,(2,2),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.);"
    );
    (lines.join("\n") + "\n", face)
}

/// Where the STEP file of `test` is laid: in a folder of the documents of its
/// own, beside no part.
fn where_the_step_lies(test: &str) -> PathBuf {
    driver::locations_of(test)
        .documents
        .expect("the driver gives every run a documents folder")
        .join("Imports")
        .join("bracket.step")
}

/// The application for `test` on its start screen, `text` laid as the STEP
/// file the system's open dialog answers with.
fn ready_to_import(test: &str, text: &str) -> driver::App {
    let path = where_the_step_lies(test);
    let dialogs = driver::Dialogs::answering(None, Some(path.clone()));
    let app =
        driver::open_with_profiles_and_dialogs(test, &larissa_prefs::Profiles::default(), &dialogs);
    std::fs::create_dir_all(path.parent().expect("a folder holds the file"))
        .expect("the folder is made");
    std::fs::write(&path, text).expect("the STEP file is laid");
    app
}

/// The application for `test` on the part the bracket's STEP file opens as,
/// imported from the start screen.
fn the_bracket_imported(test: &str) -> driver::App {
    let mut app = ready_to_import(test, &the_bracket_s_step());
    driver::click(&mut app, IMPORT);
    assert!(
        a_part_is_open(&app),
        "the bracket's STEP file does not open, the bar saying {:?}",
        driver::said(&app)
    );
    app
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
fn the_import_asks_the_system_s_dialog_for_a_step_or_stp_file() {
    let test = "the_import_asks_the_system_s_dialog_for_a_step_or_stp_file";
    let dialogs = driver::Dialogs::answering(None, None);
    let mut app =
        driver::open_with_profiles_and_dialogs(test, &larissa_prefs::Profiles::default(), &dialogs);
    let before = driver::said(&app);

    driver::click(&mut app, IMPORT);

    let asked = dialogs.asked();
    assert!(
        matches!(
            asked.as_slice(),
            [driver::Asked::Open(extensions)]
                if ["step", "stp"].iter().all(|named| extensions.iter().any(|each| each == named))
        ),
        "the import does not ask the system's dialog for a .step or a .stp: {asked:?}"
    );
    assert!(!a_part_is_open(&app), "a cancelled import opens a part");
    assert_eq!(
        driver::said(&app),
        before,
        "a cancelled import leaves the start screen other than it was"
    );
}

#[test]
fn a_step_file_imported_from_the_start_screen_opens_on_the_part_screen_with_its_body() {
    let test = "a_step_file_imported_from_the_start_screen_opens_on_the_part_screen";
    let mut app = ready_to_import(test, &the_bracket_s_step());

    driver::click(&mut app, IMPORT);

    assert!(
        a_part_is_open(&app),
        "the bracket's STEP file does not open on the part screen, the bar saying {:?}",
        driver::said(&app)
    );
    assert!(
        driver::said(&app).iter().any(|said| said == "bracket"),
        "the part is not named after its file: {:?}",
        driver::said(&app)
    );
    assert!(
        holds_matter(&app),
        "the imported part holds no matter, « Vue en coupe » not offered"
    );
}

#[test]
fn a_step_file_with_a_b_spline_face_is_declined_with_a_message_naming_the_face() {
    let test = "a_step_file_with_a_b_spline_face_is_declined_with_a_message_naming_the_face";
    let (text, face) = the_bracket_s_step_with_a_b_spline_face();
    let mut app = ready_to_import(test, &text);

    driver::click(&mut app, IMPORT);

    assert!(
        !a_part_is_open(&app),
        "a STEP file with a face on a B-spline opens"
    );
    assert!(
        driver::says(&app, "Pièces récentes"),
        "the start screen is left for a STEP file that does not open"
    );
    let said = driver::said(&app);
    let message = (said.iter())
        .find(|said| said.contains(&format!("#{face}")))
        .unwrap_or_else(|| panic!("nothing on screen names the face #{face}: {said:?}"));
    assert!(
        message.contains("B_SPLINE_SURFACE_WITH_KNOTS"),
        "the sentence naming the face does not name the surface it stands on: {message}"
    );
}

#[test]
fn an_imported_part_s_bar_says_it_is_a_reference_body_that_cannot_be_modified() {
    let test = "an_imported_part_s_bar_says_it_is_a_reference_body_that_cannot_be_modified";
    let mut app = the_bracket_imported(test);

    assert!(
        driver::says(&app, NOTICE),
        "the bar of an imported part does not say « {NOTICE} »: {:?}",
        driver::said(&app)
    );
    app.run();
    app.run();
    app.run();
    driver::click_at_world_point(&mut app, ON_THE_TOP_FACE);
    assert!(
        driver::says(&app, NOTICE),
        "the notice is gone a few frames and a click later: {:?}",
        driver::said(&app)
    );
    driver::click(&mut app, "Accueil");
    driver::create_a_part(&mut app, "Support");
    assert!(a_part_is_open(&app), "the part of one's own does not open");
    assert!(
        !driver::says(&app, "Corps de référence"),
        "a part of one's own is said to be a reference: {:?}",
        driver::said(&app)
    );
}

#[test]
fn no_sketch_starts_on_an_imported_part_from_the_ribbon_or_on_a_face() {
    let test = "no_sketch_starts_on_an_imported_part_from_the_ribbon_or_on_a_face";
    let mut app = the_bracket_imported(test);

    assert!(
        !driver::is_enabled(&app, "Nouvelle esquisse"),
        "« Nouvelle esquisse » is offered on an imported part"
    );
    driver::click(&mut app, "Nouvelle esquisse");
    driver::click_at_world_point(&mut app, ON_THE_TOP_FACE);
    assert!(
        !driver::a_sketch_is_open(&app),
        "the ribbon's « Nouvelle esquisse » and a click on a face start a sketch on an imported part"
    );
    driver::press_with_command(&mut app, egui::Key::N);
    driver::click_at_world_point(&mut app, ON_THE_TOP_FACE);
    assert!(
        !driver::a_sketch_is_open(&app),
        "Cmd+N and a click on a face start a sketch on an imported part"
    );
    driver::press_with_command(&mut app, egui::Key::Z);

    assert!(
        a_part_is_open(&app) && holds_matter(&app) && !driver::a_sketch_is_open(&app),
        "undo gives something back on an imported part, the bar saying {:?}",
        driver::said(&app)
    );
}

#[test]
fn an_imported_part_is_never_written_nor_remembered_among_the_recent_parts() {
    let test = "an_imported_part_is_never_written_nor_remembered_among_the_recent_parts";
    let text = the_bracket_s_step();
    let mut app = ready_to_import(test, &text);
    let at = driver::locations_of(test);
    let documents = at
        .documents
        .clone()
        .expect("the driver gives every run a documents folder");
    let recents = at.config.join("recents.json");
    let laid = everything_under(&documents);
    let remembered = std::fs::read(&recents).ok();
    driver::click(&mut app, IMPORT);
    assert!(
        a_part_is_open(&app),
        "the bracket's STEP file does not open, the bar saying {:?}",
        driver::said(&app)
    );

    driver::click_at_world_point(&mut app, ON_THE_TOP_FACE);
    driver::click_in_the_bar(&mut app, "Vue en coupe");
    driver::click_in_the_bar(&mut app, "Vue en coupe");
    driver::press_with_command(&mut app, egui::Key::Z);
    driver::click(&mut app, "Accueil");

    assert!(
        std::fs::read(where_the_step_lies(test)).is_ok_and(|held| held == text.as_bytes()),
        "the STEP file the part came from is written over"
    );
    assert_eq!(
        everything_under(&documents),
        laid,
        "a file is written for the imported part"
    );
    assert_eq!(
        std::fs::read(&recents).ok(),
        remembered,
        "the recent parts are written for the imported part"
    );
    assert!(
        driver::among_the_recent_parts(&app, "bracket").is_none(),
        "the imported part is among the recent parts"
    );
}

/// Whether the Variables panel offers a field to name a new variable in.
fn offers_a_new_variable(app: &driver::App) -> bool {
    app.query_all_by_role(egui::accesskit::Role::TextInput)
        .any(|field| {
            field.accesskit_node().placeholder() == Some("nom")
                && !field.accesskit_node().is_disabled()
        })
}

/// The panel may offer nothing to type on an imported part; when it does,
/// what the user adds through it must leave the part as it was.
#[test]
fn the_variables_panel_cannot_empty_an_imported_part() {
    let mut app = the_bracket_imported("the_variables_panel_cannot_empty_an_imported_part");
    driver::click_the_button(&mut app, "Variables");

    if offers_a_new_variable(&app) {
        driver::type_into(&mut app, "nom", "width");
        driver::type_into(&mut app, "formule", "120");
        driver::click_exactly(&mut app, "Ajouter");
    }

    assert!(
        holds_matter(&app),
        "the Variables panel emptied the imported part, the bar saying {:?}",
        driver::said(&app)
    );
    driver::press_with_command(&mut app, egui::Key::Z);
    assert!(
        holds_matter(&app),
        "an undo after the Variables panel emptied the imported part, the bar saying {:?}",
        driver::said(&app)
    );
}

#[test]
fn the_native_dialog_lets_a_step_file_named_in_capitals_through() {
    let offered = larissa_app::adapters::file_dialogs::extensions_offered(&["step", "stp"]);

    for named in ["step", "stp", "STEP", "STP"] {
        assert!(
            offered.iter().any(|each| each == named),
            "the native dialog's filter hides a file named .{named}: {offered:?}"
        );
    }
}
