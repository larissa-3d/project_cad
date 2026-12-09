//! What app · screens/settings/toolbar/state.rs is held to.
//!
//! Closes #747 — the whole transcription is in
//! `crates/app/tests/the_toolbar_editor.rs`; these bullets are the ones the
//! editor's presenter answers, with no window.
//! - The tree shows tab › group › command or menu. Each node carries its icon,
//!   its shortcut key (C14) and its type: « onglet » for a top-level group,
//!   « groupe · n » for a nested group, « menu · n » for a group of size
//!   `Menu`, `n` being its direct children — the rows in the tree's order, each
//!   with what it reads, `the_tree_lists_every_node_in_order_a_tab_first_then_what_it_holds`;
//!   the type, `a_group_s_row_says_tab_group_or_menu_and_counts_its_direct_children`;
//!   the key, read from the profile's own shortcuts,
//!   `a_command_s_row_carries_the_key_the_profile_binds_to_it`. Decided when
//!   the work was opened: a command and a separator read no type, and a
//!   top-level group reads « onglet » whatever its size. The icon is the
//!   drawing's. Found in review: each row says what it stands for, a group or
//!   which command, so that the drawing never reads the bar again for a row
//!   built before an action changed it — the first test above
//! - A node is dragged: an insertion line appears between two siblings of any
//!   level and dropping there puts the node there; dropping on a group makes it
//!   that group's last child — found in review, the share decided here: where
//!   a drop lands on a row, from how far down it is let go — the line above
//!   over its top fifth, the rest of a group the group itself, the rest of any
//!   other row split at its middle between the line above and the line below —
//!   `where_a_drop_lands_on_a_row_depends_on_how_far_down_it_is_let_go`; and
//!   whether a drop would be taken, asked of a copy of the bar so that a mark
//!   is drawn only where it would —
//!   `a_drop_is_accepted_only_where_it_would_be_taken_and_asking_changes_nothing`
//! - The actions keep their effect: « Grouper » (nest), « Dégrouper »
//!   (unnest), ↑, ↓, « Renommer », « + Séparateur », « Retirer ». All are
//!   disabled while nothing is selected —
//!   `nothing_selected_greys_the_actions_and_none_of_them_touches_the_bar`,
//!   which also presses each one with nothing selected;
//!   `group_nests_the_selected_node_in_the_group_before_it_and_ungroup_takes_it_back_out`,
//!   `the_arrows_move_the_selected_node_among_its_siblings_and_the_selection_follows`,
//!   `rename_gives_the_selected_group_the_typed_name_and_empties_the_field`,
//!   `remove_takes_the_selected_node_out_of_the_bar_and_nothing_stays_selected`.
//!   Decided on the issue: « + Séparateur » puts the separator where
//!   « Ajouter » would put a command, the selection staying —
//!   `a_separator_goes_where_add_would_put_a_command_and_the_selection_stays`;
//!   « + Groupe » and its name field are kept, every edit of today being kept,
//!   and the new group lands at the end of the root as today, under the name
//!   typed or « Groupe » —
//!   `a_new_group_lands_at_the_end_of_the_root_under_the_typed_name_or_as_groupe`
//! - With a group selected, a segmented selector offers « Grands », « Petits ·
//!   2 rangées », « Petits · 3 rangées » and « Menu ». The choice writes the
//!   group's `GroupSize` in the profile and the ribbon follows at once —
//!   `a_selected_group_is_offered_four_sizes_in_order_its_own_marked_and_nothing_else_is`,
//!   `choosing_a_size_writes_it_on_the_selected_group_and_nowhere_else`; how
//!   the ribbon draws each size is held in `crates/app/tests/ribbon_groups.rs`,
//!   by `a_large_group_draws_large_buttons` and the tests beside it
//! - Dropping a group into itself or one of its descendants is refused: the bar
//!   does not change. A moved node stays selected at its new place —
//!   `a_dragged_node_is_selected_at_its_new_place`, whatever was selected
//!   before; `a_refused_drop_leaves_the_bar_and_the_selection_as_they_were`
//! - The right-hand list shows only the commands absent from the tree, under
//!   their family. A command added to the bar leaves the list; a command
//!   removed from the bar comes back to it —
//!   `the_list_holds_the_commands_outside_the_bar_under_their_family_in_the_order_of_all`,
//!   `a_command_added_leaves_the_list_and_comes_back_once_removed`
//! - A search field filters that list on the displayed name, ignoring case and
//!   accents —
//!   `the_search_keeps_the_names_holding_it_whatever_the_case_and_the_accents`.
//!   Decided when the work was opened: a family none of whose commands is left
//!   is not shown, a heading is never searched, and an emptied field lists
//!   everything again —
//!   `a_search_no_name_holds_shows_no_family_and_an_emptied_one_shows_them_all`
//! - « Ajouter » puts the command in the selected group, or in the group
//!   holding the selection; with no selection, in the first group of the bar —
//!   `add_puts_the_command_where_the_bar_says_and_selects_it_there`. Decided
//!   when the work was opened: the command added is selected, so that the tree
//!   shows where it went
//! - A command of the list can also be dragged into the tree, under the rules 6
//!   to 8 — `a_command_dropped_from_the_list_lands_there_selected_and_never_at_the_root`,
//!   selected as « Ajouter » leaves it
//! - « Réinitialiser la barre d'outils » puts the whole `ToolbarLayout` of the
//!   active profile back to the redesign's ribbon — tree, position and
//!   switches — with no confirmation, as the button does today —
//!   `reset_puts_back_the_whole_default_layout_and_nothing_stays_selected`;
//!   nothing waits for an answer between the press and the reset

