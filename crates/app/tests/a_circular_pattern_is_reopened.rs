//! A circular pattern is reopened, validated or given up, driven through the
//! whole application as a user acts: the first slice of the interface of #931,
//! the canvas half. The part's half is in
//! `crates/part/tests/a_circular_pattern_is_changed_in_place.rs`.
//!
//! Closes #931.
//! - Double-clicking a copy of a circular pattern in its sketch reopens the
//!   panel of four steps on the pattern's own values: elements, centre, count,
//!   step and direction (a clockwise pattern reopens clockwise) —
//!   `a_double_click_on_a_copy_opens_the_panel_on_the_pattern_s_values`,
//!   `a_formula_stays_a_formula_when_the_panel_reopens`,
//!   `a_clockwise_pattern_reopens_clockwise_with_its_angle_read_positive`,
//!   `a_double_click_on_an_original_or_on_a_free_trait_does_not_open_the_panel`;
//!   the gestures of this file land on what they aim at —
//!   `the_gestures_of_this_file_land_on_the_traits_they_aim_at`
//! - Found in the window and by the review, after the slice: a pattern
//!   reopened a second time takes the keyboard on its count at once —
//!   `a_pattern_reopened_a_second_time_takes_the_keyboard_on_its_count_as_the_first_did`
//!   (and from another pattern's entry, in `a_circular_pattern_in_the_part_tree.rs`);
//!   an original deleted since is not listed, and with none left Validate lays
//!   nothing and asks for the elements —
//!   `an_original_deleted_since_is_not_listed_and_with_none_left_validate_lays_nothing`,
//!   `with_one_original_of_two_deleted_the_panel_lists_the_other_only`; a count
//!   written from a variable keeps its formula through an untouched Validate
//!   above the full turn —
//!   `a_count_written_from_a_variable_above_the_full_turn_survives_an_untouched_validate`;
//!   the count asked for is remembered through two bringings down — no test:
//!   here, held in `crates/app/src/screens/viewport/input/copying/tests.rs`
//! - Double-clicking the pattern's entry in the part tree does the same — no
//!   test: held by `crates/app/tests/a_circular_pattern_in_the_part_tree.rs`,
//!   in `a_double_click_on_the_entry_reopens_the_panel_on_the_pattern_s_values`
//!   and `a_double_click_on_the_entry_from_outside_the_sketch_enters_it_first`
//! - While the panel is reopened, the view shows the pattern as while it was
//!   laid: the copies dashed, the circle, the radius, the arc; the copies
//!   already laid are not drawn a second time under them — no test: here;
//!   held in `crates/app/src/screens/viewport/render/pattern/tests/reopened.rs`,
//!   under its own `Closes #931`
//! - « Valider ↵ » lays the copies again with the new values, the panel closes
//!   and the Selection tool is in hand —
//!   `validating_another_count_lays_the_pattern_again_and_returns_to_select`;
//!   validating untouched values writes the same formulas and moves nothing —
//!   `validating_untouched_values_writes_the_same_formulas_and_moves_nothing`;
//!   reopened after a change, the panel shows the changed values —
//!   `reopening_after_a_change_shows_the_changed_values`; one undo gives back
//!   the pattern as it was — `one_undo_gives_the_pattern_back_as_it_was`; the
//!   history keeps one line for the pattern, reading the new values — no test:
//!   held by `crates/app/src/screens/part_tree/state/tests/history.rs`, in
//!   `a_pattern_changed_reads_its_new_values_on_its_one_line`
//! - « Annuler » and Escape leave the pattern, the drawing and the history
//!   exactly as they were — `annuler_after_editing_the_fields_records_nothing`,
//!   `escape_after_editing_the_fields_records_nothing`
//! - Reducing the count removes the copies it drops, with the dimensions and
//!   rules that sat on them, and the message of the sketch says how many went —
//!   `reducing_the_count_says_how_many_dimensions_went_with_the_copies`, and a
//!   dimension with a rule between two copies dropped, « 2 cotes et règles
//!   retirées » —
//!   `reducing_the_count_says_how_many_dimensions_and_rules_went_with_the_copies`;
//!   the other forms of the sentence (« 1 cote retirée », « 1 règle retirée »,
//!   « 2 règles retirées ») are held beside it, in
//!   `crates/app/src/wording/outcome/tests.rs`
//! - The copies that stay keep their dimensions and rules, what was drawn,
//!   measured or ruled after the pattern still speaks of the same elements —
//!   no test: held by `crates/part/tests/a_circular_pattern_is_changed_in_place.rs`
//! - A copy deleted by hand stays deleted, a copy moved by hand is put back —
//!   no test: held by `crates/part/tests/a_circular_pattern_is_changed_in_place.rs`
//! - The part tree lists the pattern once, as « Réseau circulaire », with its
//!   copies under it — no test: held by
//!   `crates/app/tests/a_circular_pattern_in_the_part_tree.rs`, in
//!   `the_tree_lists_the_pattern_once_with_its_copies_under_it_and_none_beside_the_original`
//! - All of it survives save and reopening, replay, undo and redo; the mirror
//!   and the rectangular pattern keep their panel — no test: replay and save
//!   are held by `crates/part/tests/a_circular_pattern_is_changed_in_place.rs`,
//!   the panel of a new pattern, the mirror and the rectangular pattern by
//!   `crates/app/tests/copying_in_a_panel.rs`, which this slice leaves green

