//! The preferences window, driven through the whole application: its size, the
//! header that manages the profiles, the navigation on the left, and the
//! sections laid out with the redesign's controls
//! (`docs/redesign/preferences.md` R1, R2).
//!
//! Closes #746.
//! - The preferences window opens at 1120 × 760, radius 10, reduced to fit
//!   when the screen is smaller —
//!   `the_preferences_open_1120_by_760_where_the_screen_holds_them`,
//!   `the_preferences_shrink_to_fit_a_screen_smaller_than_they_are`; the
//!   radius is looked at, in the last bullet. The second passed before the
//!   window was redrawn: egui 0.36 holds a window inside the area it is
//!   constrained to, and caps its size there, so the shrink is egui's and the
//!   test pins that it stays
//! - The header carries on the left the `preferences` icon and « Préférences ».
//!   On the right it carries the « Profil » list (the active profile shown;
//!   choosing one makes it active), then « Dupliquer », « Exporter… »,
//!   « Importer… », « Supprimer » and ✕. ✕ closes the window —
//!   `the_header_reads_preferences_then_the_profile_list_the_four_actions_and_the_cross`
//!   for the order, `the_profile_list_shows_the_active_profile_and_choosing_one_makes_it_active`,
//!   `the_cross_closes_the_preferences`; the icon is read off the frame, by
//!   `the_header_wears_the_preferences_icon_at_the_left_of_its_title` in
//!   `crates/app/tests/icons.rs`, under its own block
//! - « Supprimer » is greyed on « Par défaut » and acts on the active profile
//!   otherwise — `delete_is_greyed_on_the_default_profile`,
//!   `delete_removes_the_active_profile_and_no_other`. « Dupliquer » creates
//!   « {name} (copie) » as today when no name has been typed —
//!   `duplicate_with_no_name_typed_makes_a_copy_named_after_the_active_profile`
//! - « Exporter… » asks for the destination through the platform's save
//!   dialog, and « Importer… » for the file through its open dialog —
//!   `export_writes_the_active_profile_where_the_save_dialog_says`,
//!   `import_adds_the_profile_the_open_dialog_names`. Cancelling a dialog
//!   changes nothing — `cancelling_either_dialog_changes_nothing_and_says_nothing`.
//!   The messages of an import and an export are shown as today — read by the
//!   first two, which find « Écrit dans … » and « Profil « … » importé. » on
//!   screen
//! - A 210 px navigation on the left lists « Profils », « Vue 3D »,
//!   « Esquisse », « Navigation », « Apparence », « Raccourcis » and « Barre
//!   d'outils », each with its icon —
//!   `the_navigation_lists_the_seven_sections_top_to_bottom_on_the_left`. The
//!   active section has the `background.hover_strong` background and a 2 px
//!   amber line on its left — looked at, in the last bullet; which one is
//!   active is announced — `clicking_a_section_opens_it_and_lights_it_alone`.
//!   Clicking a section opens it — the same test. The seven icons are added to
//!   `docs/redesign/icons/` and to `icons.md` — held, and each entry wearing
//!   its own, by `the_seven_section_icons_are_drawn_listed_and_declared` in
//!   `crates/app/tests/icons.rs`, under its own block, beside the helpers that
//!   read an icon off the frame
//! - A switch (C7) joins `ui/`: 30 × 18 px, round knob of 12 px,
//!   `background.active_neutral` when off, amber with a `text.on_accent` knob
//!   when on. It takes plain values and hands back what the user did, and
//!   knows no `larissa_*` crate — no test: in this file; `ui` is private to
//!   `larissa_app`, so the switch is held beside it, by
//!   `a_switch_stands_30_by_18_with_a_round_knob_of_12` and the three after it
//!   in `crates/app/src/ui/switch/tests.rs`, under its own block
//! - In the six sections not mocked, every checkbox becomes a switch, every
//!   exclusive choice drawn with `selectable_label` becomes a segmented
//!   selector (C6), and every tree-shaped list uses the tree rows (C10) —
//!   `the_sections_draw_no_checkbox_and_no_selectable_label`, which reads
//!   the sections' source for `checkbox(`, `selectable_label(` and the other
//!   ways egui draws either; which control took each place is looked at, in
//!   the last bullet. Decided when the work opened: the toolbar's section is
//!   left out, #747 redrawing it — and read since #747 redrew it; the « Profils » page's profiles are an
//!   exclusive choice and become a segmented selector; the shortcuts' key being
//!   recorded is a button drawn selected, not a label. Which list is
//!   tree-shaped the issue does not say, so the tree rows are looked at
//! - No setting changes name, value or scope: the same fields of `Profile` are
//!   written in the same places —
//!   `each_switch_writes_the_field_its_checkbox_wrote`,
//!   `each_choice_writes_the_field_its_selectable_label_wrote`, both written
//!   against the checkboxes and labels of today and passing before the change.
//!   Each control is found by the name it is announced with, which a switch
//!   and a segment keep; each click must leave its field reading what it read
//!   before the redesign, and every other field as it was. Both were seen to
//!   fail with a control writing the wrong field or the wrong value
//! - No `Color32` is written out: every colour is a token of `ui/theme` — no
//!   test: in this file; held for the whole of `larissa_app` by
//!   `a_colour_of_the_shell_is_written_in_its_theme_and_nowhere_else`, in
//!   `crates/app/tests/architecture.rs`
//! - no test: the 1120 × 760 window, the amber, the line, the greyed
//!   « Supprimer » and the new controls are looked at in « To try it ». What is
//!   tested with no window: the navigation state (the active section), the
//!   header's profile actions, the language key of each section, and the
//!   presence of the seven icons. Read here as: the size, the greyed state and
//!   the header's icon can be read with no window, so they are held above as
//!   well; the radius is looked at with the rest
//! - found in review: what an export or an import says stands in view, in or
//!   under the header, even on a page that runs below the window's edge —
//!   `the_notice_of_an_export_stands_in_view_above_a_long_page`, and for a
//!   file that is no profile
//!   `a_refused_import_says_so_in_view_above_a_long_page`
//! - found in review: the header's « Dupliquer » names the copy « {name}
//!   (copie) » whatever was typed on the « Profils » page, whose field belongs
//!   to that page's own « Dupliquer l'actif » —
//!   `the_header_s_duplicate_ignores_a_name_typed_on_the_profiles_page`
//! - found in review: the key being recorded is drawn by no selectable label,
//!   `toggle_value` included — held by the source scan above — and still
//!   records the next key, a second click letting it go —
//!   `a_shortcut_s_button_records_the_next_key_and_a_second_click_lets_it_go`
//! - found in review: the 210 px held closer — the first entry 190 wide, the
//!   page's padding of 26 starting past 210 —
//!   `the_navigation_s_entries_stand_190_points_wide_and_the_page_begins_past_210`
//! - found in review: with a profile in use that no profile carries, the
//!   header's list and the « Profils » page show the same one, or neither —
//!   `the_header_and_the_profiles_page_agree_on_an_unknown_profile_in_use`
//! - What must not break, pinned in review: the « Profils » page keeps its own
//!   « Dupliquer l'actif », with the name typed or as a copy —
//!   `the_profiles_page_duplicates_under_the_typed_name_or_as_a_copy`; its
//!   « Supprimer l'actif », greyed on « Par défaut » —
//!   `the_profiles_page_deletes_the_active_profile_but_never_the_default`;
//!   « Tout remettre par défaut », on the profile in use alone —
//!   `resetting_everything_touches_only_the_active_profile_and_says_so`; and
//!   its export and import through a typed path —
//!   `the_profiles_page_exports_and_imports_through_a_typed_path`
//!
//! Closes #1187 — the whole transcription is in
//! `crates/app/tests/the_newer_version_notice.rs`; these bullets are the
//! preferences' share.
//! - the switch « Chercher une nouvelle version au démarrage », on the
//!   « Apparence » page, on for a new installation, writes the installation's
//!   check off and leaves the profile in use as it was —
//!   `the_version_check_s_switch_writes_the_installation_s_check_and_no_profile`
//! - decided with the human: switched off, it stays off when another profile
//!   is chosen in the header's list —
//!   `choosing_another_profile_in_the_header_leaves_the_version_check_off`
//!
//! The driver reads the window as the node of role `Window` named
//! « Préférences », and a section's entry as the one button named exactly as
//! the section is within the window's first 210 points, lit when it announces
//! itself toggled on — what egui says of a widget drawn selected. Within that
//! strip, because a page may hold a button of the same name: the toolbar's and
//! the shortcuts' list the commands, « Esquisse » among them. A page is told by
//! one thing only it shows, a button, a slider or a switch, which the driver
//! reads by name.
//!
//! The header is read inside that window, under which egui lays every widget
//! it holds — the home screen beneath has a « Supprimer » of its own. Its title
//! is a text reading exactly « Préférences »; the profile list, the node of
//! role `ComboBox` named « Profil », whose value is the profile it shows; each
//! action, the one button named exactly so. « Dupliquer » and « Supprimer » are
//! not the « Dupliquer l'actif » and « Supprimer l'actif » of the « Profils »
//! page, which stay beside the name field and do the same. A profile is chosen
//! in the list away from that page, which lists the profiles as buttons too.
//!
//! The platform's file dialogs are played by the driver's `Dialogs`, handed to
//! the application through `CaoApp::with_file_dialogs` in place of the
//! platform's: each answers what the test gave it, and keeps what it was asked.
//! Cancelling is a dialog answering nothing. The test that cancels checks the
//! dialogs were asked first, or a button that did nothing would pass it.
//!
//! Closes #1197 — the whole transcription is in
//! `crates/app/tests/measuring_and_sectioning_an_imported_part.rs`; this is the
//! bullet the preferences hold.
//! - from the issue's "What it does", switching the components of a distance
//!   off is a setting of the application, in the preferences next to the
//!   figures of a measure: « Composantes d'une distance », on the « Vue 3D »
//!   page, writes `viewport.measure_components` and nothing else —
//!   `each_switch_writes_the_field_its_checkbox_wrote`

