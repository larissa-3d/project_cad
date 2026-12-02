//! The « Barre d'outils » section of the preferences, driven through the whole
//! application: its position and switches, the tree of the bar with its
//! actions and its drag, the commands outside the bar with their search, and
//! the reset (`docs/redesign/preferences.md` R3).
//!
//! Closes #747.
//! - « Position » is a segmented selector with five choices (`Edge::ALL`, in
//!   that order); clicking one writes `layout.edge` —
//!   `the_position_offers_the_five_edges_in_order_and_a_click_writes_the_edge`
//! - « Logo » and « Noms des boutons » are switches writing `show_logo` and
//!   `show_labels`; the logo text stays editable beside « Logo » —
//!   `the_logo_and_button_names_switches_write_their_fields`,
//!   `the_logo_text_is_typed_beside_the_logo_switch`
//! - The tree shows tab › group › command or menu. Each node carries its icon,
//!   its shortcut key (C14) and its type: « onglet » for a top-level group,
//!   « groupe · n » for a nested group, « menu · n » for a group of size
//!   `Menu`, `n` being its direct children —
//!   `each_group_of_the_tree_says_tab_group_or_menu_and_counts_its_direct_children`,
//!   `a_command_of_the_tree_shows_its_shortcut_key`,
//!   `a_command_of_the_tree_wears_its_icon`
//! - The actions keep their effect: « Grouper » (nest), « Dégrouper »
//!   (unnest), ↑, ↓, « Renommer », « + Séparateur », « Retirer ». All are
//!   disabled while nothing is selected —
//!   `the_seven_actions_are_greyed_while_nothing_is_selected`,
//!   `group_puts_the_selected_node_in_the_group_before_it_and_ungroup_takes_it_back_out`,
//!   `the_arrows_move_the_selected_node_among_its_siblings`,
//!   `rename_gives_the_selected_group_the_typed_name`,
//!   `a_separator_is_added_where_the_selection_is`,
//!   `remove_takes_the_selected_node_out_of_the_bar`
//! - With a group selected, a segmented selector offers « Grands », « Petits ·
//!   2 rangées », « Petits · 3 rangées » and « Menu ». The choice writes the
//!   group's `GroupSize` in the profile and the ribbon follows at once —
//!   `a_selected_group_offers_four_sizes_and_the_ribbon_follows_the_choice_at_once`,
//!   `the_sizes_are_offered_only_while_a_group_is_selected`
//! - A node is dragged: an insertion line appears between two siblings of any
//!   level and dropping there puts the node there; dropping on a group makes it
//!   that group's last child —
//!   `a_node_dragged_between_two_siblings_lands_between_them`,
//!   `a_node_dragged_onto_a_group_becomes_its_last_child`; the rule at every
//!   level in `crates/prefs/src/toolbar/tests.rs`, under its own block; the
//!   insertion line is painted, which no assertion reaches, and is looked at in
//!   « To try it »
//! - Dropping a group into itself or one of its descendants is refused: the bar
//!   does not change. A moved node stays selected at its new place —
//!   `a_moved_node_stays_selected_at_its_new_place`; the refusal and the path
//!   the selection follows in `crates/prefs/src/toolbar/tests.rs`, under its own
//!   block
//! - Top-level entries are groups only: dropping a command or a separator at
//!   the root is refused — no test: in this file; held in
//!   `crates/prefs/src/toolbar/tests.rs` by
//!   `a_command_or_a_separator_let_go_at_the_root_is_refused`, under its own
//!   block, the screen handing every drop to that rule
//! - The right-hand list shows only the commands absent from the tree, under
//!   their family. A command added to the bar leaves the list; a command removed
//!   from the bar comes back to it —
//!   `the_list_holds_only_the_commands_outside_the_bar_under_their_family`,
//!   `a_command_added_leaves_the_list_and_comes_back_once_removed`; which
//!   commands are outside in `crates/prefs/src/toolbar/tests.rs`, under its own
//!   block
//! - A search field filters that list on the displayed name, ignoring case and
//!   accents —
//!   `the_search_keeps_the_commands_whose_name_holds_it_whatever_the_case_and_the_accents`
//! - « Ajouter » puts the command in the selected group, or in the group holding
//!   the selection; with no selection, in the first group of the bar —
//!   `add_puts_the_command_in_the_selected_group`; the three cases, and a bar
//!   holding no group, in `crates/prefs/src/toolbar/tests.rs`, under its own
//!   block
//! - A command of the list can also be dragged into the tree, under the rules 6
//!   to 8 — `a_command_dragged_from_the_list_onto_a_group_lands_in_it`; the
//!   rules in `crates/prefs/src/toolbar/tests.rs`, under its own block
//! - « Glissez une commande vers l'arbre pour la placer. » is shown under the
//!   list — `the_hint_to_drag_a_command_stands_under_the_list`
//! - « Réinitialiser la barre d'outils » puts the whole `ToolbarLayout` of the
//!   active profile back to the redesign's ribbon — tree, position and
//!   switches — with no confirmation, as the button does today —
//!   `resetting_puts_back_the_whole_default_layout_without_asking`; what the
//!   redesign's ribbon holds is `ToolbarLayout::default()`, held in
//!   `crates/prefs/src/toolbar/tests.rs` by the three
//!   `the_default_..._tab_holds_...` tests
//! - The saved profile reads and writes the edited layout; an older profile is
//!   overwritten or ignored, no migration — no test: in this file; held in
//!   `crates/prefs/src/profiles/tests.rs` by
//!   `a_toolbar_edited_in_every_field_the_editor_writes_reads_back_as_left`,
//!   under its own block. No migration is written: a settings file of another
//!   version opens on the defaults, as
//!   `a_default_profile_saved_with_the_old_ribbon_takes_the_new_one_at_load`
//!   already holds
//! - A command removed from the bar stays reachable by its key and from the
//!   list on the right —
//!   `a_command_removed_from_the_bar_still_answers_its_key_and_is_listed_on_the_right`
//! - Shortcuts are not edited here — no test: out of scope; the section shows
//!   each key (bullet 3) and offers nothing to change it, the « Raccourcis »
//!   section being where a key is edited