mod driver;

use egui_kittest::kittest::{NodeT, Queryable};
use glam::DVec2;

const WIDE: egui::Vec2 = egui::vec2(1920.0, 800.0);

/// A point of the drawing, the pattern's centre: a click on a point is the only
/// way a centre is named.
const CENTRE: DVec2 = DVec2::new(50.0, 50.0);

/// A trait of its own, well clear of every copy.
const FREE_FROM: DVec2 = DVec2::new(162.5, 0.0);
const FREE_TO: DVec2 = DVec2::new(162.5, 50.0);
const ON_THE_FREE_TRAIT: DVec2 = DVec2::new(162.5, 25.0);

/// Where nothing is drawn: a click there lets go of what the Selection tool
/// held.
const ON_EMPTY_SPACE: DVec2 = DVec2::new(176.27, 68.61);

/// On the original, half way along: nothing else crosses it.
const ON_THE_ORIGINAL: DVec2 = DVec2::new(56.25, 25.0);

/// A fifth of the way along the original, from the end that is not the
/// centre's side, turned about the centre by this many degrees counter-clockwise:
/// a point of the copy laid that far round, off every other trait.
fn on_the_copy_turned(degrees: f64) -> DVec2 {
    let along = DVec2::new(-42.5, 12.5);
    let (sin, cos) = degrees.to_radians().sin_cos();
    CENTRE + DVec2::new(along.x * cos - along.y * sin, along.x * sin + along.y * cos)
}

/// A new part, a trait, a point for the centre, and a circular pattern laid
/// with these values: the panel closed and the Selection tool in hand.
fn a_pattern_laid(test: &str, count: &str, step: &str, clockwise: bool) -> driver::App {
    let mut app = driver::open_with(test, WIDE, larissa_prefs::Settings::default());
    driver::create_a_part(&mut app, "Platine");
    driver::click(&mut app, "Nouvelle esquisse");
    driver::click_at_world_point(&mut app, driver::ON_THE_YZ_PLANE);
    driver::draw_a_segment(&mut app);
    driver::click(&mut app, "Point (P)");
    driver::click_at_sketch_point(&mut app, CENTRE);
    driver::press(&mut app, egui::Key::Escape);
    lay_a_pattern(&mut app, count, step, clockwise);
    app
}