mod driver;

use std::path::{Path, PathBuf};

use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::{NodeT, Queryable};
use larissa_app::adapters::files::DiskFiles;
use larissa_prefs::PROFILE_EXTENSION;

/// The navigation's width, in points: R2 of `docs/redesign/preferences.md`.
const NAVIGATION: f32 = 210.0;

/// How far an edge may stand past where the design puts it, in points: the
/// window's frame, which the design does not draw.
const FRAME: f32 = 2.0;

/// The seven sections in the navigation's order, each with something only
/// its own page shows.
const SECTIONS: [(&str, &str); 7] = [
    ("Profils", "Tout remettre par défaut"),
    ("Vue 3D", "Distance minimale"),
    ("Esquisse", "Poser une règle pour 0°, 90° et 180°"),
    ("Navigation", "Vitesse de rotation"),
    ("Apparence", "Couleurs par défaut"),
    ("Raccourcis", "Raccourcis par défaut"),
    ("Barre d'outils", "Réinitialiser la barre d'outils"),
];

#[test]
fn the_navigation_lists_the_seven_sections_top_to_bottom_on_the_left() {
    let mut app = the_preferences("the_navigation_lists_the_seven_sections");
    let window = the_window(&app);
    let mut wrong = Vec::new();
    let mut above: Option<(&str, egui::Rect)> = None;

    for (section, _) in SECTIONS {
        let Some(entry) = the_entry(&app, section).map(|entry| entry.rect()) else {
            wrong.push(format!(
                "the navigation, x from {} to {}, has no button « {section} »; the buttons \
                 of the window so named span {:?}",
                window.left(),
                window.left() + NAVIGATION,
                buttons_named(&app, section)
                    .iter()
                    .map(|button| button.x_range())
                    .collect::<Vec<_>>(),
            ));
            continue;
        };
        if let Some((over, its)) = above.filter(|(_, its)| entry.top() < its.bottom() - FRAME) {
            wrong.push(format!(
                "« {section} » stands at {:?}, not below « {over} » at {:?}",
                entry.y_range(),
                its.y_range(),
            ));
        }
        above = Some((section, entry));
    }

    let (first, only_its_page) = SECTIONS[0];
    if the_entry(&app, first).is_some() {
        click_the_entry(&mut app, first);
        let page = app.get_by_label_contains(only_its_page).rect();
        if page.left() < window.left() + NAVIGATION {
            wrong.push(format!(
                "« {first} » opened, its « {only_its_page} » starts at x = {}, inside the \
                 navigation, which ends at x = {}",
                page.left(),
                window.left() + NAVIGATION,
            ));
        }
    }

    assert!(
        wrong.is_empty(),
        "the navigation of the preferences:\n{}",
        wrong.join("\n"),
    );
}

#[test]
fn clicking_a_section_opens_it_and_lights_it_alone() {
    let mut app = the_preferences("clicking_a_section_opens_it_and_lights_it_alone");

    for &(section, only_its_page) in SECTIONS.iter().cycle().skip(1).take(SECTIONS.len()) {
        click_the_entry(&mut app, section);

        let lit: Vec<&str> = SECTIONS
            .iter()
            .map(|(name, _)| *name)
            .filter(|name| is_lit(&app, name))
            .collect();
        let shown: Vec<&str> = SECTIONS
            .iter()
            .map(|(_, only)| *only)
            .filter(|only| driver::shows(&app, only))
            .collect();

        assert_eq!(
            lit,
            [section],
            "« {section} » clicked, the navigation lights {lit:?}",
        );
        assert_eq!(
            shown,
            [only_its_page],
            "« {section} » clicked, the window shows what belongs to the pages {shown:?}",
        );
    }
}

#[test]
fn the_header_reads_preferences_then_the_profile_list_the_four_actions_and_the_cross() {
    let app = the_preferences("the_header_reads_preferences_then_the_profile_list");
    let window = the_window(&app);
    let button = |named: &str| the_button(&app, named).map(|button| button.rect());
    let header = [
        ("« Préférences »", the_title(&app)),
        (
            "« Profil » list",
            the_profile_list(&app).map(|list| list.rect()),
        ),
        ("« Dupliquer »", button("Dupliquer")),
        ("« Exporter… »", button("Exporter…")),
        ("« Importer… »", button("Importer…")),
        ("« Supprimer »", button("Supprimer")),
        ("« Fermer »", button("Fermer")),
    ];
    let mut wrong: Vec<String> = header
        .iter()
        .filter(|(_, at)| at.is_none())
        .map(|(named, _)| {
            format!(
                "the preferences hold no {named}; they name {:?}",
                names_in_the_preferences(&app),
            )
        })
        .collect();

    let found: Vec<(&str, egui::Rect)> = header
        .iter()
        .filter_map(|(named, at)| at.map(|at| (*named, at)))
        .collect();
    for pair in found.windows(2) {
        let ((before, its), (after, at)) = (pair[0], pair[1]);
        if at.left() < its.right() - FRAME {
            wrong.push(format!(
                "{after} starts at x = {}, not right of {before}, which ends at x = {}",
                at.left(),
                its.right(),
            ));
        }
    }

    match the_entry(&app, "Profils") {
        None => wrong.push("the navigation has no « Profils » to stand above".to_owned()),
        Some(entry) => {
            let navigation = entry.rect().top();
            for (named, at) in found
                .iter()
                .filter(|(_, at)| at.bottom() > navigation + FRAME)
            {
                wrong.push(format!(
                    "{named} reaches down to y = {}, past the top of the navigation, y = {navigation}",
                    at.bottom(),
                ));
            }
        }
    }

    if let Some(title) = header[0]
        .1
        .filter(|title| title.left() > window.left() + EDGE)
    {
        wrong.push(format!(
            "« Préférences » starts at x = {}, not at the window's left, x = {}",
            title.left(),
            window.left(),
        ));
    }
    if let Some(cross) = header[6]
        .1
        .filter(|cross| cross.right() < window.right() - EDGE)
    {
        wrong.push(format!(
            "« Fermer » ends at x = {}, not at the window's right, x = {}",
            cross.right(),
            window.right(),
        ));
    }

    assert!(
        wrong.is_empty(),
        "the header of the preferences:\n{}",
        wrong.join("\n"),
    );
}

