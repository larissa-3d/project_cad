//! The recent parts on the home screen, driven whole: what each line shows,
//! what the card says when there is none, and the header above them
//! (`docs/redesign/home-screen.md` A3, A4).
//!
//! Closes #745.
//! - Each recent part shows a 64 × 48 thumbnail (the picture saved in the
//!   part, as in the parts tree), its name, a detail line « dossier · N
//!   esquisses · N extrusions », the date `%d/%m/%Y %H:%M` in monospace and a ›
//!   chevron; a click opens it —
//!   `a_recent_part_shows_the_picture_it_was_put_away_with` for the thumbnail,
//!   `a_recent_part_reads_its_name_what_it_holds_when_it_was_opened_and_a_chevron`
//!   for the rest of the line, `a_click_on_a_recent_part_s_line_opens_it` for
//!   the click; the proportions and the monospace are looked at, in the last
//!   bullet
//! - The folder in the detail line is the part's folder relative to the parts
//!   folder, and the root reads as the root, not as an empty string —
//!   `a_recent_part_reads_its_folder_below_the_parts_folder_and_the_root_as_the_parts_folder`;
//!   decided on the way, the issue saying nothing of it: a part lying outside
//!   the parts folder reads the folder it is in, its path as it stands, since
//!   reading it as the root would send the user looking in the wrong place
//! - « Pièces récentes » carries « N pièces » on the right of the title, N
//!   being the number of lines shown —
//!   `the_recent_parts_title_counts_the_lines_shown_on_its_right`; decided on
//!   the way, after the mockup of the empty home screen: with no line, the
//!   title carries no count
//! - The sketch and extrusion counts are read without opening the whole part:
//!   the recents list builds no `Part` to show a line —
//!   `a_recent_part_that_does_not_open_still_says_what_it_holds`, a part the
//!   application refuses to open reading what it holds all the same;
//!   beneath it, `crates/part/src/document/tests.rs` counts from the archive's
//!   index alone, and `crates/app/src/screens/start_menu/state/tests.rs` reads
//!   it once while the list stays as it was
//! - With no recent part, the card shows a dashed frame, the part icon,
//!   « Aucune pièce ouverte pour le moment. » and « Donnez un nom à gauche,
//!   puis Créer. ». —
//!   `with_no_recent_part_the_card_says_none_was_opened_and_how_to_make_one`;
//!   the dashed frame is looked at, in the last bullet
//! - The header shows « CAO » large in amber above today's subtitle,
//!   unchanged; the name reads « Larissa 3D » since #1146 —
//!   `the_header_reads_the_application_s_name_above_today_s_subtitle`, « large » read
//!   as at least twice as tall as the subtitle, the mockup's 52 px standing
//!   about three times its subtitle; the amber is looked at, in the last bullet
//! - A recent part moved or deleted outside the app behaves as today —
//!   `a_recent_part_moved_or_deleted_outside_the_app_still_shows_and_says_its_file_is_gone`
//! - no test: the amber, the dashed frame, the 64 × 48 proportions and the
//!   monospace date are looked at in « To try it ».
//!
//! Closes #1166.
//! - A test opens the home screen on 1280 × 800 with one recent part at the
//!   root of the parts folder holding nothing, and finds the detail's rect and
//!   the date's rect disjoint, the date right of the detail —
//!   `a_recent_part_s_date_stands_right_of_its_detail_on_the_default_window`
//! - The same test holds on a 700 pt wide window, and with the part in
//!   `Projets clients/Atelier Dupont/Brides/` at 1280 × 800 — amended on the
//!   issue on 2026-12-06: at 700 pt the date goes under the detail — reversed
//!   by #1168: at 700 pt the columns stack; the narrow case is read at 900 pt —
//!   `a_recent_part_s_date_goes_under_its_detail_when_narrow_and_right_of_it_from_a_deep_folder`
//! - On the narrow window the detail's full text is still on screen — every
//!   word of « Dossier des pièces · 0 esquisse · 0 extrusion » readable in the
//!   accessibility tree within the line, none of it under the date — amended
//!   on the issue on 2026-12-06: at 700 pt the date goes under the detail —
//!   reversed by #1168: at 700 pt the columns stack; the narrow case is read at
//!   900 pt —
//!   `on_a_narrow_window_a_recent_part_s_detail_is_read_whole_within_its_line_clear_of_its_date`
//! - The chevron is still the rightmost thing on the line and a click on it
//!   still opens the part —
//!   `the_chevron_stays_the_rightmost_thing_on_a_recent_line_and_a_click_on_it_opens_the_part`
//! - The tests of `the_recent_parts.rs` stay green — no test: the gate runs
//!   them, this file being the one they live in
//! - Visible to the user: yes — the pull request carries a « To try it »:
//!   narrow the window with a part in a subfolder among the recents, and watch
//!   the date stay clear of the line's text — no test: it is the pull
//!   request's « To try it », looked at by a human
//!
//! Closes #1168.
//! - A test opens the home screen at 700 × 800 with one recent part and finds
//!   the « Nom » field's rect and the recent part's line rect disjoint, and the
//!   folder button's text read whole —
//!   `on_a_narrow_window_the_name_field_stands_clear_of_the_recent_line_and_the_folder_reads_whole`;
//!   the folder's text is « Dossier des pièces », whole in the accessibility
//!   tree however cut it is on screen, so « read whole » is read off the
//!   painted text: its rect inside its clip, inside its field, and under no
//!   other widget
//! - The same holds at 1280 × 800 —
//!   `on_the_default_window_the_name_field_stands_clear_of_the_recent_line_and_the_folder_reads_whole`
//! - Decided on the issue on 2026-12-07: where the window is too narrow for
//!   both columns side by side, « Pièces récentes » moves under « Nouveau » and
//!   each column takes the full width —
//!   `the_recent_parts_go_under_the_new_card_across_the_width_when_narrow_and_beside_it_on_the_default_window`
//! - Also, from the review: the flip between stacked and side by side is held
//!   from both sides, the columns stacked at 750 pt and side by side at 880
//!   pt, clear of each other and the folder read whole on each —
//!   `on_either_side_of_where_the_columns_flip_they_stand_clear_of_each_other_and_the_folder_reads_whole`
//! - Also, from the review, decided: every recent part stays reachable, the
//!   stacked home screen scrolling as a whole — at 700 × 500 with ten recent
//!   parts, the wheel over the home screen brings the last one's line inside
//!   the window, and a click on it opens it —
//!   `on_a_short_stacked_home_screen_the_last_recent_part_is_scrolled_to_and_opens`
//! - Also, from the review: a name being typed in « Nom » keeps the keyboard
//!   when the window narrows across the flip —
//!   `the_name_being_typed_keeps_the_keyboard_when_the_window_narrows_until_the_columns_stack`

