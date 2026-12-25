//! The part tree lists a circular pattern once, with its copies under it, and
//! reopens its panel from that entry: the tree's slice of #931, driven through
//! the whole application as a user acts. The canvas half is in
//! `crates/app/tests/a_circular_pattern_is_reopened.rs`; the history line is in
//! `crates/app/src/screens/part_tree/state/tests/history.rs`.
//!
//! Closes #931.
//! - Double-clicking the pattern's entry in the part tree reopens the panel of
//!   four steps on the pattern's own values, the sketch being edited already,
//!   or entering it first from outside —
//!   `a_double_click_on_the_entry_reopens_the_panel_on_the_pattern_s_values`,
//!   `a_double_click_on_the_entry_from_outside_the_sketch_enters_it_first`
//!   and from the entry of another pattern, the panel being open on one, the
//!   keyboard goes to the count of the one opened, at once —
//!   `a_double_click_on_another_pattern_s_entry_gives_the_keyboard_to_its_count`
//! - The part tree lists the pattern once, as « Réseau circulaire », with its
//!   copies under it and no longer beside the original, the original and the
//!   free traits staying where they are —
//!   `the_tree_lists_the_pattern_once_with_its_copies_under_it_and_none_beside_the_original`;
//!   it folds and unfolds as the other headings do —
//!   `the_entry_folds_and_unfolds_like_the_other_headings`; two patterns of one
//!   sketch give two entries — `two_patterns_of_one_sketch_give_two_entries`;
//!   after a change of count the entry lists the copies that stand —
//!   `after_a_change_of_count_the_entry_lists_the_copies_that_stand`; a copy
//!   deleted is not listed, and one undo gives its row back —
//!   `a_deleted_copy_is_not_listed_and_one_undo_gives_its_row_back`,
//!   `reducing_the_count_takes_the_rows_away_and_one_undo_gives_them_back`; a
//!   click on a copy's row does what it does on a loose row —
//!   `a_click_on_a_copy_s_row_selects_it_as_it_does_a_loose_trait`
//! - The mirror and the rectangular pattern keep their loose copies — no test:
//!   held by `a_mirror_and_a_rectangular_pattern_list_their_copies_among_the_strokes`
//!   in `crates/app/src/screens/part_tree/state/tests/copies.rs`
//! - The history line of the pattern, its count of actions and going back to
//!   it — no test: held by `crates/app/src/screens/part_tree/state/tests/history.rs`
//! - Reopening and validating, the preview, the message — no test: held by
//!   `crates/app/tests/a_circular_pattern_is_reopened.rs`

mod driver;

use egui_kittest::kittest::NodeT;
use glam::DVec2;

const WIDE: egui::Vec2 = egui::vec2(1920.0, 800.0);

const ENTRY: &str = "Réseau circulaire";

const CENTRE: DVec2 = DVec2::new(50.0, 50.0);
const FREE_FROM: DVec2 = DVec2::new(162.5, 0.0);
const FREE_TO: DVec2 = DVec2::new(162.5, 50.0);
const ON_THE_FREE_TRAIT: DVec2 = DVec2::new(162.5, 25.0);

/// A fifth of the way along the original, from the end that is not the
/// centre's side, turned about the centre by this many degrees
/// counter-clockwise: a point of the copy laid that far round.
fn on_the_copy_turned(degrees: f64) -> DVec2 {
    let along = DVec2::new(-42.5, 12.5);
    let (sin, cos) = degrees.to_radians().sin_cos();
    CENTRE + DVec2::new(along.x * cos - along.y * sin, along.x * sin + along.y * cos)
}

fn lay_a_pattern_of(app: &mut driver::App, at: DVec2, count: &str, step: &str) {
    driver::click(app, "Sélection (S)");
    driver::click_the_ribbon_button_named(app, ENTRY);
    driver::click_at_sketch_point(app, at);
    driver::press(app, egui::Key::Enter);
    driver::click_at_sketch_point(app, CENTRE);
    driver::type_over(app, "4", count);
    driver::type_over(app, "90", step);
    driver::click(app, "Valider");
    driver::press(app, egui::Key::Escape);
    driver::click(app, "Sélection (S)");
}