#[test]
fn the_profile_list_shows_the_active_profile_and_choosing_one_makes_it_active() {
    let test = "the_profile_list_shows_the_active_profile";
    let mut app = preferences_with(test, &three_profiles(larissa_prefs::DEFAULT_PROFILE));
    click_the_entry(&mut app, "Apparence");

    let shown = chosen_in_the_list(&app);
    assert_eq!(
        shown.as_deref(),
        Some(DEFAULT),
        "with « {DEFAULT} » in use, the « Profil » list shows {shown:?}",
    );

    choose_in_the_list(&mut app, WORKSHOP);
    let shown = chosen_in_the_list(&app);
    assert_eq!(
        shown.as_deref(),
        Some(WORKSHOP),
        "« {WORKSHOP} » chosen, the « Profil » list shows {shown:?}",
    );
    let in_use = driver::saved_profiles(test).active_name().to_owned();
    assert_eq!(
        in_use, WORKSHOP,
        "« {WORKSHOP} » chosen in the list, the profile written down as in use is {in_use:?}",
    );
}

#[test]
fn the_cross_closes_the_preferences() {
    let mut app = the_preferences("the_cross_closes_the_preferences");

    press(&mut app, "Fermer");

    assert!(
        the_window_if_open(&app).is_none(),
        "« Fermer » pressed, the preferences are still open",
    );
}

#[test]
fn delete_is_greyed_on_the_default_profile() {
    for (active, greyed) in [(larissa_prefs::DEFAULT_PROFILE, true), (WORKSHOP, false)] {
        let test = format!("delete_is_greyed_on_the_default_profile_with_{active}");
        let app = preferences_with(&test, &three_profiles(active));

        let delete = the_button(&app, "Supprimer").unwrap_or_else(|| {
            panic!(
                "the preferences hold no « Supprimer »; they name {:?}",
                names_in_the_preferences(&app),
            )
        });
        assert_eq!(
            delete.accesskit_node().is_disabled(),
            greyed,
            "with « {} » in use, « Supprimer » is greyed: {}",
            shown(active),
            delete.accesskit_node().is_disabled(),
        );
    }
}

#[test]
fn delete_removes_the_active_profile_and_no_other() {
    let test = "delete_removes_the_active_profile_and_no_other";
    let mut app = preferences_with(test, &three_profiles(WORKSHOP));

    press(&mut app, "Supprimer");

    let left = saved_names(test);
    assert_eq!(
        left,
        [larissa_prefs::DEFAULT_PROFILE, OFFICE],
        "« Supprimer » pressed with « {WORKSHOP} » in use, the profiles left are {left:?}",
    );
}

#[test]
fn duplicate_with_no_name_typed_makes_a_copy_named_after_the_active_profile() {
    let test = "duplicate_with_no_name_typed_makes_a_copy";
    let mut app = preferences_with(test, &three_profiles(WORKSHOP));

    press(&mut app, "Dupliquer");

    let names = saved_names(test);
    assert_eq!(
        names,
        [
            larissa_prefs::DEFAULT_PROFILE,
            WORKSHOP,
            OFFICE,
            "Atelier (copie)"
        ],
        "« Dupliquer » pressed with « {WORKSHOP} » in use and no name typed, the profiles \
         are {names:?}",
    );
}

#[test]
fn export_writes_the_active_profile_where_the_save_dialog_says() {
    let test = "export_writes_the_active_profile_where_the_save_dialog_says";
    let destination = shared_folder(test).join(format!("atelier.{PROFILE_EXTENSION}"));
    let dialogs = driver::Dialogs::answering(Some(destination.clone()), None);
    let mut app = driver::open_with_profiles_and_dialogs(test, &three_profiles(WORKSHOP), &dialogs);
    driver::click_exactly(&mut app, "⚙ Préférences");

    press(&mut app, "Exporter…");

    assert_eq!(
        dialogs.asked(),
        [driver::Asked::Save(PROFILE_EXTENSION.to_owned())],
        "« Exporter… » pressed, the dialogs were asked {:?}",
        dialogs.asked(),
    );
    let written = larissa_prefs::Profile::import(&DiskFiles, &destination).map(|read| read.name);
    assert_eq!(
        written.as_ref().ok().map(String::as_str),
        Some(WORKSHOP),
        "« Exporter… » with « {WORKSHOP} » in use, {} holds {written:?}",
        destination.display(),
    );
    let said = format!("Écrit dans {}", destination.display());
    assert!(
        says_in_the_preferences(&app, &said),
        "« Exporter… » done, the preferences do not say « {said} »: they read {:?}",
        texts_in_the_preferences(&app),
    );
}

#[test]
fn import_adds_the_profile_the_open_dialog_names() {
    let test = "import_adds_the_profile_the_open_dialog_names";
    let source = shared_folder(test).join(format!("chantier.{PROFILE_EXTENSION}"));
    let dialogs = driver::Dialogs::answering(None, Some(source.clone()));
    let mut app = driver::open_with_profiles_and_dialogs(
        test,
        &three_profiles(larissa_prefs::DEFAULT_PROFILE),
        &dialogs,
    );
    larissa_prefs::Profile::new(SITE, larissa_prefs::Settings::default())
        .export(&DiskFiles, &source)
        .expect("a profile someone shared, to import");
    driver::click_exactly(&mut app, "⚙ Préférences");

    press(&mut app, "Importer…");

    assert_eq!(
        dialogs.asked(),
        [driver::Asked::Open(vec![PROFILE_EXTENSION.to_owned()])],
        "« Importer… » pressed, the dialogs were asked {:?}",
        dialogs.asked(),
    );
    let names = saved_names(test);
    assert_eq!(
        names,
        [larissa_prefs::DEFAULT_PROFILE, WORKSHOP, OFFICE, SITE],
        "« Importer… » answered with « {SITE} », the profiles are {names:?}",
    );
    let said = format!("Profil « {SITE} » importé.");
    assert!(
        says_in_the_preferences(&app, &said),
        "« Importer… » done, the preferences do not say « {said} »: they read {:?}",
        texts_in_the_preferences(&app),
    );
}

#[test]
fn cancelling_either_dialog_changes_nothing_and_says_nothing() {
    let test = "cancelling_either_dialog_changes_nothing_and_says_nothing";
    let dialogs = driver::Dialogs::answering(None, None);
    let mut app = driver::open_with_profiles_and_dialogs(test, &three_profiles(WORKSHOP), &dialogs);
    driver::click_exactly(&mut app, "⚙ Préférences");
    let before = texts_in_the_preferences(&app);

    press(&mut app, "Exporter…");
    press(&mut app, "Importer…");

    let profile = PROFILE_EXTENSION.to_owned();
    assert_eq!(
        dialogs.asked(),
        [
            driver::Asked::Save(profile.clone()),
            driver::Asked::Open(vec![profile])
        ],
        "« Exporter… » then « Importer… » pressed, the dialogs were asked {:?}",
        dialogs.asked(),
    );
    let saved = driver::saved_profiles(test);
    let names = saved_names(test);
    assert!(
        names == [larissa_prefs::DEFAULT_PROFILE, WORKSHOP, OFFICE]
            && saved.active_name() == WORKSHOP,
        "both dialogs cancelled, the profiles are {names:?}, « {} » in use",
        saved.active_name(),
    );
    let shared = profiles_written_in(&shared_folder(test));
    assert!(
        shared.is_empty(),
        "both dialogs cancelled, a profile was written all the same: {shared:?}",
    );
    let after = texts_in_the_preferences(&app);
    assert_eq!(
        after, before,
        "both dialogs cancelled, what the preferences read changed",
    );
}

#[test]
fn the_preferences_open_1120_by_760_where_the_screen_holds_them() {
    let mut app = driver::open_on("the_preferences_open_1120_by_760", ROOMY);
    driver::click_exactly(&mut app, "⚙ Préférences");

    let window = the_window(&app);
    assert!(
        (window.width() - 1120.0).abs() <= FRAME && (window.height() - 760.0).abs() <= FRAME,
        "on a screen of {ROOMY:?}, the preferences open {:?}, where the design draws them \
         1120 × 760",
        window.size(),
    );
}

