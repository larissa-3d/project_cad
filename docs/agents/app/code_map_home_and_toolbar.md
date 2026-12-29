# larissa_app — the home screen and the toolbar

Where the toolbar, the framed row of tools, the recent parts and the alerts of the part live.
Back to the [crate page](README.md).

| What one is after | File | Way in |
| --- | --- | --- |
| Toolbar — « Recadrer », « Vue en coupe » and « Matière devant » sit in the view bar, and on the ribbon only if put back from the preferences | `app/src/screens/ribbon/` | `view.rs` draws, `state.rs` says what a command is in, `Drawn` is what it is told about the part |
| The icon each button of the toolbar wears: the one a command is looked up to, and for the matter in front of the sketch the one of the state it is in — the view bar's buttons wear the same | `app/src/screens/ribbon/icons.rs`, `app/src/screens/ribbon/state.rs` | `of`, `matter_in_front`; `icon` |

- The view bar, at the bottom right of the view: « Recadrer » with its key, « Vue en coupe » pressed
  while a section is on, « Matière devant : … » opening a menu of its three states, then the
  cursor's coordinates; what is picked on it is run as a command
  File: `app/src/screens/view_bar/`, `app/src/app.rs`, `app/src/commands.rs`
  Way in: `state.rs` `ViewBar::of`, `Offered`, `MatterInFrontMenu`, `Asked`, `view.rs` `show`;
  `show_part`; `run`
- The cursor's coordinates on the bar: on the sketch's plane while one is open, the point of the
  part under the cursor in the free view, « — » over nothing, in the scale bar's unit, two decimals
  after a comma, the bar keeping room for the longest
  File: `app/src/screens/view_bar/state.rs`, `app/src/screens/viewport/matter.rs`
  Way in: `Pointed::of`, `coordinates`, `widest_coordinates`; `ViewportState::point_of_the_part_at`

| What one is after | File | Way in |
| --- | --- | --- |
| The button « Vue d'origine » beside the cube: under it, above it in a bottom corner, gone while a sketch is open; clicked, it is run as a command | `app/src/screens/origin_view/`, `app/src/app.rs`, `app/src/commands.rs` | `state.rs` `OriginViewButton::of`, `view.rs` `show`; `show_part`; `run` |
| A framed row of tools standing over a view at a given point, kept inside it | `app/src/ui/floating_bar.rs` | `floating_row` |

- A bar of tools over a view, against its bottom right corner: its buttons, a menu button, a
  separator and a reading in figures kept in a room of its own; in a view too narrow for it, its
  buttons shed their names and keys into their tooltips, then its reading goes
  File: `app/src/ui/floating_bar.rs`, `app/src/screens/view_bar/view.rs`
  Way in: `floating_bar`, `bar_button`, `bar_menu`, `bar_separator`, `bar_reading`,
  `TOP_ABOVE_THE_EDGE`; `BarForm::fitting`, `bar_button_words`, `bar_menu_words`,
  `bar_reading_width`; `form`

| What one is after | File | Way in |
| --- | --- | --- |
| Settings screen | `app/src/screens/settings/` | `show(...)`, one file per section; `choice`, `labelled_choice` an exclusive setting drawn as a segmented selector; `header.rs` the header — the profile in use and what can be done with it, shared with the « Profils » page (`duplicate_active`, `remove_active`), and the cross |

- The « Barre d'outils » page of the preferences: « Position » and the two switches; the tree in
  tree rows standing flush, a command's row wearing its ribbon icon at a row's size and the key
  bound to it, a group's its type and no icon, under the seven actions, the name field and
  « + Groupe », the sizes of a selected group under the tree so that selecting moves no row; the
  commands outside the bar beside it, narrowed by the search with no regard to case or accents, each
  with its « Ajouter »; what is selected after each action, a drag or an « Ajouter »; the reset
  File: `app/src/screens/settings/toolbar/state.rs`, `app/src/screens/settings/toolbar/view.rs`,
  `app/src/ui/tree_row.rs`
  Way in: `ToolbarEditor`, `TreeRow`, `SizeChoice`, `Family`; `section`, `node`, `entry`;
  `icon_size`

| What one is after | File | Way in |
| --- | --- | --- |
| Start menu: the title, then the « Nouveau » card beside the recent parts | `app/src/screens/start_menu.rs` | `show(...)` → `StartMenuAction` |