fn lay_a_pattern(app: &mut driver::App, count: &str, step: &str, clockwise: bool) {
    driver::click_the_ribbon_button_named(app, "Réseau circulaire");
    driver::click_at_sketch_point(app, driver::ON_THE_SEGMENT);
    driver::press(app, egui::Key::Enter);
    driver::click_at_sketch_point(app, CENTRE);
    driver::type_over(app, "4", count);
    driver::type_over(app, "90", step);
    if clockwise {
        driver::click(app, "Horaire");
    }
    driver::click(app, "Valider");
    driver::press(app, egui::Key::Escape);
    assert!(
        !a_panel_is_open(app),
        "the pattern is laid and its panel closed: {:?}",
        the_view(app)
    );
}

fn a_free_trait_drawn(app: &mut driver::App) {
    driver::click(app, "Ligne (L)");
    driver::click_at_sketch_point(app, FREE_FROM);
    driver::click_at_sketch_point(app, FREE_TO);
    driver::press(app, egui::Key::Escape);
    driver::click(app, "Sélection (S)");
}

/// Whether the panel of the circular pattern stands on screen: its title, a
/// line of text rather than the ribbon's button of that name.
fn a_panel_is_open(app: &driver::App) -> bool {
    app.query_all_by_role(egui::accesskit::Role::Label)
        .any(|node| node.accesskit_node().value().as_deref() == Some("Réseau circulaire"))
}

/// What stands over the view and in its fields, for a message to quote.
fn the_view(app: &driver::App) -> String {
    format!(
        "over the view {:?}, in the fields {:?}",
        driver::buttons_over_the_view(app),
        driver::fields(app)
    )
}

fn double_click_on(app: &mut driver::App, at: DVec2) {
    driver::hold_the_canvas(app);
    let on_screen = driver::sketch_point_on_screen(app, at);
    driver::double_click_at(app, on_screen);
}

/// The traits that a click at this place takes into a circular pattern's
/// elements, or lets go of: what stands there, read as the panel names it. The
/// tool is taken and put down again, the drawing untouched.
fn traits_at(app: &mut driver::App, at: DVec2) -> Vec<String> {
    let chips = |app: &driver::App| -> Vec<String> {
        driver::buttons_over_the_view(app)
            .into_iter()
            .filter(|chip| chip.starts_with("Trait "))
            .collect()
    };
    driver::click_at_sketch_point(app, ON_EMPTY_SPACE);
    driver::click_the_ribbon_button_named(app, "Réseau circulaire");
    let before = chips(app);
    driver::click_at_sketch_point(app, at);
    let after = chips(app);
    driver::press(app, egui::Key::Escape);
    let mut changed: Vec<String> = after
        .iter()
        .filter(|chip| !before.contains(chip))
        .chain(before.iter().filter(|chip| !after.contains(chip)))
        .cloned()
        .collect();
    changed.sort();
    changed
}

/// Every trait the sketch holds, as the pattern tool names them once
/// everything is taken into it: what a pattern laid or dropped shows as, in
/// the drawing itself. The drawing is left as it was.
fn every_trait(app: &mut driver::App) -> Vec<String> {
    driver::click_at_sketch_point(app, ON_EMPTY_SPACE);
    driver::press_with_command(app, egui::Key::A);
    driver::click_the_ribbon_button_named(app, "Réseau circulaire");
    let mut traits: Vec<String> = driver::buttons_over_the_view(app)
        .into_iter()
        .filter(|chip| chip.starts_with("Trait "))
        .collect();
    traits.sort();
    driver::press(app, egui::Key::Escape);
    driver::click_at_sketch_point(app, ON_EMPTY_SPACE);
    traits
}

fn the_first(count: usize) -> Vec<String> {
    (1..=count).map(|rank| format!("Trait {rank}")).collect()
}