use larissa_prefs::{Chord, Command, Edge, Item, Key, Landing, Shortcuts, ToolbarLayout};

use super::*;
use crate::lang::Catalogue;

/// Two tabs, one of them holding a menu:
///
/// ```text
/// [0]       A                 [1]     B
/// [0,0]       a1              [1,0]     b1
/// [0,0,0]       Undo          [1,0,0]     ExportStep
/// [0,0,1]       Redo          [1,0,1]     |
/// [0,0,2]       NewSketch
/// [0,1]       a2
/// [0,1,0]       ToolLine
/// [0,1,1]       a2x, a menu
/// [0,1,1,0]       ToolArc
/// [0,1,1,1]       ArcByCenter
/// ```
fn two_tabs() -> ToolbarLayout {
    use Command as C;
    ToolbarLayout {
        items: vec![
            Item::group(
                "A",
                vec![
                    Item::group(
                        "a1",
                        vec![
                            Item::Command(C::Undo),
                            Item::Command(C::Redo),
                            Item::Command(C::NewSketch),
                        ],
                    ),
                    Item::group(
                        "a2",
                        vec![
                            Item::Command(C::ToolLine),
                            Item::Group {
                                name: "a2x".to_string(),
                                size: GroupSize::Menu,
                                items: vec![
                                    Item::Command(C::ToolArc),
                                    Item::Command(C::ArcByCenter),
                                ],
                            },
                        ],
                    ),
                ],
            ),
            Item::group(
                "B",
                vec![Item::group(
                    "b1",
                    vec![Item::Command(C::ExportStep), Item::Separator],
                )],
            ),
        ],
        ..ToolbarLayout::default()
    }
}

#[test]
fn nothing_selected_greys_the_actions_and_none_of_them_touches_the_bar() {
    let mut editor = ToolbarEditor {
        name: "Workshop".to_string(),
        ..ToolbarEditor::default()
    };
    let mut bar = two_tabs();

    assert!(
        !editor.actions_enabled(),
        "nothing is selected, and the actions can be pressed",
    );
    editor.group(&mut bar);
    editor.ungroup(&mut bar);
    editor.move_up(&mut bar);
    editor.move_down(&mut bar);
    editor.rename(&mut bar);
    editor.add_separator(&mut bar);
    editor.remove(&mut bar);
    assert_eq!(
        bar,
        two_tabs(),
        "an action pressed with nothing selected changed the bar",
    );

    editor.select(vec![0, 0, 1]);
    assert!(
        editor.actions_enabled(),
        "Redo is selected, and the actions are greyed",
    );
}