mod driver;

use std::path::PathBuf;

use chrono::{DateTime, Utc};
use egui_kittest::kittest::{NodeT, Queryable};
use larissa_app::adapters::files::DiskFiles;
use larissa_part::{ExtrusionMode, Operation, PartDocument, Picture, StepCounts};
use larissa_sketch::WorkPlane;

fn at(text: &str) -> DateTime<Utc> {
    text.parse().expect("a date")
}

/// A part holding two sketches, the first of them raised.
fn two_sketches_and_an_extrusion(name: &str) -> PartDocument {
    let mut part = PartDocument::new(name, at("2026-11-01T09:00:00Z"));
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    part.apply(Operation::Extrude {
        sketch: 0,
        areas: Vec::new(),
        distance: 4.0.into(),
        mode: ExtrusionMode::Add,
    });
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XZ,
        on: None,
    });
    part
}

/// Where the recent parts' line that reads this name stands: from its name
/// rightwards and downwards, as low as a thumbnail reaches below it.
fn the_band_of(app: &driver::App, name: &str) -> egui::Rect {
    let named = driver::the_recent_part_named(app, name);
    egui::Rect::from_min_max(
        egui::pos2(named.left() - 1.0, named.top() - 12.0),
        egui::pos2(f32::INFINITY, named.bottom() + 40.0),
    )
}

/// Where a text reading exactly this stands on the recent line of this part.
fn where_on_the_line_of(app: &driver::App, name: &str, text: &str) -> Option<egui::Rect> {
    let line = the_band_of(app, name);
    app.get_all_by(|_| true).find_map(|node| {
        let read = node.accesskit_node();
        let said = read.label().or_else(|| read.value())?;
        let at = node.rect();
        (said == text && line.contains(at.center())).then_some(at)
    })
}

fn a_part_is_open(app: &driver::App) -> bool {
    app.state()
        .where_the_view_shows(glam::DVec3::ZERO)
        .is_some()
}

#[test]
fn a_click_on_a_recent_part_s_line_opens_it() {
    let opened_at = at("2026-11-05T15:32:00Z");
    let mut app = driver::open_remembering_parts(
        "a_click_on_a_recent_part_s_line_opens_it",
        vec![driver::RecentPart {
            lies_at: "Support.caopart".into(),
            part: two_sketches_and_an_extrusion("Support"),
            opened_at,
        }],
    );
    driver::open_the_recent_part(&mut app, "Support");
    assert!(
        a_part_is_open(&app),
        "a click on the recent part's name does not open it, showing {:?}",
        driver::on_screen(&app),
    );
    driver::click(&mut app, "Accueil");
    assert!(!a_part_is_open(&app), "back home, a part is still drawn");
    let chevron = where_on_the_line_of(&app, "Support", "›")
        .expect("the recent line of « Support » ends on a chevron");

    driver::click_at(&mut app, chevron.center());

    assert!(
        a_part_is_open(&app),
        "a click on the chevron of « Support »'s recent line, away from its name, does not \
         open it, showing {:?}",
        driver::on_screen(&app),
    );
}

/// Every text standing on the row of the « Pièces récentes » title, right of
/// it.
fn right_of_the_title(app: &driver::App) -> Vec<String> {
    let title = driver::where_it_reads(app, "Pièces récentes").unwrap_or_else(|| {
        panic!(
            "the recent parts are not titled « Pièces récentes », showing {:?}",
            driver::on_screen(app),
        )
    });
    app.get_all_by(|_| true)
        .filter_map(|node| {
            let read = node.accesskit_node();
            let text = read.label().or_else(|| read.value())?;
            let at = node.rect();
            let on_its_row =
                title.top() - 4.0 <= at.center().y && at.center().y <= title.bottom() + 4.0;
            (on_its_row && at.left() >= title.right() - 1.0).then_some(text)
        })
        .collect()
}

#[test]
fn the_recent_parts_title_counts_the_lines_shown_on_its_right() {
    let opened_at = at("2026-11-05T15:32:00Z");
    let remembered = |name: &str| driver::RecentPart {
        lies_at: format!("{name}.caopart").into(),
        part: PartDocument::new(name, opened_at),
        opened_at,
    };
    let mut wrong = Vec::new();
    for (test, parts, count) in [
        (
            "the_recent_parts_title_counts_two_lines",
            vec![remembered("Équerre"), remembered("Support")],
            vec!["2 pièces"],
        ),
        (
            "the_recent_parts_title_counts_one_line",
            vec![remembered("Support")],
            vec!["1 pièce"],
        ),
        (
            "the_recent_parts_title_counts_no_line",
            Vec::new(),
            Vec::new(),
        ),
    ] {
        let lines = parts.len();
        let app = driver::open_remembering_parts(test, parts);
        let read = right_of_the_title(&app);
        if read != count {
            wrong.push(format!(
                "lines shown: {lines}, read {read:?} where {count:?} was wanted"
            ));
        }
    }

    assert!(
        wrong.is_empty(),
        "« Pièces récentes » does not count the lines it shows on its right — none when it \
         shows none, as the empty frame of the mockup carries no count:\n  {}",
        wrong.join("\n  "),
    );
}

/// What a frame painted: each icon by the file it was drawn from — `part` for
/// `bytes://icon/part.svg` — and each text by what it says.
struct Painted {
    icons: Vec<String>,
    texts: Vec<String>,
}

/// What the last frame painted inside `within`.
fn painted_within(app: &driver::App, within: egui::Rect) -> Painted {
    let textures = app.ctx.tex_manager();
    let textures = textures.read();
    let (mut icons, mut texts) = (Vec::new(), Vec::new());
    let mut pending: Vec<&egui::Shape> = app
        .output()
        .shapes
        .iter()
        .map(|clipped| &clipped.shape)
        .collect();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(group) => pending.extend(group),
            egui::Shape::Rect(rect)
                if rect.fill_texture_id() != egui::TextureId::default()
                    && within.contains(rect.rect.center()) =>
            {
                let loaded_as = textures
                    .meta(rect.fill_texture_id())
                    .map(|meta| meta.name.clone())
                    .unwrap_or_default();
                let file = loaded_as.rsplit('/').next().unwrap_or(&loaded_as);
                icons.push(file.strip_suffix(".svg").unwrap_or(file).to_owned());
            }
            egui::Shape::Text(text) if within.contains(shape.visual_bounding_rect().center()) => {
                texts.push(text.galley.text().to_owned());
            }
            _ => {}
        }
    }
    Painted { icons, texts }
}

