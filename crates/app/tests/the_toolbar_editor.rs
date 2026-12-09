//! The « Barre d'outils » section of the preferences, driven through the whole
//! application: its position and switches, the tree of the bar with its
//! actions and its drag, the commands outside the bar with their search, and
//! the reset (`docs/redesign/preferences.md` R3).
//!
//! What the section decides is held with no window, beside its presenter, in
//! `crates/app/src/screens/settings/toolbar/state/tests.rs`; what the tree
//! does to itself, in `crates/prefs/src/toolbar/tests.rs`. Each under its own
//! block. This file holds what the drawn window shows and takes.
//!
//! Closes #747.
//! - « Position » is a segmented selector with five choices (`Edge::ALL`, in
//!   that order); clicking one writes `layout.edge` —
//!   `the_position_offers_the_five_edges_in_order_and_a_click_writes_the_edge`;
//!   that it is a segmented selector and no selectable label is held by
//!   `the_sections_draw_no_checkbox_and_no_selectable_label` in
//!   `crates/app/tests/the_preferences.rs`, which reads the toolbar's sources
//!   since #747
//! - « Logo » and « Noms des boutons » are switches writing `show_logo` and
//!   `show_labels`; the logo text stays editable beside « Logo » —
//!   `the_logo_and_button_names_switches_write_their_fields`,
//!   `the_logo_text_is_typed_beside_the_logo_switch`; that they are switches
//!   and no checkboxes, by the same source scan: a switch announces itself as a
//!   checkbox does
//! - The tree shows tab › group › command or menu. Each node carries its icon,
//!   its shortcut key (C14) and its type: « onglet » for a top-level group,
//!   « groupe · n » for a nested group, « menu · n » for a group of size
//!   `Menu`, `n` being its direct children —
//!   `each_row_of_the_tree_shows_its_type_or_its_key_beside_its_name`; the
//!   rows' order and what each reads, with no window, by the presenter's
//!   tests; a command's icon, read off the frame, by
//!   `a_command_s_row_of_the_toolbar_tree_wears_its_icon_beside_its_name` in
//!   `crates/app/tests/icons.rs`, under its own block. A row of the tree is a
//!   tree row (C10), which the source scan above holds
//! - The actions keep their effect: « Grouper » (nest), « Dégrouper »
//!   (unnest), ↑, ↓, « Renommer », « + Séparateur », « Retirer ». All are
//!   disabled while nothing is selected —
//!   `the_seven_actions_are_greyed_while_nothing_is_selected_and_add_group_is_not`,
//!   `each_action_does_to_the_selected_row_what_its_name_says`, which presses
//!   each, « + Groupe » and its name field included, and reads the profile
//!   saved after each press. « Retirer » is kept, though the mockup does not
//!   draw it, as the issue decided
//! - With a group selected, a segmented selector offers « Grands », « Petits ·
//!   2 rangées », « Petits · 3 rangées » and « Menu ». The choice writes the
//!   group's `GroupSize` in the profile and the ribbon follows at once —
//!   `a_selected_group_offers_four_sizes_and_the_ribbon_follows_the_choice_at_once`,
//!   with a part open behind the preferences, whose ribbon is read while they
//!   stay open
//! - A node is dragged: an insertion line appears between two siblings of any
//!   level and dropping there puts the node there; dropping on a group makes it
//!   that group's last child —
//!   `a_node_dragged_onto_the_line_between_two_siblings_lands_between_them`,
//!   two commands and two groups, and
//!   `a_node_dragged_onto_a_group_becomes_its_last_child_and_stays_selected`.
//!   Decided when the work was opened: the line above a row is taken a fifth
//!   of the way down that row, a group's middle is the group itself. The rule
//!   at every level is held in `crates/prefs/src/toolbar/tests.rs`. The line
//!   is read off the frame while a node is carried over it, a horizontal
//!   stroke across the tree between the two rows, which was not there before
//!   the drag —
//!   `an_insertion_line_is_drawn_between_two_rows_while_a_node_is_carried_over_it`;
//!   its colour and thickness are looked at in « To try it ». Found in review:
//!   the lower half of a command row is the line below it, the only way to
//!   land after a group's last child, and the rest of a group row is the group
//!   — `where_a_node_lands_follows_how_far_down_the_row_it_is_let_go`, the
//!   decision itself held with no window by the presenter's tests; the rows
//!   stand flush, so that no strip between two belongs to neither —
//!   `the_rows_of_the_tree_stand_flush_one_under_the_other`; a release where
//!   two rows meet lands between them —
//!   `a_node_let_go_on_the_boundary_between_two_rows_lands_between_them`; and
//!   the line does not jump as the pointer crosses that boundary —
//!   `the_insertion_line_stands_still_across_the_boundary_between_two_rows`
//! - Dropping a group into itself or one of its descendants is refused: the bar
//!   does not change. A moved node stays selected at its new place — the second
//!   half by `a_node_dragged_onto_a_group_becomes_its_last_child_and_stays_selected`;
//!   the refusal is held in `crates/prefs/src/toolbar/tests.rs`, and the
//!   selection left alone by a refused drop by the presenter's tests
//! - Top-level entries are groups only: dropping a command or a separator at
//!   the root is refused — `a_command_let_go_on_the_line_between_two_tabs_is_refused`;
//!   the rule held in `crates/prefs/src/toolbar/tests.rs` by
//!   `a_command_or_a_separator_let_go_at_the_root_is_refused`
//! - The right-hand list shows only the commands absent from the tree, under
//!   their family. A command added to the bar leaves the list; a command removed
//!   from the bar comes back to it —
//!   `the_list_holds_only_the_commands_outside_the_bar_under_their_family`,
//!   which also reads the list's heading « Commandes hors de la barre » and no
//!   « racine » anywhere;
//!   `add_puts_the_command_in_the_selected_group_and_its_entry_leaves_the_list_till_removed`.
//!   An entry is its name on the row of its « Ajouter ». The list offers the
//!   commands of `Command::ALL`: « Accueil », which the mockup lists, is none
//!   of them and cannot be put on the toolbar today
//! - A search field filters that list on the displayed name, ignoring case and
//!   accents —
//!   `the_search_keeps_the_commands_whose_name_holds_it_whatever_the_case_and_the_accents`;
//!   the other cases with no window, by the presenter's tests
//! - « Ajouter » puts the command in the selected group, or in the group holding
//!   the selection; with no selection, in the first group of the bar —
//!   `add_puts_the_command_in_the_selected_group_and_its_entry_leaves_the_list_till_removed`;
//!   the three cases and a bar with no group, in `crates/prefs/src/toolbar/tests.rs`
//! - A command of the list can also be dragged into the tree, under the rules 6
//!   to 8 — `a_command_dragged_from_the_list_onto_a_group_lands_in_it_selected`;
//!   the rules, in `crates/prefs/src/toolbar/tests.rs` and the presenter's
//!   tests
//! - « Glissez une commande vers l'arbre pour la placer. » is shown under the
//!   list — `the_hint_to_drag_a_command_stands_under_the_list`
//! - « Réinitialiser la barre d'outils » puts the whole `ToolbarLayout` of the
//!   active profile back to the redesign's ribbon — tree, position and
//!   switches — with no confirmation, as the button does today —
//!   `resetting_puts_back_the_whole_default_layout_without_asking`, one press
//!   and the profile saved; what the redesign's ribbon holds by the three
//!   `the_default_..._tab_holds_...` tests of `crates/prefs/src/toolbar/tests.rs`
//! - The saved profile reads and writes the edited layout; an older profile is
//!   overwritten or ignored, no migration — no test: in this file; held in
//!   `crates/prefs/src/profiles/tests.rs` by
//!   `a_toolbar_edited_in_every_field_the_editor_writes_reads_back_as_left`,
//!   under its own block, and every test of this file reads the profile saved.
//!   No migration is written: a settings file of another version opens on the
//!   defaults, as
//!   `a_default_profile_saved_with_the_old_ribbon_takes_the_new_one_at_load`
//!   already holds
//! - A command removed from the bar stays reachable by its key and from the
//!   list on the right —
//!   `a_command_removed_from_the_bar_still_answers_its_key_and_is_listed_on_the_right`,
//!   « Ligne » taken off the bar, then L drawing a trait in a sketch
//! - Shortcuts are not edited here —
//!   `the_toolbar_page_shows_the_keys_and_records_none`: the keys are shown,
//!   none is a button, and a key pressed after a click on one changes no
//!   shortcut; the « Raccourcis » section is where a key is edited
//! - found in review: selecting a row, a group or a command, moves no row of
//!   the tree — `selecting_a_row_moves_no_row_of_the_tree`
//! - found in review: no mark is drawn where the drop would be refused — a
//!   command over the line between two tabs, a group over itself or over a
//!   row within it — `no_mark_is_drawn_where_the_drop_would_be_refused`,
//!   which first sees the outline drawn where the drop would be taken; the
//!   rule itself with no window, by the presenter's tests