#[test]
fn the_preferences_shrink_to_fit_a_screen_smaller_than_they_are() {
    let mut app = driver::open_on("the_preferences_shrink_to_fit", CRAMPED);
    driver::click_exactly(&mut app, "⚙ Préférences");

    let screen = app.ctx.content_rect();
    let window = the_window(&app);
    assert!(
        screen.expand(FRAME).contains_rect(window),
        "on a screen of {screen:?}, the preferences span {window:?}, past its edges",
    );
    let cross = the_button(&app, "Fermer").map(|cross| cross.rect());
    assert!(
        cross.is_some_and(|cross| screen.contains_rect(cross)),
        "on a screen of {screen:?}, « Fermer » stands at {cross:?}, out of reach",
    );
}

#[test]
fn the_sections_draw_no_checkbox_and_no_selectable_label() {
    let mut still_drawn = Vec::new();

    for file in sources_of_the_sections() {
        let source = std::fs::read_to_string(&file).expect("a section's source reads");
        for (at, line) in source.lines().enumerate() {
            let code = line.split("//").next().unwrap_or_default();
            if OLD_CONTROLS.iter().any(|old| code.contains(old)) {
                let path = file
                    .strip_prefix(env!("CARGO_MANIFEST_DIR"))
                    .unwrap_or(&file);
                still_drawn.push(format!("{}:{}: {}", path.display(), at + 1, line.trim()));
            }
        }
    }

    assert!(
        still_drawn.is_empty(),
        "the sections still draw a control the redesign replaced — a checkbox is a switch \
         (C7), an exclusive choice a segmented selector (C6):\n{}",
        still_drawn.join("\n"),
    );
}

#[test]
fn each_switch_writes_the_field_its_checkbox_wrote() {
    let test = "each_switch_writes_the_field_its_checkbox_wrote";
    let mut app = the_preferences(test);
    let mut before = driver::saved_settings(test);
    let mut wrong = Vec::new();

    for switch in switches() {
        click_the_entry(&mut app, switch.page);
        click_the_control(&mut app, Role::CheckBox, switch.name, 0);

        let after = driver::saved_settings(test);
        if (switch.reads)(&after) == (switch.reads)(&before) {
            wrong.push(format!(
                "« {} » clicked, {} still reads {}",
                switch.name,
                switch.field,
                (switch.reads)(&after),
            ));
        }
        let mut only_its_field = before.clone();
        (switch.takes)(&mut only_its_field, &after);
        if only_its_field != after {
            wrong.push(format!(
                "« {} » clicked, something other than {} changed",
                switch.name, switch.field,
            ));
        }
        before = after;
    }

    assert!(
        wrong.is_empty(),
        "the switches of the preferences:\n{}",
        wrong.join("\n"),
    );
}

#[test]
fn each_choice_writes_the_field_its_selectable_label_wrote() {
    let test = "each_choice_writes_the_field_its_selectable_label_wrote";
    let mut app = preferences_with(test, &three_profiles(larissa_prefs::DEFAULT_PROFILE));
    let mut before = driver::saved_settings(test);
    let mut wrong = Vec::new();

    for choice in choices() {
        click_the_entry(&mut app, choice.page);
        for &(name, wanted) in choice.options {
            click_the_control(&mut app, Role::Button, name, choice.nth);

            let after = driver::saved_settings(test);
            let reads = (choice.reads)(&after);
            if reads != wanted {
                wrong.push(format!(
                    "« {name} » chosen, {} reads {reads}, where it reads {wanted}",
                    choice.field,
                ));
            }
            let mut only_its_field = before.clone();
            (choice.takes)(&mut only_its_field, &after);
            if only_its_field != after {
                wrong.push(format!(
                    "« {name} » chosen, something other than {} changed",
                    choice.field,
                ));
            }
            before = after;
        }
    }

    click_the_entry(&mut app, "Profils");
    for (name, key) in [
        (WORKSHOP, WORKSHOP),
        (OFFICE, OFFICE),
        (DEFAULT, larissa_prefs::DEFAULT_PROFILE),
    ] {
        click_the_control(&mut app, Role::Button, name, 0);
        let in_use = driver::saved_profiles(test).active_name().to_owned();
        if in_use != key {
            wrong.push(format!(
                "« {name} » chosen on the « Profils » page, the profile in use is {in_use:?}"
            ));
        }
    }

    assert!(
        wrong.is_empty(),
        "the choices of the preferences:\n{}",
        wrong.join("\n"),
    );
}

#[test]
fn the_notice_of_an_export_stands_in_view_above_a_long_page() {
    let test = "the_notice_of_an_export_stands_in_view";
    let destination = shared_folder(test).join(format!("atelier.{PROFILE_EXTENSION}"));
    let dialogs = driver::Dialogs::answering(Some(destination.clone()), None);
    let mut app = driver::open_with_profiles_and_dialogs(test, &three_profiles(WORKSHOP), &dialogs);
    driver::click_exactly(&mut app, "⚙ Préférences");
    on_a_page_taller_than_the_window(&mut app);

    press(&mut app, "Exporter…");

    assert_said_in_view_above_the_page(&app, &format!("Écrit dans {}", destination.display()));
}

#[test]
fn a_refused_import_says_so_in_view_above_a_long_page() {
    let test = "a_refused_import_says_so_in_view";
    let source = shared_folder(test).join(format!("draft.{PROFILE_EXTENSION}"));
    let dialogs = driver::Dialogs::answering(None, Some(source.clone()));
    let mut app = driver::open_with_profiles_and_dialogs(test, &three_profiles(WORKSHOP), &dialogs);
    std::fs::write(&source, "this is no profile").expect("a file that is no profile");
    driver::click_exactly(&mut app, "⚙ Préférences");
    on_a_page_taller_than_the_window(&mut app);

    press(&mut app, "Importer…");

    assert_said_in_view_above_the_page(&app, UNREADABLE);
    let names = saved_names(test);
    assert_eq!(
        names,
        [larissa_prefs::DEFAULT_PROFILE, WORKSHOP, OFFICE],
        "a file that is no profile imported, the profiles are {names:?}",
    );
}

#[test]
fn the_header_s_duplicate_ignores_a_name_typed_on_the_profiles_page() {
    let test = "the_header_s_duplicate_ignores_a_typed_name";
    let mut app = preferences_with(test, &three_profiles(WORKSHOP));
    driver::type_into(&mut app, NAME_FIELD, "Essai");
    click_the_entry(&mut app, "Navigation");

    press(&mut app, "Dupliquer");

    let names = saved_names(test);
    assert_eq!(
        names,
        [
            larissa_prefs::DEFAULT_PROFILE,
            WORKSHOP,
            OFFICE,
            "Atelier (copie)"
        ],
        "« Essai » typed on the « Profils » page, then the header's « Dupliquer » pressed \
         from « Navigation », the profiles are {names:?}",
    );
}

#[test]
fn a_shortcut_s_button_records_the_next_key_and_a_second_click_lets_it_go() {
    let test = "a_shortcut_s_button_records_the_next_key";
    let mut app = the_preferences(test);
    click_the_entry(&mut app, "Raccourcis");
    let bound = the_chord_of(&app, SELECT_ALL)
        .unwrap_or_else(|| panic!("« {SELECT_ALL} » shows no chord on its row"));

    click_the_chord_of(&mut app, SELECT_ALL);
    assert_eq!(
        (
            the_chord_of(&app, SELECT_ALL),
            is_recording(&app, SELECT_ALL)
        ),
        (Some(RECORDING.to_owned()), true),
        "the chord of « {SELECT_ALL} » clicked, its button does not wait for a key",
    );

    click_the_chord_of(&mut app, SELECT_ALL);
    assert_eq!(
        (
            the_chord_of(&app, SELECT_ALL),
            is_recording(&app, SELECT_ALL)
        ),
        (Some(bound.clone()), false),
        "clicked a second time, the button of « {SELECT_ALL} » does not let go and read \
         « {bound} » again",
    );

    click_the_chord_of(&mut app, SELECT_ALL);
    driver::press(&mut app, egui::Key::Q);
    assert_eq!(
        (
            the_chord_of(&app, SELECT_ALL),
            is_recording(&app, SELECT_ALL)
        ),
        (Some("Q".to_owned()), false),
        "Q pressed while « {SELECT_ALL} » waited for a key, its button does not read it",
    );
    let saved = driver::saved_settings(test)
        .shortcuts
        .chord_for(larissa_prefs::Command::SelectAll);
    assert_eq!(
        saved,
        Some(larissa_prefs::Chord::new(larissa_prefs::Key::Q)),
        "Q recorded for « {SELECT_ALL} », the profile binds it to {saved:?}",
    );
}