#[test]
fn group_nests_the_selected_node_in_the_group_before_it_and_ungroup_takes_it_back_out() {
    let mut editor = ToolbarEditor::default();
    let mut bar = two_tabs();
    editor.select(vec![0, 1]);

    editor.group(&mut bar);
    assert_eq!(
        bar.at(&[0, 0, 3]),
        two_tabs().at(&[0, 1]),
        "a2 is not the last of a1, the group before it",
    );
    assert_eq!(editor.selected(), [0, 0, 3], "the selection stayed behind");

    editor.ungroup(&mut bar);
    assert_eq!(bar, two_tabs(), "a2 did not come back out, just after a1");
    assert_eq!(editor.selected(), [0, 1], "the selection stayed behind");
}

#[test]
fn the_arrows_move_the_selected_node_among_its_siblings_and_the_selection_follows() {
    let mut editor = ToolbarEditor::default();
    let mut bar = two_tabs();
    editor.select(vec![0, 0, 0]);

    editor.move_down(&mut bar);
    assert_eq!(
        bar.at(&[0, 0, 1]),
        Some(&Item::Command(Command::Undo)),
        "↓ left Undo where it was",
    );
    assert_eq!(editor.selected(), [0, 0, 1], "the selection stayed behind");

    editor.move_up(&mut bar);
    assert_eq!(bar, two_tabs(), "↑ did not put Undo back first");
    assert_eq!(editor.selected(), [0, 0, 0], "the selection stayed behind");
}

#[test]
fn rename_gives_the_selected_group_the_typed_name_and_empties_the_field() {
    let mut editor = ToolbarEditor::default();
    let mut bar = two_tabs();
    editor.select(vec![0, 1]);
    editor.name = "  Curves ".to_string();

    editor.rename(&mut bar);

    assert!(
        matches!(bar.at(&[0, 1]), Some(Item::Group { name, .. }) if name == "Curves"),
        "a2 is not named after what was typed: {:?}",
        bar.at(&[0, 1]),
    );
    assert_eq!(editor.name, "", "the name typed is still in the field");
    assert_eq!(editor.selected(), [0, 1]);
}

#[test]
fn a_separator_goes_where_add_would_put_a_command_and_the_selection_stays() {
    let mut beside_a_command = two_tabs();
    let mut editor = ToolbarEditor::default();
    editor.select(vec![0, 0, 1]);
    editor.add_separator(&mut beside_a_command);
    assert_eq!(
        beside_a_command.at(&[0, 0, 3]),
        Some(&Item::Separator),
        "Redo selected: the separator is not last in a1, the group holding it",
    );
    assert_eq!(editor.selected(), [0, 0, 1], "the selection moved");

    let mut in_a_group = two_tabs();
    let mut editor = ToolbarEditor::default();
    editor.select(vec![0, 1]);
    editor.add_separator(&mut in_a_group);
    assert_eq!(
        in_a_group.at(&[0, 1, 2]),
        Some(&Item::Separator),
        "a2 selected: the separator is not last in a2",
    );
    assert_eq!(editor.selected(), [0, 1], "the selection moved");
}

#[test]
fn remove_takes_the_selected_node_out_of_the_bar_and_nothing_stays_selected() {
    let mut editor = ToolbarEditor::default();
    let mut bar = two_tabs();
    editor.select(vec![0, 0, 1]);

    editor.remove(&mut bar);

    let mut expected = two_tabs();
    expected.remove(&[0, 0, 1]);
    assert_eq!(bar, expected, "Redo is still in a1");
    assert!(
        editor.selected().is_empty(),
        "{:?} is still selected",
        editor.selected(),
    );
}

