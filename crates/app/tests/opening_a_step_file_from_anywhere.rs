//! A STEP file opened from anywhere but the start screen's import — from the
//! recent parts, from the library, from the command line — opens as that
//! import opens it: a reference body, read-only and saying so.
//!
//! The command line is played by `driver::open_given`, which hands
//! `CaoApp::new` the path `main` hands it, and by
//! `driver::open_given_by_a_relative_path`.
//!
//! Closes #1214.
//! - An imported STEP appears among the recent parts and reopens from there —
//!   `an_imported_step_is_among_the_recent_parts_and_reopens_from_there_as_an_import`
//! - a `.step` double-clicked in the library opens as an import, is remembered
//!   as one, and nothing is written for it —
//!   `a_step_double_clicked_in_the_library_opens_as_an_import`
//! - decided here, as the issue asks: the library lists the `.step` and the
//!   `.stp` files, whatever the case of their extension, because the parts
//!   folder is where a user puts the file they were sent, and a double click
//!   there must do what it does on a part of one's own; it does not list a
//!   `.stl`, whose unit has to be asked first. Listed under its file's name
//!   with its extension, in the order of the parts, counted and filtered as
//!   they are — no test: in this file; held in
//!   `crates/part/src/library/tests.rs`, and the row that reads no file to
//!   show no picture in `crates/app/src/screens/explorer/state/tests.rs`
//! - what the column does to a part it does to a STEP file: renamed, the field
//!   starts from its name without its extension, which the file keeps as it is
//!   written, its bytes with it, no part file being made, and it opens under
//!   its new name —
//!   `a_step_renamed_in_the_library_keeps_its_extension_and_opens_under_its_new_name`;
//!   the names refused, the name cleaned, the one confirmed as it was and the
//!   extension typed with it are held in
//!   `crates/part/src/library/tidying/tests.rs`; its recent line does not
//!   follow it to its new name, as a renamed part's does not: older than this
//!   issue, and left to #1308; dragged onto a folder, it moves there
//!   and its recent line opens it from there —
//!   `a_step_dragged_onto_a_folder_moves_there_and_its_recent_line_opens_it`;
//!   about to be thrown away, it is named with its extension, a part of the
//!   same name perhaps standing beside it —
//!   `a_step_about_to_be_thrown_away_is_named_with_its_extension`
//! - the column stands on the home screen alone, where no part is open: that an
//!   import open in the window follows what the column does to its file — no
//!   test: no gesture reaches it, for a part of one's own no more than for an
//!   import
//! - decided on the way, how it is remembered: under its file's name with its
//!   extension, which tells `bracket.step` from a part of one's own called
//!   bracket, and at the head of the list each time it is opened —
//!   `the_step_opened_last_heads_the_recent_parts_told_from_a_part_of_one_s_own_by_its_extension`;
//!   from the command line as from the import —
//!   `a_step_given_on_the_command_line_is_among_the_recent_parts`; its line
//!   reading its folder and « Fichier STEP » where a part of one's own reads
//!   what it holds, with its date and its chevron, and no picture —
//!   `a_step_s_recent_line_reads_where_it_lies_and_that_it_is_a_step_file`,
//!   the folder said as for any part being held in
//!   `crates/app/src/screens/start_menu/state/tests.rs`
//! - found in review: a file the command line names by a relative path is
//!   remembered by an absolute one that leads to it, since the next start may
//!   be from another folder —
//!   `a_step_given_by_a_relative_path_is_remembered_by_an_absolute_one`, and a
//!   part of one's own too —
//!   `a_part_of_one_s_own_given_by_a_relative_path_is_remembered_by_an_absolute_one`
//! - decided on the way: a remembered STEP moved or deleted outside the
//!   application behaves as a part of one's own does, still listed until the
//!   next start and saying its file is gone when clicked —
//!   `a_remembered_step_moved_or_deleted_outside_the_app_still_shows_and_says_its_file_is_gone`;
//!   and one the reader declines is not remembered, as a part that does not
//!   open is not — `a_step_the_reader_declines_is_not_remembered`
//! - decided on the way: an STL is still not remembered, which is #1309 —
//!   no test: here; `importing_an_stl_file.rs` is the net
//! - A `.step` given on the command line opens as an import — on the part
//!   screen, named after its file, its body the one the file holds, no sketch
//!   offered on it and the bar saying it is a reference —
//!   `a_step_given_on_the_command_line_opens_as_an_import`; one named in
//!   capitals too, as `BRACKET.STP` —
//!   `a_step_named_in_capitals_given_on_the_command_line_opens_as_an_import`;
//!   one of several bodies framed on all of them, as the start screen's import
//!   frames it —
//!   `a_step_of_several_bodies_given_on_the_command_line_is_framed_as_the_import_frames_it`;
//!   and one the reader declines told by the import's own sentence, not that it
//!   is no Larissa 3D part —
//!   `a_step_the_reader_declines_given_on_the_command_line_says_the_import_s_own_sentence`
//! - from the issue's "What it does", its unit kept: an imported part reads at
//!   1 mm per unit — the top of the bracket given on the command line measures
//!   600 mm², 30 by 20, as the file writes it in millimetres —
//!   `a_step_given_on_the_command_line_opens_as_an_import`
//! - from the issue's "What must not break", a part of one's own is remembered,
//!   listed and reopened as before: a `.lpart` given on the command line opens
//!   to be modified, and is among the recent parts —
//!   `a_part_of_one_s_own_given_on_the_command_line_opens_as_before`; the rest
//!   is held in `the_recent_parts.rs` and `the_library_column.rs`
//! - from the issue's "What must not break", #1185, an imported part is never
//!   written and no change reaches its body: reopened from the recent parts,
//!   nothing is written over its file or beside it, on a gesture or on leaving
//!   it — `a_step_reopened_from_the_recent_parts_is_never_written`; the rest is
//!   held in `importing_a_step_file.rs`
//! - from the issue's "What must not break", STEP export and its round trip —
//!   no test: here; `crates/solid/tests/a_part_read_from_step.rs` and
//!   `a_part_written_to_step.rs` are the net