mod driver;

use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::{NodeT, Queryable};
use larissa_prefs::{Command, Edge, GroupSize, Item, Landing, Settings, ToolbarLayout};

#[test]
fn the_position_offers_the_five_edges_in_order_and_a_click_writes_the_edge() {
    let test = "the_position_offers_the_five_edges";
    let mut app = the_toolbar_page(test, Settings::default());
    let edges = ["En haut", "En bas", "À gauche", "À droite", "Flottante"];

    let position = where_the_page_reads(&app, "Position")
        .unwrap_or_else(|| panic!("the page does not read « Position »: {:?}", texts(&app)));
    let offered = edges.map(|name| {
        the_page_s(&app, Role::Button, name)
            .unwrap_or_else(|| panic!("« Position » offers no « {name} »: {:?}", texts(&app)))
            .rect()
    });
    assert!(
        offered[0].left() >= position.right()
            && offered.iter().all(|edge| on_the_row_of(position, *edge))
            && offered
                .windows(2)
                .all(|pair| pair[0].right() <= pair[1].left() + 1.0),
        "the five edges do not stand left to right in this order beside « Position »: \
         « Position » at {position:?}, the edges at {offered:?}",
    );

    for (name, edge) in edges.into_iter().zip(Edge::ALL) {
        click_in_the_page(&mut app, Role::Button, name);
        assert_eq!(
            driver::saved_settings(test).toolbar.edge,
            edge,
            "« {name} » clicked",
        );
        assert!(is_marked(&app, name), "« {name} » chosen and not marked");
    }
}

#[test]
fn the_logo_and_button_names_switches_write_their_fields() {
    let test = "the_logo_and_button_names_switches";
    let mut app = the_toolbar_page(test, Settings::default());

    for (name, reads) in [
        (
            "Logo",
            (|settings| settings.toolbar.show_logo) as fn(&Settings) -> bool,
        ),
        ("Noms des boutons", |settings| settings.toolbar.show_labels),
    ] {
        let before = driver::saved_settings(test);
        assert!(
            is_marked(&app, name),
            "« {name} » is not shown on, as it starts"
        );

        click_in_the_page(&mut app, Role::CheckBox, name);

        let after = driver::saved_settings(test);
        assert!(
            !reads(&after),
            "« {name} » switched off, and its field still reads on"
        );
        assert!(
            !is_marked(&app, name),
            "« {name} » switched off, and still shown on"
        );
        let mut only_its_field = after.clone();
        only_its_field.toolbar.show_logo = before.toolbar.show_logo;
        only_its_field.toolbar.show_labels = before.toolbar.show_labels;
        assert_eq!(
            only_its_field, before,
            "« {name} » switched off, and something other than its field changed",
        );
    }
}

#[test]
fn the_logo_text_is_typed_beside_the_logo_switch() {
    let test = "the_logo_text_is_typed_beside_the_logo_switch";
    let mut app = the_toolbar_page(test, Settings::default());
    let logo = the_page_s(&app, Role::CheckBox, "Logo")
        .expect("the switch « Logo »")
        .rect();
    let field = in_the_page(&app)
        .into_iter()
        .find(|node| {
            node.accesskit_node().role() == Role::TextInput
                && said(node).as_deref() == Some("Larissa 3D")
        })
        .map(|node| node.rect())
        .unwrap_or_else(|| {
            panic!(
                "no field holds the logo's text « Larissa 3D »: {:?}",
                texts(&app)
            )
        });
    assert!(
        on_the_row_of(logo, field) && field.left() >= logo.left(),
        "the logo's text stands at {field:?}, not beside « Logo » at {logo:?}",
    );

    driver::type_beside(&mut app, "Logo", "ATELIER");

    assert_eq!(driver::saved_settings(test).toolbar.logo_text, "ATELIER");
}