#[test]
fn the_navigation_s_entries_stand_190_points_wide_and_the_page_begins_past_210() {
    let app = the_preferences("the_navigation_s_entries_stand_190_points_wide");
    let window = the_window(&app);
    let entry = the_entry(&app, "Profils")
        .expect("the navigation lists « Profils »")
        .rect();

    assert!(
        entry.width() >= NAVIGATION - 2.0 * NAVIGATION_PADDING - FRAME,
        "« Profils » stands {} wide, where the navigation's 210 less its padding of 10 on \
         either side leaves 190",
        entry.width(),
    );
    let page = where_the_page_begins(&app, entry.top());
    let wanted = window.left() + NAVIGATION + PAGE_PADDING;
    assert!(
        (page - wanted).abs() <= PAGE_WITHIN,
        "the page's first widget starts at x = {page}, where the navigation's 210 and the \
         page's padding of 26 put it at x = {wanted}",
    );
}

#[test]
fn the_header_and_the_profiles_page_agree_on_an_unknown_profile_in_use() {
    let test = "the_header_and_the_profiles_page_agree";
    let mut app =
        driver::open_with_an_unknown_profile_in_use(test, &three_profiles(WORKSHOP), "Ghost");
    driver::click_exactly(&mut app, "⚙ Préférences");

    let listed = chosen_in_the_list(&app).filter(|shown| !shown.is_empty());
    let lit: Vec<String> = [DEFAULT, WORKSHOP, OFFICE]
        .into_iter()
        .filter(|name| {
            the_control(&app, Role::Button, name, 0)
                .is_some_and(|button| button.accesskit_node().toggled() == Some(Toggled::True))
        })
        .map(str::to_owned)
        .collect();
    let agree = match &listed {
        None => lit.is_empty(),
        Some(shown) => lit == [shown.clone()],
    };
    assert!(
        agree,
        "with a profile no one has written down as in use, the « Profil » list shows \
         {listed:?} and the « Profils » page lights {lit:?}",
    );
}

#[test]
fn the_profiles_page_duplicates_under_the_typed_name_or_as_a_copy() {
    let test = "the_profiles_page_duplicates";
    let mut app = preferences_with(test, &three_profiles(WORKSHOP));

    press(&mut app, "Dupliquer l'actif");
    driver::type_into(&mut app, NAME_FIELD, "Essai");
    press(&mut app, "Dupliquer l'actif");

    let names = saved_names(test);
    assert_eq!(
        names,
        [
            larissa_prefs::DEFAULT_PROFILE,
            WORKSHOP,
            OFFICE,
            "Atelier (copie)",
            "Essai"
        ],
        "« Dupliquer l'actif » pressed with no name typed, then with « Essai », the profiles \
         are {names:?}",
    );
}

#[test]
fn the_profiles_page_deletes_the_active_profile_but_never_the_default() {
    for (active, greyed, left) in [
        (
            larissa_prefs::DEFAULT_PROFILE,
            true,
            &[larissa_prefs::DEFAULT_PROFILE, WORKSHOP, OFFICE][..],
        ),
        (
            WORKSHOP,
            false,
            &[larissa_prefs::DEFAULT_PROFILE, OFFICE][..],
        ),
    ] {
        let test = format!("the_profiles_page_deletes_with_{active}");
        let mut app = preferences_with(&test, &three_profiles(active));

        let disabled = the_button(&app, "Supprimer l'actif")
            .map(|delete| delete.accesskit_node().is_disabled());
        assert_eq!(
            disabled,
            Some(greyed),
            "with « {} » in use, « Supprimer l'actif » is greyed: {disabled:?}",
            shown(active),
        );
        press(&mut app, "Supprimer l'actif");
        let names = saved_names(&test);
        assert_eq!(
            names,
            left,
            "« Supprimer l'actif » pressed with « {} » in use, the profiles are {names:?}",
            shown(active),
        );
    }
}

#[test]
fn resetting_everything_touches_only_the_active_profile_and_says_so() {
    let test = "resetting_everything_touches_only_the_active_profile";
    let mut set_apart = larissa_prefs::Settings::default();
    set_apart.viewport.grid_snap = !set_apart.viewport.grid_snap;
    let mut profiles = larissa_prefs::Profiles::default();
    *profiles.active_mut() = set_apart.clone();
    profiles.add(larissa_prefs::Profile::new(WORKSHOP, set_apart.clone()));
    let mut app = preferences_with(test, &profiles);

    press(&mut app, "↺ Tout remettre par défaut");

    let mut saved = driver::saved_profiles(test);
    assert!(
        saved.active_name() == WORKSHOP && *saved.active() == larissa_prefs::Settings::default(),
        "« Tout remettre par défaut » pressed with « {WORKSHOP} » in use, « {} » is in use \
         and does not hold the original values",
        saved.active_name(),
    );
    saved.switch_to(larissa_prefs::DEFAULT_PROFILE);
    assert!(
        *saved.active() == set_apart,
        "« Tout remettre par défaut » pressed with « {WORKSHOP} » in use, « {DEFAULT} » was \
         reset too",
    );
    let said = format!("Profil « {WORKSHOP} » remis à ses valeurs d'origine.");
    assert!(
        says_in_the_preferences(&app, &said),
        "the reset done, the preferences do not say « {said} »: they read {:?}",
        texts_in_the_preferences(&app),
    );
}

#[test]
fn the_profiles_page_exports_and_imports_through_a_typed_path() {
    let test = "the_profiles_page_exports_through_a_typed_path";
    let destination = shared_folder(test).join(format!("atelier.{PROFILE_EXTENSION}"));
    let mut app = preferences_with(test, &three_profiles(WORKSHOP));
    driver::type_into(&mut app, PATH_FIELD, &destination.display().to_string());

    press(&mut app, "Exporter");

    let written = larissa_prefs::Profile::import(&DiskFiles, &destination).map(|read| read.name);
    assert_eq!(
        written.as_ref().ok().map(String::as_str),
        Some(WORKSHOP),
        "« Exporter » with « {WORKSHOP} » in use, {} holds {written:?}",
        destination.display(),
    );
    let said = format!("Écrit dans {}", destination.display());
    assert!(
        says_in_the_preferences(&app, &said),
        "the export done, the preferences do not say « {said} »: they read {:?}",
        texts_in_the_preferences(&app),
    );

    let test = "the_profiles_page_imports_through_a_typed_path";
    let source = shared_folder(test).join(format!("chantier.{PROFILE_EXTENSION}"));
    let mut app = preferences_with(test, &three_profiles(larissa_prefs::DEFAULT_PROFILE));
    larissa_prefs::Profile::new(SITE, larissa_prefs::Settings::default())
        .export(&DiskFiles, &source)
        .expect("a profile someone shared, to import");
    driver::type_into(&mut app, PATH_FIELD, &source.display().to_string());

    press(&mut app, "Importer");

    let names = saved_names(test);
    assert_eq!(
        names,
        [larissa_prefs::DEFAULT_PROFILE, WORKSHOP, OFFICE, SITE],
        "« Importer » given the path of « {SITE} », the profiles are {names:?}",
    );
    let said = format!("Profil « {SITE} » importé.");
    assert!(
        says_in_the_preferences(&app, &said),
        "the import done, the preferences do not say « {said} »: they read {:?}",
        texts_in_the_preferences(&app),
    );
}

/// The fields of the « Profils » page, by what they wait for.
const NAME_FIELD: &str = "nom du profil";
const PATH_FIELD: &str = "chemin d'un fichier .caoprofile";

/// What the preferences say of a file that holds no profile.
const UNREADABLE: &str = "Le contenu de ce fichier de réglages n'a pas pu être traité.";

/// A command whose row the shortcuts' page lists, and what its button reads
/// while it waits for a key.
const SELECT_ALL: &str = "Tout sélectionner";
const RECORDING: &str = "… appuyez sur une touche";