#[test]
fn with_no_recent_part_the_card_says_none_was_opened_and_how_to_make_one() {
    let mut wearing = driver::open("with_no_recent_part_the_part_icon_is_seen_elsewhere");
    driver::create_a_part(&mut wearing, "Platine");
    assert!(
        painted_within(&wearing, egui::Rect::EVERYTHING)
            .icons
            .iter()
            .any(|icon| icon == "part"),
        "the frame is read for no `part` icon even where the part's « Pièce » toggle wears \
         it: what follows could not tell an icon missing from one unseen",
    );

    let app = driver::open_remembering_parts(
        "with_no_recent_part_the_card_says_none_was_opened",
        Vec::new(),
    );
    let title = driver::where_it_reads(&app, "Pièces récentes").unwrap_or_else(|| {
        panic!(
            "the recent parts are not titled « Pièces récentes », showing {:?}",
            driver::on_screen(&app),
        )
    });
    let the_card = egui::Rect::from_min_max(
        egui::pos2(title.left() - 24.0, title.bottom()),
        egui::pos2(f32::INFINITY, f32::INFINITY),
    );
    let in_it = painted_within(&app, the_card);
    let anywhere = painted_within(&app, egui::Rect::EVERYTHING);

    let mut wrong = Vec::new();
    for sentence in [
        "Aucune pièce ouverte pour le moment.",
        "Donnez un nom à gauche, puis Créer.",
    ] {
        let in_the_card = in_it.texts.iter().filter(|text| *text == sentence).count();
        let on_screen = anywhere
            .texts
            .iter()
            .filter(|text| *text == sentence)
            .count();
        if (in_the_card, on_screen) != (1, 1) {
            wrong.push(format!(
                "« {sentence} » is painted {on_screen} times, {in_the_card} of them under the title"
            ));
        }
        match driver::where_it_reads(&app, sentence) {
            Some(at) if the_card.contains(at.center()) => {}
            at => wrong.push(format!(
                "« {sentence} » is no text under the title for whoever cannot see the screen: \
                 read at {at:?}"
            )),
        }
    }
    if !in_it.icons.iter().any(|icon| icon == "part") {
        wrong.push(format!(
            "no `part` icon under the title, only {:?}",
            in_it.icons
        ));
    }

    assert!(
        wrong.is_empty(),
        "with no recent part, the card under « Pièces récentes » does not say, once each, \
         that none was opened and how to make one, beside the part icon:\n  {}",
        wrong.join("\n  "),
    );
}

#[test]
fn a_recent_part_that_does_not_open_still_says_what_it_holds() {
    let test = "a_recent_part_that_does_not_open";
    let opened_at = at("2026-11-05T15:32:00Z");
    let mut older = two_sketches_and_an_extrusion("Support");
    older.metadata.schema_version = larissa_part::SCHEMA_VERSION - 1;
    let app = driver::open_remembering_parts(
        test,
        vec![driver::RecentPart {
            lies_at: "Support.caopart".into(),
            part: older,
            opened_at,
        }],
    );
    let laid =
        larissa_prefs::default_projects_dir(&driver::locations_of(test)).join("Support.caopart");
    assert!(
        PartDocument::load(&DiskFiles, &laid).is_err(),
        "the part laid down is one the application refuses to open: a line reading what it \
         holds can then have built no part to read it",
    );

    assert_eq!(
        the_detail_of(&app, "Support").as_deref(),
        Some("Dossier des pièces · 2 esquisses · 1 extrusion"),
    );
}

#[test]
fn the_header_reads_the_application_s_name_above_today_s_subtitle() {
    let app = driver::open_remembering_parts("the_header_reads_the_application_s_name", Vec::new());
    let read = |text: &str| {
        driver::where_it_reads(&app, text).unwrap_or_else(|| {
            panic!(
                "the home screen does not read « {text} », showing {:?}",
                driver::on_screen(&app),
            )
        })
    };
    let name = read("Larissa 3D");
    let subtitle = read("Nouvelle pièce ou reprise d'une pièce récente");

    assert!(
        name.bottom() <= subtitle.top(),
        "« Larissa 3D » at {name:?} does not stand above its subtitle, at {subtitle:?}",
    );
    assert!(
        name.height() >= 2.0 * subtitle.height(),
        "« Larissa 3D » is {} points tall and its subtitle {}: the title is not large",
        name.height(),
        subtitle.height(),
    );
}

#[test]
fn a_recent_part_moved_or_deleted_outside_the_app_still_shows_and_says_its_file_is_gone() {
    let test = "a_recent_part_moved_or_deleted_outside_the_app";
    let opened_at = at("2026-11-05T15:32:00Z");
    let remembered = |name: &str| driver::RecentPart {
        lies_at: format!("{name}.caopart").into(),
        part: PartDocument::new(name, opened_at),
        opened_at,
    };
    let mut app =
        driver::open_remembering_parts(test, vec![remembered("Équerre"), remembered("Support")]);
    let library = larissa_prefs::default_projects_dir(&driver::locations_of(test));
    let (deleted, moved) = (
        library.join("Équerre.caopart"),
        library.join("Support.caopart"),
    );
    std::fs::remove_file(&deleted).expect("the part is deleted outside the application");
    std::fs::create_dir_all(library.join("Brides")).expect("a folder to move the part to");
    std::fs::rename(&moved, library.join("Brides/Support.caopart"))
        .expect("the part is moved outside the application");
    app.run();

    let mut wrong = Vec::new();
    for (name, gone) in [("Équerre", &deleted), ("Support", &moved)] {
        if driver::among_the_recent_parts(&app, name).is_none() {
            wrong.push(format!("« {name} » is gone from the recent parts"));
            continue;
        }
        driver::open_the_recent_part(&mut app, name);
        let error = format!("Aucun fichier à {}.", gone.display());
        if !driver::reads(&app, &error) {
            wrong.push(format!(
                "a click on « {name} » does not say « {error} », showing {:?}",
                driver::on_screen(&app),
            ));
        }
    }
    let again = driver::open_again(test);
    for name in ["Équerre", "Support"] {
        if driver::among_the_recent_parts(&again, name).is_some() {
            wrong.push(format!(
                "started again, the recent parts still list « {name} », whose file is gone"
            ));
        }
    }

    assert!(
        wrong.is_empty(),
        "a recent part moved or deleted outside the application does not behave as it \
         did: still listed until the next start, saying its file is gone when clicked:\n  {}",
        wrong.join("\n  "),
    );
}