#[test]
fn each_row_of_the_tree_shows_its_type_or_its_key_beside_its_name() {
    let app = the_toolbar_page("each_row_shows_its_type_or_its_key", small_bar());

    let mut wrong = Vec::new();
    for (row, shown) in [
        ("Esquisse", "onglet"),
        ("Dessin", "groupe · 2"),
        ("Ligne", "L"),
        ("Exporter en STL…", "menu · 3"),
        ("Édition", "groupe · 2"),
        ("Annuler", "Cmd+Z"),
        ("Rétablir", "Cmd+Maj+Z"),
    ] {
        let beside = beside_the_row(&app, row);
        if !beside.iter().any(|text| text == shown) {
            wrong.push(format!(
                "« {row} » shows {beside:?} beside it, not « {shown} »"
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "the rows of the tree:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn the_seven_actions_are_greyed_while_nothing_is_selected_and_add_group_is_not() {
    let mut app = the_toolbar_page("the_seven_actions_are_greyed", small_bar());

    let mut wrong = Vec::new();
    for name in ACTIONS {
        match the_page_s(&app, Role::Button, name) {
            None => wrong.push(format!("no « {name} »")),
            Some(action) if !action.accesskit_node().is_disabled() => {
                wrong.push(format!("« {name} » can be pressed with nothing selected"));
            }
            Some(_) => {}
        }
    }
    match the_page_s(&app, Role::Button, "+ Groupe") {
        None => wrong.push("no « + Groupe »".to_string()),
        Some(add) if add.accesskit_node().is_disabled() => {
            wrong.push("« + Groupe » is greyed with nothing selected".to_string());
        }
        Some(_) => {}
    }
    assert!(
        wrong.is_empty(),
        "the actions, nothing selected:\n{}\nthe page reads {:?}",
        wrong.join("\n"),
        texts(&app),
    );

    select(&mut app, "Ligne");
    for name in ACTIONS {
        assert!(
            the_page_s(&app, Role::Button, name)
                .is_some_and(|action| !action.accesskit_node().is_disabled()),
            "« Ligne » selected, « {name} » is greyed or gone",
        );
    }
}

#[test]
fn each_action_does_to_the_selected_row_what_its_name_says() {
    let test = "each_action_does_what_its_name_says";
    let mut app = the_toolbar_page(test, small_bar());
    let mut expected = small_bar().toolbar;
    let mut wrong = Vec::new();
    let mut check = |expected: &ToolbarLayout, what: &str| {
        let saved = driver::saved_settings(test).toolbar;
        if saved != *expected {
            wrong.push(format!("{what}: the bar reads {:?}", saved.items));
        }
    };

    select(&mut app, "Cercle");
    click_in_the_page(&mut app, Role::Button, "↑");
    expected.shift(&[0, 0, 1], false);
    check(&expected, "« Cercle » moved up");
    click_in_the_page(&mut app, Role::Button, "↓");
    expected.shift(&[0, 0, 0], true);
    check(&expected, "« Cercle » moved back down");

    select(&mut app, "Exporter en STL…");
    click_in_the_page(&mut app, Role::Button, "Grouper");
    expected.nest(&[0, 1]);
    check(&expected, "« Exporter en STL… » grouped into « Dessin »");
    click_in_the_page(&mut app, Role::Button, "Dégrouper");
    expected.move_to(&[0, 0, 2], Landing::Between(vec![0, 1]));
    check(&expected, "« Exporter en STL… » ungrouped");

    select(&mut app, "Édition");
    driver::type_into(&mut app, "nom du groupe", "Atelier");
    click_in_the_page(&mut app, Role::Button, "Renommer");
    expected.rename(&[0, 2], "Atelier".to_string());
    check(&expected, "« Édition » renamed « Atelier »");

    click_in_the_page(&mut app, Role::Button, "+ Séparateur");
    expected.add(Item::Separator, &[0, 2]);
    check(&expected, "a separator added with « Atelier » selected");

    click_in_the_page(&mut app, Role::Button, "Retirer");
    expected.remove(&[0, 2]);
    check(&expected, "« Atelier » removed");

    driver::type_into(&mut app, "nom du groupe", "Gabarits");
    click_in_the_page(&mut app, Role::Button, "+ Groupe");
    expected.items.push(Item::group("Gabarits", Vec::new()));
    check(&expected, "« Gabarits » added");

    assert!(wrong.is_empty(), "the actions:\n{}", wrong.join("\n"));
}

#[test]
fn a_selected_group_offers_four_sizes_and_the_ribbon_follows_the_choice_at_once() {
    let test = "a_selected_group_offers_four_sizes";
    let mut app = a_part_and_the_toolbar_page(test, small_bar());
    let sizes = ["Grands", "Petits · 2 rangées", "Petits · 3 rangées", "Menu"];
    assert!(
        sizes
            .iter()
            .all(|size| the_page_s(&app, Role::Button, size).is_none()),
        "sizes are offered with nothing selected: {:?}",
        texts(&app),
    );
    let large = ribbon_button(&app, "Ligne");
    assert!(
        large.height() >= 64.0,
        "the premise: « Ligne », in the large group « Dessin », is {} high",
        large.height(),
    );

    select(&mut app, "Dessin");
    let offered = sizes.map(|size| {
        the_page_s(&app, Role::Button, size)
            .unwrap_or_else(|| panic!("« Dessin » selected, no « {size} »: {:?}", texts(&app)))
            .rect()
    });
    assert!(
        offered
            .windows(2)
            .all(|pair| pair[0].right() <= pair[1].left() + 1.0 && on_the_row_of(pair[0], pair[1])),
        "the four sizes do not stand left to right in this order: {offered:?}",
    );
    assert!(
        is_marked(&app, "Grands"),
        "« Dessin » is large, and « Grands » is not marked"
    );

    click_in_the_page(&mut app, Role::Button, "Petits · 3 rangées");

    let saved = driver::saved_settings(test).toolbar;
    assert!(
        matches!(
            saved.at(&[0, 0]),
            Some(Item::Group {
                size: GroupSize::SmallThreeRows,
                ..
            })
        ),
        "« Petits · 3 rangées » chosen, « Dessin » reads {:?}",
        saved.at(&[0, 0]),
    );
    let small = ribbon_button(&app, "Ligne");
    assert!(
        (small.height() - 20.0).abs() < 1.0,
        "« Dessin » made small on three rows, and « Ligne » on the ribbon is still {} high",
        small.height(),
    );
}

/// The application with a part open on `settings`, the preferences opened over
/// it on « Barre d'outils », the ribbon standing behind them.
fn a_part_and_the_toolbar_page(test: &str, settings: Settings) -> driver::App {
    let mut app = driver::open_with(test, ROOMY, settings);
    driver::create_a_part(&mut app, "Platine");
    driver::press_with_command(&mut app, egui::Key::Comma);
    open_the_toolbar_page(&mut app);
    app
}

/// The ribbon's button whose name starts with this: never a row of the tree
/// nor an entry of the list, which egui lays inside the preferences' window —
/// a window that may stand over the ribbon.
fn ribbon_button(app: &driver::App, name: &str) -> egui::Rect {
    let in_the_preferences: Vec<_> = the_window_node(app)
        .children_recursive()
        .map(|node| node.accesskit_node().id())
        .collect();
    app.query_all_by_role(Role::Button)
        .filter(|node| node.accesskit_node().bounding_box().is_some())
        .find(|node| {
            let read = node.accesskit_node();
            read.label().is_some_and(|read| read.starts_with(name))
                && !in_the_preferences.contains(&read.id())
        })
        .unwrap_or_else(|| panic!("the ribbon has no « {name} »: {:?}", driver::on_screen(app)))
        .rect()
}

#[test]
fn a_node_dragged_onto_a_group_becomes_its_last_child_and_stays_selected() {
    let test = "a_node_dragged_onto_a_group";
    let mut app = the_toolbar_page(test, drag_bar());

    let (undo, drawing) = (
        the_row_s_rect(&app, "Annuler"),
        the_row_s_rect(&app, "Dessin"),
    );
    driver::drag_and_drop(&mut app, undo.center(), drawing.center());

    let mut expected = drag_bar().toolbar;
    expected.move_to(&[0, 1, 0], Landing::Onto(vec![0, 0]));
    assert_eq!(
        driver::saved_settings(test).toolbar,
        expected,
        "« Annuler », let go on the middle of « Dessin », is not its last child",
    );
    assert!(
        is_marked(&app, "Annuler"),
        "« Annuler » moved, and not selected at its new place",
    );
}

#[test]
fn a_node_dragged_onto_the_line_between_two_siblings_lands_between_them() {
    let test = "a_node_dragged_between_two_siblings";
    let mut app = the_toolbar_page(test, drag_bar());
    let mut expected = drag_bar().toolbar;

    let (circle, line) = (
        the_row_s_rect(&app, "Cercle"),
        the_row_s_rect(&app, "Ligne"),
    );
    driver::drag_and_drop(&mut app, circle.center(), on_the_line_above(line));
    expected.move_to(&[0, 0, 1], Landing::Between(vec![0, 0, 0]));
    assert_eq!(
        driver::saved_settings(test).toolbar,
        expected,
        "« Cercle », let go on the line above « Ligne », is not before it",
    );

    let (edit, drawing) = (
        the_row_s_rect(&app, "Édition"),
        the_row_s_rect(&app, "Dessin"),
    );
    driver::drag_and_drop(&mut app, edit.center(), on_the_line_above(drawing));
    expected.move_to(&[0, 1], Landing::Between(vec![0, 0]));
    assert_eq!(
        driver::saved_settings(test).toolbar,
        expected,
        "the group « Édition », let go on the line above the group « Dessin », is not \
         before it but {:?}",
        driver::saved_settings(test).toolbar.items,
    );
}

#[test]
fn a_command_let_go_on_the_line_between_two_tabs_is_refused() {
    let test = "a_command_let_go_between_two_tabs";
    let mut app = the_toolbar_page(test, drag_bar());

    let (line, extrusion) = (
        the_row_s_rect(&app, "Ligne"),
        the_row_s_rect(&app, "Extrusion"),
    );
    driver::drag_and_drop(&mut app, line.center(), on_the_line_above(extrusion));

    assert_eq!(
        driver::saved_settings(test).toolbar,
        drag_bar().toolbar,
        "« Ligne », let go on the line between the tabs « Esquisse » and « Extrusion », was \
         taken",
    );
}

#[test]
fn a_command_dragged_from_the_list_onto_a_group_lands_in_it_selected() {
    let test = "a_command_dragged_from_the_list";
    let mut app = the_toolbar_page(test, drag_bar());
    driver::type_into(&mut app, SEARCH, "intelligente");

    let smart = the_entry_s_name(&mut app, "Cote intelligente");
    let drawing = the_row_s_rect(&app, "Dessin");
    driver::drag_and_drop(&mut app, smart.center(), drawing.center());

    let mut expected = drag_bar().toolbar;
    expected.insert(
        Item::Command(Command::DimensionAuto),
        Landing::Onto(vec![0, 0]),
    );
    assert_eq!(
        driver::saved_settings(test).toolbar,
        expected,
        "« Cote intelligente », let go on « Dessin », is not its last child",
    );
    assert!(
        is_marked(&app, "Cote intelligente"),
        "« Cote intelligente » put in the bar, and not selected there",
    );
}

/// What the search field waits for.
const SEARCH: &str = "Chercher une commande…";

/// Where the name of an entry of the list stands, once brought into view. A
/// command the bar does not hold is named nowhere else on the page.
fn the_entry_s_name(app: &mut driver::App, name: &str) -> egui::Rect {
    let find = |app: &driver::App| {
        in_the_page(app)
            .into_iter()
            .find(|node| {
                node.accesskit_node().role() != Role::TextInput
                    && said(node).as_deref() == Some(name)
            })
            .map(|node| node.rect())
    };
    let Some(_) = find(app) else {
        panic!("the list has no « {name} »: {:?}", texts(app));
    };
    in_the_page(app)
        .into_iter()
        .find(|node| {
            node.accesskit_node().role() != Role::TextInput && said(node).as_deref() == Some(name)
        })
        .expect("the entry just found")
        .scroll_to_me();
    app.run();
    find(app).expect("the entry just brought into view")
}

#[test]
fn the_list_holds_only_the_commands_outside_the_bar_under_their_family() {
    let app = the_toolbar_page(
        "the_list_holds_only_the_commands_outside",
        Settings::default(),
    );

    let entries = listed(&app);
    let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        OUTSIDE_THE_DEFAULT_BAR
            .iter()
            .flat_map(|(_, names)| names.iter().copied())
            .collect::<Vec<_>>(),
        "the page reads {:?}",
        texts(&app),
    );

    let column = the_list_column(&app);
    let mut above = the_search_field(&app).bottom();
    for (heading, names) in OUTSIDE_THE_DEFAULT_BAR {
        let first = entries
            .iter()
            .find(|(name, _)| name == names[0])
            .map(|(_, at)| *at)
            .expect("the first entry of a family, listed above");
        let written = in_the_page(&app).into_iter().any(|node| {
            let at = node.rect();
            node.accesskit_node().role() != Role::Button
                && said(&node).as_deref() == Some(heading)
                && at.left() >= column
                && at.top() >= above - 1.0
                && at.bottom() <= first.top() + 1.0
        });
        assert!(
            written,
            "« {heading} » is not written between {above} and « {} » at {first:?}",
            names[0],
        );
        above = entries
            .iter()
            .filter(|(name, _)| names.contains(&name.as_str()))
            .map(|(_, at)| at.bottom())
            .fold(above, f32::max);
    }

    assert!(
        where_the_page_reads(&app, "Commandes hors de la barre").is_some(),
        "the list is not headed « Commandes hors de la barre »: {:?}",
        texts(&app),
    );
    let stale: Vec<String> = texts(&app)
        .into_iter()
        .filter(|text| text.contains("racine"))
        .collect();
    assert!(stale.is_empty(), "the page still says {stale:?}");
}

#[test]
fn the_search_keeps_the_commands_whose_name_holds_it_whatever_the_case_and_the_accents() {
    let mut app = the_toolbar_page("the_search_keeps_the_commands", Settings::default());

    let column = the_list_column(&app);
    driver::type_into(&mut app, SEARCH, "COTÉ");

    let names: Vec<String> = listed_in(&app, column)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        names,
        [
            "Inverser les côtés",
            "Cote intelligente",
            "Cote point à point",
            "Cote de trait",
            "Cote d'angle",
            "Cote de rayon",
        ],
        "the search reads « COTÉ »; the page reads {:?}",
        texts(&app),
    );
}

#[test]
fn add_puts_the_command_in_the_selected_group_and_its_entry_leaves_the_list_till_removed() {
    let test = "add_puts_the_command_in_the_selected_group";
    let mut app = the_toolbar_page(test, drag_bar());
    let smart = "Cote intelligente".to_string();

    select(&mut app, "Dessin");
    add_from_the_list(&mut app, &smart);

    let mut expected = drag_bar().toolbar;
    expected.add(Item::Command(Command::DimensionAuto), &[0, 0]);
    assert_eq!(
        driver::saved_settings(test).toolbar,
        expected,
        "« Ajouter » on « Cote intelligente » with « Dessin » selected",
    );
    assert!(
        !listed_names(&app).contains(&smart),
        "« Cote intelligente » put in the bar, and still listed",
    );
    assert!(
        is_marked(&app, &smart),
        "« Cote intelligente » added, and not selected in the tree",
    );

    click_in_the_page(&mut app, Role::Button, "Retirer");
    assert_eq!(driver::saved_settings(test).toolbar, drag_bar().toolbar);
    assert!(
        listed_names(&app).contains(&smart),
        "« Cote intelligente » taken out of the bar, and not listed again",
    );
}

/// Presses the « Ajouter » on the row of that entry of the list.
fn add_from_the_list(app: &mut driver::App, name: &str) {
    the_add_of(app, name).scroll_to_me();
    app.run();
    the_add_of(app, name).click_accesskit();
    app.run();
}

/// The « Ajouter » on the row of that entry of the list.
fn the_add_of<'tree>(app: &'tree driver::App, name: &str) -> egui_kittest::Node<'tree> {
    let (_, entry) = listed(app)
        .into_iter()
        .find(|(listed, _)| listed == name)
        .unwrap_or_else(|| panic!("the list has no « {name} »: {:?}", listed_names(app)));
    in_the_page(app)
        .into_iter()
        .find(|node| {
            let read = node.accesskit_node();
            read.role() == Role::Button
                && read.label().as_deref() == Some("Ajouter")
                && on_the_row_of(entry, node.rect())
        })
        .expect("an « Ajouter » on the entry's row")
}