#[test]
fn a_new_group_lands_at_the_end_of_the_root_under_the_typed_name_or_as_groupe() {
    let lang = Catalogue::french();
    let mut editor = ToolbarEditor::default();
    let mut bar = two_tabs();

    editor.select(vec![0, 1]);
    editor.name = " Curves ".to_string();
    editor.add_group(&mut bar, &lang);
    assert_eq!(
        bar.items.get(2),
        Some(&Item::group("Curves", vec![])),
        "with a2 selected, the new group is not last at the root, under the name typed",
    );
    assert_eq!(editor.name, "", "the name typed is still in the field");

    editor.select(Vec::new());
    editor.add_group(&mut bar, &lang);
    assert_eq!(
        bar.items.get(3),
        Some(&Item::group("Groupe", vec![])),
        "with nothing typed and nothing selected, the new group is not « Groupe », last at the root",
    );
    assert_eq!(bar.items.len(), 4);
}

#[test]
fn a_selected_group_is_offered_four_sizes_in_order_its_own_marked_and_nothing_else_is() {
    let lang = Catalogue::french();
    let bar = two_tabs();
    let mut editor = ToolbarEditor::default();

    for (selected, what) in [
        (vec![], "nothing"),
        (vec![0, 0, 0], "the command Undo"),
        (vec![1, 0, 1], "a separator"),
    ] {
        editor.select(selected);
        assert_eq!(
            editor.size_choice(&bar, &lang),
            None,
            "with {what} selected, sizes are offered",
        );
    }

    editor.select(vec![0, 1, 1]);
    let offered = editor
        .size_choice(&bar, &lang)
        .expect("with the group a2x selected, no size is offered");
    let options: Vec<(&str, GroupSize)> = offered
        .options
        .iter()
        .map(|(name, size)| (name.as_str(), *size))
        .collect();
    assert_eq!(
        options,
        [
            ("Grands", GroupSize::Large),
            ("Petits · 2 rangées", GroupSize::SmallTwoRows),
            ("Petits · 3 rangées", GroupSize::SmallThreeRows),
            ("Menu", GroupSize::Menu),
        ],
    );
    assert_eq!(offered.current, GroupSize::Menu, "a2x is a menu");
}

#[test]
fn choosing_a_size_writes_it_on_the_selected_group_and_nowhere_else() {
    let mut editor = ToolbarEditor::default();
    let mut bar = two_tabs();
    editor.select(vec![0, 0]);

    editor.choose_size(&mut bar, GroupSize::SmallThreeRows);

    let mut expected = two_tabs();
    if let Some(Item::Group { items, .. }) = expected.items.first_mut()
        && let Some(Item::Group { size, .. }) = items.first_mut()
    {
        *size = GroupSize::SmallThreeRows;
    }
    assert_ne!(
        expected,
        two_tabs(),
        "the premise: a1 was made small on 3 rows"
    );
    assert_eq!(bar, expected, "a1 was not made small on 3 rows, alone");

    editor.select(vec![0, 0, 0]);
    editor.choose_size(&mut bar, GroupSize::Large);
    assert_eq!(bar, expected, "a size was written with a command selected");
}

#[test]
fn a_dragged_node_is_selected_at_its_new_place() {
    let mut editor = ToolbarEditor::default();
    let mut bar = two_tabs();
    editor.select(vec![1, 0, 0]);

    editor.drop_node(&mut bar, &[0, 0, 0], Landing::Between(vec![0, 0, 3]));

    assert_eq!(
        bar.at(&[0, 0, 2]),
        Some(&Item::Command(Command::Undo)),
        "Undo, let go on the line after NewSketch, is not last in a1",
    );
    assert_eq!(
        editor.selected(),
        [0, 0, 2],
        "the selection did not follow Undo to its new place",
    );
}

#[test]
fn a_refused_drop_leaves_the_bar_and_the_selection_as_they_were() {
    let mut taken = two_tabs();
    let mut editor = ToolbarEditor::default();
    editor.drop_node(&mut taken, &[0, 1], Landing::Onto(vec![1, 0]));
    assert_eq!(
        editor.selected(),
        [1, 0, 2],
        "a2, let go on b1, is not selected there: only within itself is it refused",
    );

    for (from, landing) in [
        (vec![0, 1], Landing::Onto(vec![0, 1, 1])),
        (vec![0, 0, 0], Landing::Between(vec![1])),
    ] {
        let said = format!("the node at {from:?} let go {landing:?}");
        let mut bar = two_tabs();
        let mut editor = ToolbarEditor::default();
        editor.select(vec![0, 0, 1]);

        editor.drop_node(&mut bar, &from, landing);

        assert_eq!(bar, two_tabs(), "{said} changed the bar");
        assert_eq!(editor.selected(), [0, 0, 1], "{said} moved the selection");
    }
}