#[test]
fn the_gestures_of_this_file_land_on_the_traits_they_aim_at() {
    let mut app = a_pattern_laid("the_gestures_land", "4", "90", false);

    assert_eq!(traits_at(&mut app, ON_THE_ORIGINAL), ["Trait 1"]);
    assert_eq!(traits_at(&mut app, on_the_copy_turned(90.0)), ["Trait 2"]);
    assert_eq!(traits_at(&mut app, on_the_copy_turned(180.0)), ["Trait 3"]);
    assert_eq!(traits_at(&mut app, on_the_copy_turned(270.0)), ["Trait 4"]);
    assert_eq!(
        every_trait(&mut app),
        the_first(4),
        "the pattern is four traits"
    );
    a_free_trait_drawn(&mut app);
    assert_eq!(traits_at(&mut app, ON_THE_FREE_TRAIT), ["Trait 5"]);
    assert_eq!(every_trait(&mut app), the_first(5));
}

#[test]
fn a_double_click_on_a_copy_opens_the_panel_on_the_pattern_s_values() {
    let mut app = a_pattern_laid("a_double_click_opens", "4", "90", false);
    assert!(!a_panel_is_open(&app));

    double_click_on(&mut app, on_the_copy_turned(180.0));

    assert!(
        a_panel_is_open(&app),
        "the panel of the pattern is open: {:?}",
        the_view(&app)
    );
    for step in ["Éléments à copier", "Centre", "Nombre", "Pas", "Sens"] {
        assert!(
            driver::says(&app, step),
            "the four steps stand in the panel, {step} among them: {:?}",
            the_view(&app)
        );
    }
    let chips = driver::buttons_over_the_view(&app);
    assert!(
        chips.contains(&"Trait 1".to_string()),
        "the original is the element: {chips:?}"
    );
    assert!(
        !chips
            .iter()
            .any(|chip| ["Trait 2", "Trait 3", "Trait 4"].contains(&chip.as_str())),
        "no copy is an element of the pattern: {chips:?}"
    );
    assert!(
        chips.contains(&"Point (50 ; 50)".to_string()),
        "the centre is the point it was laid about: {chips:?}"
    );
    assert_eq!(driver::fields(&app), ["4", "90"], "the count and the step");
    assert!(driver::is_on(&app, "Anti-horaire"), "counter-clockwise");
    assert!(!driver::is_on(&app, "Horaire"));
}

#[test]
fn a_formula_stays_a_formula_when_the_panel_reopens() {
    let mut app = a_pattern_laid("a_formula_stays_a_formula", "4", "2*45", false);

    double_click_on(&mut app, on_the_copy_turned(180.0));

    assert!(a_panel_is_open(&app), "{}", the_view(&app));
    assert_eq!(
        driver::fields(&app),
        ["4", "2*45"],
        "the step as it was written, not as it comes to"
    );
}

#[test]
fn a_clockwise_pattern_reopens_clockwise_with_its_angle_read_positive() {
    let mut app = a_pattern_laid("a_clockwise_pattern_reopens", "4", "90", true);

    double_click_on(&mut app, on_the_copy_turned(-180.0));

    assert!(a_panel_is_open(&app), "{}", the_view(&app));
    assert!(driver::is_on(&app, "Horaire"), "the direction is clockwise");
    assert!(!driver::is_on(&app, "Anti-horaire"));
    assert_eq!(
        driver::fields(&app),
        ["4", "90"],
        "the angle reads positive, the direction carries the sign"
    );
}

#[test]
fn a_double_click_on_an_original_or_on_a_free_trait_does_not_open_the_panel() {
    let mut app = a_pattern_laid("a_double_click_on_an_original", "4", "90", false);
    a_free_trait_drawn(&mut app);

    double_click_on(&mut app, ON_THE_ORIGINAL);
    assert!(
        !a_panel_is_open(&app),
        "the original is no copy: {:?}",
        the_view(&app)
    );
    double_click_on(&mut app, ON_THE_FREE_TRAIT);
    assert!(
        !a_panel_is_open(&app),
        "a trait drawn alone is no copy: {:?}",
        the_view(&app)
    );

    double_click_on(&mut app, on_the_copy_turned(180.0));
    assert!(
        a_panel_is_open(&app),
        "and the same gesture on a copy does open it: {:?}",
        the_view(&app)
    );
}