#[test]
fn the_hint_to_drag_a_command_stands_under_the_list() {
    let mut app = the_toolbar_page("the_hint_to_drag_a_command", Settings::default());
    let said = "Glissez une commande vers l'arbre pour la placer.";
    assert!(
        where_the_page_reads(&app, said).is_some(),
        "the page does not say how to place a command: {:?}",
        texts(&app),
    );

    let column = the_list_column(&app);
    driver::type_into(&mut app, SEARCH, "intelligente");
    let (_, last) = listed_in(&app, column)
        .pop()
        .unwrap_or_else(|| panic!("the search left no entry: {:?}", texts(&app)));
    let hint = where_the_page_reads(&app, said).expect("the hint, read above");

    assert!(
        hint.top() >= last.bottom() && hint.left() >= column,
        "the hint stands at {hint:?}, not under the list, whose last entry stands at {last:?}",
    );
}

#[test]
fn resetting_puts_back_the_whole_default_layout_without_asking() {
    let test = "resetting_puts_back_the_whole_default_layout";
    let mut own = drag_bar();
    own.toolbar.edge = Edge::Left;
    own.toolbar.show_logo = false;
    own.toolbar.logo_text = "ATELIER".to_string();
    own.toolbar.show_labels = false;
    let mut app = the_toolbar_page(test, own);

    click_in_the_page(&mut app, Role::Button, "Réinitialiser la barre d'outils");

    assert_eq!(
        driver::saved_settings(test).toolbar,
        ToolbarLayout::default(),
        "one press on « Réinitialiser la barre d'outils », and the tree, the position, the \
         switches and the logo's text are not all back",
    );
}