/// The list as it reads: one line per family, its heading then its commands.
fn read(families: &[Family]) -> Vec<String> {
    families
        .iter()
        .map(|family| {
            let names: Vec<&str> = family
                .commands
                .iter()
                .map(|listed| listed.name.as_str())
                .collect();
            format!("{}: {}", family.heading, names.join(", "))
        })
        .collect()
}

#[test]
fn the_list_holds_the_commands_outside_the_bar_under_their_family_in_the_order_of_all() {
    let lang = Catalogue::french();
    let bar = ToolbarLayout::default();
    let editor = ToolbarEditor::default();

    let families = editor.outside(&bar, &lang);

    assert_eq!(
        read(&families),
        [
            "Esquisse: Terminer, Recadrer, Vue d'origine, Matière devant, Vue en coupe",
            "Édition: Compacter l'historique, Tout sélectionner",
            "Outils de dessin: Inverser les côtés",
            "Cotes: Cote intelligente, Cote point à point, Cote de trait, Cote d'angle, \
             Cote de rayon",
            "Extrusion: Appliquer, Annuler l'extrusion, Appliquer le chanfrein ou le congé",
            "Fenêtre: Panneau Historique, Ancrer / détacher la barre",
        ],
    );
    let commands: Vec<Command> = families
        .iter()
        .flat_map(|family| family.commands.iter().map(|listed| listed.command))
        .collect();
    assert_eq!(
        commands,
        bar.commands_outside(),
        "a name stands for another command"
    );
}

fn listed_names(editor: &ToolbarEditor, bar: &ToolbarLayout, lang: &Catalogue) -> Vec<String> {
    editor
        .outside(bar, lang)
        .into_iter()
        .flat_map(|family| family.commands.into_iter().map(|listed| listed.name))
        .collect()
}

#[test]
fn a_command_added_leaves_the_list_and_comes_back_once_removed() {
    let lang = Catalogue::french();
    let mut bar = ToolbarLayout::default();
    let mut editor = ToolbarEditor::default();
    let smart = "Cote intelligente".to_string();
    assert!(
        listed_names(&editor, &bar, &lang).contains(&smart),
        "the default bar does not hold « Cote intelligente », and the list does not offer it",
    );

    editor.add_command(&mut bar, Command::DimensionAuto);
    assert!(
        !listed_names(&editor, &bar, &lang).contains(&smart),
        "« Cote intelligente » was added to the bar, and the list still offers it",
    );

    editor.select(vec![0, 5]);
    editor.remove(&mut bar);
    assert!(
        listed_names(&editor, &bar, &lang).contains(&smart),
        "« Cote intelligente » was taken out of the bar, and the list does not offer it again",
    );
}

#[test]
fn add_puts_the_command_where_the_bar_says_and_selects_it_there() {
    let mut beside = two_tabs();
    let mut editor = ToolbarEditor::default();
    editor.select(vec![0, 0, 1]);
    editor.add_command(&mut beside, Command::DimensionAuto);
    assert_eq!(
        beside.at(&[0, 0, 3]),
        Some(&Item::Command(Command::DimensionAuto)),
        "Redo selected: « Cote intelligente » is not last in a1, the group holding it",
    );
    assert_eq!(
        editor.selected(),
        [0, 0, 3],
        "the command added is not selected"
    );

    let mut first = two_tabs();
    let mut editor = ToolbarEditor::default();
    editor.add_command(&mut first, Command::DimensionAuto);
    assert_eq!(
        first.at(&[0, 2]),
        Some(&Item::Command(Command::DimensionAuto)),
        "nothing selected: « Cote intelligente » is not last in the first tab",
    );
    assert_eq!(
        editor.selected(),
        [0, 2],
        "the command added is not selected"
    );
}