/// The panel reopened on `a_pattern_laid`'s copy, its count and step typed
/// over.
fn reopened_and_edited(app: &mut driver::App, count: &str, step: &str) {
    double_click_on(app, on_the_copy_turned(180.0));
    assert!(
        a_panel_is_open(app),
        "the panel is reopened to be edited: {:?}",
        the_view(app)
    );
    driver::type_over(app, "4", count);
    driver::type_over(app, "90", step);
}

#[test]
fn validating_another_count_lays_the_pattern_again_and_returns_to_select() {
    let mut app = a_pattern_laid("validating_another_count", "4", "90", false);
    reopened_and_edited(&mut app, "6", "60");

    driver::click(&mut app, "Valider");

    assert!(
        !a_panel_is_open(&app),
        "Validate closes the panel: {:?}",
        the_view(&app)
    );
    assert!(
        driver::is_on(&app, "Sélection (S)"),
        "and the Selection tool is in hand, the pattern tool not re-armed"
    );
    assert_eq!(
        every_trait(&mut app),
        the_first(6),
        "the original and five copies are laid, where there were three"
    );
}

#[test]
fn one_undo_gives_the_pattern_back_as_it_was() {
    let mut app = a_pattern_laid("one_undo_gives_it_back", "4", "90", false);
    reopened_and_edited(&mut app, "6", "60");
    driver::click(&mut app, "Valider");
    assert_eq!(every_trait(&mut app), the_first(6), "laid again");

    driver::press_with_command(&mut app, egui::Key::Z);

    assert_eq!(
        every_trait(&mut app),
        the_first(4),
        "one undo took the change and nothing else: the pattern is whole, as it was"
    );
    assert_eq!(traits_at(&mut app, on_the_copy_turned(90.0)), ["Trait 2"]);
}

#[test]
fn validating_untouched_values_writes_the_same_formulas_and_moves_nothing() {
    let mut app = a_pattern_laid("validating_untouched_values", "4", "2*45", false);
    driver::open_the_history(&mut app);
    let history = driver::steps(&app);
    double_click_on(&mut app, on_the_copy_turned(180.0));
    assert!(a_panel_is_open(&app), "{}", the_view(&app));

    driver::click(&mut app, "Valider");

    assert!(!a_panel_is_open(&app), "{}", the_view(&app));
    assert_eq!(driver::steps(&app), history, "the history reads as before");
    assert_eq!(every_trait(&mut app), the_first(4));
    assert_eq!(traits_at(&mut app, on_the_copy_turned(90.0)), ["Trait 2"]);
    assert_eq!(traits_at(&mut app, on_the_copy_turned(180.0)), ["Trait 3"]);
    assert_eq!(traits_at(&mut app, on_the_copy_turned(270.0)), ["Trait 4"]);
    double_click_on(&mut app, on_the_copy_turned(180.0));
    assert_eq!(
        driver::fields(&app),
        ["4", "2*45"],
        "the same formulas, written again"
    );
}

#[test]
fn reopening_after_a_change_shows_the_changed_values() {
    let mut app = a_pattern_laid("reopening_after_a_change", "4", "90", false);
    reopened_and_edited(&mut app, "6", "60");
    driver::click(&mut app, "Valider");

    double_click_on(&mut app, on_the_copy_turned(180.0));

    assert!(a_panel_is_open(&app), "{}", the_view(&app));
    assert_eq!(driver::fields(&app), ["6", "60"]);
}

