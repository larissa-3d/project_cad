//! The « Barre d'outils » section of the preferences, driven through the whole
//! application: its position and switches, the tree of the bar with its
//! actions and its drag, the commands outside the bar with their search, and
//! the reset (`docs/redesign/preferences.md` R3).
//!
//! What the section decides is held with no window, beside its presenter, in
//! `crates/app/src/screens/settings/toolbar/state/tests.rs`; what the tree
//! does to itself, in `crates/prefs/src/toolbar/tests.rs`. Each under its own
//! block. This file holds what only the drawn window shows, and its tests come
//! with the drawing: until then a bullet says where its share is held and
//! names the test the window will answer it with.
//!
//! Closes #747.
//! - « Position » is a segmented selector with five choices (`Edge::ALL`, in
//!   that order); clicking one writes `layout.edge` — no test: yet; it is the
//!   drawing's, and comes with it as
//!   `the_position_offers_the_five_edges_in_order_and_a_click_writes_the_edge`
//! - « Logo » and « Noms des boutons » are switches writing `show_logo` and
//!   `show_labels`; the logo text stays editable beside « Logo » — no test:
//!   yet; it is the drawing's, and comes with it as
//!   `the_logo_and_button_names_switches_write_their_fields` and
//!   `the_logo_text_is_typed_beside_the_logo_switch`
//! - The tree shows tab › group › command or menu. Each node carries its icon,
//!   its shortcut key (C14) and its type: « onglet » for a top-level group,
//!   « groupe · n » for a nested group, « menu · n » for a group of size
//!   `Menu`, `n` being its direct children — no test: in this file yet; the
//!   rows, their type and their key are held with no window by
//!   `a_group_s_row_says_tab_group_or_menu_and_counts_its_direct_children` and
//!   the two tests beside it in the presenter's tests; the icon and the row
//!   drawn come with the drawing, as `a_command_of_the_tree_wears_its_icon`
//! - The actions keep their effect: « Grouper » (nest), « Dégrouper »
//!   (unnest), ↑, ↓, « Renommer », « + Séparateur », « Retirer ». All are
//!   disabled while nothing is selected — no test: in this file yet; each
//!   action, the greying and what « + Séparateur » and the kept « + Groupe »
//!   do are held with no window by the presenter's tests; the buttons drawn
//!   greyed come with the drawing, as
//!   `the_seven_actions_are_greyed_while_nothing_is_selected`. « Retirer » is
//!   kept, though the mockup does not draw it, as the issue decided
//! - With a group selected, a segmented selector offers « Grands », « Petits ·
//!   2 rangées », « Petits · 3 rangées » and « Menu ». The choice writes the
//!   group's `GroupSize` in the profile and the ribbon follows at once — no
//!   test: in this file yet; the offer and the write are held with no window by
//!   the presenter's tests, how the ribbon draws a size by
//!   `crates/app/tests/ribbon_groups.rs`; the selector drawn and the ribbon
//!   following at once come with the drawing, as
//!   `a_selected_group_offers_four_sizes_and_the_ribbon_follows_the_choice_at_once`
//! - A node is dragged: an insertion line appears between two siblings of any
//!   level and dropping there puts the node there; dropping on a group makes it
//!   that group's last child — no test: in this file yet; the rule at every
//!   level is held in `crates/prefs/src/toolbar/tests.rs`; the drag in the
//!   window comes with the drawing, as
//!   `a_node_dragged_between_two_siblings_lands_between_them` and
//!   `a_node_dragged_onto_a_group_becomes_its_last_child`; the insertion line
//!   is painted, which no assertion reaches, and is looked at in « To try it »
//! - Dropping a group into itself or one of its descendants is refused: the bar
//!   does not change. A moved node stays selected at its new place — no test:
//!   in this file; the refusal is held in `crates/prefs/src/toolbar/tests.rs`,
//!   the selection following the node by the presenter's tests
//! - Top-level entries are groups only: dropping a command or a separator at
//!   the root is refused — no test: in this file; held in
//!   `crates/prefs/src/toolbar/tests.rs` by
//!   `a_command_or_a_separator_let_go_at_the_root_is_refused`, the presenter
//!   handing every drop to that rule
//! - The right-hand list shows only the commands absent from the tree, under
//!   their family. A command added to the bar leaves the list; a command removed
//!   from the bar comes back to it — no test: in this file yet; which commands
//!   are outside is held in `crates/prefs/src/toolbar/tests.rs`, the list under
//!   its headings by the presenter's tests; the list drawn comes with the
//!   drawing, as
//!   `the_list_holds_only_the_commands_outside_the_bar_under_their_family`. The
//!   list offers the commands of `Command::ALL`: « Accueil », which the mockup
//!   lists, is none of them and cannot be put on the toolbar today
//! - A search field filters that list on the displayed name, ignoring case and
//!   accents — no test: in this file yet; held with no window by the
//!   presenter's tests; the field drawn comes with the drawing, as
//!   `the_search_keeps_the_commands_whose_name_holds_it_whatever_the_case_and_the_accents`
//! - « Ajouter » puts the command in the selected group, or in the group holding
//!   the selection; with no selection, in the first group of the bar — no test:
//!   in this file yet; where it goes is held in
//!   `crates/prefs/src/toolbar/tests.rs`, the command added being selected by
//!   the presenter's tests; the button drawn comes with the drawing, as
//!   `add_puts_the_command_in_the_selected_group`
//! - A command of the list can also be dragged into the tree, under the rules 6
//!   to 8 — no test: in this file yet; the rules are held in
//!   `crates/prefs/src/toolbar/tests.rs` and the presenter's tests; the drag in
//!   the window comes with the drawing, as
//!   `a_command_dragged_from_the_list_onto_a_group_lands_in_it`
//! - « Glissez une commande vers l'arbre pour la placer. » is shown under the
//!   list — no test: yet; it is the drawing's, and comes with it as
//!   `the_hint_to_drag_a_command_stands_under_the_list`
//! - « Réinitialiser la barre d'outils » puts the whole `ToolbarLayout` of the
//!   active profile back to the redesign's ribbon — tree, position and
//!   switches — with no confirmation, as the button does today — no test: in
//!   this file yet; the reset is held with no window by the presenter's tests,
//!   and what the redesign's ribbon holds by the three
//!   `the_default_..._tab_holds_...` tests of `crates/prefs/src/toolbar/tests.rs`;
//!   the button and the profile saved come with the drawing, as
//!   `resetting_puts_back_the_whole_default_layout_without_asking`
//! - The saved profile reads and writes the edited layout; an older profile is
//!   overwritten or ignored, no migration — no test: in this file; held in
//!   `crates/prefs/src/profiles/tests.rs` by
//!   `a_toolbar_edited_in_every_field_the_editor_writes_reads_back_as_left`,
//!   under its own block. No migration is written: a settings file of another
//!   version opens on the defaults, as
//!   `a_default_profile_saved_with_the_old_ribbon_takes_the_new_one_at_load`
//!   already holds
//! - A command removed from the bar stays reachable by its key and from the
//!   list on the right — no test: yet; it is the whole application's, and comes
//!   with the drawing as
//!   `a_command_removed_from_the_bar_still_answers_its_key_and_is_listed_on_the_right`
//! - Shortcuts are not edited here — no test: out of scope; the section shows
//!   each key (bullet 3) and offers nothing to change it, the « Raccourcis »
//!   section being where a key is edited