#[test]
fn a_recent_part_s_line_is_one_button_named_after_the_part_and_pressing_it_opens_it() {
    let mut app = driver::open_remembering_parts(
        "a_recent_part_s_line_is_one_button",
        vec![driver::RecentPart {
            lies_at: "Support.caopart".into(),
            part: two_sketches_and_an_extrusion("Support"),
            opened_at: at("2026-11-05T15:32:00Z"),
        }],
    );
    let recents = driver::where_it_reads(&app, "Pièces récentes")
        .expect("the recent parts are titled")
        .left()
        - 24.0;
    let named = |node: &egui_kittest::Node<'_>| {
        node.accesskit_node().label().as_deref() == Some("Support") && node.rect().left() >= recents
    };
    let buttons: Vec<egui::Rect> = app
        .query_all_by_role(egui::accesskit::Role::Button)
        .filter(named)
        .map(|node| node.rect())
        .collect();
    let chevron = where_on_the_line_of(&app, "Support", "›")
        .expect("the recent line of « Support » ends on a chevron");
    assert!(
        matches!(buttons[..], [line] if line.contains(chevron.center())),
        "the recent line of « Support » is not one button named « Support » reaching its \
         chevron, for whoever cannot see it: buttons so named {buttons:?}, chevron at \
         {chevron:?}",
    );

    app.query_all_by_role(egui::accesskit::Role::Button)
        .find(named)
        .expect("the line's button")
        .click();
    app.run();

    assert!(
        a_part_is_open(&app),
        "pressing the button of « Support »'s recent line, as assistive technology does, \
         opens nothing, showing {:?}",
        driver::on_screen(&app),
    );
}

/// Every text standing on the recent parts' line that reads this name.
fn the_line_of(app: &driver::App, name: &str) -> Vec<String> {
    let line = the_band_of(app, name);
    app.get_all_by(|_| true)
        .filter_map(|node| {
            let read = node.accesskit_node();
            let text = read.label().or_else(|| read.value())?;
            line.contains(node.rect().center()).then_some(text)
        })
        .collect()
}

#[test]
fn a_recent_part_reads_its_name_what_it_holds_when_it_was_opened_and_a_chevron() {
    let test = "a_recent_part_reads_its_name_what_it_holds";
    let opened_at = at("2026-11-05T15:32:00Z");
    let app = driver::open_remembering_parts(
        test,
        vec![driver::RecentPart {
            lies_at: "Support.caopart".into(),
            part: two_sketches_and_an_extrusion("Support"),
            opened_at,
        }],
    );
    let laid =
        larissa_prefs::default_projects_dir(&driver::locations_of(test)).join("Support.caopart");
    assert_eq!(
        PartDocument::step_counts_in(&DiskFiles, &laid),
        Some(StepCounts {
            sketches: 2,
            extrusions: 1,
        }),
        "the part laid down holds two sketches and an extrusion",
    );

    let read = the_line_of(&app, "Support");

    let when = opened_at
        .with_timezone(&larissa_app::adapters::clock::reader_zone())
        .format("%d/%m/%Y %H:%M")
        .to_string();
    let missing: Vec<&str> = ["Support", "2 esquisses · 1 extrusion", &when, "›"]
        .into_iter()
        .filter(|wanted| !read.iter().any(|text| text.contains(wanted)))
        .collect();
    assert!(
        missing.is_empty(),
        "the recent line of « Support » does not read {missing:?}; it reads {read:?}",
    );
}

fn a_drawn_picture() -> Picture {
    Picture::new(4, 3, vec![200; 4 * 3 * 4]).expect("the pixels fill the size")
}

/// Whether an image stands left of this text, from `from_x` on, as high as a
/// line beginning at the text reaches: where a thumbnail goes.
fn an_image_left_of(app: &driver::App, text: egui::Rect, from_x: f32) -> bool {
    let thumbnail = egui::Rect::from_min_max(
        egui::pos2(from_x, text.top() - 12.0),
        egui::pos2(text.left(), text.bottom() + 40.0),
    );
    app.query_all_by_role(egui::accesskit::Role::Image)
        .any(|node| thumbnail.contains(node.rect().center()))
}

#[test]
fn a_recent_part_shows_the_picture_it_was_put_away_with() {
    let test = "a_recent_part_shows_the_picture";
    let opened_at = at("2026-11-05T15:32:00Z");
    let mut pictured = PartDocument::new("Support", opened_at);
    pictured.set_picture(a_drawn_picture());
    let app = driver::open_remembering_parts(
        test,
        vec![
            driver::RecentPart {
                lies_at: "Équerre.caopart".into(),
                part: PartDocument::new("Équerre", opened_at),
                opened_at,
            },
            driver::RecentPart {
                lies_at: "Support.caopart".into(),
                part: pictured,
                opened_at,
            },
        ],
    );
    let laid =
        larissa_prefs::default_projects_dir(&driver::locations_of(test)).join("Support.caopart");
    assert_eq!(
        PartDocument::picture_in(&DiskFiles, &laid),
        Some(a_drawn_picture()),
        "the part laid down carries its picture",
    );
    let row = *driver::rows_of_the_file_list_reading(&app, "Support")
        .first()
        .expect("the part laid down is in the library's column");
    assert!(
        an_image_left_of(&app, row, 0.0),
        "the library's column shows no image beside « Support »: the accessibility tree \
         does not carry the picture, and what follows could not tell",
    );

    let recents = driver::where_it_reads(&app, "Pièces récentes")
        .expect("the recent parts are titled")
        .left()
        - 24.0;
    let shown =
        |name: &str| an_image_left_of(&app, driver::the_recent_part_named(&app, name), recents);

    assert_eq!(
        (shown("Support"), shown("Équerre")),
        (true, false),
        "(the recent part put away with a picture shows it, the one put away with none \
         shows no image), as the library's column does",
    );
}

/// What the recent line of this part says of where it lies and what it holds:
/// the text of its line joining them with « · ».
fn the_detail_of(app: &driver::App, name: &str) -> Option<String> {
    the_line_of(app, name)
        .into_iter()
        .find(|text| text.contains(" · "))
}