#[test]
fn a_command_removed_from_the_bar_still_answers_its_key_and_is_listed_on_the_right() {
    let mut app = driver::open_held_with(
        "a_command_removed_still_answers_its_key",
        Settings::default(),
    );
    driver::create_a_part(&mut app, "Platine");
    driver::press_with_command(&mut app, egui::Key::Comma);
    open_the_toolbar_page(&mut app);

    select(&mut app, "Ligne");
    click_in_the_page(&mut app, Role::Button, "Retirer");
    assert!(
        listed_names(&app).iter().any(|name| name == "Ligne"),
        "« Ligne » taken out of the bar, and not listed: {:?}",
        listed_names(&app),
    );

    driver::close_the_preferences(&mut app);
    assert!(
        driver::the_ribbon_s(&app, "Ligne (L)").is_none(),
        "the premise: « Ligne » is no longer on the ribbon",
    );
    driver::start_a_sketch(&mut app);
    driver::press(&mut app, egui::Key::L);
    driver::click_at_sketch_point(&mut app, driver::A_POINT_ABOVE_THE_ORIGIN);
    driver::click_at_sketch_point(&mut app, driver::A_POINT_BELOW_AND_RIGHT);
    driver::press(&mut app, egui::Key::Escape);

    assert!(
        driver::in_the_tree(&app, "Trait 1"),
        "L and two clicks drew no trait once « Ligne » was off the bar: {:?}",
        driver::on_screen(&app),
    );
}

#[test]
fn the_toolbar_page_shows_the_keys_and_records_none() {
    let test = "the_toolbar_page_shows_the_keys_and_records_none";
    let mut app = the_toolbar_page(test, small_bar());
    let keys = ["L", "Cmd+Z", "Cmd+Maj+Z"];
    assert!(
        keys.iter()
            .all(|key| texts(&app).iter().any(|text| text == key)),
        "the premise: the page shows the keys {keys:?}, and reads {:?}",
        texts(&app),
    );

    let pressable: Vec<&str> = keys
        .into_iter()
        .filter(|key| the_page_s(&app, Role::Button, key).is_some())
        .collect();
    assert!(
        pressable.is_empty(),
        "the toolbar's page offers {pressable:?} to be pressed, as the shortcuts' page does to \
         record a key",
    );

    let undo = in_the_page(&app)
        .into_iter()
        .find(|node| said(node).as_deref() == Some("Cmd+Z"))
        .map(|node| node.rect())
        .expect("the key of « Annuler », read above");
    driver::click_at(&mut app, undo.center());
    driver::key(&mut app, egui::Key::Q, "q");
    assert_eq!(
        driver::saved_settings(test).shortcuts,
        larissa_prefs::Shortcuts::default(),
        "a key pressed after a click on « Cmd+Z » in the toolbar's page changed a shortcut",
    );
}

/// The commands the default bar does not hold, under their family, in the
/// order of `Command::ALL`.
const OUTSIDE_THE_DEFAULT_BAR: [(&str, &[&str]); 6] = [
    (
        "Esquisse",
        &[
            "Terminer",
            "Recadrer",
            "Vue d'origine",
            "Matière devant",
            "Vue en coupe",
        ],
    ),
    ("Édition", &["Compacter l'historique", "Tout sélectionner"]),
    ("Outils de dessin", &["Inverser les côtés"]),
    (
        "Cotes",
        &[
            "Cote intelligente",
            "Cote point à point",
            "Cote de trait",
            "Cote d'angle",
            "Cote de rayon",
        ],
    ),
    (
        "Extrusion",
        &[
            "Appliquer",
            "Annuler l'extrusion",
            "Appliquer le chanfrein ou le congé",
        ],
    ),
    (
        "Fenêtre",
        &["Panneau Historique", "Ancrer / détacher la barre"],
    ),
];

#[test]
fn an_insertion_line_is_drawn_between_two_rows_while_a_node_is_carried_over_it() {
    let mut app = the_toolbar_page("an_insertion_line_is_drawn", drag_bar());
    let (circle, drawing, line) = (
        the_row_s_rect(&app, "Cercle"),
        the_row_s_rect(&app, "Dessin"),
        the_row_s_rect(&app, "Ligne"),
    );
    let between = egui::Rect::from_x_y_ranges(
        the_window(&app).left() + NAVIGATION..=the_window(&app).right(),
        drawing.bottom() - ON_THE_ROW..=line.top() + ON_THE_ROW,
    );
    assert!(
        horizontal_strokes_within(&app, between).is_empty(),
        "the premise: nothing is drawn across the tree between « Dessin » and « Ligne » \
         before a drag",
    );

    app.hover_at(circle.center());
    app.run();
    app.drag_at(circle.center());
    app.run();
    app.hover_at(circle.center() + egui::vec2(12.0, 12.0));
    app.run();
    app.hover_at(on_the_line_above(line));
    app.run();

    assert!(
        !horizontal_strokes_within(&app, between).is_empty(),
        "« Cercle » carried over the line above « Ligne », and no line is drawn between \
         « Dessin » at {drawing:?} and « Ligne » at {line:?}",
    );
}