- The recent parts, « N pièces » on the right of their title and nothing there while there is none,
  the empty card then saying none was opened and how to make one, else a card holding the lines, a
  thin rule between two; a recent part's line: its picture, its name over
  « folder · N esquisses · N extrusions », the hour it was opened in monospace and a › chevron, a
  click anywhere on it opening the part; the folder read below the parts folder, the root as the
  parts folder and a folder outside it by its whole path; what each part holds, from its archive's
  index, and its picture read in one glance at its file once its line changes, never every frame nor
  for a line left as it was (#745); a STEP's line « folder · Fichier STEP » with no picture, its
  file never read for it (#1214)
  File: `app/src/screens/start_menu/state.rs`, `app/src/screens/start_menu/view.rs`,
  `app/src/wording/library.rs`
  Way in: `StartMenu::follow`, `StartMenu::lines`, `StartMenu::lines_counted`,
  `StartMenu::picture_of`, `RecentLine`; `show`, `recent_line`; `where_a_part_lies`
- The « Nouveau » card of the home screen, drawn whole: « Type », the name, where the part goes and
  « Créer ↵ », which ↵ in the name field does too; the folder is the one chosen in the column, else
  a pick of « Choisir… » until the column's selection changes or the folder leaves the library;
  « Choisir… » offers the root first, then each folder by its depth, in a list that scrolls
  File: `app/src/screens/new_card/state.rs`, `app/src/screens/new_card/view.rs`,
  `app/src/screens/explorer/state.rs`, `app/src/wording/library.rs`
  Way in: `NewCard::folder`, `NewCard::make`, `folders_offered`; `show`; `Explorer::chosen_folder`,
  `Explorer::is_a_folder`; `folder`, `parts_folder`
- A STEP or an STL file imported: the one import under the « Nouveau » card asks the system's open
  dialog, which offers the extensions a file may be named with in either case, a file named `.stl`
  in any case is read as a mesh, once a modal has asked in which unit its numbers are written —
  millimetres, centimetres, metres or inches, millimetres chosen first, « Annuler » opening nothing
  — and any other as STEP at once, and the file is opened as a reference part — named after it, its
  title bar saying it cannot be modified (#1185, #1186); a STEP handed to `open_part`, as the command
  line, the recent parts and the library's column do, is imported the same way, while an `.stl` is
  refused there, its unit being asked by the import alone; so a STEP that opened is among the recent
  parts, under its file's name with its extension, and an STL is not (#1214)
  File: `app/src/app/opening.rs`, `app/src/app/unit_question.rs`, `app/src/screens/start_menu.rs`,
  `app/src/screens/start_menu/view.rs`, `app/src/ports/file_dialogs.rs`,
  `app/src/adapters/file_dialogs.rs`
  Way in: `CaoApp::import`, `import_step`, `import_stl`, `open_imported`, `ask_the_unit`,
  `UnitAsked`, `Unit`, `create_new_part`, `open_part`, `is_a_step`, `is_an_stl`, `open_document`,
  `open_unremembered`, `StartMenuAction::Import`, `FileDialogs::open_from`, `extensions_offered`,
  `IMPORTED_EXTENSIONS`;
  `app/tests/importing_a_step_file.rs`, `app/tests/importing_an_stl_file.rs`,
  `app/tests/opening_a_step_file_from_anywhere.rs`
- An import made editable, from the button beside the notice that it cannot be modified: the save
  dialog on its name, the part written there by `larissa_part`, which checks the path, and only then
  opened in the import's place, seen from where the import was; a refusal or a failed write leaves
  the import open and takes the pill; greyed with its reason on an STL, on several bodies and on a
  file too long (#1196)
  File: `app/src/app/opening.rs`, `app/src/screens/title_bar/`,
  `app/src/screens/viewport/opening_view.rs`, `app/src/wording/making_editable.rs`
  Way in: `CaoApp::make_editable`, `PartDocument::made_editable_in`; `TitleBar::make_editable`,
  `Asked`; `ViewportState::stand_as`; `why_not`, `not_made`;
  `app/tests/making_an_import_editable.rs`
- A reference part changes under no command and takes no new sketch: every command that would draw
  in it, raise or cut matter, blend an edge, move through its history or rewrite it is neither
  offered nor run, while the views, the exports, the history panel and the window around it stay; a
  click in the free view starts no sketch on a face (#1185)
  File: `app/src/screens/ribbon/state.rs`, `app/src/commands.rs`,
  `app/src/screens/viewport/input/planes.rs`
  Way in: `changes_the_part`, `is_enabled`, `run`, `choose_a_plane`
- Title bar of the part screen: « Accueil » with its icon, the part's name, its path on hover, and
  where the view stands in a pill — the sketch open, the section view, the kept section shown, the
  plane, or the free view, and a pill naming the file a reference part was read from, or the import
  a part was made from, a long name cut short before it pushes the rest out of the window — then the
  message, in the middle of the window, or an error in its place until the next message or command
  File: `app/src/screens/title_bar/`, `app/src/screens/mod.rs`, `app/src/wording/view.rs`
  Way in: `state.rs` `TitleBar::of`, `Said`, `Covering`, `settle`, `notice`, `view.rs`
  `show`; `OpenPart::covering`; `Standing`, `standing_on`
- The part's alerts: one for each element wearing a badge in the tree, and one for each chamfer or
  fillet of an edge a replay could not build, which has no row — its history line's name,
  « non construite », and why in the user's words (#920), offering « Modifier » alone, which reopens
  the step (#988); and a warning for a part read from a mesh that is not closed,
  « maillage ouvert », saying its volume is not reliable, offering neither button (#1186)
  File: `app/src/screens/title_bar/state.rs`, `app/src/wording/alerts.rs`,
  `app/src/screens/part_tree/state/flagged.rs`, `app/src/ui/alert_line.rs`
  Way in: `alerts_of`, `blends_not_built`, `open_mesh`, `Alert`, `Alert::offers`, `asks`,
  `About::Blend`, `About::Body`, `blend_not_built`, `alert_line`
- The pill over the view while a sketch is open: its name, the kept section it was laid on or else
  its plane, the degrees of freedom the solver leaves it, and « Terminer ↵ », which finishes it as
  the key does
  File: `app/src/screens/sketch_pill/`, `app/src/wording/view.rs`, `app/src/ui/pill.rs`,
  `app/src/ui/primary_button.rs`, `app/src/app.rs`
  Way in: `SketchPill::of`, `Left`, `show`; `kept_section`; `floating_pill`, `name_and_detail`,
  `note`; `primary_button`; `show_part`