/// The navigation's padding on either side, and the page's on its left, as
/// `docs/redesign/source/preferences.html` draws them; and how far the page's
/// first widget may stand from where they put it — a widget's own margin.
const NAVIGATION_PADDING: f32 = 10.0;
const PAGE_PADDING: f32 = 26.0;
const PAGE_WITHIN: f32 = 6.0;

/// Opens « Raccourcis », whose list runs far below the window's edge, and
/// checks it does: a message written at the foot of that page is out of view.
fn on_a_page_taller_than_the_window(app: &mut driver::App) {
    click_the_entry(app, "Raccourcis");
    let window = the_window(app);
    let lowest = in_the_preferences(app)
        .iter()
        .filter(|node| node.accesskit_node().bounding_box().is_some())
        .map(|node| node.rect().bottom())
        .fold(f32::MIN, f32::max);
    assert!(
        lowest > window.bottom(),
        "« Raccourcis » ends at y = {lowest}, inside the window ending at y = {}: it no \
         longer runs below it",
        window.bottom(),
    );
}

/// The preferences say `said` where it can be read: inside the window, and
/// above the navigation and the page — in or under the header, never at the
/// foot of a page that scrolls.
fn assert_said_in_view_above_the_page(app: &driver::App, said: &str) {
    let window = the_window(app);
    let navigation = the_entry(app, "Profils")
        .expect("the navigation lists « Profils »")
        .rect()
        .top();
    let at = in_the_preferences(app)
        .into_iter()
        .find(|node| {
            let read = node.accesskit_node();
            read.bounding_box().is_some()
                && read
                    .label()
                    .or_else(|| read.value())
                    .is_some_and(|text| text.contains(said))
        })
        .map(|node| node.rect())
        .unwrap_or_else(|| {
            panic!(
                "the preferences do not say « {said} »: they read {:?}",
                texts_in_the_preferences(app),
            )
        });
    assert!(
        window.contains_rect(at) && at.bottom() <= navigation + FRAME,
        "« {said} » stands at {at:?}: out of the window {window:?}, or below the top of the \
         navigation and the page, y = {navigation}",
    );
}

/// The leftmost edge of what the open page shows, below the header and past
/// the navigation's entries: what is laid inside the window from the top of
/// the navigation down, but the entries and the window's own resize handles.
fn where_the_page_begins(app: &driver::App, navigation: f32) -> f32 {
    in_the_preferences(app)
        .iter()
        .filter(|node| {
            let read = node.accesskit_node();
            read.bounding_box().is_some()
                && read.role() != Role::Splitter
                && !SECTIONS
                    .iter()
                    .any(|(section, _)| read.label().as_deref() == Some(section))
        })
        .map(|node| node.rect())
        .filter(|rect| rect.top() >= navigation)
        .map(|rect| rect.left())
        .fold(f32::MAX, f32::min)
}

/// The button on the row of `command` in the shortcuts' page, between its name
/// and « Retirer »: what it reads.
fn the_chord_of(app: &driver::App, command: &str) -> Option<String> {
    the_chord_button(app, command).and_then(|button| button.accesskit_node().label())
}

fn is_recording(app: &driver::App, command: &str) -> bool {
    the_chord_button(app, command)
        .is_some_and(|button| button.accesskit_node().toggled() == Some(Toggled::True))
}

fn click_the_chord_of(app: &mut driver::App, command: &str) {
    the_chord_button(app, command)
        .unwrap_or_else(|| panic!("« {command} » has no chord button on its row"))
        .scroll_to_me();
    app.run();
    the_chord_button(app, command)
        .expect("the chord button just brought into view")
        .click_accesskit();
    app.run();
}

fn the_chord_button<'tree>(
    app: &'tree driver::App,
    command: &str,
) -> Option<egui_kittest::Node<'tree>> {
    let nodes = in_the_preferences(app);
    let name = nodes
        .iter()
        .find(|node| {
            let read = node.accesskit_node();
            read.bounding_box().is_some()
                && read.label().or_else(|| read.value()).as_deref() == Some(command)
        })?
        .rect();
    nodes
        .into_iter()
        .filter(|node| {
            let read = node.accesskit_node();
            read.role() == Role::Button
                && read.bounding_box().is_some()
                && read.label().as_deref() != Some("Retirer")
        })
        .filter(|button| {
            let rect = button.rect();
            (rect.center().y - name.center().y).abs() < ON_THE_ROW && rect.left() >= name.right()
        })
        .min_by(|one, other| one.rect().left().total_cmp(&other.rect().left()))
}

/// How far apart two centres may stand and still be on one row, in points.
const ON_THE_ROW: f32 = 4.0;

/// A screen with room for the preferences at their full size, and one without.
const ROOMY: egui::Vec2 = egui::vec2(1600.0, 1000.0);
const CRAMPED: egui::Vec2 = egui::vec2(900.0, 600.0);

/// What drew a setting before the redesign: a checkbox, and the labels and
/// radio buttons an exclusive choice was made of. `selectable(` catches
/// `Button::selectable`, and `toggle_value(` and `SelectableLabel` are egui's
/// selectable label under two more names, which no section may reach for
/// either — the key being recorded among them.
const OLD_CONTROLS: [&str; 9] = [
    "checkbox(",
    "Checkbox::new(",
    "selectable_label(",
    "selectable_value(",
    "SelectableLabel",
    "selectable(",
    "toggle_value(",
    "radio_value(",
    "radio(",
];