/// The panel reopened and edited, then given up the way `give_up` does: the
/// drawing and the history are as they were, and a single undo takes the whole
/// pattern, which no change recorded under it would have let it.
fn given_up_leaves_everything_as_it_was(test: &str, give_up: fn(&mut driver::App)) {
    let mut app = a_pattern_laid(test, "4", "90", false);
    driver::open_the_history(&mut app);
    let history = driver::steps(&app);
    reopened_and_edited(&mut app, "6", "60");

    give_up(&mut app);

    assert!(
        !a_panel_is_open(&app),
        "the panel is closed: {:?}",
        the_view(&app)
    );
    assert_eq!(driver::steps(&app), history, "the history is as it was");
    assert_eq!(
        every_trait(&mut app),
        the_first(4),
        "nothing of the six copies was laid"
    );
    assert_eq!(traits_at(&mut app, on_the_copy_turned(90.0)), ["Trait 2"]);
    driver::press_with_command(&mut app, egui::Key::Z);
    assert_eq!(
        every_trait(&mut app),
        the_first(1),
        "one undo takes the pattern itself: no change was recorded over it"
    );
}

#[test]
fn annuler_after_editing_the_fields_records_nothing() {
    given_up_leaves_everything_as_it_was("annuler_after_editing", |app| {
        driver::click_exactly(app, "Annuler");
    });
}

#[test]
fn escape_after_editing_the_fields_records_nothing() {
    given_up_leaves_everything_as_it_was("escape_after_editing", |app| {
        driver::press(app, egui::Key::Escape);
    });
}

/// A dimension taken on the trait under `at` and left where it reads, its
/// value kept as it measures.
fn dimension_the_trait_at(app: &mut driver::App, at: DVec2) {
    driver::pick_the_dimension_tool(app);
    driver::click_at_sketch_point(app, at);
    driver::click_at_sketch_point(app, at + DVec2::new(27.5, 38.5));
    driver::press(app, egui::Key::Enter);
    driver::click(app, "Sélection (S)");
}

#[test]
fn reducing_the_count_says_how_many_dimensions_went_with_the_copies() {
    let mut app = a_pattern_laid("reducing_the_count", "4", "90", false);
    for turned in [90.0, 180.0, 270.0] {
        dimension_the_trait_at(&mut app, on_the_copy_turned(turned));
    }
    driver::open_the_history(&mut app);
    let dimensions = driver::steps(&app)
        .iter()
        .filter(|line| line.contains(". Cote"))
        .count();
    assert_eq!(
        dimensions,
        3,
        "the three dimensions are placed, one per copy: {:?}",
        driver::steps(&app)
    );
    double_click_on(&mut app, on_the_copy_turned(180.0));
    assert!(a_panel_is_open(&app), "{}", the_view(&app));
    driver::type_over(&mut app, "4", "2");

    driver::click(&mut app, "Valider");

    assert!(
        driver::says(&app, "2 cotes retirées"),
        "two of the three dimensions sat on the copies dropped, the third on the copy that stays: {:?}",
        driver::said(&app)
    );
    assert_eq!(
        every_trait(&mut app),
        the_first(2),
        "the original and one copy stay"
    );
}

/// The « Égalité » rule laid between the traits under two places, then the
/// Selection tool back in hand.
fn make_equal(app: &mut driver::App, first: DVec2, second: DVec2) {
    driver::click_exactly(app, "Contraintes ⌄");
    driver::click_exactly(app, "Égalité");
    driver::click_at_sketch_point(app, first);
    driver::click_at_sketch_point(app, second);
    driver::press(app, egui::Key::Escape);
    driver::click(app, "Sélection (S)");
}

