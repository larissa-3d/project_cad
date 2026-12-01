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
//!   `the_cross_closes_the_preferences`; the icon is drawn and not announced,
//!   so it is looked at, in the last bullet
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
//!   knows no `cao_*` crate — no test: in this file; `ui` is private to
//!   `cao_app`, so the switch is held beside it, by
//!   `a_switch_stands_30_by_18_with_a_round_knob_of_12` and the three after it
//!   in `crates/app/src/ui/switch/tests.rs`, under its own block
//! - In the six sections not mocked, every checkbox becomes a switch, every
//!   exclusive choice drawn with `selectable_label` becomes a segmented
//!   selector (C6), and every tree-shaped list uses the tree rows (C10) —
//!   `the_six_sections_draw_no_checkbox_and_no_selectable_label`, which reads
//!   the sections' source for `checkbox(`, `selectable_label(` and the other
//!   ways egui draws either; which control took each place is looked at, in
//!   the last bullet. Decided when the work opened: the toolbar's section is
//!   left out, #747 redrawing it; the « Profils » page's profiles are an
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
//!   test: in this file; held for the whole of `cao_app` by
//!   `a_colour_of_the_shell_is_written_in_its_theme_and_nowhere_else`, in
//!   `crates/app/tests/architecture.rs`
//! - no test: the 1120 × 760 window, the amber, the line, the greyed
//!   « Supprimer » and the new controls are looked at in « To try it ». What is
//!   tested with no window: the navigation state (the active section), the
//!   header's profile actions, the language key of each section, and the
//!   presence of the seven icons. Read here as: the size and the greyed state
//!   are also announced, so they are held above as well; the radius and the
//!   header's icon are looked at with the rest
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

mod driver;

use std::path::{Path, PathBuf};

use cao_app::adapters::files::DiskFiles;
use cao_prefs::PROFILE_EXTENSION;
use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::{NodeT, Queryable};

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
    ("Barre d'outils", "Barre par défaut"),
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
    let mut app = preferences_with(test, &three_profiles(cao_prefs::DEFAULT_PROFILE));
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
    for (active, greyed) in [(cao_prefs::DEFAULT_PROFILE, true), (WORKSHOP, false)] {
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
        [cao_prefs::DEFAULT_PROFILE, OFFICE],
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
            cao_prefs::DEFAULT_PROFILE,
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
    let written = cao_prefs::Profile::import(&DiskFiles, &destination).map(|read| read.name);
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
        &three_profiles(cao_prefs::DEFAULT_PROFILE),
        &dialogs,
    );
    cao_prefs::Profile::new(SITE, cao_prefs::Settings::default())
        .export(&DiskFiles, &source)
        .expect("a profile someone shared, to import");
    driver::click_exactly(&mut app, "⚙ Préférences");

    press(&mut app, "Importer…");

    assert_eq!(
        dialogs.asked(),
        [driver::Asked::Open(PROFILE_EXTENSION.to_owned())],
        "« Importer… » pressed, the dialogs were asked {:?}",
        dialogs.asked(),
    );
    let names = saved_names(test);
    assert_eq!(
        names,
        [cao_prefs::DEFAULT_PROFILE, WORKSHOP, OFFICE, SITE],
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
            driver::Asked::Open(profile)
        ],
        "« Exporter… » then « Importer… » pressed, the dialogs were asked {:?}",
        dialogs.asked(),
    );
    let saved = driver::saved_profiles(test);
    let names = saved_names(test);
    assert!(
        names == [cao_prefs::DEFAULT_PROFILE, WORKSHOP, OFFICE] && saved.active_name() == WORKSHOP,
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
fn the_six_sections_draw_no_checkbox_and_no_selectable_label() {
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
    let mut app = preferences_with(test, &three_profiles(cao_prefs::DEFAULT_PROFILE));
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
        (DEFAULT, cao_prefs::DEFAULT_PROFILE),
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

/// A screen with room for the preferences at their full size, and one without.
const ROOMY: egui::Vec2 = egui::vec2(1600.0, 1000.0);
const CRAMPED: egui::Vec2 = egui::vec2(900.0, 600.0);

/// What drew a setting before the redesign: a checkbox, and the labels and
/// radio buttons an exclusive choice was made of — `Button::selectable` being
/// `selectable_label` under another name.
const OLD_CONTROLS: [&str; 7] = [
    "checkbox(",
    "Checkbox::new(",
    "selectable_label(",
    "selectable_value(",
    "radio_value(",
    "radio(",
    "Button::selectable(",
];

/// Every source of the preferences' screen but the toolbar's, which #747
/// redraws, and but tests.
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
            if name.starts_with("toolbar") || name == "tests.rs" || name == "tests" {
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
    reads: fn(&cao_prefs::Settings) -> bool,
    takes: fn(&mut cao_prefs::Settings, &cao_prefs::Settings),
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
    reads: fn(&cao_prefs::Settings) -> String,
    takes: fn(&mut cao_prefs::Settings, &cao_prefs::Settings),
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

fn kind_of(background: &cao_prefs::Background) -> &'static str {
    match background {
        cao_prefs::Background::Solid(_) => "Solid",
        cao_prefs::Background::Linear { .. } => "Linear",
        cao_prefs::Background::Radial { .. } => "Radial",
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
fn three_profiles(active: &str) -> cao_prefs::Profiles {
    let mut profiles = cao_prefs::Profiles::default();
    for name in [WORKSHOP, OFFICE] {
        profiles.add(cao_prefs::Profile::new(
            name,
            cao_prefs::Settings::default(),
        ));
    }
    profiles.switch_to(active);
    profiles
}

fn shown(profile: &str) -> &str {
    if profile == cao_prefs::DEFAULT_PROFILE {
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
fn preferences_with(test: &str, profiles: &cao_prefs::Profiles) -> driver::App {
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