/// A new part, a trait, a point for the centre, and a circular pattern of the
/// trait: the panel closed, the sketch open.
fn a_pattern_laid(test: &str, count: &str, step: &str) -> driver::App {
    let mut app = driver::open_with(test, WIDE, larissa_prefs::Settings::default());
    driver::create_a_part(&mut app, "Platine");
    driver::click(&mut app, "Nouvelle esquisse");
    driver::click_at_world_point(&mut app, driver::ON_THE_YZ_PLANE);
    driver::draw_a_segment(&mut app);
    driver::click(&mut app, "Point (P)");
    driver::click_at_sketch_point(&mut app, CENTRE);
    driver::press(&mut app, egui::Key::Escape);
    driver::click(&mut app, "Sélection (S)");
    driver::click_the_ribbon_button_named(&mut app, ENTRY);
    driver::click_at_sketch_point(&mut app, driver::ON_THE_SEGMENT);
    driver::press(&mut app, egui::Key::Enter);
    driver::click_at_sketch_point(&mut app, CENTRE);
    driver::type_over(&mut app, "4", count);
    driver::type_over(&mut app, "90", step);
    driver::click(&mut app, "Valider");
    driver::press(&mut app, egui::Key::Escape);
    driver::click(&mut app, "Sélection (S)");
    assert!(
        !panel_is_open(&app),
        "the pattern is laid and its panel closed: {:?}",
        driver::fields(&app)
    );
    app
}

fn a_free_trait_drawn(app: &mut driver::App) {
    driver::click(app, "Ligne (L)");
    driver::click_at_sketch_point(app, FREE_FROM);
    driver::click_at_sketch_point(app, FREE_TO);
    driver::press(app, egui::Key::Escape);
    driver::click(app, "Sélection (S)");
}

/// Whether the panel of the circular pattern stands over the view: its first
/// step, and the fields of its count and step.
fn panel_is_open(app: &driver::App) -> bool {
    driver::says(app, "Éléments à copier") && !driver::fields(app).is_empty()
}

fn double_click_on(app: &mut driver::App, at: DVec2) {
    driver::hold_the_canvas(app);
    let on_screen = driver::sketch_point_on_screen(app, at);
    driver::double_click_at(app, on_screen);
}

fn tree_rows(app: &driver::App) -> Vec<(String, egui::Rect)> {
    driver::rows_of_the_tree(app)
}

fn the_tree_reads(app: &driver::App, name: &str) -> bool {
    tree_rows(app).iter().any(|(row, _)| row == name)
}

fn left_of(app: &driver::App, name: &str) -> f32 {
    tree_rows(app)
        .into_iter()
        .find(|(row, _)| row == name)
        .unwrap_or_else(|| {
            panic!(
                "no row of the tree reads « {name} », it holds {:?}",
                tree_rows(app)
                    .iter()
                    .map(|(row, _)| row)
                    .collect::<Vec<_>>()
            )
        })
        .1
        .left()
}

/// The entries of the tree and, for each, the names of the rows under it that
/// stand deeper than it.
fn entries(app: &driver::App) -> Vec<Vec<String>> {
    let rows = tree_rows(app);
    let mut found: Vec<Vec<String>> = Vec::new();
    let mut depth = 0.0;
    let mut under = false;
    for (name, rect) in rows {
        if name == ENTRY {
            found.push(Vec::new());
            depth = rect.left();
            under = true;
        } else if under && rect.left() > depth + 1.0 {
            found.last_mut().expect("an entry").push(name);
        } else {
            under = false;
        }
    }
    found
}

fn click_the_entry(app: &mut driver::App, rank: usize) {
    let at = tree_rows(app)
        .into_iter()
        .filter(|(row, _)| row == ENTRY)
        .nth(rank)
        .unwrap_or_else(|| {
            panic!(
                "no entry « {ENTRY} » of rank {rank} in the tree: {:?}",
                tree_rows(app)
            )
        })
        .1
        .center();
    driver::click_at(app, at);
    driver::hold_the_canvas(app);
}