#[test]
fn reducing_the_count_says_how_many_dimensions_and_rules_went_with_the_copies() {
    let mut app = a_pattern_laid("reducing_the_count_dimensions_and_rules", "4", "90", false);
    dimension_the_trait_at(&mut app, on_the_copy_turned(270.0));
    make_equal(
        &mut app,
        on_the_copy_turned(180.0),
        on_the_copy_turned(270.0),
    );
    driver::open_the_history(&mut app);
    let steps = driver::steps(&app);
    assert_eq!(
        steps.iter().filter(|line| line.contains(". Cote")).count(),
        1,
        "{steps:?}"
    );
    assert_eq!(
        steps.iter().filter(|line| line.contains("Égalité")).count(),
        1,
        "the rule is laid between the two copies that will go: {steps:?}"
    );
    double_click_on(&mut app, on_the_copy_turned(90.0));
    assert!(a_panel_is_open(&app), "{}", the_view(&app));
    driver::type_over(&mut app, "4", "2");

    driver::click(&mut app, "Valider");

    assert!(
        driver::says(&app, "2 cotes et règles retirées"),
        "one dimension and one rule sat on the copies dropped: {:?}",
        driver::said(&app)
    );
    assert_eq!(
        every_trait(&mut app),
        the_first(2),
        "the original and one copy stay"
    );
}

#[test]
fn a_pattern_reopened_a_second_time_takes_the_keyboard_on_its_count_as_the_first_did() {
    let mut app = a_pattern_laid("reopened_a_second_time", "6", "60", false);
    double_click_on(&mut app, on_the_copy_turned(60.0));
    assert!(a_panel_is_open(&app), "{}", the_view(&app));
    driver::press(&mut app, egui::Key::Escape);
    assert!(!a_panel_is_open(&app), "{}", the_view(&app));
    double_click_on(&mut app, on_the_copy_turned(60.0));
    assert!(a_panel_is_open(&app), "{}", the_view(&app));

    driver::key(&mut app, egui::Key::Num2, "2");

    assert_eq!(
        driver::fields(&app),
        ["2", "60"],
        "the 2 typed straight away replaces the count: {}",
        the_view(&app)
    );
}

/// The chips of the elements the panel holds: traits and loose points, not the
/// centre, which reads « Point (x ; y) ».
fn element_chips(app: &driver::App) -> Vec<String> {
    driver::buttons_over_the_view(app)
        .into_iter()
        .filter(|chip| {
            chip.starts_with("Trait ")
                || chip
                    .strip_prefix("Point ")
                    .is_some_and(|rank| rank.parse::<usize>().is_ok())
        })
        .collect()
}

fn delete_the_trait_at(app: &mut driver::App, at: DVec2) {
    driver::click_at_sketch_point(app, at);
    driver::press(app, egui::Key::Delete);
}

fn the_copies() -> Vec<String> {
    (2..=4).map(|rank| format!("Trait {rank}")).collect()
}

const WAITING_FOR_THE_ELEMENTS: &str = "Réseau circulaire — étape 1 : éléments à copier";

#[test]
fn an_original_deleted_since_is_not_listed_and_with_none_left_validate_lays_nothing() {
    let mut app = a_pattern_laid("an_original_deleted_since", "4", "90", false);
    delete_the_trait_at(&mut app, ON_THE_ORIGINAL);
    assert_eq!(every_trait(&mut app), the_copies(), "the copies stand");
    driver::open_the_history(&mut app);
    let history = driver::steps(&app);

    double_click_on(&mut app, on_the_copy_turned(90.0));

    assert!(a_panel_is_open(&app), "{}", the_view(&app));
    assert_eq!(
        element_chips(&app),
        Vec::<String>::new(),
        "the ends of the deleted trait are not elements to copy: {}",
        the_view(&app)
    );
    assert!(
        driver::says(&app, WAITING_FOR_THE_ELEMENTS),
        "the panel opens on its first step: {:?}",
        driver::said(&app)
    );

    driver::click(&mut app, "Valider");

    assert!(a_panel_is_open(&app), "{}", the_view(&app));
    assert_eq!(driver::steps(&app), history, "nothing is recorded");
    assert!(
        driver::says(&app, WAITING_FOR_THE_ELEMENTS),
        "it asks for the elements: {:?}",
        driver::said(&app)
    );
    driver::press(&mut app, egui::Key::Escape);
    assert_eq!(every_trait(&mut app), the_copies(), "no copy is erased");
}