/// Every source of the preferences' screen but tests — the toolbar's
/// included since #747 redrew it.
fn sources_of_the_sections() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/screens/settings");
    let mut found = Vec::new();
    let mut pending = vec![root];
    while let Some(folder) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for path in entries.flatten().map(|entry| entry.path()) {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            if name == "tests.rs" || name == "tests" {
                continue;
            }
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// A setting turned on and off, as the user finds it and as the profile keeps
/// it: the field it reads, and how to take that field alone from another
/// profile.
struct Switch {
    page: &'static str,
    name: &'static str,
    field: &'static str,
    reads: fn(&larissa_prefs::Settings) -> bool,
    takes: fn(&mut larissa_prefs::Settings, &larissa_prefs::Settings),
}

fn switches() -> [Switch; 5] {
    [
        Switch {
            page: "Vue 3D",
            name: "Aimantation sur la grille",
            field: "viewport.grid_snap",
            reads: |settings| settings.viewport.grid_snap,
            takes: |settings, from| settings.viewport.grid_snap = from.viewport.grid_snap,
        },
        Switch {
            page: "Vue 3D",
            name: "Afficher la barre d'échelle",
            field: "viewport.ruler_visible",
            reads: |settings| settings.viewport.ruler_visible,
            takes: |settings, from| settings.viewport.ruler_visible = from.viewport.ruler_visible,
        },
        Switch {
            page: "Vue 3D",
            name: "Composantes d'une distance",
            field: "viewport.measure_components",
            reads: |settings| settings.viewport.measure_components,
            takes: |settings, from| {
                settings.viewport.measure_components = from.viewport.measure_components;
            },
        },
        Switch {
            page: "Esquisse",
            name: "Poser une règle pour 0°, 90° et 180°",
            field: "sketching.exact_angles_lay_rules",
            reads: |settings| settings.sketching.exact_angles_lay_rules,
            takes: |settings, from| {
                settings.sketching.exact_angles_lay_rules = from.sketching.exact_angles_lay_rules
            },
        },
        Switch {
            page: "Navigation",
            name: "Le pincement zoome",
            field: "viewport.trackpad.pinch_zooms",
            reads: |settings| settings.viewport.trackpad.pinch_zooms,
            takes: |settings, from| {
                settings.viewport.trackpad.pinch_zooms = from.viewport.trackpad.pinch_zooms
            },
        },
        Switch {
            page: "Apparence",
            name: "Rouvrir à la dernière taille",
            field: "reopen_at_last_size",
            reads: |settings| settings.reopen_at_last_size,
            takes: |settings, from| settings.reopen_at_last_size = from.reopen_at_last_size,
        },
    ]
}

/// One exclusive choice: the page it is on, which of the page's groups whose
/// options share their names it is — the first drawn is 0 — the field it
/// writes, read as text, and each option with what the field reads once it is
/// chosen.
struct Choice {
    page: &'static str,
    nth: usize,
    field: &'static str,
    reads: fn(&larissa_prefs::Settings) -> String,
    takes: fn(&mut larissa_prefs::Settings, &larissa_prefs::Settings),
    options: &'static [(&'static str, &'static str)],
}

const GESTURES: &[(&str, &str)] = &[
    ("Orbiter", "Orbit"),
    ("Zoomer", "Zoom"),
    ("Rien", "Ignore"),
    ("Déplacer", "Pan"),
];

const KINDS: &[(&str, &str)] = &[
    ("Dégradé linéaire", "Linear"),
    ("Dégradé radial", "Radial"),
    ("Uni", "Solid"),
];

const CORNERS: &[(&str, &str)] = &[
    ("↖", "TopLeft"),
    ("↗", "TopRight"),
    ("↘", "BottomRight"),
    ("↙", "BottomLeft"),
];

fn choices() -> [Choice; 9] {
    [
        Choice {
            page: "Vue 3D",
            nth: 0,
            field: "viewport.cube_corner",
            reads: |settings| format!("{:?}", settings.viewport.cube_corner),
            takes: |settings, from| settings.viewport.cube_corner = from.viewport.cube_corner,
            options: CORNERS,
        },
        Choice {
            page: "Vue 3D",
            nth: 1,
            field: "viewport.ruler_corner",
            reads: |settings| format!("{:?}", settings.viewport.ruler_corner),
            takes: |settings, from| settings.viewport.ruler_corner = from.viewport.ruler_corner,
            options: CORNERS,
        },
        Choice {
            page: "Vue 3D",
            nth: 0,
            field: "viewport.unit",
            reads: |settings| format!("{:?}", settings.viewport.unit),
            takes: |settings, from| settings.viewport.unit = from.viewport.unit,
            options: &[
                ("µm", "Fixed(Micrometer)"),
                ("mm", "Fixed(Millimeter)"),
                ("cm", "Fixed(Centimeter)"),
                ("m", "Fixed(Meter)"),
                ("km", "Fixed(Kilometer)"),
                ("Auto", "Auto"),
            ],
        },
        Choice {
            page: "Navigation",
            nth: 0,
            field: "viewport.navigation",
            reads: |settings| format!("{:?}", settings.viewport.navigation),
            takes: |settings, from| settings.viewport.navigation = from.viewport.navigation,
            options: &[
                ("SolidWorks", "SolidWorks"),
                ("Blender", "Blender"),
                ("Fusion 360", "Fusion360"),
            ],
        },
        Choice {
            page: "Navigation",
            nth: 0,
            field: "viewport.trackpad.scroll",
            reads: |settings| format!("{:?}", settings.viewport.trackpad.scroll),
            takes: |settings, from| {
                settings.viewport.trackpad.scroll = from.viewport.trackpad.scroll
            },
            options: GESTURES,
        },
        Choice {
            page: "Navigation",
            nth: 1,
            field: "viewport.trackpad.shift_scroll",
            reads: |settings| format!("{:?}", settings.viewport.trackpad.shift_scroll),
            takes: |settings, from| {
                settings.viewport.trackpad.shift_scroll = from.viewport.trackpad.shift_scroll
            },
            options: GESTURES,
        },
        Choice {
            page: "Apparence",
            nth: 0,
            field: "theme.background",
            reads: |settings| kind_of(&settings.theme.background).to_owned(),
            takes: |settings, from| settings.theme.background = from.theme.background.clone(),
            options: KINDS,
        },
        Choice {
            page: "Apparence",
            nth: 1,
            field: "theme.sketch_background",
            reads: |settings| kind_of(&settings.theme.sketch_background).to_owned(),
            takes: |settings, from| {
                settings.theme.sketch_background = from.theme.sketch_background.clone()
            },
            options: KINDS,
        },
        Choice {
            page: "Raccourcis",
            nth: 0,
            field: "shortcuts.let_go",
            reads: |settings| format!("{:?}", settings.shortcuts.let_go),
            takes: |settings, from| settings.shortcuts.let_go = from.shortcuts.let_go,
            options: &[("Maj", "Shift"), ("Alt", "Alt"), ("Cmd", "Command")],
        },
    ]
}

fn kind_of(background: &larissa_prefs::Background) -> &'static str {
    match background {
        larissa_prefs::Background::Solid(_) => "Solid",
        larissa_prefs::Background::Linear { .. } => "Linear",
        larissa_prefs::Background::Radial { .. } => "Radial",
    }
}

/// Brings the `nth` control of the preferences of that role and exactly that
/// name into view, and clicks it as a screen reader would: the page scrolls,
/// and much of it stands below the window's edge.
fn click_the_control(app: &mut driver::App, role: Role, name: &str, nth: usize) {
    the_control(app, role, name, nth)
        .unwrap_or_else(|| {
            panic!(
                "the preferences hold no {role:?} « {name} » number {nth}; they name {:?}",
                names_in_the_preferences(app),
            )
        })
        .scroll_to_me();
    app.run();
    the_control(app, role, name, nth)
        .expect("the control just brought into view")
        .click_accesskit();
    app.run();
}

fn the_control<'tree>(
    app: &'tree driver::App,
    role: Role,
    name: &str,
    nth: usize,
) -> Option<egui_kittest::Node<'tree>> {
    in_the_preferences(app)
        .into_iter()
        .filter(|node| {
            let read = node.accesskit_node();
            read.role() == role && read.label().as_deref() == Some(name)
        })
        .nth(nth)
}

/// What the « Par défaut » profile is called on screen; its key is `default`.
const DEFAULT: &str = "Par défaut";
const WORKSHOP: &str = "Atelier";
const OFFICE: &str = "Bureau";
/// A profile someone else made, which only an import brings in.
const SITE: &str = "Chantier";

/// How far from the window's side the header's two ends may stand, in points:
/// the mockup's padding of 18, with room for the window's frame.
const EDGE: f32 = 40.0;

/// « Atelier » and « Bureau » beside « Par défaut », `active` in use.
fn three_profiles(active: &str) -> larissa_prefs::Profiles {
    let mut profiles = larissa_prefs::Profiles::default();
    for name in [WORKSHOP, OFFICE] {
        profiles.add(larissa_prefs::Profile::new(
            name,
            larissa_prefs::Settings::default(),
        ));
    }
    profiles.switch_to(active);
    profiles
}

fn shown(profile: &str) -> &str {
    if profile == larissa_prefs::DEFAULT_PROFILE {
        DEFAULT
    } else {
        profile
    }
}

fn saved_names(test: &str) -> Vec<String> {
    driver::saved_profiles(test)
        .names()
        .map(str::to_owned)
        .collect()
}

/// The application on its home screen, the preferences opened from there.
fn the_preferences(test: &str) -> driver::App {
    let mut app = driver::open(test);
    driver::click_exactly(&mut app, "⚙ Préférences");
    app
}

/// The same, with these profiles saved before the application opened.
fn preferences_with(test: &str, profiles: &larissa_prefs::Profiles) -> driver::App {
    let mut app = driver::open_with_profiles(test, profiles);
    driver::click_exactly(&mut app, "⚙ Préférences");
    app
}

fn the_window_if_open(app: &driver::App) -> Option<egui_kittest::Node<'_>> {
    app.query_all_by_role(Role::Window)
        .find(|node| node.accesskit_node().label().as_deref() == Some("Préférences"))
}

fn the_window_node(app: &driver::App) -> egui_kittest::Node<'_> {
    the_window_if_open(app).unwrap_or_else(|| {
        panic!(
            "no window is named « Préférences »; the screen names {:?}",
            driver::on_screen(app),
        )
    })
}

fn the_window(app: &driver::App) -> egui::Rect {
    the_window_node(app).rect()
}

/// Every node egui laid inside the preferences window.
fn in_the_preferences(app: &driver::App) -> Vec<egui_kittest::Node<'_>> {
    the_window_node(app).children_recursive().collect()
}

/// Every text of the preferences, as a name or as a label's value — the
/// notice under the page is a label's.
fn texts_in_the_preferences(app: &driver::App) -> Vec<String> {
    in_the_preferences(app)
        .iter()
        .filter_map(|node| {
            let read = node.accesskit_node();
            read.label().or_else(|| read.value())
        })
        .collect()
}