#[test]
fn a_recent_part_reads_its_folder_below_the_parts_folder_and_the_root_as_the_parts_folder() {
    let test = "a_recent_part_reads_its_folder";
    let elsewhere = driver::locations_of(test)
        .documents
        .expect("the test keeps its documents in a folder of its own")
        .join("Ailleurs");
    let opened_at = at("2026-11-05T15:32:00Z");
    let laid = |lies_at: PathBuf, name: &str| driver::RecentPart {
        lies_at,
        part: PartDocument::new(name, opened_at),
        opened_at,
    };
    let app = driver::open_remembering_parts(
        test,
        vec![
            laid("Équerre.caopart".into(), "Équerre"),
            laid("Brides/Platine.caopart".into(), "Platine"),
            laid("Brides/Anciennes/Cale.caopart".into(), "Cale"),
            laid(elsewhere.join("Support.caopart"), "Support"),
        ],
    );

    let wrong: Vec<String> = [
        ("Équerre", "Dossier des pièces".to_string()),
        ("Platine", "Brides".to_string()),
        ("Cale", "Brides / Anciennes".to_string()),
        ("Support", elsewhere.display().to_string()),
    ]
    .into_iter()
    .filter_map(|(name, folder)| {
        let detail = the_detail_of(&app, name);
        let reads_it = detail
            .as_deref()
            .is_some_and(|said| said.starts_with(&format!("{folder} · ")));
        (!reads_it).then(|| format!("« {name} » reads {detail:?}, not « {folder} · … »"))
    })
    .collect();

    assert!(
        wrong.is_empty(),
        "a recent part does not say where it lies below the parts folder — the \
         root as the parts folder, a part outside it by the folder it is really \
         in:\n  {}",
        wrong.join("\n  "),
    );
}

/// Narrow enough for the home screen's two columns to stack.
const A_WINDOW_TOO_NARROW_FOR_TWO_COLUMNS: egui::Vec2 = egui::vec2(700.0, 800.0);

/// The columns still side by side, a recent line too narrow for its detail
/// beside its date.
const A_NARROW_WINDOW: egui::Vec2 = egui::vec2(900.0, 800.0);

const OPENED_AT: &str = "2026-11-05T15:32:00Z";

/// The application on a window of this size, remembering one part named
/// « Support » that holds nothing, laid in this folder below the parts folder
/// — `""` for its root.
fn one_empty_part_in(test: &str, size: egui::Vec2, folder: &str) -> driver::App {
    let opened_at = at(OPENED_AT);
    driver::open_on_remembering_parts(
        test,
        size,
        vec![driver::RecentPart {
            lies_at: PathBuf::from(folder).join("Support.caopart"),
            part: PartDocument::new("Support", opened_at),
            opened_at,
        }],
    )
}

/// The date a recent line opened at `OPENED_AT` reads, in the reader's zone.
fn the_date_read() -> String {
    at(OPENED_AT)
        .with_timezone(&larissa_app::adapters::clock::reader_zone())
        .format("%d/%m/%Y %H:%M")
        .to_string()
}

/// The one button that is the recent line of this part: the whole line, its
/// chevron included.
fn the_recent_line(app: &driver::App, name: &str) -> egui::Rect {
    let recents = driver::where_it_reads(app, "Pièces récentes")
        .expect("the recent parts are titled")
        .left()
        - 24.0;
    let buttons: Vec<egui::Rect> = app
        .query_all_by_role(egui::accesskit::Role::Button)
        .filter(|node| {
            node.accesskit_node().label().as_deref() == Some(name) && node.rect().left() >= recents
        })
        .map(|node| node.rect())
        .collect();
    match buttons[..] {
        [line] => line,
        _ => panic!("no single recent line is a button named « {name} »: {buttons:?}"),
    }
}

/// Every text and image standing inside this line, the line's own button
/// aside, by what it reads and where.
fn standing_in(app: &driver::App, line: egui::Rect) -> Vec<(String, egui::Rect)> {
    app.get_all_by(|_| true)
        .filter(|node| node.accesskit_node().bounding_box().is_some())
        .filter(|node| node.rect() != line && line.expand(0.5).contains_rect(node.rect()))
        .map(|node| {
            let read = node.accesskit_node();
            let said = read
                .label()
                .or_else(|| read.value())
                .unwrap_or_else(|| format!("{:?}", read.role()));
            (said, node.rect())
        })
        .collect()
}

/// Where a text reading exactly this stands inside this line.
fn read_in(app: &driver::App, line: egui::Rect, text: &str) -> Option<egui::Rect> {
    standing_in(app, line)
        .into_iter()
        .find_map(|(said, at)| (said == text).then_some(at))
}

/// Where the name, the detail, the date and the chevron of « Support »'s
/// recent line stand, each read whole inside the line, the detail being its
/// text joined with « · ».
struct OnTheLine {
    line: egui::Rect,
    name: egui::Rect,
    detail: (String, egui::Rect),
    date: egui::Rect,
    chevron: egui::Rect,
}

/// What the recent line of « Support » holds, or what it reads instead.
fn on_the_line(app: &driver::App) -> Result<OnTheLine, String> {
    let line = the_recent_line(app, "Support");
    let date = the_date_read();
    let detail = the_detail_of(app, "Support")
        .and_then(|said| read_in(app, line, &said).map(|at| (said, at)));
    match (
        read_in(app, line, "Support"),
        detail,
        read_in(app, line, &date),
        read_in(app, line, "›"),
    ) {
        (Some(name), Some(detail), Some(date), Some(chevron)) => Ok(OnTheLine {
            line,
            name,
            detail,
            date,
            chevron,
        }),
        _ => Err(format!(
            "the line at {line:?} does not read all of « Support », a detail joined with « · », \
             « {date} » and « › »: it reads {:?}",
            standing_in(app, line),
        )),
    }
}

/// What is wrong with where the detail and the date of « Support »'s recent
/// line stand, or `None` when the date stands clear right of the detail.
fn the_date_over_the_detail(app: &driver::App) -> Option<String> {
    let read = match on_the_line(app) {
        Ok(read) => read,
        Err(wrong) => return Some(wrong),
    };
    let (said, detail) = &read.detail;
    (detail.right() > read.date.left() || detail.intersects(read.date)).then(|| {
        format!(
            "« {said} » at {detail:?} runs {} pt past the left of the date at {:?}, on a line \
             at {:?} reading {:?}",
            detail.right() - read.date.left(),
            read.date,
            read.line,
            standing_in(app, read.line),
        )
    })
}

