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
//!   radius is looked at, in the last bullet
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
//!   the sections' source; which control took each place is looked at, in the
//!   last bullet
//! - No setting changes name, value or scope: the same fields of `Profile` are
//!   written in the same places —
//!   `each_switch_writes_the_field_its_checkbox_wrote`,
//!   `each_choice_writes_the_field_its_selectable_label_wrote`, both written
//!   against the checkboxes and labels of today and passing before the change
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

mod driver;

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

/// The application on its home screen, the preferences opened from there.
fn the_preferences(test: &str) -> driver::App {
    let mut app = driver::open(test);
    driver::click_exactly(&mut app, "⚙ Préférences");
    app
}

fn the_window(app: &driver::App) -> egui::Rect {
    app.get_all_by_role(Role::Window)
        .find(|node| node.accesskit_node().label().as_deref() == Some("Préférences"))
        .map(|node| node.rect())
        .unwrap_or_else(|| {
            panic!(
                "no window is named « Préférences »; the screen names {:?}",
                driver::on_screen(app),
            )
        })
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