#[test]
fn with_one_original_of_two_deleted_the_panel_lists_the_other_only() {
    let mut app = driver::open_with(
        "one_original_of_two_deleted",
        WIDE,
        larissa_prefs::Settings::default(),
    );
    driver::create_a_part(&mut app, "Platine");
    driver::click(&mut app, "Nouvelle esquisse");
    driver::click_at_world_point(&mut app, driver::ON_THE_YZ_PLANE);
    driver::draw_a_segment(&mut app);
    driver::click(&mut app, "Point (P)");
    driver::click_at_sketch_point(&mut app, CENTRE);
    driver::press(&mut app, egui::Key::Escape);
    a_free_trait_drawn(&mut app);
    driver::click_the_ribbon_button_named(&mut app, "Réseau circulaire");
    driver::click_at_sketch_point(&mut app, driver::ON_THE_SEGMENT);
    driver::click_at_sketch_point(&mut app, ON_THE_FREE_TRAIT);
    driver::press(&mut app, egui::Key::Enter);
    driver::click_at_sketch_point(&mut app, CENTRE);
    driver::type_over(&mut app, "4", "3");
    driver::type_over(&mut app, "90", "120");
    driver::click(&mut app, "Valider");
    driver::press(&mut app, egui::Key::Escape);
    driver::click(&mut app, "Sélection (S)");
    delete_the_trait_at(&mut app, ON_THE_FREE_TRAIT);

    double_click_on(&mut app, on_the_copy_turned(120.0));

    assert!(a_panel_is_open(&app), "{}", the_view(&app));
    assert_eq!(
        element_chips(&app),
        ["Trait 1"],
        "only the original still drawn is listed: {}",
        the_view(&app)
    );
}

/// A part holding `n` at 4, a trait, a centre, and a circular pattern of the
/// trait written « n » copies at 90°: the variables panel closed.
fn a_pattern_counted_by_a_variable(test: &str) -> driver::App {
    let mut app = driver::open_with(test, WIDE, larissa_prefs::Settings::default());
    driver::create_a_part(&mut app, "Platine");
    driver::click_the_button(&mut app, "Variables");
    driver::type_into(&mut app, "nom", "n");
    driver::type_into(&mut app, "formule", "4");
    driver::click_exactly(&mut app, "Ajouter");
    driver::click_the_button(&mut app, "Variables");
    driver::click(&mut app, "Nouvelle esquisse");
    driver::click_at_world_point(&mut app, driver::ON_THE_YZ_PLANE);
    driver::draw_a_segment(&mut app);
    driver::click(&mut app, "Point (P)");
    driver::click_at_sketch_point(&mut app, CENTRE);
    driver::press(&mut app, egui::Key::Escape);
    lay_a_pattern(&mut app, "n", "90", false);
    app
}

fn set_n_to(app: &mut driver::App, was: &str, formula: &str) {
    driver::click_the_button(app, "Variables");
    driver::type_over(app, was, formula);
    driver::press(app, egui::Key::Enter);
    driver::click_the_button(app, "Variables");
}

#[test]
fn a_count_written_from_a_variable_above_the_full_turn_survives_an_untouched_validate() {
    let mut app = a_pattern_counted_by_a_variable("a_count_from_a_variable_above_the_full_turn");
    set_n_to(&mut app, "4", "12");
    assert_eq!(
        every_trait(&mut app),
        the_first(4),
        "the part caps the pattern at a full turn by itself"
    );

    double_click_on(&mut app, on_the_copy_turned(180.0));
    assert!(a_panel_is_open(&app), "{}", the_view(&app));
    assert_eq!(
        driver::fields(&app),
        ["n", "90"],
        "the count is shown as it was written, untouched: {}",
        the_view(&app)
    );
    driver::click(&mut app, "Valider");

    set_n_to(&mut app, "12", "3");
    assert_eq!(
        every_trait(&mut app),
        the_first(3),
        "the pattern is still written with n: 3 stand once n is 3"
    );
}