/// What is wrong with where the date of « Support »'s recent line stands, or
/// `None` when it stands under its name and its detail, left of its chevron,
/// meeting neither.
fn the_date_not_under_the_detail(app: &driver::App) -> Option<String> {
    let read = match on_the_line(app) {
        Ok(read) => read,
        Err(wrong) => return Some(wrong),
    };
    let (said, detail) = &read.detail;
    let under = read.date.top() >= detail.bottom() && read.date.top() >= read.name.bottom();
    let clear = !read.date.intersects(*detail) && !read.date.intersects(read.name);
    let left_of_the_chevron = read.date.right() <= read.chevron.left();
    (!(under && clear && left_of_the_chevron)).then(|| {
        format!(
            "the date at {:?} does not stand under the name at {:?} and « {said} » at \
             {detail:?}, clear of both and left of the chevron at {:?}, on a line at {:?} \
             reading {:?}",
            read.date,
            read.name,
            read.chevron,
            read.line,
            standing_in(app, read.line),
        )
    })
}

const A_DEEP_FOLDER: &str = "Projets clients/Atelier Dupont/Brides";

#[test]
fn a_recent_part_s_date_stands_right_of_its_detail_on_the_default_window() {
    let app = one_empty_part_in(
        "a_recent_part_s_date_stands_right_of_its_detail_on_the_default_window",
        driver::SCREEN,
        "",
    );

    let wrong = the_date_over_the_detail(&app);

    assert!(
        wrong.is_none(),
        "on 1280 × 800, a recent part at the root of the parts folder holding nothing has \
         its date drawn over its detail rather than right of it: {}",
        wrong.unwrap_or_default(),
    );
}

#[test]
fn a_recent_part_s_date_goes_under_its_detail_when_narrow_and_right_of_it_from_a_deep_folder() {
    let under = |test: &str, size: egui::Vec2, folder: &str, why: &str| {
        the_date_not_under_the_detail(&one_empty_part_in(test, size, folder))
            .map(|wrong| format!("{} × {}, in « {folder} », {why}: {wrong}", size.x, size.y))
    };
    let wrong: Vec<String> = [
        under(
            "a_recent_part_s_date_goes_under_its_detail_on_a_narrow_window",
            A_NARROW_WINDOW,
            "",
            "with no room for the detail beside the date",
        ),
        under(
            "a_recent_part_s_date_goes_under_a_deep_folder_s_detail_wrapping_in_three_rows",
            egui::vec2(1100.0, 800.0),
            A_DEEP_FOLDER,
            "where the detail would take three rows beside the date",
        ),
        the_date_over_the_detail(&one_empty_part_in(
            "a_recent_part_s_date_stands_right_of_a_deep_folder_s_detail",
            driver::SCREEN,
            A_DEEP_FOLDER,
        ))
        .map(|wrong| format!("1280 × 800, in « {A_DEEP_FOLDER} »: {wrong}")),
    ]
    .into_iter()
    .flatten()
    .collect();

    assert!(
        wrong.is_empty(),
        "a recent part's date is drawn over its detail, rather than right of it where the \
         detail fits beside it in two rows and under it where it does not:\n  {}",
        wrong.join("\n  "),
    );
}

#[test]
fn on_a_narrow_window_a_recent_part_s_detail_is_read_whole_within_its_line_clear_of_its_date() {
    let app = one_empty_part_in(
        "on_a_narrow_window_a_recent_part_s_detail_is_read_whole",
        A_NARROW_WINDOW,
        "",
    );
    let detail = "Dossier des pièces · 0 esquisse · 0 extrusion";
    let line = the_recent_line(&app, "Support");
    let screen = app.ctx.content_rect();

    let read = read_in(&app, line, detail);

    let mut wrong = Vec::new();
    match read {
        None => wrong.push(format!(
            "the line at {line:?} does not read « {detail} » whole: it reads {:?}",
            standing_in(&app, line),
        )),
        Some(at) if !screen.contains_rect(at) => wrong.push(format!(
            "« {detail} » at {at:?} runs off the window, {screen:?}"
        )),
        Some(_) => {}
    }
    wrong.extend(the_date_not_under_the_detail(&app));

    assert!(
        wrong.is_empty(),
        "on a 900 pt wide window, a recent part's detail is not read whole on screen, \
         within its line, with its date under it and clear of it:\n  {}",
        wrong.join("\n  "),
    );
}

#[test]
fn the_chevron_stays_the_rightmost_thing_on_a_recent_line_and_a_click_on_it_opens_the_part() {
    let mut wrong = Vec::new();
    for (test, size, folder) in [
        (
            "the_chevron_stays_the_rightmost_thing_on_the_default_window",
            driver::SCREEN,
            "",
        ),
        (
            "the_chevron_stays_the_rightmost_thing_on_a_narrow_window",
            A_NARROW_WINDOW,
            "",
        ),
        (
            "the_chevron_stays_the_rightmost_thing_from_a_deep_folder",
            driver::SCREEN,
            A_DEEP_FOLDER,
        ),
    ] {
        let case = format!("{} × {}, in « {folder} »", size.x, size.y);
        let mut app = one_empty_part_in(test, size, folder);
        let line = the_recent_line(&app, "Support");
        let Some(chevron) = read_in(&app, line, "›") else {
            wrong.push(format!(
                "{case}: the line ends on no chevron, reading {:?}",
                standing_in(&app, line),
            ));
            continue;
        };
        let past_it: Vec<(String, egui::Rect)> = standing_in(&app, line)
            .into_iter()
            .filter(|(said, at)| said != "›" && at.right() > chevron.left() + 0.5)
            .collect();
        if !past_it.is_empty() {
            wrong.push(format!(
                "{case}: the chevron at {chevron:?} is not the rightmost thing on its line, \
                 {past_it:?} reaching past its left"
            ));
        }

        driver::click_at(&mut app, chevron.center());

        if !a_part_is_open(&app) {
            wrong.push(format!(
                "{case}: a click on the chevron opens nothing, showing {:?}",
                driver::on_screen(&app),
            ));
        }
    }

    assert!(
        wrong.is_empty(),
        "a recent line does not end on a chevron that opens its part:\n  {}",
        wrong.join("\n  "),
    );
}

/// What is wrong with where the « Nom » field and « Support »'s recent line
/// stand, or `None` when no part of one lies over the other.
fn the_name_field_over_the_recent_line(app: &driver::App) -> Option<String> {
    let field = driver::the_field_beside(app, "Nom :").rect();
    let line = the_recent_line(app, "Support");
    let shared = field.intersect(line);
    (shared.width() > 0.0 && shared.height() > 0.0).then(|| {
        format!(
            "the « Nom » field at {field:?} and the recent line at {line:?} share {shared:?}, \
             the line reading {:?}",
            standing_in(app, line),
        )
    })
}