#[test]
fn a_command_dropped_from_the_list_lands_there_selected_and_never_at_the_root() {
    let mut bar = two_tabs();
    let mut editor = ToolbarEditor::default();
    editor.select(vec![1, 0, 0]);
    editor.drop_command(
        &mut bar,
        Command::DimensionAuto,
        Landing::Between(vec![0, 0, 1]),
    );
    assert_eq!(
        bar.at(&[0, 0, 1]),
        Some(&Item::Command(Command::DimensionAuto)),
        "« Cote intelligente », let go between Undo and Redo, is not there",
    );
    assert_eq!(
        editor.selected(),
        [0, 0, 1],
        "the command dropped is not selected"
    );

    let mut refused = two_tabs();
    let mut editor = ToolbarEditor::default();
    editor.select(vec![1, 0, 0]);
    editor.drop_command(
        &mut refused,
        Command::DimensionAuto,
        Landing::Between(vec![1]),
    );
    assert_eq!(
        refused,
        two_tabs(),
        "a command let go at the root was taken"
    );
    assert_eq!(
        editor.selected(),
        [1, 0, 0],
        "a refused drop moved the selection"
    );
}

#[test]
fn the_search_keeps_the_names_holding_it_whatever_the_case_and_the_accents() {
    let lang = Catalogue::french();
    let bar = ToolbarLayout::default();
    let mut editor = ToolbarEditor::default();
    let dimensions = [
        "Outils de dessin: Inverser les côtés",
        "Cotes: Cote intelligente, Cote point à point, Cote de trait, Cote d'angle, \
         Cote de rayon",
    ];

    for (search, expected) in [
        ("cote", dimensions.as_slice()),
        ("COTÉ", dimensions.as_slice()),
        ("selectionner", ["Édition: Tout sélectionner"].as_slice()),
        (
            "HISTORIQUE",
            [
                "Édition: Compacter l'historique",
                "Fenêtre: Panneau Historique",
            ]
            .as_slice(),
        ),
    ] {
        editor.search = search.to_string();
        assert_eq!(
            read(&editor.outside(&bar, &lang)),
            expected,
            "the search reads « {search} »",
        );
    }
}

#[test]
fn a_search_no_name_holds_shows_no_family_and_an_emptied_one_shows_them_all() {
    let lang = Catalogue::french();
    let bar = ToolbarLayout::default();
    let mut editor = ToolbarEditor::default();
    let everything = read(&editor.outside(&bar, &lang));

    editor.search = "fenetre".to_string();
    assert_eq!(
        read(&editor.outside(&bar, &lang)),
        Vec::<String>::new(),
        "« fenetre » is a heading, « Fenêtre », and no command's name",
    );

    editor.search = String::new();
    assert_eq!(read(&editor.outside(&bar, &lang)), everything);
    assert_eq!(
        everything.len(),
        6,
        "an empty search does not list the six families outside the default bar: {everything:?}",
    );
}

#[test]
fn reset_puts_back_the_whole_default_layout_and_nothing_stays_selected() {
    let mut bar = ToolbarLayout {
        edge: Edge::Left,
        show_logo: false,
        logo_text: "Workshop".to_string(),
        show_labels: false,
        ..two_tabs()
    };
    let mut editor = ToolbarEditor::default();
    editor.select(vec![0, 0, 1]);

    editor.reset(&mut bar);

    assert_eq!(
        bar,
        ToolbarLayout::default(),
        "the tree, the position, the switches and the logo text are not all back",
    );
    assert!(
        editor.selected().is_empty(),
        "{:?} is still selected in a bar that was put back",
        editor.selected(),
    );
}

