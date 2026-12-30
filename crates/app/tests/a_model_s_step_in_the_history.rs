//! The word « modèle » on the lines of the history a model made, read off the
//! Part panel of the whole application, the part opened from its file.
//!
//! Slice 1 of #1369; the whole transcription is in
//! `a_model_works_in_the_open_application.rs`. The part is signed there
//! by `History::sign_as_a_model(since)`; the panel shows the quiet word of a
//! line, `HistoryLine::mark`, said by `part_tree.history.by_a_model` in
//! `lang/fr.json`.
//!
//! The lines of a model stand in a block, which is unfolded to read them (#1436,
//! `a_model_s_block_in_the_history.rs`).
//!
//! - a line a model made reads « modèle », one made by hand does not —
//!   `a_line_a_model_made_reads_so_and_one_by_hand_does_not`
//! - a part made from an import keeps « expérimental » on each line that opens
//!   a step, whoever made it; a line of a model there reads « modèle » too, the
//!   two words in the one mark —
//!   `on_an_import_a_model_s_line_reads_both_words`
//!
//! #1436: an extrusion of the user's from a drawing the model took back keeps its
//! line and its alert —
//! `an_extrusion_of_what_is_gone_keeps_its_line_and_is_said_broken`.
//!
//! « Rétablir » is greyed when what it would bring back is a variable whose name
//! was taken since. Hovered, it reads why in place of what the button does, and
//! only then —
//! `redoing_says_which_name_was_taken`:
//! ```text
//! command.hint.redo_name_taken
//!     Impossible de rétablir : une autre variable s'appelle « {name} » maintenant
//! ```

mod driver;

use std::path::{Path, PathBuf};

use driver::step_files;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use glam::DVec2;
use larissa_part::history::{Operation, PointRef};
use larissa_part::{
    ExtrusionMode, Files as _, Holder, InMemoryFiles, PartDocument, VariableChange,
};
use larissa_sketch::WorkPlane;

const BY_A_MODEL: &str = "modèle";

const EXPERIMENTAL: &str = "expérimental";

fn at(text: &str) -> chrono::DateTime<chrono::Utc> {
    text.parse().expect("a date")
}

fn sketch(part: &mut PartDocument) {
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XZ,
        on: None,
    });
}

fn segment(part: &mut PartDocument, sketch: usize, height: f64) {
    part.apply(Operation::AddSegment {
        sketch,
        start: PointRef::New(DVec2::new(0.0, height)),
        end: PointRef::New(DVec2::new(30.0, height)),
        construction: false,
    });
}

fn by_a_model(part: &mut PartDocument, make: impl FnOnce(&mut PartDocument)) {
    let since = part.history.mark();
    make(part);
    part.history.sign_as_a_model(since);
}

/// The application with `part` open from its file, its history unfolded, and
/// the window tall enough for no line to be scrolled out.
fn opened(test: &str, part: PartDocument) -> driver::App {
    let name = part.name().to_string();
    let mut app = driver::open_remembering_parts(
        test,
        vec![driver::RecentPart {
            lies_at: PathBuf::from(format!("{name}.lpart")),
            part,
            opened_at: at("2026-12-29T10:00:00Z"),
        }],
    );
    driver::open_the_recent_part(&mut app, &name);
    driver::open_the_history(&mut app);
    app.set_size(egui::vec2(1280.0, 1600.0));
    app.run();
    driver::unfold_the_blocks(&mut app);
    app
}

/// Each line of the history, and whether « modèle » and « expérimental » are
/// read on it, beside its name or under it.
fn words_on_the_lines(app: &driver::App) -> Vec<(String, bool, bool)> {
    let texts: Vec<(egui::Rect, String)> = app
        .get_all_by(|_| true)
        .filter_map(|node| {
            let read = node.accesskit_node();
            let text = read.label().or_else(|| read.value())?;
            Some((node.rect(), text))
        })
        .collect();
    driver::steps(app)
        .into_iter()
        .map(|line| {
            let row = driver::the_row(app, &line)
                .expect("a line of the history")
                .rect();
            let reads = |word: &str| {
                texts.iter().any(|(at, text)| {
                    *text != line && row.contains(at.center()) && text.contains(word)
                })
            };
            let words = (reads(BY_A_MODEL), reads(EXPERIMENTAL));
            (line, words.0, words.1)
        })
        .collect()
}

fn expected(lines: &[(&str, bool, bool)]) -> Vec<(String, bool, bool)> {
    lines
        .iter()
        .map(|(line, model, experimental)| (line.to_string(), *model, *experimental))
        .collect()
}

#[test]
fn a_line_a_model_made_reads_so_and_one_by_hand_does_not() {
    let mut part = step_files::a_block_from(DVec2::ZERO, DVec2::new(30.0, 20.0), 10.0);
    by_a_model(&mut part, sketch);
    segment(&mut part, 1, 0.0);
    by_a_model(&mut part, |part| segment(part, 1, 10.0));

    let app = opened("a_line_a_model_made_reads_so", part);

    assert_eq!(
        words_on_the_lines(&app),
        expected(&[
            ("1. Esquisse 1", false, false),
            ("2. Rectangle", false, false),
            ("3. Extrusion 1", false, false),
            ("4. Esquisse 2", true, false),
            ("5. Trait", false, false),
            ("6. Trait", true, false),
        ]),
        "as (the line, whether it reads « {BY_A_MODEL} », whether « {EXPERIMENTAL} »)",
    );
}