/// Every text the last frame painted reading exactly this: where it was
/// painted, and the rect it was clipped to.
fn painted_reading(app: &driver::App, text: &str) -> Vec<(egui::Rect, egui::Rect)> {
    let mut found = Vec::new();
    for clipped in &app.output().shapes {
        let mut pending = vec![&clipped.shape];
        while let Some(shape) = pending.pop() {
            match shape {
                egui::Shape::Vec(group) => pending.extend(group),
                egui::Shape::Text(painted) if painted.galley.text() == text => {
                    found.push((shape.visual_bounding_rect(), clipped.clip_rect));
                }
                _ => {}
            }
        }
    }
    found
}

/// What keeps « Dossier des pièces », in the field « Enregistrer dans » shows,
/// from being read whole on screen, or `None` when it is.
fn the_folder_not_read_whole(app: &driver::App) -> Option<String> {
    let shown = "Dossier des pièces";
    let Some(field) = driver::where_it_reads(app, shown) else {
        return Some(format!(
            "no field reads « {shown} », the screen reading {:?}",
            driver::on_screen(app),
        ));
    };
    let (text, clip) = match painted_reading(app, shown)[..] {
        [painted] => painted,
        ref painted => {
            return Some(format!(
                "« {shown} » is painted {} times, at {painted:?}, rather than once",
                painted.len(),
            ));
        }
    };
    if !clip.expand(0.5).contains_rect(text) {
        return Some(format!(
            "« {shown} » is painted at {text:?} but clipped to {clip:?}, cut {} pt short, in \
             its field at {field:?}",
            text.right() - clip.right(),
        ));
    }
    let screen = app.ctx.content_rect();
    let mut wrong = Vec::new();
    if !field.expand(0.5).contains_rect(text) {
        wrong.push(format!(
            "it is painted at {text:?}, outside its field at {field:?}"
        ));
    }
    if !screen.contains_rect(text) {
        wrong.push(format!(
            "it is painted at {text:?}, off the window {screen:?}"
        ));
    }
    let over_it: Vec<(String, egui::Rect)> = app
        .get_all_by(|_| true)
        .filter(|node| node.accesskit_node().bounding_box().is_some())
        .map(|node| {
            let read = node.accesskit_node();
            let said = read
                .label()
                .or_else(|| read.value())
                .unwrap_or_else(|| format!("{:?}", read.role()));
            (said, node.rect())
        })
        .filter(|(_, at)| *at != field && !at.contains_rect(field))
        .filter(|(_, at)| {
            let shared = at.intersect(text);
            shared.width() > 0.0 && shared.height() > 0.0
        })
        .collect();
    if !over_it.is_empty() {
        wrong.push(format!("it is painted at {text:?}, under {over_it:?}"));
    }
    (!wrong.is_empty()).then(|| format!("« {shown} »: {}", wrong.join("; ")))
}