/// How long a stroke across the tree is at the least, in points: longer than
/// any mark a row draws, shorter than the narrowest tree.
const ACROSS: f32 = 30.0;

/// Every horizontal stroke the last frame painted inside `band`: a line
/// segment, or a rectangle at most three points tall, at least `ACROSS` long.
fn horizontal_strokes_within(app: &driver::App, band: egui::Rect) -> Vec<egui::Rect> {
    let mut found = Vec::new();
    let mut pending: Vec<&egui::Shape> = app
        .output()
        .shapes
        .iter()
        .map(|clipped| &clipped.shape)
        .collect();
    while let Some(shape) = pending.pop() {
        let drawn = match shape {
            egui::Shape::Vec(group) => {
                pending.extend(group);
                continue;
            }
            egui::Shape::LineSegment { points, .. } if (points[0].y - points[1].y).abs() < 0.5 => {
                egui::Rect::from_two_pos(points[0], points[1])
            }
            egui::Shape::Rect(rect) if rect.rect.height() <= 3.0 => rect.rect,
            _ => continue,
        };
        if drawn.width() >= ACROSS && band.contains(drawn.center()) {
            found.push(drawn);
        }
    }
    found
}

#[test]
fn the_rows_of_the_tree_stand_flush_one_under_the_other() {
    let app = the_toolbar_page("the_rows_of_the_tree_stand_flush", drag_bar());

    let rows = DRAG_BAR_ROWS.map(|name| the_row_s_rect(&app, name));
    let apart: Vec<String> = rows
        .windows(2)
        .zip(DRAG_BAR_ROWS.windows(2))
        .filter(|(pair, _)| (pair[1].top() - pair[0].bottom()).abs() > 1.0)
        .map(|(pair, names)| {
            format!(
                "« {} » ends at {}, « {} » starts at {}",
                names[0],
                pair[0].bottom(),
                names[1],
                pair[1].top(),
            )
        })
        .collect();
    assert!(
        apart.is_empty(),
        "a strip between two rows belongs to neither, and a drop there is lost:\n{}",
        apart.join("\n"),
    );
}

#[test]
fn a_node_let_go_on_the_boundary_between_two_rows_lands_between_them() {
    let test = "a_node_let_go_on_the_boundary_between_two_rows";
    let mut app = the_toolbar_page(test, drag_bar());
    let (undo, line, circle) = (
        the_row_s_rect(&app, "Annuler"),
        the_row_s_rect(&app, "Ligne"),
        the_row_s_rect(&app, "Cercle"),
    );

    let boundary = egui::pos2(line.center().x, (line.bottom() + circle.top()) / 2.0);
    driver::drag_and_drop(&mut app, undo.center(), boundary);

    let mut expected = drag_bar().toolbar;
    expected.move_to(&[0, 1, 0], Landing::Between(vec![0, 0, 1]));
    assert_eq!(
        driver::saved_settings(test).toolbar,
        expected,
        "« Annuler », let go where « Ligne » meets « Cercle », is not between them",
    );
}

#[test]
fn the_insertion_line_stands_still_across_the_boundary_between_two_rows() {
    let mut app = the_toolbar_page("the_insertion_line_stands_still", drag_bar());
    let (undo, line, circle) = (
        the_row_s_rect(&app, "Annuler"),
        the_row_s_rect(&app, "Ligne"),
        the_row_s_rect(&app, "Cercle"),
    );
    let around = egui::Rect::from_x_y_ranges(
        the_window(&app).left() + NAVIGATION..=the_window(&app).right(),
        line.center().y..=circle.center().y,
    );

    carry(&mut app, undo.center());
    let mut drawn_at = Vec::new();
    for y in [line.bottom() - 1.0, circle.top() + 1.0] {
        app.hover_at(egui::pos2(line.center().x, y));
        app.run();
        let strokes = horizontal_strokes_within(&app, around);
        assert_eq!(
            strokes.len(),
            1,
            "« Annuler » carried at y = {y}, between « Ligne » and « Cercle »: {strokes:?}",
        );
        drawn_at.push(strokes[0].center().y);
    }

    assert!(
        (drawn_at[0] - drawn_at[1]).abs() <= 1.0,
        "the line between « Ligne » and « Cercle » jumps from {} to {} as the pointer crosses \
         where they meet",
        drawn_at[0],
        drawn_at[1],
    );
}

/// Takes what lies under `from` and starts carrying it, the button held.
fn carry(app: &mut driver::App, from: egui::Pos2) {
    app.hover_at(from);
    app.run();
    app.drag_at(from);
    app.run();
    app.hover_at(from + egui::vec2(12.0, 12.0));
    app.run();
}

#[test]
fn selecting_a_row_moves_no_row_of_the_tree() {
    let mut app = the_toolbar_page("selecting_a_row_moves_no_row", drag_bar());
    let before = the_row_s_rect(&app, "Ligne").top();

    for (selected, what) in [
        ("Dessin", "the group « Dessin »"),
        ("Cercle", "the command « Cercle »"),
    ] {
        select(&mut app, selected);
        let after = the_row_s_rect(&app, "Ligne").top();
        assert!(
            (after - before).abs() <= 1.0,
            "{what} selected, « Ligne » moved from y = {before} to y = {after}",
        );
    }
}

#[test]
fn where_a_node_lands_follows_how_far_down_the_row_it_is_let_go() {
    for (case, row, down, landing, what) in [
        (
            "below_a_command",
            "Ligne",
            0.75,
            Landing::Between(vec![0, 0, 1]),
            "in the lower half of « Ligne »: after it",
        ),
        (
            "below_the_last_child",
            "Ajout de matière",
            0.75,
            Landing::Between(vec![1, 0, 1]),
            "in the lower half of « Ajout de matière », the last of « Matière »: last in it",
        ),
        (
            "low_on_a_group",
            "Dessin",
            0.9,
            Landing::Onto(vec![0, 0]),
            "on the bottom of the group « Dessin »: into it",
        ),
        (
            "above_a_command",
            "Cercle",
            0.4,
            Landing::Between(vec![0, 0, 1]),
            "in the upper half of « Cercle », past its top fifth: before it",
        ),
    ] {
        let test = format!("where_a_node_lands_{case}");
        let mut app = the_toolbar_page(&test, drag_bar());
        let (undo, onto) = (the_row_s_rect(&app, "Annuler"), the_row_s_rect(&app, row));

        let at = egui::pos2(onto.center().x, onto.top() + onto.height() * down);
        driver::drag_and_drop(&mut app, undo.center(), at);

        let mut expected = drag_bar().toolbar;
        expected.move_to(&[0, 1, 0], landing);
        assert_eq!(
            driver::saved_settings(&test).toolbar,
            expected,
            "« Annuler » let go {what}",
        );
    }
}