/// Opens every entry that is folded: the copies are shown whichever way the
/// entry stands by default.
fn unfold_every_entry(app: &mut driver::App) {
    for rank in 0..tree_rows(app)
        .iter()
        .filter(|(row, _)| row == ENTRY)
        .count()
    {
        if entries(app)[rank].is_empty() {
            click_the_entry(app, rank);
        }
    }
}

fn names(rows: &[&str]) -> Vec<String> {
    rows.iter().map(|row| row.to_string()).collect()
}

#[test]
fn the_tree_lists_the_pattern_once_with_its_copies_under_it_and_none_beside_the_original() {
    let mut app = a_pattern_laid("the_tree_lists_the_pattern_once", "4", "90");
    a_free_trait_drawn(&mut app);

    assert_eq!(
        entries(&app).len(),
        1,
        "« {ENTRY} » is listed once: {:?}",
        tree_rows(&app)
    );
    unfold_every_entry(&mut app);

    assert_eq!(
        entries(&app),
        [names(&["Trait 2", "Trait 3", "Trait 4"])],
        "the three copies stand under the entry, under the names they have today"
    );
    let entry = left_of(&app, ENTRY);
    let original = left_of(&app, "Trait 1");
    assert_eq!(
        left_of(&app, "Trait 5"),
        original,
        "the free trait stays where it is, beside the original"
    );
    assert!(
        (entry - original).abs() < 1.0,
        "the entry stands as a loose trait does, {entry} against {original}"
    );
    for copy in ["Trait 2", "Trait 3", "Trait 4"] {
        assert!(
            left_of(&app, copy) > original + 1.0,
            "{copy} is indented under the entry, no longer beside the original"
        );
    }
    let beside: Vec<String> = tree_rows(&app)
        .into_iter()
        .filter(|(_, rect)| (rect.left() - original).abs() < 1.0)
        .map(|(row, _)| row)
        .filter(|row| row.starts_with("Trait "))
        .collect();
    assert_eq!(
        beside,
        ["Trait 1", "Trait 5"],
        "of the strokes, the original and the free trait stand beside the entry"
    );
}

#[test]
fn the_entry_folds_and_unfolds_like_the_other_headings() {
    let mut app = a_pattern_laid("the_entry_folds_and_unfolds", "4", "90");
    assert_eq!(entries(&app).len(), 1, "{:?}", tree_rows(&app));
    let first = the_tree_reads(&app, "Trait 3");

    click_the_entry(&mut app, 0);
    let second = the_tree_reads(&app, "Trait 3");
    click_the_entry(&mut app, 0);
    let third = the_tree_reads(&app, "Trait 3");

    assert_ne!(first, second, "a click on the entry folds or unfolds it");
    assert_eq!(first, third, "and a second click puts it back");
    assert!(
        the_tree_reads(&app, "Trait 1"),
        "the original is no part of what folds"
    );
    assert!(the_tree_reads(&app, ENTRY), "the entry itself stays");
}

#[test]
fn two_patterns_of_one_sketch_give_two_entries() {
    let mut app = a_pattern_laid("two_patterns_of_one_sketch", "4", "90");
    a_free_trait_drawn(&mut app);
    lay_a_pattern_of(&mut app, ON_THE_FREE_TRAIT, "2", "180");
    assert!(
        the_tree_reads(&app, "Trait 6") && !the_tree_reads(&app, "Trait 7"),
        "the second pattern laid one copy: {:?}",
        tree_rows(&app)
    );

    unfold_every_entry(&mut app);

    assert_eq!(
        entries(&app),
        [
            names(&["Trait 2", "Trait 3", "Trait 4"]),
            names(&["Trait 6"])
        ],
        "each pattern is its own entry, with its own copies: {:?}",
        tree_rows(&app)
    );
}