#[test]
fn the_tree_lists_every_node_in_order_a_tab_first_then_what_it_holds() {
    let lang = Catalogue::french();
    let editor = ToolbarEditor::default();

    let rows = editor.rows(&two_tabs(), &Shortcuts::default(), &lang);

    let read: Vec<(Vec<usize>, &str)> = rows
        .iter()
        .map(|row| (row.path.clone(), row.name.as_str()))
        .collect();
    assert_eq!(
        read,
        [
            (vec![0], "A"),
            (vec![0, 0], "a1"),
            (vec![0, 0, 0], "Annuler"),
            (vec![0, 0, 1], "Rétablir"),
            (vec![0, 0, 2], "Nouvelle esquisse"),
            (vec![0, 1], "a2"),
            (vec![0, 1, 0], "Ligne"),
            (vec![0, 1, 1], "a2x"),
            (vec![0, 1, 1, 0], "Arc"),
            (vec![0, 1, 1, 1], "Centre, départ et arrivée"),
            (vec![1], "B"),
            (vec![1, 0], "b1"),
            (vec![1, 0, 0], "Exporter en STEP…"),
            (vec![1, 0, 1], "— séparateur —"),
        ],
    );

    let what: Vec<(Vec<usize>, bool, Option<Command>)> = rows
        .iter()
        .map(|row| (row.path.clone(), row.group, row.command))
        .filter(|(path, _, _)| [vec![0, 0], vec![0, 0, 0], vec![1, 0, 1]].contains(path))
        .collect();
    assert_eq!(
        what,
        [
            (vec![0, 0], true, None),
            (vec![0, 0, 0], false, Some(Command::Undo)),
            (vec![1, 0, 1], false, None),
        ],
        "a row does not say what it stands for: the group a1, the command Undo, a separator",
    );

    let default = editor.rows(&ToolbarLayout::default(), &Shortcuts::default(), &lang);
    assert_eq!(
        default.first().map(|row| row.name.as_str()),
        Some("Esquisse"),
        "a group of the default bar is not read under its name",
    );
}

#[test]
fn where_a_drop_lands_on_a_row_depends_on_how_far_down_it_is_let_go() {
    let rows =
        ToolbarEditor::default().rows(&two_tabs(), &Shortcuts::default(), &Catalogue::french());
    let row = |path: &[usize]| {
        rows.iter()
            .find(|row| row.path == path)
            .unwrap_or_else(|| panic!("no row at {path:?}"))
    };
    let (top, bottom) = (100.0, 120.0);

    for (path, y, expected, what) in [
        (
            vec![0, 0, 1],
            101.0,
            Landing::Between(vec![0, 0, 1]),
            "Redo, its top fifth",
        ),
        (
            vec![0, 0, 1],
            108.0,
            Landing::Between(vec![0, 0, 1]),
            "Redo, its upper half",
        ),
        (
            vec![0, 0, 1],
            112.0,
            Landing::Between(vec![0, 0, 2]),
            "Redo, its lower half",
        ),
        (
            vec![0, 0, 1],
            119.0,
            Landing::Between(vec![0, 0, 2]),
            "Redo, its bottom",
        ),
        (
            vec![0, 1, 1, 1],
            115.0,
            Landing::Between(vec![0, 1, 1, 2]),
            "ArcByCenter, the last of a2x, its lower half",
        ),
        (
            vec![0, 1],
            101.0,
            Landing::Between(vec![0, 1]),
            "the group a2, its top fifth",
        ),
        (
            vec![0, 1],
            108.0,
            Landing::Onto(vec![0, 1]),
            "the group a2, its upper half",
        ),
        (
            vec![0, 1],
            119.0,
            Landing::Onto(vec![0, 1]),
            "the group a2, its bottom",
        ),
        (
            vec![1, 0, 1],
            115.0,
            Landing::Between(vec![1, 0, 2]),
            "a separator, its lower half",
        ),
    ] {
        assert_eq!(
            row(&path).landing(top, bottom, y),
            expected,
            "let go at y = {y} on {what}, the row standing from {top} to {bottom}",
        );
    }
}

