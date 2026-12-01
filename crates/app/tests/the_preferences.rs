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
//!   `docs/redesign/icons/` and to `icons.md` —
//!   `the_seven_section_icons_are_drawn_listed_and_declared`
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