#[test]
fn no_mark_is_drawn_where_the_drop_would_be_refused() {
    let mut onto_a_group = the_toolbar_page("no_mark_where_refused_control", drag_bar());
    let (undo, drawing) = (
        the_row_s_rect(&onto_a_group, "Annuler"),
        the_row_s_rect(&onto_a_group, "Dessin"),
    );
    carry(&mut onto_a_group, undo.center());
    onto_a_group.hover_at(drawing.center());
    onto_a_group.run();
    assert!(
        !outlines_around(&onto_a_group, drawing).is_empty(),
        "the premise: « Annuler » carried onto « Dessin », which takes it, outlines it",
    );

    let mut between_tabs = the_toolbar_page("no_mark_where_refused_between_tabs", drag_bar());
    let (line, undo, extrusion) = (
        the_row_s_rect(&between_tabs, "Ligne"),
        the_row_s_rect(&between_tabs, "Annuler"),
        the_row_s_rect(&between_tabs, "Extrusion"),
    );
    let above_the_tab = egui::Rect::from_x_y_ranges(
        the_window(&between_tabs).left() + NAVIGATION..=the_window(&between_tabs).right(),
        undo.center().y..=extrusion.center().y,
    );
    carry(&mut between_tabs, line.center());
    between_tabs.hover_at(on_the_line_above(extrusion));
    between_tabs.run();
    assert!(
        horizontal_strokes_within(&between_tabs, above_the_tab).is_empty(),
        "« Ligne », a command, carried over the line between two tabs where it would be refused, \
         and a line is drawn there",
    );

    let mut within_itself = the_toolbar_page("no_mark_where_refused_within_itself", drag_bar());
    let (drawing, line) = (
        the_row_s_rect(&within_itself, "Dessin"),
        the_row_s_rect(&within_itself, "Ligne"),
    );
    let around_the_line = egui::Rect::from_x_y_ranges(
        the_window(&within_itself).left() + NAVIGATION..=the_window(&within_itself).right(),
        line.top() - ON_THE_ROW..=line.bottom() + ON_THE_ROW,
    );
    carry(&mut within_itself, drawing.center());
    within_itself.hover_at(drawing.center());
    within_itself.run();
    assert!(
        outlines_around(&within_itself, drawing).is_empty(),
        "the group « Dessin », carried over itself, is outlined as if it would go into itself",
    );
    within_itself.hover_at(egui::pos2(
        line.center().x,
        line.top() + line.height() * 0.75,
    ));
    within_itself.run();
    assert!(
        horizontal_strokes_within(&within_itself, around_the_line).is_empty(),
        "the group « Dessin », carried over « Ligne » within it, is shown a line to go to",
    );
}

/// Every rectangle the last frame stroked around `row`: its top, its bottom
/// and its left within a few points of the row's, reaching at least the row's
/// right — the outline of a group taking what is let go, which may run on
/// over what stands beside its name.
fn outlines_around(app: &driver::App, row: egui::Rect) -> Vec<egui::Rect> {
    let mut found = Vec::new();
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
                if rect.stroke.width > 0.0
                    && (rect.rect.top() - row.top()).abs() <= ON_THE_ROW
                    && (rect.rect.bottom() - row.bottom()).abs() <= ON_THE_ROW
                    && (rect.rect.left() - row.left()).abs() <= ON_THE_ROW
                    && rect.rect.right() >= row.right() - ON_THE_ROW =>
            {
                found.push(rect.rect);
            }
            _ => {}
        }
    }
    found
}

/// The rows of `drag_bar`, top to bottom.
const DRAG_BAR_ROWS: [&str; 9] = [
    "Esquisse",
    "Dessin",
    "Ligne",
    "Cercle",
    "Édition",
    "Annuler",
    "Extrusion",
    "Matière",
    "Ajout de matière",
];

/// A bar of nine rows, which the tree shows whole:
///
/// ```text
/// [0]     Esquisse, a tab       [1]     Extrusion, a tab
/// [0,0]     Dessin              [1,0]     Matière
/// [0,0,0]     Ligne             [1,0,0]     Ajout de matière
/// [0,0,1]     Cercle
/// [0,1]     Édition
/// [0,1,0]     Annuler
/// ```
fn drag_bar() -> Settings {
    use Command as C;
    let mut settings = Settings::default();
    settings.toolbar.items = vec![
        Item::group(
            "sketch",
            vec![
                Item::group(
                    "drawing",
                    vec![Item::Command(C::ToolLine), Item::Command(C::ToolCircle)],
                ),
                Item::group("edit", vec![Item::Command(C::Undo)]),
            ],
        ),
        Item::group(
            "extrusion",
            vec![Item::group("matter", vec![Item::Command(C::ExtrusionAdd)])],
        ),
    ];
    settings
}

/// Where a pointer lets go on the line drawn above a row: a fifth of the way
/// down it, well inside the row and near its top edge.
fn on_the_line_above(row: egui::Rect) -> egui::Pos2 {
    egui::pos2(row.center().x, row.top() + row.height() / 5.0)
}

/// The actions on the selection, as the issue names them.
const ACTIONS: [&str; 7] = [
    "Grouper",
    "Dégrouper",
    "↑",
    "↓",
    "Renommer",
    "+ Séparateur",
    "Retirer",
];

/// Selects the row of the tree named so, by a click on it.
fn select(app: &mut driver::App, row: &str) {
    the_row(app, row)
        .unwrap_or_else(|| panic!("the tree has no row « {row} »: {:?}", texts(app)))
        .scroll_to_me();
    app.run();
    the_row(app, row)
        .expect("the row just brought into view")
        .click();
    app.run();
}

/// A bar small enough for its whole tree to stand in view:
///
/// ```text
/// [0]     Esquisse, a tab        [1]     Extrusion, a tab
/// [0,0]     Dessin               [1,0]     Matière
/// [0,0,0]     Ligne              [1,0,0]     Ajout de matière
/// [0,0,1]     Cercle
/// [0,1]     Exporter en STL…, a menu
/// [0,1,0]     Grossière
/// [0,1,1]     Normale
/// [0,1,2]     Fine
/// [0,2]     Édition
/// [0,2,0]     Annuler
/// [0,2,1]     Rétablir
/// ```
fn small_bar() -> Settings {
    use Command as C;
    let mut settings = Settings::default();
    settings.toolbar.items = vec![
        Item::group(
            "sketch",
            vec![
                Item::group(
                    "drawing",
                    vec![Item::Command(C::ToolLine), Item::Command(C::ToolCircle)],
                ),
                Item::Group {
                    name: "stl".to_string(),
                    size: GroupSize::Menu,
                    items: vec![
                        Item::Command(C::ExportStlCoarse),
                        Item::Command(C::ExportStlNormal),
                        Item::Command(C::ExportStlFine),
                    ],
                },
                Item::group("edit", vec![Item::Command(C::Undo), Item::Command(C::Redo)]),
            ],
        ),
        Item::group(
            "extrusion",
            vec![Item::group("matter", vec![Item::Command(C::ExtrusionAdd)])],
        ),
    ];
    settings
}