#[test]
fn a_drop_is_accepted_only_where_it_would_be_taken_and_asking_changes_nothing() {
    let bar = two_tabs();
    let smart = Carried::Command(Command::DimensionAuto);
    let a2 = Carried::Node(vec![0, 1]);
    let undo = Carried::Node(vec![0, 0, 0]);

    for (carried, at, taken, what) in [
        (
            &smart,
            Landing::Between(vec![0, 0, 1]),
            true,
            "a command, between Undo and Redo",
        ),
        (
            &smart,
            Landing::Onto(vec![0, 1]),
            true,
            "a command, onto the group a2",
        ),
        (
            &smart,
            Landing::Between(vec![1]),
            false,
            "a command, between the two tabs",
        ),
        (
            &smart,
            Landing::Between(vec![2]),
            false,
            "a command, after the last tab",
        ),
        (
            &undo,
            Landing::Between(vec![1, 0, 1]),
            true,
            "Undo, into b1",
        ),
        (
            &undo,
            Landing::Between(vec![1]),
            false,
            "Undo, between the two tabs",
        ),
        (
            &a2,
            Landing::Onto(vec![1, 0]),
            true,
            "the group a2, onto b1",
        ),
        (
            &a2,
            Landing::Between(vec![1]),
            true,
            "the group a2, between the two tabs",
        ),
        (
            &a2,
            Landing::Onto(vec![0, 1]),
            false,
            "the group a2, onto itself",
        ),
        (
            &a2,
            Landing::Onto(vec![0, 1, 1]),
            false,
            "the group a2, onto a2x within it",
        ),
        (
            &a2,
            Landing::Between(vec![0, 1, 0]),
            false,
            "the group a2, above its own first child",
        ),
    ] {
        assert_eq!(accepts(&bar, carried, &at), taken, "{what}");
    }
    assert_eq!(
        bar,
        two_tabs(),
        "asking where a drop would be taken changed the bar"
    );
}

/// The type a row reads, beside its name, in the tree drawn from `bar`.
fn kinds(bar: &ToolbarLayout) -> Vec<(Vec<usize>, Option<String>)> {
    ToolbarEditor::default()
        .rows(bar, &Shortcuts::default(), &Catalogue::french())
        .into_iter()
        .map(|row| (row.path, row.kind))
        .collect()
}

#[test]
fn a_group_s_row_says_tab_group_or_menu_and_counts_its_direct_children() {
    let said = |kind: &str| Some(kind.to_string());
    assert_eq!(
        kinds(&two_tabs()),
        [
            (vec![0], said("onglet")),
            (vec![0, 0], said("groupe · 3")),
            (vec![0, 0, 0], None),
            (vec![0, 0, 1], None),
            (vec![0, 0, 2], None),
            (vec![0, 1], said("groupe · 2")),
            (vec![0, 1, 0], None),
            (vec![0, 1, 1], said("menu · 2")),
            (vec![0, 1, 1, 0], None),
            (vec![0, 1, 1, 1], None),
            (vec![1], said("onglet")),
            (vec![1, 0], said("groupe · 2")),
            (vec![1, 0, 0], None),
            (vec![1, 0, 1], None),
        ],
    );

    let a_tab_sized_as_a_menu = ToolbarLayout {
        items: vec![Item::Group {
            name: "T".to_string(),
            size: GroupSize::Menu,
            items: vec![Item::Command(Command::Undo)],
        }],
        ..ToolbarLayout::default()
    };
    assert_eq!(
        kinds(&a_tab_sized_as_a_menu).first(),
        Some(&(vec![0], said("onglet"))),
        "a top-level group is a tab, whatever its size",
    );
}

#[test]
fn a_command_s_row_carries_the_key_the_profile_binds_to_it() {
    let mut keys = Shortcuts::default();
    keys.bind(Command::Undo, Chord::new(Key::Q).cmd());

    let rows = ToolbarEditor::default().rows(&two_tabs(), &keys, &Catalogue::french());

    let key_of = |path: &[usize]| {
        rows.iter()
            .find(|row| row.path == path)
            .map(|row| row.key.as_deref())
    };
    assert_eq!(
        key_of(&[0, 0, 0]),
        Some(Some("Cmd+Q")),
        "Undo, bound to Cmd+Q in this profile",
    );
    assert_eq!(key_of(&[0, 0, 1]), Some(Some("Cmd+Maj+Z")), "Redo");
    assert_eq!(key_of(&[0, 1, 0]), Some(Some("L")), "Line");
    assert_eq!(key_of(&[0, 1, 1, 0]), Some(None), "Arc, bound to no key");
    assert_eq!(key_of(&[0, 1]), Some(None), "the group a2");
}