#[test]
fn a_double_click_on_the_entry_reopens_the_panel_on_the_pattern_s_values() {
    let mut app = a_pattern_laid("a_double_click_on_the_entry", "5", "2*36");
    assert!(driver::a_sketch_is_open(&app));
    assert!(!panel_is_open(&app));

    driver::double_click(&mut app, ENTRY);

    assert!(
        panel_is_open(&app),
        "the panel of the pattern is open, showing {:?}",
        driver::on_screen(&app)
    );
    assert_eq!(
        driver::fields(&app),
        ["5", "2*36"],
        "the count and the step as they were written"
    );
    let chips = driver::buttons_over_the_view(&app);
    assert!(
        chips.contains(&"Trait 1".to_string()),
        "the original is the element: {chips:?}"
    );
    assert!(driver::is_on(&app, "Anti-horaire"), "counter-clockwise");
}

#[test]
fn a_double_click_on_the_entry_from_outside_the_sketch_enters_it_first() {
    let mut app = a_pattern_laid("a_double_click_from_outside", "4", "90");
    driver::finish_the_sketch(&mut app);
    assert!(!driver::a_sketch_is_open(&app), "the sketch is closed");
    if !the_tree_reads(&app, "Trait 1") {
        let at = tree_rows(&app)
            .into_iter()
            .find(|(row, _)| row == "Esquisse 1")
            .expect("the sketch's row")
            .1
            .center();
        driver::click_at(&mut app, at);
    }
    assert!(
        the_tree_reads(&app, "Trait 1"),
        "the closed sketch is unfolded by a click on its row: {:?}",
        tree_rows(&app)
    );
    assert!(
        the_tree_reads(&app, ENTRY),
        "the closed sketch, unfolded, lists the pattern: {:?}",
        tree_rows(&app)
    );

    driver::double_click(&mut app, ENTRY);

    assert!(
        driver::a_sketch_is_open(&app),
        "the sketch is entered first: {:?}",
        driver::on_screen(&app)
    );
    assert!(
        panel_is_open(&app),
        "and the panel is open on the pattern: {:?}",
        driver::on_screen(&app)
    );
    assert_eq!(driver::fields(&app), ["4", "90"]);
}

/// The panel reopened on the pattern from a copy, its count typed over and
/// validated.
fn change_the_count(app: &mut driver::App, count: &str, step: &str) {
    double_click_on(app, on_the_copy_turned(180.0));
    assert!(panel_is_open(app), "{:?}", driver::on_screen(app));
    driver::type_over(app, "4", count);
    driver::type_over(app, "90", step);
    driver::click(app, "Valider");
    assert!(!panel_is_open(app), "{:?}", driver::on_screen(app));
}

#[test]
fn after_a_change_of_count_the_entry_lists_the_copies_that_stand() {
    let mut app = a_pattern_laid("after_a_change_of_count", "4", "90");

    change_the_count(&mut app, "6", "60");

    for copy in ["Trait 5", "Trait 6"] {
        assert!(the_tree_reads(&app, copy), "the change laid {copy}");
    }
    assert_eq!(entries(&app).len(), 1, "{:?}", tree_rows(&app));
    unfold_every_entry(&mut app);
    assert_eq!(
        entries(&app),
        [names(&[
            "Trait 2", "Trait 3", "Trait 4", "Trait 5", "Trait 6"
        ])],
        "the copies that stayed keep their names and the new ones follow"
    );
}

#[test]
fn reducing_the_count_takes_the_rows_away_and_one_undo_gives_them_back() {
    let mut app = a_pattern_laid("reducing_the_count_takes_rows", "4", "90");
    change_the_count(&mut app, "2", "90");
    assert!(
        the_tree_reads(&app, "Trait 2") && !the_tree_reads(&app, "Trait 3"),
        "the change dropped the copies: {:?}",
        tree_rows(&app)
    );
    unfold_every_entry(&mut app);
    assert_eq!(
        entries(&app),
        [names(&["Trait 2"])],
        "the copies dropped are no longer listed: {:?}",
        tree_rows(&app)
    );
    assert!(!the_tree_reads(&app, "Trait 3"));

    driver::press_with_command(&mut app, egui::Key::Z);
    assert!(
        the_tree_reads(&app, "Trait 3") && the_tree_reads(&app, "Trait 4"),
        "the undo gave the copies back"
    );
    unfold_every_entry(&mut app);
    assert_eq!(
        entries(&app),
        [names(&["Trait 2", "Trait 3", "Trait 4"])],
        "one undo gives the rows back under the entry: {:?}",
        tree_rows(&app)
    );
}