mod driver;

use std::path::PathBuf;

use driver::step_files;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use glam::{DVec2, DVec3};

/// The start screen's one import, as the user reads it.
const IMPORT: &str = "Importer un STEP ou un STL…";

/// The bracket every test but the framing opens: 30 by 20 on the ground, raised
/// 10.
const BRACKET: DVec3 = DVec3::new(30.0, 20.0, 10.0);

/// The middle of the bracket's top face, and that face as « Mesurer » writes
/// it.
const ON_THE_TOP_FACE: DVec3 = DVec3::new(15.0, 10.0, 10.0);
const THE_TOP_S_READING: &str = "Aire 600 mm²\nPérimètre 100 mm";

fn the_bracket_s_step() -> String {
    step_files::a_block_s_step(DVec2::ZERO, BRACKET.truncate(), BRACKET.z)
}

/// The application started with the path of a STEP file on its command line,
/// `text` laid in it.
fn given_a_step(test: &str, named: &str, text: &str) -> driver::App {
    driver::open_given(test, named, |path| {
        std::fs::write(path, text).expect("the STEP file is laid")
    })
}

/// The same file imported from the start screen, what the command line is
/// compared with.
fn imported_from_the_start_screen(test: &str, named: &str, text: &str) -> driver::App {
    let mut app = driver::open_to_import(&format!("{test}_imported"), named, text);
    driver::click(&mut app, IMPORT);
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

/// Holds the application to the bracket opened as an import, `from` where: the
/// part named `part` after the file `file`, its body measured, nothing offered
/// to modify it.
fn assert_the_bracket_is_open_as_an_import(
    app: &mut driver::App,
    from: &str,
    file: &str,
    part: &str,
) {
    let notice = format!("Corps de référence importé de {file} : il ne peut pas être modifié.");
    assert!(
        a_part_is_open(app),
        "{file}, opened from {from}, does not open on the part screen, which says {:?}",
        driver::said(app)
    );
    assert!(
        driver::reads(app, part) && driver::says(app, &notice),
        "{file}, opened from {from}, opens without its name « {part} » or without \
         « {notice} »: {:?}",
        driver::said(app)
    );
    assert!(
        !driver::is_enabled(app, "Nouvelle esquisse"),
        "« Nouvelle esquisse » is offered on {file}, opened from {from}"
    );
    driver::click_in_the_ribbon(app, "Mesurer");
    driver::click_at_world_point(app, ON_THE_TOP_FACE);
    let written: Vec<String> = (app.state().what_the_measure_writes().into_iter())
        .map(|written| written.text)
        .collect();
    assert!(
        written.iter().any(|text| text == THE_TOP_S_READING),
        "the top of the bracket measures {written:?}, not {THE_TOP_S_READING:?}"
    );
}

#[test]
fn a_step_given_on_the_command_line_opens_as_an_import() {
    let test = "a_step_given_on_the_command_line_opens_as_an_import";

    let mut app = given_a_step(test, "bracket.step", &the_bracket_s_step());

    assert_the_bracket_is_open_as_an_import(
        &mut app,
        "the command line",
        "bracket.step",
        "bracket",
    );
}

#[test]
fn a_step_named_in_capitals_given_on_the_command_line_opens_as_an_import() {
    let test = "a_step_named_in_capitals_given_on_the_command_line_opens_as_an_import";

    let mut app = given_a_step(test, "BRACKET.STP", &the_bracket_s_step());

    assert_the_bracket_is_open_as_an_import(&mut app, "the command line", "BRACKET.STP", "BRACKET");
}

#[test]
fn a_step_of_several_bodies_given_on_the_command_line_is_framed_as_the_import_frames_it() {
    let test = "a_step_of_several_bodies_given_on_the_command_line_is_framed";
    let blocks = [
        (DVec3::ZERO, DVec3::new(40.0, 30.0, 20.0)),
        (DVec3::new(300.0, 0.0, 0.0), DVec3::new(320.0, 20.0, 10.0)),
    ];
    let [first, second] = blocks
        .map(|(low, high)| step_files::a_block_s_step(low.truncate(), high.truncate(), high.z));
    let text = step_files::in_one_file(&first, &second);
    let corners: Vec<DVec3> = blocks
        .iter()
        .flat_map(|&(low, high)| driver::corners_of(low, high))
        .collect();
    let shown = |app: &driver::App| -> Vec<Option<egui::Pos2>> {
        (corners.iter())
            .map(|&corner| app.state().where_the_view_shows(corner))
            .collect()
    };

    let mut app = given_a_step(test, "apart.step", &text);
    let imported = imported_from_the_start_screen(test, "apart.step", &text);

    assert!(
        a_part_is_open(&app) && a_part_is_open(&imported),
        "the STEP file of two blocks does not open: given on the command line, the screen says \
         {:?}, and imported from the start screen, {:?}",
        driver::said(&app),
        driver::said(&imported)
    );
    let out = driver::out_of_the_view(&mut app, &corners);
    assert!(
        out.is_empty(),
        "given on the command line, these corners of the two blocks are out of the view: {out:?}"
    );
    assert_eq!(
        shown(&app),
        shown(&imported),
        "given on the command line, the two blocks are not framed as the import frames them"
    );
}

#[test]
fn a_step_the_reader_declines_given_on_the_command_line_says_the_import_s_own_sentence() {
    let test = "a_step_the_reader_declines_given_on_the_command_line";
    let (text, face) = step_files::with_a_b_spline_face(&the_bracket_s_step());
    let imported = imported_from_the_start_screen(test, "bracket.step", &text);
    let sentence = driver::said(&imported)
        .into_iter()
        .find(|said| said.contains(&format!("#{face}")))
        .expect("the import names the face it stops at");

    let app = given_a_step(test, "bracket.step", &text);

    let said = driver::said(&app);
    assert!(
        said.contains(&sentence) && !driver::says(&app, "n'est pas une pièce Larissa 3D"),
        "given on the command line, a STEP the reader declines does not say « {sentence} »: \
         {said:?}"
    );
    assert!(
        !a_part_is_open(&app) && driver::says(&app, "Pièces récentes"),
        "the start screen is left for a STEP file that does not open"
    );
}

/// Lays a part of one's own, the bracket's block, at `path`.
fn lay_the_block_as_a_part(path: &std::path::Path) {
    let put_away_at = "2026-12-22T09:00:00Z".parse().expect("a date");
    step_files::a_block_from(DVec2::ZERO, BRACKET.truncate(), BRACKET.z)
        .put_away(&larissa_app::adapters::files::DiskFiles, path, put_away_at)
        .expect("the part is laid");
}

#[test]
fn a_part_of_one_s_own_given_on_the_command_line_opens_as_before() {
    let test = "a_part_of_one_s_own_given_on_the_command_line_opens_as_before";

    let mut app = driver::open_given(test, "Bloc.lpart", lay_the_block_as_a_part);

    assert!(
        a_part_is_open(&app) && holds_matter(&app),
        "a part of one's own given on the command line does not open with its body, the screen \
         saying {:?}",
        driver::said(&app)
    );
    assert!(
        driver::is_enabled(&app, "Nouvelle esquisse") && !driver::says(&app, "Corps de référence"),
        "a part of one's own given on the command line opens as a reference: {:?}",
        driver::said(&app)
    );
    driver::click(&mut app, "Accueil");
    assert!(
        driver::among_the_recent_parts(&app, "Bloc").is_some(),
        "a part of one's own given on the command line is not among the recent parts: {:?}",
        driver::said(&app)
    );
}

/// The lines of the recent parts, the top one first: the name each is called
/// by, and where it stands.
fn the_recent_lines(app: &driver::App) -> Vec<(String, egui::Rect)> {
    let title = driver::where_it_reads(app, "Pièces récentes")
        .unwrap_or_else(|| panic!("no « Pièces récentes » on screen: {:?}", driver::said(app)));
    let mut lines: Vec<(String, egui::Rect)> = app
        .query_all_by_role(egui::accesskit::Role::Button)
        .map(|button| (button.accesskit_node().label(), button.rect()))
        .filter(|(_, at)| at.left() >= title.left() - 24.0 && at.top() >= title.bottom())
        .map(|(name, at)| (name.unwrap_or_default(), at))
        .collect();
    lines.sort_by(|(_, one), (_, other)| one.top().total_cmp(&other.top()));
    lines
}

fn the_names_remembered(app: &driver::App) -> Vec<String> {
    (the_recent_lines(app).into_iter())
        .map(|(name, _)| name)
        .collect()
}

/// Where the recent line called exactly `name` stands.
fn the_recent_line(app: &driver::App, name: &str) -> egui::Rect {
    let lines = the_recent_lines(app);
    (lines.iter())
        .find_map(|(called, at)| (called == name).then_some(*at))
        .unwrap_or_else(|| {
            panic!(
                "no line of the recent parts is called « {name} »: {lines:?}, the screen saying \
                 {:?}",
                driver::said(app)
            )
        })
}

fn click_the_recent_line(app: &mut driver::App, name: &str) {
    let at = the_recent_line(app, name).center();
    driver::click_at(app, at);
}

/// The application back on its start screen, the bracket's STEP file imported
/// from there and closed.
fn the_bracket_imported_and_closed(test: &str) -> driver::App {
    let mut app = driver::open_to_import(test, "bracket.step", &the_bracket_s_step());
    driver::click(&mut app, IMPORT);
    assert!(
        a_part_is_open(&app),
        "the bracket's STEP file does not open, the screen saying {:?}",
        driver::said(&app)
    );
    driver::click(&mut app, "Accueil");
    app
}

#[test]
fn an_imported_step_is_among_the_recent_parts_and_reopens_from_there_as_an_import() {
    let test = "an_imported_step_is_among_the_recent_parts_and_reopens";
    let mut app = the_bracket_imported_and_closed(test);

    click_the_recent_line(&mut app, "bracket.step");

    assert_the_bracket_is_open_as_an_import(
        &mut app,
        "the recent parts",
        "bracket.step",
        "bracket",
    );
    drop(app);
    let mut again = driver::open_again(test);
    click_the_recent_line(&mut again, "bracket.step");
    assert_the_bracket_is_open_as_an_import(
        &mut again,
        "the recent parts of the application started again",
        "bracket.step",
        "bracket",
    );
}

#[test]
fn a_step_given_on_the_command_line_is_among_the_recent_parts() {
    let test = "a_step_given_on_the_command_line_is_among_the_recent_parts";
    let mut app = given_a_step(test, "BRACKET.STP", &the_bracket_s_step());
    driver::click(&mut app, "Accueil");

    click_the_recent_line(&mut app, "BRACKET.STP");

    assert_the_bracket_is_open_as_an_import(&mut app, "the recent parts", "BRACKET.STP", "BRACKET");
}

/// Holds the recent parts the application given `named` wrote down to that one
/// file, by an absolute path that leads to it.
fn assert_remembered_by_an_absolute_path(app: &driver::App, test: &str, named: &str) {
    assert!(
        a_part_is_open(app),
        "{named}, given by a relative path, does not open: {:?}",
        driver::said(app)
    );
    let remembered: Vec<PathBuf> = larissa_prefs::RecentList::load(
        &larissa_app::adapters::files::DiskFiles,
        &driver::locations_of(test),
    )
    .expect("the recent list reads")
    .entries()
    .iter()
    .map(|entry| entry.path.clone())
    .collect();
    let laid = driver::where_it_is_laid(test, named);
    let real = |path: &std::path::Path| std::fs::canonicalize(path).ok();
    assert!(
        matches!(&remembered[..], [path] if path.is_absolute() && real(path) == real(&laid)),
        "{named}, given by a relative path, is remembered by {remembered:?}, not by the one \
         absolute path that leads to {}",
        laid.display()
    );
}

#[test]
fn a_step_given_by_a_relative_path_is_remembered_by_an_absolute_one() {
    let test = "a_step_given_by_a_relative_path_is_remembered";

    let app = driver::open_given_by_a_relative_path(test, "bracket.step", |path| {
        std::fs::write(path, the_bracket_s_step()).expect("the STEP file is laid")
    });

    assert_remembered_by_an_absolute_path(&app, test, "bracket.step");
}

#[test]
fn a_part_of_one_s_own_given_by_a_relative_path_is_remembered_by_an_absolute_one() {
    let test = "a_part_given_by_a_relative_path_is_remembered";

    let app = driver::open_given_by_a_relative_path(test, "Bloc.lpart", lay_the_block_as_a_part);

    assert_remembered_by_an_absolute_path(&app, test, "Bloc.lpart");
}

#[test]
fn the_step_opened_last_heads_the_recent_parts_told_from_a_part_of_one_s_own_by_its_extension() {
    let test = "the_step_opened_last_heads_the_recent_parts";
    let mut app = driver::open_to_import(test, "bracket.step", &the_bracket_s_step());
    driver::create_a_part(&mut app, "bracket");
    driver::click(&mut app, "Accueil");

    driver::click(&mut app, IMPORT);
    driver::click(&mut app, "Accueil");
    let once_imported = the_names_remembered(&app);
    assert_eq!(
        once_imported,
        ["bracket.step", "bracket"],
        "the recent parts, once a part of one's own then the STEP were opened"
    );
    click_the_recent_line(&mut app, "bracket");
    assert!(
        driver::is_enabled(&app, "Nouvelle esquisse") && !driver::says(&app, "Corps de référence"),
        "the line « bracket » does not open the part of one's own: {:?}",
        driver::said(&app)
    );
    driver::click(&mut app, "Accueil");
    let once_the_part_reopened = the_names_remembered(&app);
    click_the_recent_line(&mut app, "bracket.step");
    driver::click(&mut app, "Accueil");

    assert_eq!(
        (once_the_part_reopened, the_names_remembered(&app)),
        (
            vec!["bracket".to_owned(), "bracket.step".to_owned()],
            vec!["bracket.step".to_owned(), "bracket".to_owned()],
        ),
        "(the recent parts once the part of one's own was reopened from there, then once the \
         STEP was)"
    );
}

#[test]
fn a_step_s_recent_line_reads_where_it_lies_and_that_it_is_a_step_file() {
    let test = "a_step_s_recent_line_reads_where_it_lies";
    let now = || {
        chrono::Utc::now()
            .with_timezone(&larissa_app::adapters::clock::reader_zone())
            .format("%d/%m/%Y %H:%M")
            .to_string()
    };
    let before = now();
    let app = the_bracket_imported_and_closed(test);
    let after = now();
    let laid = driver::where_it_is_laid(test, "bracket.step");
    let folder = laid.parent().expect("a folder holds the file").display();

    let line = the_recent_line(&app, "bracket.step");

    let read: Vec<String> = app
        .query_all_by_role(egui::accesskit::Role::Label)
        .filter(|label| line.contains(label.rect().center()))
        .filter_map(|label| label.accesskit_node().value())
        .collect();
    let detail = format!("{folder} · Fichier STEP");
    let reads = |wanted: &str| read.iter().any(|text| text == wanted);
    assert!(
        reads("bracket.step") && reads(&detail) && reads("›"),
        "the recent line of bracket.step does not read its name, « {detail} » and « › »: \
         {read:?}"
    );
    assert!(
        reads(&before) || reads(&after),
        "the recent line of bracket.step does not read when it was opened, {before} or {after}: \
         {read:?}"
    );
    assert_eq!(
        read.len(),
        4,
        "the recent line of bracket.step reads more than its name, its detail, its date and \
         its chevron: {read:?}"
    );
    assert!(
        !app.query_all_by_role(egui::accesskit::Role::Image)
            .any(|image| line.contains(image.rect().center())),
        "the recent line of bracket.step shows a picture"
    );
}

#[test]
fn a_remembered_step_moved_or_deleted_outside_the_app_still_shows_and_says_its_file_is_gone() {
    type Gesture = fn(&std::path::Path) -> std::io::Result<()>;
    let gestures: [(&str, Gesture); 2] = [
        ("a_remembered_step_deleted_outside_the_app", |laid| {
            std::fs::remove_file(laid)
        }),
        ("a_remembered_step_moved_outside_the_app", |laid| {
            std::fs::rename(laid, laid.with_file_name("elsewhere.step"))
        }),
    ];
    for (test, gesture) in gestures {
        let mut app = the_bracket_imported_and_closed(test);
        let laid = driver::where_it_is_laid(test, "bracket.step");
        gesture(&laid).expect("the file goes outside the application");
        app.run();

        click_the_recent_line(&mut app, "bracket.step");

        let gone = format!("Aucun fichier à {}.", laid.display());
        assert!(
            driver::reads(&app, &gone) && !a_part_is_open(&app),
            "{test}: a click on its line does not say « {gone} »: {:?}",
            driver::said(&app)
        );
        assert_eq!(
            the_names_remembered(&app),
            ["bracket.step"],
            "{test}: the recent parts until the next start"
        );
        drop(app);
        assert_eq!(
            the_names_remembered(&driver::open_again(test)),
            Vec::<String>::new(),
            "{test}: the recent parts of the application started again"
        );
    }
}

#[test]
fn a_step_the_reader_declines_is_not_remembered() {
    let (text, face) = step_files::with_a_b_spline_face(&the_bracket_s_step());
    let imported =
        imported_from_the_start_screen("a_step_declined_is_not_remembered", "bracket.step", &text);
    let given = given_a_step(
        "a_step_declined_on_the_command_line_is_not_remembered",
        "bracket.step",
        &text,
    );

    for (app, from) in [(&imported, "the import"), (&given, "the command line")] {
        assert!(
            driver::says(app, &format!("#{face}")),
            "opened from {from}, the STEP file is not declined for its face #{face}: {:?}",
            driver::said(app)
        );
        assert_eq!(
            the_names_remembered(app),
            Vec::<String>::new(),
            "the recent parts, once a STEP file opened from {from} was declined"
        );
    }
}

#[test]
fn a_step_reopened_from_the_recent_parts_is_never_written() {
    let test = "a_step_reopened_from_the_recent_parts_is_never_written";
    let documents = driver::locations_of(test)
        .documents
        .expect("the driver gives every run a documents folder");
    let mut app = the_bracket_imported_and_closed(test);
    let laid = driver::everything_under(&documents);

    click_the_recent_line(&mut app, "bracket.step");
    driver::click_at_world_point(&mut app, ON_THE_TOP_FACE);
    driver::click_in_the_bar(&mut app, "Vue en coupe");
    driver::click_in_the_bar(&mut app, "Vue en coupe");
    driver::press_with_command(&mut app, egui::Key::Z);
    driver::click(&mut app, "Accueil");

    assert!(
        std::fs::read_to_string(driver::where_it_is_laid(test, "bracket.step"))
            .is_ok_and(|held| held == the_bracket_s_step()),
        "the STEP file reopened from the recent parts is written over"
    );
    assert_eq!(
        driver::everything_under(&documents),
        laid,
        "a file is written for the STEP reopened from the recent parts"
    );
}

fn the_parts_folder(test: &str) -> PathBuf {
    larissa_prefs::default_projects_dir(&driver::locations_of(test))
}

/// The application on its home screen, the bracket's STEP file put in its
/// parts folder as `named` before it started, beside an empty folder « Brides ».
fn the_bracket_in_the_library(test: &str, named: &str) -> driver::App {
    driver::open_over_documents(test, |_| {
        let parts = the_parts_folder(test);
        std::fs::create_dir_all(parts.join("Brides")).expect("the folders are made");
        std::fs::write(parts.join(named), the_bracket_s_step()).expect("the STEP file is laid");
    })
}

/// The middle of the row of the library's column called exactly `name`.
fn the_library_s_row(app: &driver::App, name: &str) -> egui::Pos2 {
    driver::rows_of_the_file_list_reading(app, name)
        .first()
        .unwrap_or_else(|| {
            panic!(
                "no row of the library's column is called « {name} »: {:?}",
                driver::on_screen(app)
            )
        })
        .center()
}

fn double_click_in_the_library(app: &mut driver::App, name: &str) {
    let at = the_library_s_row(app, name);
    driver::double_click_at(app, at);
}

/// Renames the row called `row` from the column, the field starting from
/// `held`, `typed` typed over it.
fn rename_in_the_library(app: &mut driver::App, row: &str, held: &str, typed: &str) {
    let at = the_library_s_row(app, row);
    driver::click_at(app, at);
    driver::click(app, "Renommer");
    let fields = driver::fields(app);
    assert!(
        fields.iter().any(|field| field == held),
        "the field « {row} » is renamed in does not start from « {held} »: {fields:?}"
    );
    driver::type_over(app, held, typed);
    driver::press(app, egui::Key::Enter);
}

fn holds_the_bracket_s_step(path: &std::path::Path) -> bool {
    std::fs::read_to_string(path).is_ok_and(|held| held == the_bracket_s_step())
}

#[test]
fn a_step_double_clicked_in_the_library_opens_as_an_import() {
    let test = "a_step_double_clicked_in_the_library_opens_as_an_import";
    let mut app = the_bracket_in_the_library(test, "bracket.step");
    let parts = the_parts_folder(test);
    let laid = driver::everything_under(&parts);

    double_click_in_the_library(&mut app, "bracket.step");

    assert_the_bracket_is_open_as_an_import(&mut app, "the library", "bracket.step", "bracket");
    driver::click(&mut app, "Accueil");
    assert_eq!(
        the_names_remembered(&app),
        ["bracket.step"],
        "the recent parts, once the STEP was opened from the library"
    );
    assert!(
        holds_the_bracket_s_step(&parts.join("bracket.step")),
        "the STEP file opened from the library is written over"
    );
    assert_eq!(
        driver::everything_under(&parts),
        laid,
        "a file is written for the STEP opened from the library"
    );
}

#[test]
fn a_step_renamed_in_the_library_keeps_its_extension_and_opens_under_its_new_name() {
    let test = "a_step_renamed_in_the_library_keeps_its_extension";
    let mut app = the_bracket_in_the_library(test, "BRACKET.STP");
    let parts = the_parts_folder(test);

    rename_in_the_library(&mut app, "BRACKET.STP", "BRACKET", "Platine");

    assert_eq!(
        driver::everything_under(&parts),
        ["Brides", "Platine.STP"],
        "the parts folder, once BRACKET.STP was renamed « Platine », the screen saying {:?}",
        driver::said(&app)
    );
    assert!(
        holds_the_bracket_s_step(&parts.join("Platine.STP")),
        "the renamed STEP file does not hold what it held"
    );
    double_click_in_the_library(&mut app, "Platine.STP");
    assert_the_bracket_is_open_as_an_import(&mut app, "the library", "Platine.STP", "Platine");
}

#[test]
fn a_step_dragged_onto_a_folder_moves_there_and_its_recent_line_opens_it() {
    let test = "a_step_dragged_onto_a_folder_moves_there";
    let mut app = the_bracket_in_the_library(test, "bracket.step");
    let parts = the_parts_folder(test);
    double_click_in_the_library(&mut app, "bracket.step");
    driver::click(&mut app, "Accueil");
    let (step, folder) = (
        the_library_s_row(&app, "bracket.step"),
        the_library_s_row(&app, "Brides"),
    );

    driver::drag_and_drop(&mut app, step, folder);

    assert!(
        holds_the_bracket_s_step(&parts.join("Brides").join("bracket.step"))
            && !parts.join("bracket.step").exists(),
        "the STEP dragged onto « Brides » is not there alone, as it was: {:?}",
        driver::everything_under(&parts)
    );
    click_the_recent_line(&mut app, "bracket.step");
    assert_the_bracket_is_open_as_an_import(
        &mut app,
        "the recent parts once it was moved",
        "bracket.step",
        "bracket",
    );
}

#[test]
fn a_step_about_to_be_thrown_away_is_named_with_its_extension() {
    let test = "a_step_about_to_be_thrown_away_is_named_with_its_extension";
    let mut app = the_bracket_in_the_library(test, "bracket.step");
    let at = the_library_s_row(&app, "bracket.step");
    driver::click_at(&mut app, at);

    driver::click(&mut app, "Supprimer");

    let asked = "« bracket.step » sera mis à la corbeille";
    assert!(
        driver::says(&app, asked),
        "the question does not say « {asked} »: {:?}",
        driver::said(&app)
    );
    driver::click_exactly(&mut app, "Annuler");
    the_library_s_row(&app, "bracket.step");
    assert!(
        holds_the_bracket_s_step(&the_parts_folder(test).join("bracket.step")),
        "the STEP file is gone though the question was answered no"
    );
}