fn says_in_the_preferences(app: &driver::App, said: &str) -> bool {
    texts_in_the_preferences(app)
        .iter()
        .any(|text| text.contains(said))
}

/// The folder a profile is shared through in `test`: its documents, which the
/// driver makes afresh each run.
fn shared_folder(test: &str) -> PathBuf {
    driver::locations_of(test)
        .documents
        .expect("the driver gives every test a documents folder")
}

/// The profiles written in `folder`, by the file's extension.
fn profiles_written_in(folder: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| {
                    path.extension()
                        .is_some_and(|extension| extension == PROFILE_EXTENSION)
                })
                .collect()
        })
        .unwrap_or_default()
}

fn names_in_the_preferences(app: &driver::App) -> Vec<String> {
    in_the_preferences(app)
        .iter()
        .filter_map(|node| node.accesskit_node().label())
        .collect()
}

/// Where a text of the window reads exactly « Préférences ».
fn the_title(app: &driver::App) -> Option<egui::Rect> {
    in_the_preferences(app)
        .into_iter()
        .find(|node| {
            let read = node.accesskit_node();
            read.label().or_else(|| read.value()).as_deref() == Some("Préférences")
        })
        .map(|node| node.rect())
}

fn the_profile_list(app: &driver::App) -> Option<egui_kittest::Node<'_>> {
    in_the_preferences(app).into_iter().find(|node| {
        let read = node.accesskit_node();
        read.role() == Role::ComboBox && read.label().as_deref() == Some("Profil")
    })
}

fn chosen_in_the_list(app: &driver::App) -> Option<String> {
    the_profile_list(app)
        .unwrap_or_else(|| {
            panic!(
                "the preferences hold no « Profil » list; they name {:?}",
                names_in_the_preferences(app),
            )
        })
        .accesskit_node()
        .value()
}

/// Opens the « Profil » list and takes `name` from it: the one button of the
/// screen so named, which asks for the « Profils » page to be closed.
fn choose_in_the_list(app: &mut driver::App, name: &str) {
    the_profile_list(app)
        .unwrap_or_else(|| panic!("the preferences hold no « Profil » list"))
        .click();
    app.run();
    {
        let offered: Vec<egui_kittest::Node<'_>> = app
            .query_all_by_role(Role::Button)
            .filter(|node| node.accesskit_node().label().as_deref() == Some(name))
            .collect();
        assert_eq!(
            offered.len(),
            1,
            "the open « Profil » list offers {} buttons « {name} »; the screen names {:?}",
            offered.len(),
            driver::on_screen(app),
        );
        offered[0].click();
    }
    app.run();
}

/// Presses the one button of the preferences named exactly so.
fn press(app: &mut driver::App, named: &str) {
    the_button(app, named)
        .unwrap_or_else(|| {
            panic!(
                "the preferences hold no « {named} »; they name {:?}",
                names_in_the_preferences(app),
            )
        })
        .click();
    app.run();
}

/// The one button of the preferences named exactly so, wherever it stands in
/// them.
fn the_button<'tree>(app: &'tree driver::App, named: &str) -> Option<egui_kittest::Node<'tree>> {
    let mut so_named = in_the_preferences(app).into_iter().filter(|node| {
        let read = node.accesskit_node();
        read.role() == Role::Button && read.label().as_deref() == Some(named)
    });
    let button = so_named.next();
    assert!(
        so_named.next().is_none(),
        "the preferences hold more than one button named « {named} »",
    );
    button
}

/// The one button named exactly as the section is within the navigation: the
/// window's first 210 points, give or take its frame.
fn the_entry<'tree>(app: &'tree driver::App, section: &str) -> Option<egui_kittest::Node<'tree>> {
    let window = the_window(app);
    let strip = egui::Rect::from_x_y_ranges(
        window.left() - FRAME..=window.left() + NAVIGATION + FRAME,
        window.y_range(),
    );
    let mut named =
        in_the_window_named(app, section).filter(|node| strip.contains_rect(node.rect()));
    let entry = named.next();
    assert!(
        named.next().is_none(),
        "the navigation holds more than one button named « {section} »",
    );
    entry
}

/// Where every button of the window named exactly as the section is stands.
fn buttons_named(app: &driver::App, section: &str) -> Vec<egui::Rect> {
    in_the_window_named(app, section)
        .map(|node| node.rect())
        .collect()
}

fn in_the_window_named<'tree>(
    app: &'tree driver::App,
    section: &str,
) -> impl Iterator<Item = egui_kittest::Node<'tree>> {
    let window = the_window(app).expand(FRAME);
    app.get_all_by_role(Role::Button).filter(move |node| {
        node.accesskit_node().label().as_deref() == Some(section)
            && window.contains_rect(node.rect())
    })
}

fn is_lit(app: &driver::App, section: &str) -> bool {
    the_entry(app, section)
        .is_some_and(|entry| entry.accesskit_node().toggled() == Some(Toggled::True))
}

fn click_the_entry(app: &mut driver::App, section: &str) {
    the_entry(app, section)
        .unwrap_or_else(|| {
            panic!(
                "the navigation has no « {section} »; the screen names {:?}",
                driver::on_screen(app),
            )
        })
        .click();
    app.run();
}

/// The switch that turns the check for a newer version off, the
/// installation's rather than a profile's.
const CHECK_FOR_A_NEWER_VERSION: &str = "Chercher une nouvelle version au démarrage";

/// Whether the check for a newer version's switch reads on, the preferences
/// open on the page that holds it.
fn the_version_check_reads_on(app: &driver::App) -> bool {
    the_control(app, Role::CheckBox, CHECK_FOR_A_NEWER_VERSION, 0)
        .unwrap_or_else(|| {
            panic!(
                "the preferences hold no « {CHECK_FOR_A_NEWER_VERSION} » switch; they name {:?}",
                names_in_the_preferences(app),
            )
        })
        .accesskit_node()
        .toggled()
        == Some(egui::accesskit::Toggled::True)
}

#[test]
fn the_version_check_s_switch_writes_the_installation_s_check_and_no_profile() {
    let test = "the_version_check_s_switch_writes_the_installation_s_check";
    let mut app = the_preferences(test);
    click_the_entry(&mut app, "Apparence");
    let before = driver::saved_profiles(test);
    assert!(
        the_version_check_reads_on(&app),
        "a new installation shows « {CHECK_FOR_A_NEWER_VERSION} » off",
    );

    click_the_control(&mut app, Role::CheckBox, CHECK_FOR_A_NEWER_VERSION, 0);

    let after = driver::saved_profiles(test);
    assert!(
        !the_version_check_reads_on(&app),
        "« {CHECK_FOR_A_NEWER_VERSION} » clicked, it still reads on",
    );
    assert!(
        !after.check_for_newer_version,
        "« {CHECK_FOR_A_NEWER_VERSION} » clicked, the installation's settings still check",
    );
    assert_eq!(
        after.active(),
        before.active(),
        "« {CHECK_FOR_A_NEWER_VERSION} » clicked, the profile in use changed",
    );
}

#[test]
fn choosing_another_profile_in_the_header_leaves_the_version_check_off() {
    let test = "choosing_another_profile_in_the_header_leaves_the_version_check_off";
    let mut profiles = three_profiles(larissa_prefs::DEFAULT_PROFILE);
    profiles.check_for_newer_version = false;
    let mut app = preferences_with(test, &profiles);
    click_the_entry(&mut app, "Apparence");
    assert!(
        !the_version_check_reads_on(&app),
        "the check switched off, « {CHECK_FOR_A_NEWER_VERSION} » reads on",
    );

    choose_in_the_list(&mut app, WORKSHOP);

    let saved = driver::saved_profiles(test);
    assert_eq!(
        saved.active_name(),
        WORKSHOP,
        "« {WORKSHOP} » chosen in the list is not the profile in use",
    );
    assert!(
        !the_version_check_reads_on(&app),
        "« {WORKSHOP} » chosen in the list, « {CHECK_FOR_A_NEWER_VERSION} » reads on again",
    );
    assert!(
        !saved.check_for_newer_version,
        "« {WORKSHOP} » chosen in the list, the installation's settings check again",
    );
}