#[test]
fn a_deleted_copy_is_not_listed_and_one_undo_gives_its_row_back() {
    let mut app = a_pattern_laid("a_deleted_copy_is_not_listed", "4", "90");
    unfold_every_entry(&mut app);
    assert_eq!(entries(&app).len(), 1, "{:?}", tree_rows(&app));
    assert!(the_tree_reads(&app, "Trait 3"));

    driver::click_at_sketch_point(&mut app, on_the_copy_turned(180.0));
    driver::press(&mut app, egui::Key::Delete);
    assert!(
        the_tree_reads(&app, "Trait 2")
            && !the_tree_reads(&app, "Trait 3")
            && the_tree_reads(&app, "Trait 4"),
        "the delete took the copy and no other: {:?}",
        tree_rows(&app)
    );
    unfold_every_entry(&mut app);
    assert_eq!(
        entries(&app),
        [names(&["Trait 2", "Trait 4"])],
        "the copy deleted by hand is not listed: {:?}",
        tree_rows(&app)
    );

    driver::press_with_command(&mut app, egui::Key::Z);
    assert!(
        the_tree_reads(&app, "Trait 3"),
        "the undo gave the copy back"
    );
    unfold_every_entry(&mut app);
    assert_eq!(
        entries(&app),
        [names(&["Trait 2", "Trait 3", "Trait 4"])],
        "one undo gives its row back"
    );
}

#[test]
fn a_click_on_a_copy_s_row_selects_it_as_it_does_a_loose_trait() {
    let mut app = a_pattern_laid("a_click_on_a_copy_s_row", "4", "90");
    unfold_every_entry(&mut app);
    assert_eq!(entries(&app).len(), 1, "{:?}", tree_rows(&app));
    let selected = |app: &driver::App, name: &str| {
        driver::the_row(app, name).is_some_and(|node| {
            node.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
        })
    };

    driver::click_the_button(&mut app, "Trait 1");
    assert!(
        selected(&app, "Trait 1"),
        "a loose row is selected by a click"
    );
    driver::click_the_button(&mut app, "Trait 3");

    assert!(
        selected(&app, "Trait 3"),
        "the copy's row is selected by a click"
    );
    assert!(
        !selected(&app, "Trait 1"),
        "and the selection moved to it, as it moves from one loose row to another"
    );
    assert!(
        !panel_is_open(&app),
        "a single click on a copy's row opens no panel"
    );
}

#[test]
fn a_double_click_on_another_pattern_s_entry_gives_the_keyboard_to_its_count() {
    let mut app = a_pattern_laid("the_entry_of_another_pattern_takes_the_keyboard", "4", "90");
    a_free_trait_drawn(&mut app);
    lay_a_pattern_of(&mut app, ON_THE_FREE_TRAIT, "3", "90");
    double_click_on(&mut app, on_the_copy_turned(90.0));
    assert_eq!(driver::fields(&app), ["4", "90"], "the first is open");
    let second = tree_rows(&app)
        .into_iter()
        .filter(|(row, _)| row == ENTRY)
        .nth(1)
        .expect("the entry of the second pattern")
        .1
        .center();

    driver::double_click_at(&mut app, second);
    assert_eq!(
        driver::fields(&app),
        ["3", "90"],
        "the panel is on the second pattern"
    );
    driver::key(&mut app, egui::Key::Num2, "2");

    assert_eq!(
        driver::fields(&app),
        ["2", "90"],
        "the 2 typed straight away replaces the second pattern's count"
    );
}