fn the_home_columns_apart(test: &str, size: egui::Vec2) -> Vec<String> {
    let app = one_empty_part_in(test, size, "");
    [
        the_name_field_over_the_recent_line(&app),
        the_folder_not_read_whole(&app),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[test]
fn on_a_narrow_window_the_name_field_stands_clear_of_the_recent_line_and_the_folder_reads_whole() {
    let wrong = the_home_columns_apart(
        "on_a_narrow_window_the_name_field_stands_clear_of_the_recent_line",
        A_WINDOW_TOO_NARROW_FOR_TWO_COLUMNS,
    );

    assert!(
        wrong.is_empty(),
        "on 700 × 800, with one recent part, the home screen's columns run into each other:\n  {}",
        wrong.join("\n  "),
    );
}

#[test]
fn on_the_default_window_the_name_field_stands_clear_of_the_recent_line_and_the_folder_reads_whole()
{
    let wrong = the_home_columns_apart(
        "on_the_default_window_the_name_field_stands_clear_of_the_recent_line",
        driver::SCREEN,
    );

    assert!(
        wrong.is_empty(),
        "on 1280 × 800, with one recent part, the home screen's columns run into each other:\n  {}",
        wrong.join("\n  "),
    );
}

/// Where « Nouveau » is titled, where « Créer ↵ » ends its card, where
/// « Pièces récentes » is titled and where « Support »'s recent line stands.
struct TheColumns {
    new: egui::Rect,
    create: egui::Rect,
    recents: egui::Rect,
    line: egui::Rect,
}

fn the_columns(app: &driver::App) -> TheColumns {
    let titled = |text: &str| {
        driver::where_it_reads(app, text).unwrap_or_else(|| {
            panic!(
                "nothing reads « {text} », the screen reading {:?}",
                driver::on_screen(app),
            )
        })
    };
    let create = app
        .get(
            egui_kittest::kittest::by()
                .role(egui::accesskit::Role::Button)
                .label("Créer ↵"),
        )
        .rect();
    TheColumns {
        new: titled("Nouveau"),
        create,
        recents: titled("Pièces récentes"),
        line: the_recent_line(app, "Support"),
    }
}

/// What keeps « Pièces récentes » from standing under « Nouveau », each across
/// the whole width.
fn not_stacked(app: &driver::App) -> Vec<String> {
    let at = the_columns(app);
    let room = app.ctx.content_rect().right() - at.new.left();
    let mut wrong = Vec::new();
    if at.recents.top() < at.create.bottom() {
        wrong.push(format!(
            "« Pièces récentes » at {:?} is not under the card « Créer ↵ » ends at {:?}",
            at.recents, at.create,
        ));
    }
    if (at.recents.left() - at.new.left()).abs() > 1.0 {
        wrong.push(format!(
            "« Pièces récentes » at {:?} does not start where « Nouveau » does, at {:?}",
            at.recents, at.new,
        ));
    }
    for (what, rect) in [("« Créer ↵ »", at.create), ("the recent line", at.line)] {
        if rect.width() < 0.75 * room {
            wrong.push(format!(
                "{what} at {rect:?} takes {} pt of the {room} pt from « Nouveau » to the \
                 window's right, not the full width",
                rect.width(),
            ));
        }
    }
    wrong
}

/// What keeps « Pièces récentes » from standing beside « Nouveau ».
fn not_side_by_side(app: &driver::App) -> Option<String> {
    let at = the_columns(app);
    ((at.recents.top() - at.new.top()).abs() > 1.0 || at.recents.left() < at.create.right()).then(
        || {
            format!(
                "« Pièces récentes » at {:?} does not stand level with « Nouveau » at {:?} and \
                 right of the card « Créer ↵ » ends at {:?}",
                at.recents, at.new, at.create,
            )
        },
    )
}

#[test]
fn the_recent_parts_go_under_the_new_card_across_the_width_when_narrow_and_beside_it_on_the_default_window()
 {
    let narrow = one_empty_part_in(
        "the_recent_parts_go_under_the_new_card_when_narrow",
        A_WINDOW_TOO_NARROW_FOR_TWO_COLUMNS,
        "",
    );
    let wide = one_empty_part_in(
        "the_recent_parts_stand_beside_the_new_card_on_the_default_window",
        driver::SCREEN,
        "",
    );
    let wrong: Vec<String> = not_stacked(&narrow)
        .into_iter()
        .map(|wrong| format!("700 × 800: {wrong}"))
        .chain(not_side_by_side(&wide).map(|wrong| format!("1280 × 800: {wrong}")))
        .collect();

    assert!(
        wrong.is_empty(),
        "« Pièces récentes » does not go under « Nouveau », each across the whole width, where \
         the window is too narrow for both side by side, and beside it where it is not:\n  {}",
        wrong.join("\n  "),
    );
}

/// The widest window that stacks, short of where the columns stand side by
/// side, and the narrowest that does not: the flip lies between.
const JUST_BELOW_THE_FLIP: egui::Vec2 = egui::vec2(750.0, 800.0);
const JUST_ABOVE_THE_FLIP: egui::Vec2 = egui::vec2(880.0, 800.0);

#[test]
fn on_either_side_of_where_the_columns_flip_they_stand_clear_of_each_other_and_the_folder_reads_whole()
 {
    let below = one_empty_part_in(
        "the_columns_stack_just_below_the_flip",
        JUST_BELOW_THE_FLIP,
        "",
    );
    let above = one_empty_part_in(
        "the_columns_stand_side_by_side_just_above_the_flip",
        JUST_ABOVE_THE_FLIP,
        "",
    );
    let mut wrong: Vec<String> = Vec::new();
    for (size, app, layout) in [
        (JUST_BELOW_THE_FLIP, &below, not_stacked(&below)),
        (
            JUST_ABOVE_THE_FLIP,
            &above,
            not_side_by_side(&above).into_iter().collect(),
        ),
    ] {
        wrong.extend(
            layout
                .into_iter()
                .chain(the_name_field_over_the_recent_line(app))
                .chain(the_folder_not_read_whole(app))
                .map(|wrong| format!("{} × {}: {wrong}", size.x, size.y)),
        );
    }

    assert!(
        wrong.is_empty(),
        "on either side of where the home screen's columns go from stacked to side by side, \
         they run into each other or cut the folder short:\n  {}",
        wrong.join("\n  "),
    );
}

/// A window too narrow for the two columns, and too short for the card and ten
/// recent parts under it.
const NARROW_AND_SHORT: egui::Vec2 = egui::vec2(700.0, 500.0);

/// The application on this window, remembering ten parts « Pièce 01 » to
/// « Pièce 10 », « Pièce 01 » the most recently opened.
fn ten_recent_parts(test: &str, size: egui::Vec2) -> driver::App {
    let opened_at = at(OPENED_AT);
    let parts = (1..=10)
        .map(|rank| {
            let name = format!("Pièce {rank:02}");
            driver::RecentPart {
                lies_at: PathBuf::from(format!("{name}.caopart")),
                part: PartDocument::new(&name, opened_at),
                opened_at: opened_at - chrono::Duration::minutes(rank),
            }
        })
        .collect();
    driver::open_on_remembering_parts(test, size, parts)
}

/// Where the recent line named this stands, right of where the library's
/// column ends, if it is in the tree at all.
fn a_recent_line(app: &driver::App, name: &str) -> Option<egui::Rect> {
    let library = driver::where_it_reads(app, "Toutes les pièces")?.left() + 300.0;
    app.query_all_by_role(egui::accesskit::Role::Button)
        .filter(|node| node.accesskit_node().label().as_deref() == Some(name))
        .map(|node| node.rect())
        .find(|at| at.left() >= library)
}

#[test]
fn on_a_short_stacked_home_screen_the_last_recent_part_is_scrolled_to_and_opens() {
    let mut app = ten_recent_parts(
        "on_a_short_stacked_home_screen_the_last_recent_part_is_scrolled_to",
        NARROW_AND_SHORT,
    );
    let window = app.ctx.content_rect();
    let home = egui::pos2(500.0, window.center().y);
    let last = "Pièce 10";

    let mut turns = 0;
    while turns < 40 && !a_recent_line(&app, last).is_some_and(|at| window.contains_rect(at)) {
        app.hover_at(home);
        app.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -100.0),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
        });
        app.run();
        turns += 1;
    }
    let line = a_recent_line(&app, last);
    let Some(line) = line.filter(|at| window.contains_rect(*at)) else {
        panic!(
            "on 700 × 500, with ten recent parts, the wheel turned {turns} times over the home \
             screen at {home:?} never brings « {last} »'s recent line inside the window \
             {window:?}: it stands at {line:?}, « Pièces récentes » at {:?}",
            driver::where_it_reads(&app, "Pièces récentes"),
        );
    };

    driver::click_at(&mut app, line.center());

    assert!(
        a_part_is_open(&app),
        "on 700 × 500, « {last} »'s recent line, scrolled into the window at {line:?}, opens \
         nothing when clicked, showing {:?}",
        driver::on_screen(&app),
    );
}

#[test]
fn the_name_being_typed_keeps_the_keyboard_when_the_window_narrows_until_the_columns_stack() {
    let mut app = one_empty_part_in(
        "the_name_being_typed_keeps_the_keyboard_when_the_columns_stack",
        A_NARROW_WINDOW,
        "",
    );
    driver::type_beside(&mut app, "Nom :", "Plat");

    app.set_size(A_WINDOW_TOO_NARROW_FOR_TWO_COLUMNS);
    app.run();
    app.event(egui::Event::Text("ine".to_owned()));
    app.run();

    let held = driver::field_beside(&app, "Nom :");
    assert_eq!(
        held, "Platine",
        "a name typed in « Nom » on a 900 pt window, the window narrowed to 700 pt where the \
         columns stack, does not take the next letters typed: the field holds « {held} »",
    );
}