/// The row of the tree named exactly so: a button of the page. A command is
/// either in the bar or in the list, never both, and no command is named as a
/// group is.
fn the_row<'tree>(app: &'tree driver::App, name: &str) -> Option<egui_kittest::Node<'tree>> {
    the_page_s(app, Role::Button, name)
}

fn the_row_s_rect(app: &driver::App, name: &str) -> egui::Rect {
    the_row(app, name)
        .unwrap_or_else(|| panic!("the tree has no row « {name} »: {:?}", texts(app)))
        .rect()
}

/// What stands on a row of the tree, right of its name, that is not a button.
fn beside_the_row(app: &driver::App, name: &str) -> Vec<String> {
    let row = the_row_s_rect(app, name);
    in_the_page(app)
        .iter()
        .filter(|node| {
            node.accesskit_node().role() != Role::Button
                && on_the_row_of(row, node.rect())
                && node.rect().left() >= row.right() - 1.0
        })
        .filter_map(said)
        .collect()
}

/// The entries of the list, top to bottom: each the name standing on the row
/// of an « Ajouter », left of it, in the list's column — the search field's,
/// whatever stands beside it on the same line.
fn listed(app: &driver::App) -> Vec<(String, egui::Rect)> {
    listed_in(app, the_list_column(app))
}

/// The same, in a column already measured: the search field announces what it
/// waits for only while it is empty.
fn listed_in(app: &driver::App, column: f32) -> Vec<(String, egui::Rect)> {
    let page = in_the_page(app);
    let mut entries: Vec<(String, egui::Rect)> = page
        .iter()
        .filter(|node| {
            let read = node.accesskit_node();
            read.role() == Role::Button && read.label().as_deref() == Some("Ajouter")
        })
        .filter_map(|add| {
            let add = add.rect();
            page.iter()
                .filter(|node| {
                    let at = node.rect();
                    on_the_row_of(add, at) && at.left() >= column && at.right() <= add.left() + 1.0
                })
                .filter_map(|node| said(node).map(|name| (name, node.rect())))
                .filter(|(name, _)| !name.is_empty())
                .min_by(|one, other| one.1.left().total_cmp(&other.1.left()))
        })
        .collect();
    entries.sort_by(|one, other| one.1.top().total_cmp(&other.1.top()));
    entries
}

fn listed_names(app: &driver::App) -> Vec<String> {
    listed(app).into_iter().map(|(name, _)| name).collect()
}

/// Where the list's column starts: the search field's left edge, give or take.
fn the_list_column(app: &driver::App) -> f32 {
    the_search_field(app).left() - ON_THE_ROW
}

fn the_search_field(app: &driver::App) -> egui::Rect {
    in_the_page(app)
        .into_iter()
        .find(|node| {
            let read = node.accesskit_node();
            read.role() == Role::TextInput && read.placeholder() == Some(SEARCH)
        })
        .unwrap_or_else(|| panic!("no field waits for « {SEARCH} »: {:?}", texts(app)))
        .rect()
}

/// The application on its home screen with `settings` saved before it opened,
/// the preferences open on « Barre d'outils ».
fn the_toolbar_page(test: &str, settings: Settings) -> driver::App {
    let mut app = driver::open_with(test, ROOMY, settings);
    driver::click_exactly(&mut app, "⚙ Préférences");
    open_the_toolbar_page(&mut app);
    app
}

/// A screen with room for the preferences at their full size.
const ROOMY: egui::Vec2 = egui::vec2(1600.0, 1000.0);

/// The navigation's width: the page stands right of it.
const NAVIGATION: f32 = 210.0;

/// How far from one another the middles of two things on one row may stand.
const ON_THE_ROW: f32 = 4.0;

fn open_the_toolbar_page(app: &mut driver::App) {
    {
        let window = the_window(app);
        let entry = the_window_node(app)
            .children_recursive()
            .find(|node| {
                let read = node.accesskit_node();
                read.role() == Role::Button
                    && read.label().as_deref() == Some("Barre d'outils")
                    && node.rect().right() <= window.left() + NAVIGATION
            })
            .unwrap_or_else(|| panic!("the navigation has no « Barre d'outils »"));
        entry.click();
    }
    app.run();
}

fn the_window_node(app: &driver::App) -> egui_kittest::Node<'_> {
    app.query_all_by_role(Role::Window)
        .find(|node| node.accesskit_node().label().as_deref() == Some("Préférences"))
        .unwrap_or_else(|| {
            panic!(
                "no window is named « Préférences »; the screen names {:?}",
                driver::on_screen(app),
            )
        })
}

fn the_window(app: &driver::App) -> egui::Rect {
    the_window_node(app).rect()
}

/// Every node of the page: inside the preferences, right of their navigation.
fn in_the_page(app: &driver::App) -> Vec<egui_kittest::Node<'_>> {
    let page = the_window(app).left() + NAVIGATION;
    the_window_node(app)
        .children_recursive()
        .filter(|node| node.accesskit_node().bounding_box().is_some() && node.rect().left() >= page)
        .collect()
}

/// What a node says: its name, or a text's value.
fn said(node: &egui_kittest::Node<'_>) -> Option<String> {
    let read = node.accesskit_node();
    read.label().or_else(|| read.value())
}

/// Every text of the page, in the order it is laid out.
fn texts(app: &driver::App) -> Vec<String> {
    in_the_page(app).iter().filter_map(said).collect()
}

/// Where a text of the page, not a button nor a field, reads exactly this.
fn where_the_page_reads(app: &driver::App, text: &str) -> Option<egui::Rect> {
    in_the_page(app)
        .into_iter()
        .find(|node| {
            !matches!(
                node.accesskit_node().role(),
                Role::Button | Role::TextInput | Role::CheckBox
            ) && said(node).as_deref() == Some(text)
        })
        .map(|node| node.rect())
}

/// The first control of the page of that role named exactly so.
fn the_page_s<'tree>(
    app: &'tree driver::App,
    role: Role,
    name: &str,
) -> Option<egui_kittest::Node<'tree>> {
    in_the_page(app).into_iter().find(|node| {
        let read = node.accesskit_node();
        read.role() == role && read.label().as_deref() == Some(name)
    })
}

/// Brings that control into view and clicks it as a screen reader would: the
/// page, the tree and the list each scroll.
fn click_in_the_page(app: &mut driver::App, role: Role, name: &str) {
    the_page_s(app, role, name)
        .unwrap_or_else(|| panic!("the page has no {role:?} « {name} »: {:?}", texts(app)))
        .scroll_to_me();
    app.run();
    the_page_s(app, role, name)
        .expect("the control just brought into view")
        .click_accesskit();
    app.run();
}

fn is_marked(app: &driver::App, name: &str) -> bool {
    in_the_page(app).iter().any(|node| {
        let read = node.accesskit_node();
        read.label().as_deref() == Some(name) && read.toggled() == Some(Toggled::True)
    })
}

fn on_the_row_of(one: egui::Rect, other: egui::Rect) -> bool {
    (one.center().y - other.center().y).abs() <= ON_THE_ROW
}