/// The part a block's STEP file becomes once made editable by hand.
fn an_import_made_editable() -> PartDocument {
    let files = InMemoryFiles::default();
    let path = Path::new("/imports/bracket.step");
    let text = step_files::a_block_s_step(DVec2::ZERO, DVec2::new(30.0, 20.0), 10.0);
    files
        .write(path, text.as_bytes())
        .expect("the file is laid");
    PartDocument::imported(&files, path, at("2026-12-29T09:00:00Z"))
        .expect("the STEP file opens")
        .made_editable(at("2026-12-29T09:00:00Z"))
        .expect("the import is made editable")
}

#[test]
fn on_an_import_a_model_s_line_reads_both_words() {
    let mut part = an_import_made_editable();
    sketch(&mut part);
    by_a_model(&mut part, |part| segment(part, 0, 0.0));
    by_a_model(&mut part, sketch);
    segment(&mut part, 1, 10.0);

    let app = opened("on_an_import_a_model_s_line_reads_both", part);

    assert_eq!(
        words_on_the_lines(&app),
        expected(&[
            ("1. Import — bracket.step", false, true),
            ("2. Esquisse 1", false, true),
            ("3. Trait", true, false),
            ("4. Esquisse 2", true, true),
            ("5. Trait", false, false),
        ]),
        "as (the line, whether it reads « {BY_A_MODEL} », whether « {EXPERIMENTAL} »)",
    );
}

fn hover(app: &mut driver::App, what: egui::Rect) {
    app.hover_at(what.center());
    for _ in 0..8 {
        app.step();
    }
}

/// The part as the model leaves it once it undid that many of its own.
fn the_model_undid(part: &PartDocument, times: usize) -> PartDocument {
    let mut copy = part.copy_to_work_on_as(Holder(1));
    for _ in 0..times {
        assert!(copy.undo(), "the model undoes its own");
    }
    copy.take_holds_of(part);
    copy
}

#[test]
fn an_extrusion_of_what_is_gone_keeps_its_line_and_is_said_broken() {
    let test = "an_extrusion_of_what_is_gone";
    let mut part = step_files::a_block_from(DVec2::ZERO, DVec2::new(30.0, 20.0), 10.0);
    by_a_model(&mut part, sketch);
    by_a_model(&mut part, |part| {
        part.apply(Operation::AddRectangle {
            sketch: 1,
            corner: PointRef::New(DVec2::new(50.0, 0.0)),
            opposite: PointRef::New(DVec2::new(70.0, 10.0)),
            construction: false,
        });
    });
    let areas = part.areas_at(1, &[DVec2::new(60.0, 5.0)]);
    part.apply(Operation::Extrude {
        sketch: 1,
        areas,
        distance: 10.0.into(),
        mode: ExtrusionMode::Add,
    });
    let part = the_model_undid(&part, 2);
    assert_eq!(part.broken_steps().len(), 1, "the fixture");
    let name = part.name().to_string();
    let mut app = opened(test, part);

    let shown = driver::steps(&app);
    let last = shown.last().expect("a line");
    assert!(last.ends_with("Extrusion 2"), "{shown:?}");
    let kept = driver::the_part_put_away(&mut app, test, &name);
    assert_eq!(
        kept.broken_steps().len(),
        1,
        "it is no longer said broken once put away"
    );
}

const REDO: &str = "Rétablir";

const WHAT_REDO_DOES: &str = "Avancer d'une étape dans l'historique";

const NAME_TAKEN: &str =
    "Impossible de rétablir : une autre variable s'appelle « largeur » maintenant";

fn add_a_width(part: &mut PartDocument) {
    part.apply(Operation::Variable(VariableChange::Added {
        name: "largeur".to_string(),
        formula: 40.0.into(),
    }));
}

#[test]
fn redoing_says_which_name_was_taken() {
    let nothing_undone = step_files::a_block_from(DVec2::ZERO, DVec2::new(30.0, 20.0), 10.0);
    let mut undone = nothing_undone.clone();
    add_a_width(&mut undone);
    assert!(undone.undo(), "the user undoes their variable");
    let mut taken = undone.copy_to_work_on_as(Holder(1));
    by_a_model(&mut taken, add_a_width);
    taken.take_holds_of(&undone);
    assert!(!taken.history.can_redo(), "the name is the model's now");

    for (test, part, offered, reason) in [
        ("redoing_nothing", nothing_undone, false, false),
        ("redoing_a_variable", undone, true, false),
        ("redoing_a_name_taken", taken, false, true),
    ] {
        let mut app = opened(test, part);
        let button = app.get_by_label_contains(REDO).rect();
        assert_eq!(driver::is_enabled(&app, REDO), offered, "{test}: offered");

        hover(&mut app, button);

        assert_eq!(driver::reads(&app, NAME_TAKEN), reason, "{test}: why");
        assert_eq!(
            driver::reads(&app, WHAT_REDO_DOES),
            offered,
            "{test}: what it does",
        );
    }
}
